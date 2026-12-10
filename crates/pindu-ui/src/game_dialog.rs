//! The Add Game and Edit Game dialog. Games added by hand get their type (native,
//! Windows or Flatpak), folder and program or Flatpak app ID, title and options here,
//! native games whether they run on the host instead of in the Steam Linux Runtime,
//! Windows games their Proton build, prefix and installer, with a note when umu-launcher
//! is missing, and Flatpak games their installation and extra launch arguments; every
//! game can get its own cover, banner and logo, and, when edited, its own title,
//! developer, genres, release year and description (`pindu_core::metadata::edit_by_user`).

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gettextrs::gettext;
use gtk::{gio, glib};
use pindu_core::add_store::Installation;
use pindu_core::get_games::is_app_id;
use pindu_core::manual::{self, FlatpakOptions, ManualGame, WindowsOptions};
use pindu_core::metadata::{Metadata, NotAYear};
use pindu_core::model::{ArtLayout, ArtOrigin, GameId, Source};
use pindu_core::paths::{default_library_db_path, default_user_art_dir};
use pindu_core::pe::{self, Icon};
use pindu_core::proton::Defaults;
use pindu_core::sources::desktop::{self, InstalledFlatpak};
use pindu_core::store::{Store, StoreError};

use crate::artwork_dialog::{ArtworkDialog, PickerGame};
use crate::file_service::{self, PickedImage};
use crate::library_service::LibraryService;
use crate::proton_choice::{FirstChoice, ProtonChoice};
use crate::proton_launch;
use crate::session_service;
use crate::steamgriddb_service::steam_app_id;
use crate::window::PinduWindow;

// What the dialog is for: adding a game by hand or editing one.
pub use pindu_core::manual::Mode;

/// The Windows row of the Type list; the native one comes first.
const WINDOWS: u32 = 1;
/// The Flatpak row of the Type list.
const FLATPAK: u32 = 2;

/// Rows of the Flatpak installation list: Automatic, User (`--user`), System (`--system`).
const INSTALL_AUTO: u32 = 0;
const INSTALL_USER: u32 = 1;
const INSTALL_SYSTEM: u32 = 2;

/// A pending change to the user's art in one layout.
#[derive(Debug, Clone)]
pub enum ArtChange {
    /// Replace the art with a picked image.
    Set(PickedImage),
    /// Remove the user's own image.
    Remove,
}

const LAYOUTS: [ArtLayout; 3] = [ArtLayout::Cover, ArtLayout::Hero, ArtLayout::Logo];

mod imp {
    use super::*;

    #[derive(Debug, Default, gtk::CompositeTemplate)]
    #[template(resource = "/io/github/tim_van_oudheusden/pindu-launcher/ui/game_dialog.ui")]
    pub struct GameDialog {
        #[template_child]
        pub save_button: TemplateChild<gtk::Button>,
        #[template_child]
        pub toast_overlay: TemplateChild<adw::ToastOverlay>,
        #[template_child]
        pub game_group: TemplateChild<adw::PreferencesGroup>,
        #[template_child]
        pub folder_row: TemplateChild<adw::ActionRow>,
        #[template_child]
        pub executable_row: TemplateChild<adw::ComboRow>,
        #[template_child]
        pub executables: TemplateChild<gtk::StringList>,
        #[template_child]
        pub flatpak_row: TemplateChild<adw::ComboRow>,
        #[template_child]
        pub flatpaks: TemplateChild<gtk::StringList>,
        #[template_child]
        pub flatpak_id_row: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub flatpak_installation_row: TemplateChild<adw::ComboRow>,
        /// The selected Flatpak app's icon, at the start of the Installed Flatpak row
        /// while there is one.
        pub flatpak_icon_widget: gtk::Image,
        /// The installed Flatpaks listed in `flatpak_row`, after the first "Custom" item.
        pub installed_flatpaks: RefCell<Vec<InstalledFlatpak>>,
        /// The selected Flatpak app's exported icon, stored as the game's icon on add.
        pub flatpak_icon: RefCell<Option<Icon>>,
        /// Guards against re-entrant selection updates between `flatpak_row` and
        /// `flatpak_id_row`.
        pub filling_flatpak: Cell<bool>,
        #[template_child]
        pub title_row: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub arguments_row: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub working_dir_row: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub kind_row: TemplateChild<adw::ComboRow>,
        #[template_child]
        pub host_row: TemplateChild<adw::SwitchRow>,
        /// The selected Windows program's icon, at the start of the Program row while
        /// there is one (an empty prefix would still indent the row).
        pub program_icon: gtk::Image,
        #[template_child]
        pub windows_group: TemplateChild<adw::PreferencesGroup>,
        #[template_child]
        pub umu_row: TemplateChild<adw::ActionRow>,
        #[template_child]
        pub umu_link: TemplateChild<gtk::LinkButton>,
        #[template_child]
        pub proton_row: TemplateChild<adw::ComboRow>,
        #[template_child]
        pub prefix_row: TemplateChild<adw::ActionRow>,
        #[template_child]
        pub reset_prefix_button: TemplateChild<gtk::Button>,
        #[template_child]
        pub installer_row: TemplateChild<adw::ActionRow>,
        #[template_child]
        pub installer_spinner: TemplateChild<adw::Spinner>,
        #[template_child]
        pub installer_button: TemplateChild<gtk::Button>,
        #[template_child]
        pub cover_row: TemplateChild<adw::ActionRow>,
        #[template_child]
        pub hero_row: TemplateChild<adw::ActionRow>,
        #[template_child]
        pub logo_row: TemplateChild<adw::ActionRow>,
        #[template_child]
        pub details_group: TemplateChild<adw::PreferencesGroup>,
        #[template_child]
        pub display_title_row: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub developer_row: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub genres_row: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub release_year_row: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub description_group: TemplateChild<adw::PreferencesGroup>,
        #[template_child]
        pub description_view: TemplateChild<gtk::TextView>,
        /// The details of the game being edited as the dialog first showed them, once read.
        pub shown_details: RefCell<Option<Metadata>>,
        /// The manual game's original form, kept so a title-only edit does not rewrite it.
        pub original_form: RefCell<Option<ManualGame>>,
        pub mode: RefCell<Mode>,
        pub library: OnceCell<LibraryService>,
        /// The chosen game folder, as the host sees it (for native games run on the host).
        pub folder: RefCell<Option<PathBuf>>,
        /// The chosen game folder, as the sandbox sees it (for the games umu runs inside
        /// it), and for listing its programs.
        pub local_folder: RefCell<Option<PathBuf>>,
        /// The Proton row's builds.
        pub proton: OnceCell<Rc<ProtonChoice>>,
        /// The Windows game's prefix; `None` for a new one of its own.
        pub prefix: RefCell<Option<PathBuf>>,
        /// The icon of the selected Windows program.
        pub exe_icon: RefCell<Option<Icon>>,
        /// The title the dialog filled in itself, which a program's own title replaces.
        pub auto_title: RefCell<Option<String>>,
        /// Whether an installer is running; the game cannot be saved meanwhile.
        pub installing: Cell<bool>,
        pub art: RefCell<HashMap<ArtLayout, ArtChange>>,
        /// Layouts that already have art the user picked.
        pub user_art: RefCell<Vec<ArtLayout>>,
        pub remove_buttons: RefCell<HashMap<ArtLayout, gtk::Button>>,
        /// The source title, used for artwork lookup when the Add Game title is empty.
        pub game_title: RefCell<String>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for GameDialog {
        const NAME: &'static str = "PinduGameDialog";
        type Type = super::GameDialog;
        type ParentType = adw::Dialog;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
            klass.bind_template_callbacks();
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    #[gtk::template_callbacks]
    impl GameDialog {
        #[template_callback]
        fn save(&self) {
            self.obj().save();
        }

        #[template_callback]
        fn choose_folder(&self) {
            self.obj().choose_folder();
        }

        #[template_callback]
        fn form_changed(&self) {
            self.obj().update_save_button();
        }

        #[template_callback]
        fn flatpak_id_changed(&self) {
            self.obj().flatpak_id_changed();
        }

        #[template_callback]
        fn release_year_changed(&self) {
            self.obj().release_year_changed();
        }

        #[template_callback]
        fn choose_prefix(&self) {
            self.obj().choose_prefix();
        }

        #[template_callback]
        fn reset_prefix(&self) {
            self.obj().set_prefix(None);
        }

        #[template_callback]
        fn run_installer(&self) {
            self.obj().run_installer();
        }
    }

    impl ObjectImpl for GameDialog {
        fn constructed(&self) {
            self.parent_constructed();
            let dialog = self.obj();
            for layout in LAYOUTS {
                dialog.add_art_buttons(layout);
            }
            self.executable_row
                .connect_selected_item_notify(glib::clone!(
                    #[weak]
                    dialog,
                    move |_| {
                        dialog.read_program();
                        dialog.update_save_button();
                    }
                ));
            self.kind_row.connect_selected_notify(glib::clone!(
                #[weak]
                dialog,
                move |_| dialog.kind_changed()
            ));
            self.flatpak_row.connect_selected_notify(glib::clone!(
                #[weak]
                dialog,
                move |_| dialog.flatpak_selected()
            ));
            self.flatpak_installation_row
                .connect_selected_notify(glib::clone!(
                    #[weak]
                    dialog,
                    move |_| dialog.update_save_button()
                ));
            dialog.load_installed_flatpaks();
            dialog.set_prefix(None);
            self.umu_row.set_visible(!proton_launch::umu_installed());
            self.umu_link.set_uri(proton_launch::UMU_INSTALL_URI);
            self.proton
                .set(ProtonChoice::new(
                    &self.proton_row,
                    FirstChoice::Default,
                    None,
                ))
                .expect("constructed once");
            self.description_view.buffer().connect_changed(glib::clone!(
                #[weak]
                dialog,
                move |_| dialog.update_save_button()
            ));
        }
    }
    impl WidgetImpl for GameDialog {}
    impl AdwDialogImpl for GameDialog {}
}

glib::wrapper! {
    /// The Add Game and Edit Game dialog.
    pub struct GameDialog(ObjectSubclass<imp::GameDialog>)
        @extends adw::Dialog, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::ShortcutManager;
}

impl GameDialog {
    /// A dialog that adds a game by hand.
    pub fn add(library: &LibraryService) -> Self {
        let dialog: Self = glib::Object::new();
        let imp = dialog.imp();
        imp.library.set(library.clone()).expect("new dialog");
        dialog.set_title(&gettext("Add Game"));
        imp.save_button.set_label(&gettext("_Add"));
        dialog.show_art_state();
        dialog
    }

    /// A dialog that edits a game's title, details and art, plus launch options for a
    /// game added by hand.
    pub fn edit(library: &LibraryService, id: &GameId, title: &str) -> Self {
        let dialog: Self = glib::Object::new();
        let imp = dialog.imp();
        imp.library.set(library.clone()).expect("new dialog");
        let manual = id.source() == Source::Manual;
        imp.mode.replace(Mode::Edit {
            id: id.clone(),
            manual,
        });
        dialog.set_title(&gettext("Edit “{title}”").replace("{title}", title));
        imp.game_title.replace(title.to_owned());
        imp.save_button.set_label(&gettext("_Save"));
        imp.game_group.set_visible(manual);
        imp.title_row.set_visible(false);
        imp.display_title_row.set_text(title);
        imp.details_group.set_sensitive(false);
        imp.details_group.set_visible(true);
        imp.description_group.set_visible(true);
        dialog.load(id.clone(), manual);
        dialog
    }

    fn library(&self) -> &LibraryService {
        self.imp().library.get().expect("set at construction")
    }

    fn toast(&self, message: &str) {
        self.imp().toast_overlay.add_toast(adw::Toast::new(message));
    }

    /// Reads the stored form, the details the game shows and which layouts have user art,
    /// off the main thread.
    fn load(&self, id: GameId, manual: bool) {
        let dialog = self.downgrade();
        glib::spawn_future_local(async move {
            let read = gio::spawn_blocking(move || {
                let store = Store::open(&default_library_db_path()).map_err(|e| e.to_string())?;
                let form = if manual {
                    manual::read_game(&store, &id).map_err(|e| e.to_string())?
                } else {
                    None
                };
                let user_art = store
                    .artwork(&id)
                    .map_err(|e| e.to_string())?
                    .into_iter()
                    .filter(|art| art.origin == ArtOrigin::User)
                    .map(|art| art.layout)
                    .collect::<Vec<_>>();
                let game = require_game(store.game(&id).map_err(|e| e.to_string())?)?;
                let details = (Metadata::of(&game), game.title);
                Ok::<_, String>((form, user_art, details))
            })
            .await;
            let Some(dialog) = dialog.upgrade() else {
                return;
            };
            match read {
                Ok(Ok((form, user_art, details))) => {
                    dialog.imp().user_art.replace(user_art);
                    if let Some(form) = form {
                        dialog.fill(&form);
                        dialog.imp().original_form.replace(Some(form));
                    }
                    let (details, source_title) = details;
                    dialog.imp().game_title.replace(source_title);
                    dialog.fill_details(&details);
                    dialog.imp().details_group.set_sensitive(true);
                    dialog.show_art_state();
                    dialog.update_save_button();
                }
                Ok(Err(error)) => dialog.toast(&error),
                Err(_) => {}
            }
        });
    }

    /// Shows a stored game's form.
    fn fill(&self, form: &ManualGame) {
        let imp = self.imp();
        imp.title_row.set_text(&form.title);
        imp.arguments_row.set_text(&form.arguments);
        imp.working_dir_row.set_text(&form.working_dir);
        imp.host_row.set_active(form.host);
        if let Some(flatpak) = &form.flatpak {
            imp.filling_flatpak.set(true);
            imp.flatpak_id_row.set_text(&flatpak.app_id);
            imp.flatpak_installation_row
                .set_selected(installation_index(flatpak.installation));
            imp.filling_flatpak.set(false);
            imp.kind_row.set_selected(FLATPAK);
            self.sync_flatpak_selection();
            return;
        }
        if let Some(windows) = &form.windows {
            self.proton().select(windows.proton_version.clone());
            self.set_prefix(windows.prefix.clone());
            imp.kind_row.set_selected(WINDOWS);
        }
        // The stored folder is the one the game's runner sees, and the one to list.
        self.set_folder(
            form.folder.clone(),
            Some(form.folder.clone()),
            Some(form.executable.clone()),
        );
    }

    /// Shows the details the game shows, as the user can edit them.
    fn fill_details(&self, details: &Metadata) {
        let imp = self.imp();
        imp.developer_row
            .set_text(details.developer.as_deref().unwrap_or_default());
        imp.genres_row.set_text(&details.genres.join(", "));
        imp.release_year_row.set_text(
            &details
                .release_year
                .map(|year| year.to_string())
                .unwrap_or_default(),
        );
        imp.description_view
            .buffer()
            .set_text(details.description.as_deref().unwrap_or_default());
        imp.shown_details.replace(Some(Metadata {
            release_year: details.release_year,
            ..self.typed_text_details()
        }));
    }

    /// The details as the text rows hold them, without the release year.
    fn typed_text_details(&self) -> Metadata {
        let imp = self.imp();
        let buffer = imp.description_view.buffer();
        let (start, end) = buffer.bounds();
        let title = imp.display_title_row.text();
        let title = title.trim();
        Metadata {
            title: (!title.is_empty()).then(|| title.to_owned()),
            ..Metadata::typed(
                &imp.developer_row.text(),
                &imp.genres_row.text(),
                &buffer.text(&start, &end, false),
            )
        }
    }

    /// The details as the rows hold them; `Err` while the release year row holds text
    /// that is not a year.
    fn typed_details(&self) -> Result<Metadata, NotAYear> {
        Ok(Metadata {
            release_year: Metadata::typed_year(&self.imp().release_year_row.text())?,
            ..self.typed_text_details()
        })
    }

    /// The details as the dialog showed them and as the user left them, when the user
    /// changed them into ones that can be saved.
    fn changed_details(&self) -> Option<(Metadata, Metadata)> {
        let shown = self.imp().shown_details.borrow().clone()?;
        let edited = self.typed_details().ok()?;
        (edited != shown).then_some((shown, edited))
    }

    /// Marks the release year row while it holds text that is not a year.
    fn release_year_changed(&self) {
        let row = self.imp().release_year_row.get();
        let accessible = row.upcast_ref::<gtk::Widget>();
        if Metadata::typed_year(&row.text()).is_ok() {
            row.remove_css_class("error");
            accessible.reset_state(gtk::AccessibleState::Invalid);
        } else {
            row.add_css_class("error");
            accessible.update_state(&[gtk::accessible::State::Invalid(
                gtk::AccessibleInvalidState::True,
            )]);
        }
        self.update_save_button();
    }

    fn is_windows(&self) -> bool {
        self.imp().kind_row.selected() == WINDOWS
    }

    fn is_flatpak(&self) -> bool {
        self.imp().kind_row.selected() == FLATPAK
    }

    fn selected_flatpak_installation(&self) -> Option<Installation> {
        match self.imp().flatpak_installation_row.selected() {
            INSTALL_USER => Some(Installation::User),
            INSTALL_SYSTEM => Some(Installation::System),
            _ => None,
        }
    }

    /// Native, Windows and Flatpak games show different pickers and options.
    fn kind_changed(&self) {
        let imp = self.imp();
        let windows = self.is_windows();
        let flatpak = self.is_flatpak();
        imp.windows_group.set_visible(windows);
        imp.host_row.set_visible(!windows && !flatpak);
        imp.folder_row.set_visible(!flatpak);
        imp.executable_row.set_visible(!flatpak);
        imp.working_dir_row.set_visible(!flatpak);
        imp.flatpak_row
            .set_visible(flatpak && !imp.installed_flatpaks.borrow().is_empty());
        imp.flatpak_id_row.set_visible(flatpak);
        imp.flatpak_installation_row.set_visible(flatpak);
        imp.game_group.set_description(Some(&if flatpak {
            gettext(
                "Choose an installed Flatpak or enter its app ID, then set its title and any \
                 arguments.",
            )
        } else {
            gettext("Choose the game's folder; its program, title and options come next.")
        }));
        if !flatpak {
            let local = imp.local_folder.borrow().clone();
            if let Some(local) = local {
                self.list_programs(local, self.selected_executable());
            }
        }
        self.read_program();
        self.update_save_button();
    }

    /// Reads the installed Flatpak apps off the main thread for the Flatpak dropdown.
    fn load_installed_flatpaks(&self) {
        let dialog = self.downgrade();
        glib::spawn_future_local(async move {
            let apps = file_service::installed_flatpaks().await;
            let Some(dialog) = dialog.upgrade() else {
                return;
            };
            let mut counts: HashMap<&str, usize> = HashMap::new();
            for app in &apps {
                *counts.entry(app.app_id.as_str()).or_insert(0) += 1;
            }
            let mut labels = vec![gettext("Custom App ID")];
            for app in &apps {
                let duplicate = counts.get(app.app_id.as_str()).copied().unwrap_or(0) > 1;
                labels.push(flatpak_row_label(app, duplicate));
            }
            let imp = dialog.imp();
            imp.filling_flatpak.set(true);
            let refs: Vec<&str> = labels.iter().map(String::as_str).collect();
            imp.flatpaks.splice(0, imp.flatpaks.n_items(), &refs);
            imp.flatpak_row.set_selected(0);
            imp.installed_flatpaks.replace(apps);
            imp.filling_flatpak.set(false);
            imp.flatpak_row
                .set_visible(dialog.is_flatpak() && !imp.installed_flatpaks.borrow().is_empty());
            dialog.sync_flatpak_selection();
        });
    }

    /// Picking an installed Flatpak fills its app ID, installation, default title and icon.
    fn flatpak_selected(&self) {
        let imp = self.imp();
        if imp.filling_flatpak.get() {
            return;
        }
        self.clear_flatpak_icon();
        let selected = imp.flatpak_row.selected();
        if selected == 0 {
            self.update_save_button();
            return;
        }
        let app = imp
            .installed_flatpaks
            .borrow()
            .get((selected - 1) as usize)
            .cloned();
        let Some(app) = app else {
            return;
        };
        imp.filling_flatpak.set(true);
        imp.flatpak_id_row.set_text(&app.app_id);
        imp.flatpak_installation_row
            .set_selected(installation_index(Some(app.installation)));
        imp.filling_flatpak.set(false);
        self.validate_flatpak_id();
        let current = imp.title_row.text();
        if current.is_empty() || imp.auto_title.borrow().as_deref() == Some(current.as_str()) {
            self.set_auto_title(&app.name);
        }
        if let Some(icon_path) = app.icon {
            self.load_flatpak_icon(app.app_id, icon_path);
        }
        self.update_save_button();
    }

    /// Marks the Flatpak app ID row while it holds text that is not a valid app ID, and
    /// syncs the dropdown and default title when the user edits it.
    fn flatpak_id_changed(&self) {
        self.validate_flatpak_id();
        let imp = self.imp();
        if !imp.filling_flatpak.get() {
            self.sync_flatpak_selection();
            let text = imp.flatpak_id_row.text();
            let id = text.trim();
            if is_app_id(id) {
                let current = imp.title_row.text();
                if current.is_empty()
                    || imp.auto_title.borrow().as_deref() == Some(current.as_str())
                {
                    let title = imp
                        .installed_flatpaks
                        .borrow()
                        .iter()
                        .find(|app| app.app_id == id)
                        .map(|app| app.name.clone())
                        .unwrap_or_else(|| desktop::flatpak_default_title(id));
                    self.set_auto_title(&title);
                }
            }
        }
        self.update_save_button();
    }

    /// Marks the Flatpak app ID row while it holds non-empty text that is not a valid app ID.
    fn validate_flatpak_id(&self) {
        let row = self.imp().flatpak_id_row.get();
        let text = row.text();
        let id = text.trim();
        let accessible = row.upcast_ref::<gtk::Widget>();
        if id.is_empty() || is_app_id(id) {
            row.remove_css_class("error");
            accessible.reset_state(gtk::AccessibleState::Invalid);
        } else {
            row.add_css_class("error");
            accessible.update_state(&[gtk::accessible::State::Invalid(
                gtk::AccessibleInvalidState::True,
            )]);
        }
    }

    /// Selects the installed Flatpak matching the current app ID (and installation when set)
    /// without changing the typed fields, and loads or clears its icon.
    fn sync_flatpak_selection(&self) {
        let imp = self.imp();
        let text = imp.flatpak_id_row.text();
        let id = text.trim();
        let installation = self.selected_flatpak_installation();
        let matched = {
            let apps = imp.installed_flatpaks.borrow();
            let index = apps
                .iter()
                .position(|app| app.app_id == id && installation == Some(app.installation))
                .or_else(|| apps.iter().position(|app| app.app_id == id));
            index.map(|index| (index, apps[index].clone()))
        };
        imp.filling_flatpak.set(true);
        imp.flatpak_row
            .set_selected(matched.as_ref().map_or(0, |(index, _)| (*index + 1) as u32));
        imp.filling_flatpak.set(false);
        self.clear_flatpak_icon();
        if let Some((_, app)) = matched
            && let Some(icon_path) = app.icon
        {
            self.load_flatpak_icon(app.app_id, icon_path);
        }
    }

    fn clear_flatpak_icon(&self) {
        let imp = self.imp();
        imp.flatpak_icon.replace(None);
        if imp.flatpak_icon_widget.parent().is_some() {
            imp.flatpak_row.remove(&imp.flatpak_icon_widget);
        }
    }

    /// Reads and previews an installed Flatpak's exported icon off the main thread.
    fn load_flatpak_icon(&self, app_id: String, icon_path: PathBuf) {
        let dialog = self.downgrade();
        glib::spawn_future_local(async move {
            let Some(icon) = file_service::read_icon(icon_path).await else {
                return;
            };
            let texture = crate::widgets::textures::decode_bytes(&icon.bytes)
                .await
                .inspect_err(|error| {
                    glib::g_debug!("pindu", "Could not read the icon of {app_id}: {error}")
                })
                .ok();
            let Some(dialog) = dialog.upgrade() else {
                return;
            };
            let imp = dialog.imp();
            if imp.flatpak_id_row.text().trim() != app_id {
                return;
            }
            if let Some(texture) = texture {
                imp.flatpak_icon_widget.set_paintable(Some(&texture));
                imp.flatpak_icon_widget.set_pixel_size(32);
                if imp.flatpak_icon_widget.parent().is_none() {
                    imp.flatpak_row.add_prefix(&imp.flatpak_icon_widget);
                }
            }
            imp.flatpak_icon.replace(Some(icon));
        });
    }

    fn choose_folder(&self) {
        let chooser = gtk::FileDialog::builder()
            .title(gettext("Choose the Game's Folder"))
            .modal(true)
            .build();
        let root = self.root().and_downcast::<gtk::Window>();
        let dialog = self.downgrade();
        glib::spawn_future_local(async move {
            let Ok(folder) = chooser.select_folder_future(root.as_ref()).await else {
                return;
            };
            let Some(dialog) = dialog.upgrade() else {
                return;
            };
            let Some(host) = file_service::host_path(&folder).await else {
                dialog.toast(&gettext("This folder cannot be used"));
                return;
            };
            if dialog.imp().title_row.text().is_empty()
                && let Some(name) = host.file_name()
            {
                dialog.set_auto_title(&name.to_string_lossy());
            }
            dialog.set_folder(host, folder.path(), None);
        });
    }

    /// Records the folder as the host and the sandbox see it, and lists its programs;
    /// `keep` is the program to keep selected.
    fn set_folder(&self, host: PathBuf, local: Option<PathBuf>, keep: Option<String>) {
        let imp = self.imp();
        imp.folder_row.set_subtitle(&host.to_string_lossy());
        imp.folder.replace(Some(host));
        imp.local_folder.replace(local.clone());
        match local {
            Some(local) => self.list_programs(local, keep),
            None => self.show_programs(Vec::new(), keep),
        }
    }

    /// Lists the programs in a folder: `.exe` files for Windows games, files with an
    /// execute bit for native ones.
    fn list_programs(&self, folder: PathBuf, keep: Option<String>) {
        let windows = self.is_windows();
        let dialog = self.downgrade();
        glib::spawn_future_local(async move {
            let found = gio::spawn_blocking(move || {
                if windows {
                    manual::find_windows_executables(&folder)
                } else {
                    manual::find_executables(&folder)
                }
            })
            .await
            .unwrap_or_default();
            if let Some(dialog) = dialog.upgrade() {
                dialog.show_programs(found, keep);
            }
        });
    }

    fn show_programs(&self, found: Vec<PathBuf>, keep: Option<String>) {
        let imp = self.imp();
        let mut names: Vec<String> = found
            .iter()
            .map(|path| path.to_string_lossy().into_owned())
            .collect();
        if let Some(keep) = &keep
            && !names.contains(keep)
        {
            names.insert(0, keep.clone());
        }
        let refs: Vec<&str> = names.iter().map(String::as_str).collect();
        imp.executables.splice(0, imp.executables.n_items(), &refs);
        let selected = keep
            .and_then(|keep| names.iter().position(|name| *name == keep))
            .unwrap_or(0);
        imp.executable_row.set_selected(selected as u32);
        imp.executable_row.set_sensitive(!names.is_empty());
        imp.executable_row.set_subtitle(&if names.is_empty() {
            gettext("No programs found in this folder")
        } else {
            String::new()
        });
        self.update_save_button();
    }

    /// A title the dialog fills in itself, until the user types their own.
    /// Only used when adding a game; edits keep the original title as the fallback.
    fn set_auto_title(&self, title: &str) {
        let imp = self.imp();
        if !matches!(*imp.mode.borrow(), Mode::Add) {
            return;
        }
        imp.auto_title.replace(Some(title.to_owned()));
        imp.title_row.set_text(title);
    }

    /// Reads the selected Windows program's own title and icon, off the main thread: the
    /// title replaces one the dialog filled in, the icon becomes the game's.
    fn read_program(&self) {
        let imp = self.imp();
        imp.exe_icon.replace(None);
        if imp.program_icon.parent().is_some() {
            imp.executable_row.remove(&imp.program_icon);
        }
        let folder = imp.local_folder.borrow().clone();
        let (true, Some(folder), Some(program)) =
            (self.is_windows(), folder, self.selected_executable())
        else {
            return;
        };
        let dialog = self.downgrade();
        glib::spawn_future_local(async move {
            let path = folder.join(&program);
            let info = gio::spawn_blocking(move || pe::read_exe(&path))
                .await
                .unwrap_or_default();
            let texture = match &info.icon {
                Some(icon) => crate::widgets::textures::decode_bytes(&icon.bytes)
                    .await
                    .inspect_err(|error| {
                        glib::g_debug!("pindu", "Could not read the icon of {program}: {error}")
                    })
                    .ok(),
                None => None,
            };
            let Some(dialog) = dialog.upgrade() else {
                return;
            };
            if !dialog.is_windows() || dialog.selected_executable().as_ref() != Some(&program) {
                return;
            }
            let imp = dialog.imp();
            if let Some(title) = &info.title {
                let current = imp.title_row.text();
                if current.is_empty()
                    || imp.auto_title.borrow().as_deref() == Some(current.as_str())
                {
                    dialog.set_auto_title(title);
                }
            }
            if let Some(texture) = texture {
                imp.program_icon.set_paintable(Some(&texture));
                imp.program_icon.set_pixel_size(32);
                if imp.program_icon.parent().is_none() {
                    imp.executable_row.add_prefix(&imp.program_icon);
                }
                imp.exe_icon.replace(info.icon);
            }
        });
    }

    fn proton(&self) -> &ProtonChoice {
        self.imp().proton.get().expect("constructed")
    }

    fn selected_proton(&self) -> Option<String> {
        self.proton().selected()
    }

    /// Shows the prefix the game gets: the one chosen, or a new one of its own.
    fn set_prefix(&self, prefix: Option<PathBuf>) {
        let imp = self.imp();
        imp.prefix_row.set_subtitle(&match &prefix {
            Some(prefix) => prefix.to_string_lossy().into_owned(),
            None => gettext("A new folder in {folder}").replace(
                "{folder}",
                &proton_launch::defaults().prefixes.to_string_lossy(),
            ),
        });
        imp.reset_prefix_button.set_visible(prefix.is_some());
        imp.prefix.replace(prefix);
    }

    fn choose_prefix(&self) {
        let chooser = gtk::FileDialog::builder()
            .title(gettext("Choose the Game's Prefix"))
            .modal(true)
            .initial_folder(&gio::File::for_path(proton_launch::defaults().prefixes))
            .build();
        let root = self.root().and_downcast::<gtk::Window>();
        let dialog = self.downgrade();
        glib::spawn_future_local(async move {
            let Ok(folder) = chooser.select_folder_future(root.as_ref()).await else {
                return;
            };
            // umu runs inside the sandbox, so the path the sandbox sees is the one kept.
            if let (Some(dialog), Some(path)) = (dialog.upgrade(), folder.path()) {
                dialog.set_prefix(Some(path));
            }
        });
    }

    /// Runs an installer the user picks in the game's prefix, then lists the programs it
    /// installed, in the folder they share, for the user to pick the game's.
    fn run_installer(&self) {
        let filter = gtk::FileFilter::new();
        filter.set_name(Some(&gettext("Windows Programs")));
        filter.add_suffix("exe");
        let filters = gio::ListStore::new::<gtk::FileFilter>();
        filters.append(&filter);
        let chooser = gtk::FileDialog::builder()
            .title(gettext("Choose the Game's Installer"))
            .modal(true)
            .filters(&filters)
            .build();
        let root = self.root().and_downcast::<gtk::Window>();
        let dialog = self.downgrade();
        glib::spawn_future_local(async move {
            let Ok(file) = chooser.open_future(root.as_ref()).await else {
                return;
            };
            let (Some(dialog), Some(installer)) = (dialog.upgrade(), file.path()) else {
                return;
            };
            let Some(app) = root.as_ref().and_then(|root| root.application()) else {
                return;
            };
            let imp = dialog.imp();
            // The installer and the game share the prefix, so it is fixed now.
            let prefix = imp.prefix.borrow().clone().unwrap_or_else(|| {
                manual::new_prefix(
                    &proton_launch::defaults().prefixes,
                    imp.title_row.text().trim(),
                )
            });
            dialog.set_prefix(Some(prefix.clone()));
            dialog.set_installing(true);
            let before = {
                let prefix = prefix.clone();
                gio::spawn_blocking(move || manual::prefix_programs(&prefix))
                    .await
                    .unwrap_or_default()
            };
            let toast = {
                let dialog = dialog.downgrade();
                move |toast: adw::Toast| {
                    if let Some(dialog) = dialog.upgrade() {
                        dialog.imp().toast_overlay.add_toast(toast);
                    }
                }
            };
            let ran = proton_launch::run_installer(
                &app,
                root,
                installer,
                dialog.selected_proton(),
                prefix.clone(),
                toast,
            )
            .await;
            let installed = gio::spawn_blocking(move || {
                manual::installed_programs(&before, &manual::prefix_programs(&prefix))
            })
            .await
            .ok()
            .flatten();
            dialog.set_installing(false);
            match installed {
                Some((folder, programs)) => {
                    if dialog.imp().title_row.text().is_empty()
                        && let Some(name) = folder.file_name()
                    {
                        dialog.set_auto_title(&name.to_string_lossy());
                    }
                    // Prefixes are in the games folder, which host and sandbox see alike.
                    let imp = dialog.imp();
                    imp.folder_row.set_subtitle(&folder.to_string_lossy());
                    imp.folder.replace(Some(folder.clone()));
                    imp.local_folder.replace(Some(folder));
                    dialog.show_programs(programs, None);
                    dialog.toast(&gettext("Installed. Pick the game's program."));
                }
                None if ran => {
                    dialog.toast(&gettext(
                        "The installer added no programs. Choose the game's folder instead.",
                    ));
                }
                None => {}
            }
        });
    }

    /// While an installer runs, the row says so and cannot start another.
    fn set_installing(&self, installing: bool) {
        let imp = self.imp();
        imp.installing.set(installing);
        imp.installer_spinner.set_visible(installing);
        imp.installer_button.set_sensitive(!installing);
        imp.kind_row.set_sensitive(!installing);
        self.update_save_button();
        imp.installer_row.set_subtitle(&if installing {
            gettext("Installing… Finish the installer to go on.")
        } else {
            gettext("Run the game's installer in its prefix, then pick the program it installed")
        });
    }

    fn selected_executable(&self) -> Option<String> {
        let imp = self.imp();
        imp.executable_row
            .selected_item()
            .and_downcast::<gtk::StringObject>()
            .map(|item| item.string().to_string())
    }

    fn form(&self) -> Option<ManualGame> {
        let imp = self.imp();
        if self.is_flatpak() {
            let app_id = imp.flatpak_id_row.text().trim().to_owned();
            if !is_app_id(&app_id) {
                return None;
            }
            return Some(ManualGame {
                title: imp.title_row.text().to_string(),
                folder: PathBuf::new(),
                executable: String::new(),
                arguments: imp.arguments_row.text().to_string(),
                working_dir: String::new(),
                host: false,
                windows: None,
                flatpak: Some(FlatpakOptions {
                    app_id,
                    installation: self.selected_flatpak_installation(),
                }),
            });
        }
        let windows = self.is_windows();
        let host = !windows && imp.host_row.is_active();
        let folder = if host {
            imp.folder.borrow().clone()?
        } else {
            imp.local_folder.borrow().clone()?
        };
        Some(ManualGame {
            title: imp.title_row.text().to_string(),
            folder,
            executable: self.selected_executable()?,
            arguments: imp.arguments_row.text().to_string(),
            working_dir: imp.working_dir_row.text().to_string(),
            host,
            windows: windows.then(|| WindowsOptions {
                proton_version: self.selected_proton(),
                prefix: imp.prefix.borrow().clone(),
            }),
            flatpak: None,
        })
    }

    fn is_ready(&self) -> bool {
        let imp = self.imp();
        if self.typed_details().is_err() {
            return false;
        }
        if matches!(*imp.mode.borrow(), Mode::Edit { .. }) && imp.shown_details.borrow().is_none() {
            return false;
        }
        match &*imp.mode.borrow() {
            Mode::Add | Mode::Edit { manual: true, .. } => self
                .form()
                .is_some_and(|form| !form.title.trim().is_empty()),
            Mode::Edit { manual: false, .. } => {
                !imp.art.borrow().is_empty() || self.changed_details().is_some()
            }
        }
    }

    fn update_save_button(&self) {
        let imp = self.imp();
        imp.save_button
            .set_sensitive(!imp.installing.get() && self.is_ready());
    }

    fn art_row(&self, layout: ArtLayout) -> adw::ActionRow {
        let imp = self.imp();
        match layout {
            ArtLayout::Cover => imp.cover_row.get(),
            ArtLayout::Hero => imp.hero_row.get(),
            _ => imp.logo_row.get(),
        }
    }

    /// Adds "from file", "from web address" and "remove" buttons to an art row.
    fn add_art_buttons(&self, layout: ArtLayout) {
        let row = self.art_row(layout);
        let button = |icon: &str, tooltip: String| {
            let button = gtk::Button::builder()
                .icon_name(icon)
                .tooltip_text(tooltip)
                .valign(gtk::Align::Center)
                .css_classes(["flat"])
                .build();
            row.add_suffix(&button);
            button
        };
        let from_file = button("document-open-symbolic", gettext("Choose an Image File"));
        let from_web = button("web-browser-symbolic", gettext("Use a Web Address"));
        let from_grid = button("system-search-symbolic", gettext("Choose From SteamGridDB"));
        let remove = button("user-trash-symbolic", gettext("Remove Your Image"));
        from_file.connect_clicked(glib::clone!(
            #[weak(rename_to = dialog)]
            self,
            move |_| dialog.pick_art_file(layout)
        ));
        from_web.connect_clicked(glib::clone!(
            #[weak(rename_to = dialog)]
            self,
            move |_| dialog.ask_art_address(layout)
        ));
        from_grid.connect_clicked(glib::clone!(
            #[weak(rename_to = dialog)]
            self,
            move |_| dialog.pick_from_steamgriddb(layout)
        ));
        remove.connect_clicked(glib::clone!(
            #[weak(rename_to = dialog)]
            self,
            move |_| dialog.set_art(layout, ArtChange::Remove)
        ));
        self.imp()
            .remove_buttons
            .borrow_mut()
            .insert(layout, remove);
    }

    fn pick_art_file(&self, layout: ArtLayout) {
        let filter = gtk::FileFilter::new();
        filter.set_name(Some(&gettext("Images")));
        filter.add_mime_type("image/*");
        let filters = gio::ListStore::new::<gtk::FileFilter>();
        filters.append(&filter);
        let chooser = gtk::FileDialog::builder()
            .title(gettext("Choose an Image"))
            .modal(true)
            .filters(&filters)
            .build();
        let root = self.root().and_downcast::<gtk::Window>();
        let dialog = self.downgrade();
        glib::spawn_future_local(async move {
            let Ok(file) = chooser.open_future(root.as_ref()).await else {
                return;
            };
            let read = file_service::read_image(&file).await;
            let Some(dialog) = dialog.upgrade() else {
                return;
            };
            match read {
                Ok(image) => dialog.set_art(layout, ArtChange::Set(image)),
                Err(error) => dialog.toast(&error),
            }
        });
    }

    /// Opens Change Artwork for one kind of the game's art: by Steam app ID for Steam
    /// games, else by the title, or the match the user chose before.
    fn pick_from_steamgriddb(&self, layout: ArtLayout) {
        let imp = self.imp();
        let id = match &*imp.mode.borrow() {
            Mode::Edit { id, .. } => Some(id.clone()),
            Mode::Add => None,
        };
        let title = match imp.title_row.text().trim() {
            "" => imp.game_title.borrow().clone(),
            title => title.to_owned(),
        };
        let game = PickerGame {
            steam_app_id: id.as_ref().and_then(steam_app_id),
            id,
            title,
        };
        let dialog = self.downgrade();
        ArtworkDialog::pick(self, self.library().clone(), layout, game, move |image| {
            if let Some(dialog) = dialog.upgrade() {
                dialog.set_art(layout, ArtChange::Set(image));
            }
        });
    }

    fn ask_art_address(&self, layout: ArtLayout) {
        let entry = gtk::Entry::builder()
            .placeholder_text("https://")
            .activates_default(true)
            .input_purpose(gtk::InputPurpose::Url)
            .build();
        let ask = adw::AlertDialog::builder()
            .heading(gettext("Use a Web Address"))
            .body(gettext(
                "The image is downloaded once and kept with your library.",
            ))
            .extra_child(&entry)
            .close_response("cancel")
            .default_response("use")
            .focus_widget(&entry)
            .build();
        ask.add_responses(&[("cancel", &gettext("_Cancel")), ("use", &gettext("_Use"))]);
        ask.set_response_appearance("use", adw::ResponseAppearance::Suggested);
        let dialog = self.downgrade();
        ask.connect_response(Some("use"), move |_, _| {
            let address = entry.text().to_string();
            let dialog = dialog.clone();
            glib::spawn_future_local(async move {
                let fetched = file_service::fetch_image(&address).await;
                let Some(dialog) = dialog.upgrade() else {
                    return;
                };
                match fetched {
                    Ok(image) => dialog.set_art(layout, ArtChange::Set(image)),
                    Err(error) => dialog.toast(
                        &gettext("Could not use the address: {error}").replace("{error}", &error),
                    ),
                }
            });
        });
        ask.present(Some(self));
    }

    fn set_art(&self, layout: ArtLayout, change: ArtChange) {
        self.imp().art.borrow_mut().insert(layout, change);
        self.show_art_state();
        self.update_save_button();
    }

    /// Each art row says what will happen to it.
    fn show_art_state(&self) {
        let imp = self.imp();
        let art = imp.art.borrow();
        let user_art = imp.user_art.borrow();
        let adding = matches!(
            *imp.mode.borrow(),
            Mode::Add | Mode::Edit { manual: true, .. }
        );
        for layout in LAYOUTS {
            let has_user_art = user_art.contains(&layout);
            let (subtitle, removable) = match art.get(&layout) {
                Some(ArtChange::Set(image)) => (
                    gettext("New image ({extension})").replace("{extension}", &image.extension),
                    true,
                ),
                Some(ArtChange::Remove) => (gettext("Your image will be removed"), false),
                None if has_user_art => (gettext("Your image"), true),
                None if adding => (gettext("None"), false),
                None => (gettext("From the launcher, if it has one"), false),
            };
            self.art_row(layout).set_subtitle(&subtitle);
            if let Some(remove) = imp.remove_buttons.borrow().get(&layout) {
                remove.set_visible(removable);
            }
        }
    }

    /// Writes the game, details and art changes off the main thread, then closes.
    fn save(&self) {
        let imp = self.imp();
        let mode = imp.mode.borrow().clone();
        let form = self
            .form()
            .filter(|form| imp.original_form.borrow().as_ref() != Some(form));
        let art: Vec<(ArtLayout, ArtChange)> = imp.art.borrow().clone().into_iter().collect();
        let details = self.changed_details();
        // Keep the Flatpak's exported icon on add (or when switching to a different
        // Flatpak app), and a Windows program's icon for Windows games.
        let flatpak_app_changed = match (&mode, &form, &*imp.original_form.borrow()) {
            (Mode::Add, Some(new_form), _) => new_form.flatpak.is_some(),
            (Mode::Edit { .. }, Some(new_form), Some(old_form)) => {
                new_form.flatpak.is_some()
                    && new_form.flatpak.as_ref().map(|flatpak| &flatpak.app_id)
                        != old_form.flatpak.as_ref().map(|flatpak| &flatpak.app_id)
            }
            _ => false,
        };
        let icon = if flatpak_app_changed {
            imp.flatpak_icon.borrow().clone()
        } else {
            form.as_ref()
                .and_then(|form| form.windows.as_ref())
                .and_then(|_| imp.exe_icon.borrow().clone())
        };
        let title = imp.title_row.text().to_string();
        imp.save_button.set_sensitive(false);
        let defaults = proton_launch::defaults();
        let dialog = self.downgrade();
        glib::spawn_future_local(async move {
            let saved = gio::spawn_blocking(move || {
                save_to_store(mode, form, icon, art, details, defaults)
            })
            .await;
            let Some(dialog) = dialog.upgrade() else {
                return;
            };
            match saved {
                Ok(Ok(added)) => {
                    dialog.library().reload();
                    if added && let Some(window) = dialog.root().and_downcast::<PinduWindow>() {
                        window.add_toast(adw::Toast::new(
                            &gettext("Added “{title}”").replace("{title}", &title),
                        ));
                    }
                    dialog.close();
                }
                Ok(Err(error)) => {
                    dialog.toast(&error);
                    dialog.update_save_button();
                }
                Err(_) => dialog.update_save_button(),
            }
        });
    }
}

/// Stores the dialog's changes, with `details` as the dialog showed them and as the user
/// left them when the user changed them; returns whether a game was added. Fullscreen
/// mode's Add Game (`fullscreen_add_game`) stores its games through it too. The writes
/// are `pindu_core::manual::save`'s.
pub(crate) fn save_to_store(
    mode: Mode,
    form: Option<ManualGame>,
    icon: Option<Icon>,
    art: Vec<(ArtLayout, ArtChange)>,
    details: Option<(Metadata, Metadata)>,
    defaults: Defaults,
) -> Result<bool, String> {
    if matches!(mode, Mode::Add) && form.is_none() {
        return Err(gettext("Choose a folder and a program first"));
    }
    let store = Store::open(&default_library_db_path()).map_err(|error| {
        glib::g_warning!("pindu", "Could not save a game: {error}");
        error.to_string()
    })?;
    let art = art
        .into_iter()
        .map(|(layout, change)| {
            let change = match change {
                ArtChange::Set(image) => manual::ArtChange::Set {
                    extension: image.extension,
                    bytes: image.bytes,
                },
                ArtChange::Remove => manual::ArtChange::Remove,
            };
            (layout, change)
        })
        .collect();
    let change = manual::Change {
        mode,
        form,
        icon,
        art,
        details,
    };
    manual::save(
        &store,
        &default_user_art_dir(),
        &change,
        &defaults,
        session_service::now(),
    )
    .map_err(|error| {
        if is_failure(&error) {
            glib::g_warning!("pindu", "Could not save a game: {error}");
        }
        error.to_string()
    })
}

/// Whether a save failed on the system's side (the store or a file), which goes to the
/// journal as well as the toast; a form the user can correct is left to the toast alone.
fn is_failure(error: &manual::ManualError) -> bool {
    matches!(
        error,
        manual::ManualError::Store(_) | manual::ManualError::Io(_)
    )
}

/// The index in `flatpak_installation_row` for `installation`.
fn installation_index(installation: Option<Installation>) -> u32 {
    match installation {
        None => INSTALL_AUTO,
        Some(Installation::User) => INSTALL_USER,
        Some(Installation::System) => INSTALL_SYSTEM,
    }
}

/// How an installed Flatpak appears in the Installed Flatpak dropdown, including its
/// installation when the same app ID is installed in both user and system exports.
fn flatpak_row_label(app: &InstalledFlatpak, duplicate: bool) -> String {
    let install = match app.installation {
        Installation::User => gettext("User"),
        Installation::System => gettext("System"),
    };
    if duplicate {
        format!("{} ({install}) — {}", app.name, app.app_id)
    } else if app.name == app.app_id {
        app.app_id.clone()
    } else {
        format!("{} — {}", app.name, app.app_id)
    }
}

/// The game the editor loads, or the error to show when it was removed after the dialog
/// opened and before this read, which leaves the details nothing to show.
fn require_game<T>(game: Option<T>) -> Result<T, String> {
    game.ok_or_else(|| StoreError::NotFound.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_game_removed_before_the_editor_loads_it_is_an_error() {
        assert_eq!(
            require_game::<u8>(None),
            Err("no such entry in the library".to_owned())
        );
    }

    #[test]
    fn a_stored_game_loads() {
        assert_eq!(require_game(Some(7)), Ok(7));
    }

    #[test]
    fn a_store_or_file_failure_is_logged() {
        assert!(is_failure(&manual::ManualError::Store("locked".to_owned())));
        assert!(is_failure(&manual::ManualError::Io("read-only".to_owned())));
    }

    #[test]
    fn a_form_the_user_can_correct_is_not_logged() {
        assert!(!is_failure(&manual::ManualError::NoTitle));
        assert!(!is_failure(&manual::ManualError::NoExecutable));
        assert!(!is_failure(&manual::ManualError::InvalidFlatpakAppId));
        assert!(!is_failure(&manual::ManualError::Arguments(
            "quote".to_owned()
        )));
    }
}
