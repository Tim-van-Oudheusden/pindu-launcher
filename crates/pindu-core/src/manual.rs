//! Games added by hand: a folder the user granted, a program in it, a title and options.
//! Native games run in the Steam Linux Runtime through umu, or through host spawn when
//! the user chooses it, and record their own sessions; Windows games run through umu and
//! Proton. Art the user picks for any game, and art fetched from SteamGridDB, is kept here
//! too, in the data folder.

use std::fmt;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::add_store::Installation;
use crate::get_games::is_app_id;
use crate::metadata::{self, Metadata};
use crate::model::{
    ArtLayout, ArtOrigin, Artwork, Game, GameId, LaunchConfig, LaunchKind, Platform, Source,
    Timestamp,
};
use crate::pe::Icon;
use crate::proton::Defaults;
use crate::sources::sha256::sha256_hex;
use crate::store::{self, Store};

/// How deep below the game folder programs are looked for.
const EXECUTABLE_DEPTH: usize = 3;
/// How deep below a Windows game's folder its programs are looked for.
const WINDOWS_EXECUTABLE_DEPTH: usize = 4;
/// How deep below a prefix's top folders (such as `Program Files`) installed programs are
/// looked for: deep enough for a publisher folder above an engine's `Binaries/Win64`.
const PREFIX_PROGRAM_DEPTH: usize = 6;

/// The Add or Edit form of a game added by hand. The program and working folder may be
/// relative to the game folder. Paths are as the game's runner sees them: host paths for
/// native games run on the host (host spawn), paths inside the sandbox for the others
/// (umu runs there).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManualGame {
    /// The game's title.
    pub title: String,
    /// The game folder.
    pub folder: PathBuf,
    /// The program to run, as typed.
    pub executable: String,
    /// Arguments as typed, split with shell-like quoting (no shell is run).
    pub arguments: String,
    /// Empty for the program's own folder.
    pub working_dir: String,
    /// For a native game: run it on the host through host spawn, instead of in the Steam
    /// Linux Runtime.
    pub host: bool,
    /// Set for a Windows game, run through umu and Proton.
    pub windows: Option<WindowsOptions>,
    /// Set for a Flatpak game, run on the host through `flatpak run`.
    pub flatpak: Option<FlatpakOptions>,
}

/// How a Flatpak game added by hand runs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FlatpakOptions {
    /// The Flatpak app ID, such as `org.example.Game`.
    pub app_id: String,
    /// The Flatpak installation to pass (`--user` or `--system`), or `None` to let
    /// `flatpak run` pick (user first, then system).
    pub installation: Option<Installation>,
}

/// How a Windows game added by hand runs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WindowsOptions {
    /// The Proton build, by its internal name; `None` for the newest one at each start.
    pub proton_version: Option<String>,
    /// The game's Wine prefix; `None` for a new one of its own in the prefixes folder.
    pub prefix: Option<PathBuf>,
}

/// What the Add or Edit form saves for: adding a game by hand, or editing a game.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Mode {
    /// Adding a game by hand.
    #[default]
    Add,
    /// Editing a game; `manual` games also have their folder and program edited.
    Edit {
        /// The game being edited.
        id: GameId,
        /// Whether the game was added by hand.
        manual: bool,
    },
}

/// A pending change to the user's art in one layout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArtChange {
    /// Replace the art with an image.
    Set {
        /// The image's file extension, without the dot.
        extension: String,
        /// The image file's contents.
        bytes: Vec<u8>,
    },
    /// Remove the user's own image.
    Remove,
}

/// Everything the Add or Edit form saves at once; see [`save`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Change {
    /// Whether a game is added or edited.
    pub mode: Mode,
    /// The form of a game added by hand, or `None` when it is unchanged (or the game was
    /// not added by hand). Adding needs one.
    pub form: Option<ManualGame>,
    /// The icon a Windows game's program carries, kept as the game's own icon.
    pub icon: Option<Icon>,
    /// The changes to the user's art, by layout.
    pub art: Vec<(ArtLayout, ArtChange)>,
    /// The details as the form showed them and as the user left them, when the user
    /// changed them.
    pub details: Option<(Metadata, Metadata)>,
}

/// Why an action on a game added by hand failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ManualError {
    /// The form has no title.
    NoTitle,
    /// The form has no program.
    NoExecutable,
    /// The Flatpak app ID is empty or not a valid Flatpak app ID.
    InvalidFlatpakAppId,
    /// The arguments could not be split, and why.
    Arguments(String),
    /// The store failed, and why.
    Store(String),
    /// A file could not be read or written, and why.
    Io(String),
}

impl fmt::Display for ManualError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoTitle => write!(f, "the game has no title"),
            Self::NoExecutable => write!(f, "the game has no program"),
            Self::InvalidFlatpakAppId => write!(f, "the Flatpak app ID is not valid"),
            Self::Arguments(error) => write!(f, "the arguments are not valid: {error}"),
            Self::Store(error) | Self::Io(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for ManualError {}

impl From<store::StoreError> for ManualError {
    fn from(error: store::StoreError) -> Self {
        Self::Store(error.to_string())
    }
}

impl From<std::io::Error> for ManualError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error.to_string())
    }
}

/// Adds a game by hand and returns its new ID. A Windows game without a prefix gets a
/// new one of its own in the default prefixes folder, and starts with the default tools.
pub fn add_game(
    store: &Store,
    form: &ManualGame,
    defaults: &Defaults,
    now: Timestamp,
) -> Result<GameId, ManualError> {
    let mut config = launch_config(form)?;
    let id = GameId::new(Source::Manual, &new_native_id(&form.title));
    set_runner(&mut config, form, || defaults.prefixes.join(id.native_id()));
    if form.flatpak.is_none() && form.windows.is_some() {
        config.mangohud = defaults.mangohud;
        config.gamemode = defaults.gamemode;
    }
    let mut game = Game::new(id.clone(), form.title.trim(), LaunchKind::HostCommand, now);
    describe(&mut game, form);
    store.in_transaction(|store| {
        store.insert_game(&game)?;
        store.set_launch_config(&id, &config)
    })?;
    Ok(id)
}

/// Saves an edited game added by hand. Launch options set elsewhere (environment,
/// wrappers, GameMode, MangoHud) are kept, and so is a Windows game's prefix unless the
/// form names another; a game that becomes a Windows game gets one in `prefixes`.
pub fn update_game(
    store: &Store,
    id: &GameId,
    form: &ManualGame,
    prefixes: &Path,
) -> Result<(), ManualError> {
    let command = launch_config(form)?;
    store.in_transaction(|store| {
        let Some(mut game) = store.game(id)? else {
            return Err(store::StoreError::NotFound);
        };
        game.title = form.title.trim().to_owned();
        game.sort_title = game.title.clone();
        describe(&mut game, form);
        store.update_game(&game)?;
        let mut config = store.launch_config(id)?.unwrap_or_default();
        config.executable = command.executable;
        config.arguments = command.arguments;
        config.working_dir = command.working_dir;
        let kept = config.prefix_path.take();
        set_runner(&mut config, form, || {
            kept.unwrap_or_else(|| prefixes.join(id.native_id()))
        });
        store.set_launch_config(id, &config)
    })?;
    Ok(())
}

/// Saves what the Add or Edit form changed: the game itself when there is a form (an
/// edited game only when it was added by hand), then the program's icon, the art changes
/// and the details, with art files in `art_dir`. Returns whether a game was added.
///
/// Adding is all or nothing: when a step fails, the new game, its records and its art
/// folder are gone, so saving again adds one game rather than a second copy.
pub fn save(
    store: &Store,
    art_dir: &Path,
    change: &Change,
    defaults: &Defaults,
    now: Timestamp,
) -> Result<bool, ManualError> {
    let id = match (&change.mode, &change.form) {
        (Mode::Add, Some(form)) => {
            return add_with_art(store, art_dir, form, change, defaults, now).map(|_| true);
        }
        (Mode::Add, None) => return Err(ManualError::NoExecutable),
        (Mode::Edit { id, manual: true }, Some(form)) => {
            update_game(store, id, form, &defaults.prefixes)?;
            id
        }
        (Mode::Edit { id, .. }, _) => id,
    };
    // An edit commits step by step rather than in one transaction: removing user art
    // deletes its file before its record, and rolling the record back would leave it
    // naming a file that is gone, which is worse than an edit saved in part.
    save_art_and_details(store, art_dir, id, change, now)?;
    Ok(false)
}

/// Adds the game in `form` with the icon, art and details in `change`, in one
/// transaction; when it fails, removes the art folder the new game had.
fn add_with_art(
    store: &Store,
    art_dir: &Path,
    form: &ManualGame,
    change: &Change,
    defaults: &Defaults,
    now: Timestamp,
) -> Result<GameId, ManualError> {
    let mut folder = None;
    let added = in_one_transaction(store, |store| {
        let id = add_game(store, form, defaults, now)?;
        folder = Some(art_folder(art_dir, &id));
        save_art_and_details(store, art_dir, &id, change, now)?;
        Ok(id)
    });
    if added.is_err()
        && let Some(folder) = folder
    {
        // The ID is new, so no other game shares the folder. Removing it is best effort:
        // the error to report is the one that stopped the add.
        let _ = std::fs::remove_dir_all(folder);
    }
    added
}

/// Stores the program's icon, the art changes and the details in `change` for `id`.
fn save_art_and_details(
    store: &Store,
    art_dir: &Path,
    id: &GameId,
    change: &Change,
    now: Timestamp,
) -> Result<(), ManualError> {
    if let Some(icon) = &change.icon {
        set_exe_icon(store, art_dir, id, icon)?;
    }
    for (layout, art) in &change.art {
        match art {
            ArtChange::Set { extension, bytes } => {
                set_user_art(store, art_dir, id, *layout, extension, bytes)?;
            }
            ArtChange::Remove => remove_user_art(store, id, *layout)?,
        }
    }
    if let Some((shown, edited)) = &change.details {
        metadata::edit_by_user(store, id, shown, edited, now)?;
    }
    Ok(())
}

/// Runs `work` in one transaction, as [`Store::in_transaction`] does, failing with the
/// error `work` failed with.
fn in_one_transaction<T>(
    store: &Store,
    work: impl FnOnce(&Store) -> Result<T, ManualError>,
) -> Result<T, ManualError> {
    let mut failed = None;
    let done = store.in_transaction(|store| {
        work(store).map_err(|error| {
            let rollback = store::StoreError::Io(std::io::Error::other(error.to_string()));
            failed = Some(error);
            rollback
        })
    });
    done.map_err(|error| failed.unwrap_or_else(|| error.into()))
}

/// The form of a stored game added by hand, for editing.
pub fn read_game(store: &Store, id: &GameId) -> Result<Option<ManualGame>, ManualError> {
    let (Some(game), Some(config)) = (store.game(id)?, store.launch_config(id)?) else {
        return Ok(None);
    };
    if game.launch_kind == LaunchKind::HostCommand
        && let Some((flatpak, extra_start)) = parse_flatpak_launch(&config)
    {
        return Ok(Some(ManualGame {
            title: game.title,
            folder: PathBuf::new(),
            executable: String::new(),
            arguments: join_arguments(&config.arguments[extra_start..]),
            working_dir: String::new(),
            host: false,
            windows: None,
            flatpak: Some(flatpak),
        }));
    }
    let folder = game.install_path.unwrap_or_default();
    let relative = |path: &Path| {
        path.strip_prefix(&folder)
            .unwrap_or(path)
            .to_string_lossy()
            .into_owned()
    };
    let working_dir = match &config.working_dir {
        Some(dir) if Some(dir.as_path()) != config.executable.parent() => relative(dir),
        _ => String::new(),
    };
    let windows = (game.launch_kind == LaunchKind::Proton).then(|| WindowsOptions {
        proton_version: config.proton_version.clone(),
        prefix: config.prefix_path.clone(),
    });
    Ok(Some(ManualGame {
        title: game.title,
        executable: relative(&config.executable),
        arguments: join_arguments(&config.arguments),
        working_dir,
        folder,
        host: game.launch_kind == LaunchKind::HostCommand,
        windows,
        flatpak: None,
    }))
}

fn describe(game: &mut Game, form: &ManualGame) {
    game.installed = true;
    if form.flatpak.is_some() {
        game.launch_kind = LaunchKind::HostCommand;
        game.platform = Some(Platform::Linux);
        game.install_path = None;
        return;
    }
    (game.launch_kind, game.platform) = match (&form.windows, form.host) {
        (Some(_), _) => (LaunchKind::Proton, Some(Platform::Windows)),
        (None, true) => (LaunchKind::HostCommand, Some(Platform::Linux)),
        (None, false) => (LaunchKind::RuntimeNative, Some(Platform::Linux)),
    };
    game.install_path = Some(form.folder.clone());
}

/// Sets the Proton build and prefix of a Windows game, `default_prefix` when the form
/// names none; native and Flatpak games have neither.
fn set_runner(
    config: &mut LaunchConfig,
    form: &ManualGame,
    default_prefix: impl FnOnce() -> PathBuf,
) {
    if form.flatpak.is_some() {
        config.proton_version = None;
        config.prefix_path = None;
        return;
    }
    (config.proton_version, config.prefix_path) = match &form.windows {
        Some(windows) => (
            windows.proton_version.clone(),
            Some(windows.prefix.clone().unwrap_or_else(default_prefix)),
        ),
        None => (None, None),
    };
}

/// The command that runs a Flatpak game on the host.
const FLATPAK_COMMAND: &str = "flatpak";

/// Recognises a `flatpak run [--user|--system] <app_id> [args…]` launch config, returning
/// its Flatpak options and the index in `config.arguments` where the extra arguments start.
fn parse_flatpak_launch(config: &LaunchConfig) -> Option<(FlatpakOptions, usize)> {
    let is_flatpak = config.executable == Path::new(FLATPAK_COMMAND)
        || config.executable == Path::new("/usr/bin/flatpak");
    if !is_flatpak || config.arguments.first().map(String::as_str) != Some("run") {
        return None;
    }
    let (installation, id_index) = match config.arguments.get(1).map(String::as_str) {
        Some("--user") => (Some(Installation::User), 2),
        Some("--system") => (Some(Installation::System), 2),
        _ => (None, 1),
    };
    let app_id = config.arguments.get(id_index)?;
    if !is_app_id(app_id) {
        return None;
    }
    Some((
        FlatpakOptions {
            app_id: app_id.clone(),
            installation,
        },
        id_index + 1,
    ))
}

/// The launch arguments the user edits on a game's page: for a Flatpak game, only the
/// arguments passed after its app ID (keeping `run [--user|--system] <app_id>` out of
/// the box); for any other game, its full argument list.
pub fn editable_arguments(config: &LaunchConfig) -> &[String] {
    match parse_flatpak_launch(config) {
        Some((_, extra_start)) => &config.arguments[extra_start..],
        None => &config.arguments,
    }
}

/// Replaces the launch arguments the user edits on a game's page, keeping a Flatpak
/// game's `run [--user|--system] <app_id>` prefix intact.
pub fn set_editable_arguments(config: &mut LaunchConfig, arguments: Vec<String>) {
    match parse_flatpak_launch(config) {
        Some((_, extra_start)) => {
            config.arguments.truncate(extra_start);
            config.arguments.extend(arguments);
        }
        None => config.arguments = arguments,
    }
}

fn launch_config(form: &ManualGame) -> Result<LaunchConfig, ManualError> {
    if form.title.trim().is_empty() {
        return Err(ManualError::NoTitle);
    }
    if let Some(flatpak) = &form.flatpak {
        let app_id = flatpak.app_id.trim();
        if !is_app_id(app_id) {
            return Err(ManualError::InvalidFlatpakAppId);
        }
        let extra = split_arguments(&form.arguments).map_err(ManualError::Arguments)?;
        let mut arguments = vec!["run".to_owned()];
        match flatpak.installation {
            Some(Installation::User) => arguments.push("--user".to_owned()),
            Some(Installation::System) => arguments.push("--system".to_owned()),
            None => {}
        }
        arguments.push(app_id.to_owned());
        arguments.extend(extra);
        return Ok(LaunchConfig {
            executable: PathBuf::from(FLATPAK_COMMAND),
            arguments,
            ..LaunchConfig::default()
        });
    }
    if form.executable.trim().is_empty() {
        return Err(ManualError::NoExecutable);
    }
    let arguments = split_arguments(&form.arguments).map_err(ManualError::Arguments)?;
    let executable = form.folder.join(form.executable.trim());
    let working_dir = match form.working_dir.trim() {
        "" => executable.parent().map(Path::to_owned),
        dir => Some(form.folder.join(dir)),
    };
    Ok(LaunchConfig {
        executable,
        arguments,
        working_dir,
        ..LaunchConfig::default()
    })
}

/// A native ID no other game has: a hash of the title, the time and a counter.
fn new_native_id(title: &str) -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos());
    let count = COUNTER.fetch_add(1, Ordering::Relaxed);
    let seed = format!("{title}\n{nanos}\n{count}\n{}", std::process::id());
    sha256_hex(seed.as_bytes())[..16].to_owned()
}

/// A prefix folder in `prefixes` that no game has yet, for an installer run before the
/// game is added.
pub fn new_prefix(prefixes: &Path, title: &str) -> PathBuf {
    prefixes.join(new_native_id(title))
}

/// The title a game added from `program` starts with: the program's own product name
/// (`product`, from a Windows program's version resource) when it has one, else its file
/// name without the extension.
pub fn program_title(program: &Path, product: Option<&str>) -> String {
    match product.map(str::trim) {
        Some(product) if !product.is_empty() => product.to_owned(),
        _ => program
            .file_stem()
            .map_or_else(String::new, |stem| stem.to_string_lossy().into_owned()),
    }
}

/// The programs in a game folder (files with an execute bit), at most three folders
/// deep, skipping hidden ones; relative to the folder, shallowest first, then by name.
pub fn find_executables(folder: &Path) -> Vec<PathBuf> {
    let mut found = find_files(folder, EXECUTABLE_DEPTH, &|_, metadata| {
        metadata.permissions().mode() & 0o111 != 0
    });
    found.sort_by(|a, b| (a.components().count(), a).cmp(&(b.components().count(), b)));
    found
}

/// The Windows programs in a game folder (`.exe` files), at most four folders deep, as
/// engines keep theirs in folders like `Binaries/Win64`; relative to the folder,
/// uninstallers last, then shallowest first, then by name.
pub fn find_windows_executables(folder: &Path) -> Vec<PathBuf> {
    let mut found = find_files(folder, WINDOWS_EXECUTABLE_DEPTH, &|path, _| is_exe(path));
    sort_windows_programs(&mut found);
    found
}

/// The Windows programs in a prefix's `drive_c`, skipping Wine's own `windows` folder:
/// what an installer may add to.
pub fn prefix_programs(prefix: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(prefix.join("drive_c")) else {
        return Vec::new();
    };
    let mut found: Vec<PathBuf> = entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter(|entry| !entry.file_name().eq_ignore_ascii_case("windows"))
        .flat_map(|entry| {
            let folder = entry.path();
            find_files(&folder, PREFIX_PROGRAM_DEPTH, &|path, _| is_exe(path))
                .into_iter()
                .map(move |program| folder.join(program))
        })
        .collect();
    found.sort();
    found
}

/// What an installer added to a prefix, from its programs before and after it ran: the
/// deepest folder the new programs share, and the programs relative to it, sorted as in
/// [`find_windows_executables`]. `None` when it added none.
pub fn installed_programs(
    before: &[PathBuf],
    after: &[PathBuf],
) -> Option<(PathBuf, Vec<PathBuf>)> {
    let added: Vec<&PathBuf> = after
        .iter()
        .filter(|program| !before.contains(program))
        .collect();
    let mut folder = added.first()?.parent()?.to_owned();
    while !added.iter().all(|program| program.starts_with(&folder)) {
        folder = folder.parent()?.to_owned();
    }
    let mut programs: Vec<PathBuf> = added
        .iter()
        .filter_map(|program| Some(program.strip_prefix(&folder).ok()?.to_owned()))
        .collect();
    sort_windows_programs(&mut programs);
    Some((folder, programs))
}

fn is_exe(path: &Path) -> bool {
    path.extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("exe"))
}

fn sort_windows_programs(programs: &mut [PathBuf]) {
    let is_uninstaller = |path: &Path| {
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase();
        name.starts_with("unins") || name.contains("uninstall")
    };
    programs.sort_by_cached_key(|path| {
        (
            is_uninstaller(path),
            path.components().count(),
            path.clone(),
        )
    });
}

/// The files below `folder` that `keep` accepts, at most `depth` levels deep (1 is the
/// folder itself), skipping hidden ones; relative to the folder, unsorted.
fn find_files(
    folder: &Path,
    depth: usize,
    keep: &dyn Fn(&Path, &std::fs::Metadata) -> bool,
) -> Vec<PathBuf> {
    fn walk(
        folder: &Path,
        base: &Path,
        level: usize,
        depth: usize,
        keep: &dyn Fn(&Path, &std::fs::Metadata) -> bool,
        out: &mut Vec<PathBuf>,
    ) {
        let Ok(entries) = std::fs::read_dir(folder) else {
            return;
        };
        for entry in entries.flatten() {
            if entry.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            let path = entry.path();
            let Ok(metadata) = entry.metadata() else {
                continue;
            };
            if metadata.is_dir() && level < depth {
                walk(&path, base, level + 1, depth, keep, out);
            } else if metadata.is_file()
                && keep(&path, &metadata)
                && let Ok(relative) = path.strip_prefix(base)
            {
                out.push(relative.to_owned());
            }
        }
    }
    let mut found = Vec::new();
    walk(folder, folder, 1, depth, keep, &mut found);
    found
}

/// Splits typed arguments into a list the way a POSIX shell would, without running one:
/// single quotes keep text as it is, double quotes allow `\"`, `\\`, `\$` and `` \` ``,
/// and a backslash outside quotes keeps the next character.
pub fn split_arguments(text: &str) -> Result<Vec<String>, String> {
    let mut arguments = Vec::new();
    let mut word: Option<String> = None;
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        match c {
            ' ' | '\t' | '\n' => arguments.extend(word.take()),
            '\'' => {
                let word = word.get_or_insert_default();
                loop {
                    match chars.next() {
                        Some('\'') => break,
                        Some(c) => word.push(c),
                        None => return Err("a single quote is not closed".into()),
                    }
                }
            }
            '"' => {
                let word = word.get_or_insert_default();
                loop {
                    match chars.next() {
                        Some('"') => break,
                        Some('\\') => match chars.next() {
                            Some(c @ ('"' | '\\' | '$' | '`')) => word.push(c),
                            Some(c) => word.extend(['\\', c]),
                            None => return Err("a double quote is not closed".into()),
                        },
                        Some(c) => word.push(c),
                        None => return Err("a double quote is not closed".into()),
                    }
                }
            }
            '\\' => match chars.next() {
                Some(c) => word.get_or_insert_default().push(c),
                None => return Err("the text ends with a backslash".into()),
            },
            c => word.get_or_insert_default().push(c),
        }
    }
    arguments.extend(word);
    Ok(arguments)
}

/// Joins arguments into text that [`split_arguments`] reads back the same, quoting only
/// where needed.
pub fn join_arguments(arguments: &[String]) -> String {
    let quote = |argument: &String| {
        let plain = !argument.is_empty()
            && argument
                .chars()
                .all(|c| c.is_alphanumeric() || "-_./=:,+@%".contains(c));
        if plain {
            argument.clone()
        } else {
            format!("'{}'", argument.replace('\'', r"'\''"))
        }
    };
    arguments.iter().map(quote).collect::<Vec<_>>().join(" ")
}

/// Stores art the user picked for a game, in `art_dir`, as the game's art in `layout`.
/// Replaces earlier user art in that layout.
pub fn set_user_art(
    store: &Store,
    art_dir: &Path,
    id: &GameId,
    layout: ArtLayout,
    extension: &str,
    bytes: &[u8],
) -> Result<PathBuf, ManualError> {
    store_art(
        store,
        art_dir,
        id,
        layout,
        ArtOrigin::User,
        extension,
        bytes,
    )
}

/// Removes the user's art of a game in `layout`, file and record.
pub fn remove_user_art(store: &Store, id: &GameId, layout: ArtLayout) -> Result<(), ManualError> {
    remove_art(store, id, layout, ArtOrigin::User)
}

/// Stores art fetched from SteamGridDB, beside user art in `art_dir` (not in a cache
/// that may be cleared). Replaces art fetched earlier in that layout.
pub fn set_steamgriddb_art(
    store: &Store,
    art_dir: &Path,
    id: &GameId,
    layout: ArtLayout,
    extension: &str,
    bytes: &[u8],
) -> Result<PathBuf, ManualError> {
    store_art(
        store,
        art_dir,
        id,
        layout,
        ArtOrigin::SteamGridDb,
        extension,
        bytes,
    )
}

/// Stores the icon a Windows game's program or a Flatpak app carries as the game's own
/// icon, beside user art in `art_dir`.
pub fn set_exe_icon(
    store: &Store,
    art_dir: &Path,
    id: &GameId,
    icon: &Icon,
) -> Result<PathBuf, ManualError> {
    store_art(
        store,
        art_dir,
        id,
        ArtLayout::Icon,
        ArtOrigin::Source,
        icon.extension,
        &icon.bytes,
    )
}

/// The largest exported icon file [`read_icon`] reads (4 MiB).
const MAX_ICON_BYTES: u64 = 4_194_304;

/// Reads a PNG or SVG icon file (such as an installed Flatpak's exported icon) into an
/// [`Icon`] that [`set_exe_icon`] can store; `None` when the file is missing, unreadable,
/// larger than 4 MiB or neither PNG nor SVG.
pub fn read_icon(path: &Path) -> Option<Icon> {
    let ext = path.extension()?.to_str()?;
    let extension = if ext.eq_ignore_ascii_case("png") {
        "png"
    } else if ext.eq_ignore_ascii_case("svg") {
        "svg"
    } else {
        return None;
    };
    let meta = std::fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() > MAX_ICON_BYTES {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    Some(Icon { bytes, extension })
}

fn store_art(
    store: &Store,
    art_dir: &Path,
    id: &GameId,
    layout: ArtLayout,
    origin: ArtOrigin,
    extension: &str,
    bytes: &[u8],
) -> Result<PathBuf, ManualError> {
    let folder = art_folder(art_dir, id);
    let name = match origin {
        ArtOrigin::User => format!("{layout}.{extension}"),
        _ => format!("{layout}-{origin}.{extension}"),
    };
    let path = folder.join(name);
    std::fs::create_dir_all(&folder)?;
    remove_art(store, id, layout, origin)?;
    std::fs::write(&path, bytes)?;
    store.set_artwork(&Artwork {
        game_id: id.clone(),
        layout,
        origin,
        path: path.clone(),
    })?;
    Ok(path)
}

/// The folder in `art_dir` that holds a game's art files, its own and no other game's.
fn art_folder(art_dir: &Path, id: &GameId) -> PathBuf {
    art_dir.join(&sha256_hex(id.as_str().as_bytes())[..16])
}

fn remove_art(
    store: &Store,
    id: &GameId,
    layout: ArtLayout,
    origin: ArtOrigin,
) -> Result<(), ManualError> {
    for art in store.artwork(id)? {
        if art.layout == layout && art.origin == origin {
            match std::fs::remove_file(&art.path) {
                Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                    return Err(error.into());
                }
                _ => {}
            }
            store.delete_artwork(id, layout, origin)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;

    use super::*;
    use crate::model::{ArtLayout, ArtOrigin, LaunchKind, Platform, Source};
    use crate::store::Store;

    const PREFIXES: &str = "/home/me/Games/pindu-launcher/prefixes";

    fn temp_store() -> (tempfile::TempDir, Store) {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(&dir.path().join("library.db")).unwrap();
        (dir, store)
    }

    fn defaults() -> Defaults {
        Defaults {
            proton_version: None,
            prefixes: PREFIXES.into(),
            mangohud: false,
            gamemode: false,
        }
    }

    fn form() -> ManualGame {
        ManualGame {
            title: "Celeste".into(),
            folder: "/games/Celeste".into(),
            executable: "bin/Celeste".into(),
            arguments: "--fullscreen \"--save dir\"".into(),
            working_dir: String::new(),
            host: false,
            windows: None,
            flatpak: None,
        }
    }

    #[test]
    fn a_title_comes_from_the_program_s_own_name_or_else_its_file_name() {
        assert_eq!(
            program_title(Path::new("Binaries/Win64/HK.exe"), Some("  Hollow Knight ")),
            "Hollow Knight"
        );
        assert_eq!(
            program_title(Path::new("bin/Celeste.x86_64"), None),
            "Celeste"
        );
        assert_eq!(program_title(Path::new("Game.EXE"), Some(" ")), "Game");
        assert_eq!(program_title(Path::new("tunic"), None), "tunic");
    }

    #[test]
    fn arguments_split_like_a_shell_without_one() {
        assert_eq!(
            split_arguments(r#"-w 1920 "two words" 'single quoted' back\ slash"#),
            Ok(vec![
                "-w".into(),
                "1920".into(),
                "two words".into(),
                "single quoted".into(),
                "back slash".into(),
            ])
        );
        assert_eq!(split_arguments("  "), Ok(vec![]));
        assert!(split_arguments("\"unclosed").is_err());
    }

    #[test]
    fn joined_arguments_split_back_the_same() {
        let arguments = vec![
            "plain".to_owned(),
            "two words".to_owned(),
            "it's".to_owned(),
            "say \"hi\"".to_owned(),
            String::new(),
        ];

        assert_eq!(split_arguments(&join_arguments(&arguments)), Ok(arguments));
    }

    #[test]
    fn executables_are_listed_relative_to_the_folder() {
        let dir = tempfile::tempdir().unwrap();
        let touch = |path: &str, mode: u32| {
            let path = dir.path().join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, "").unwrap();
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).unwrap();
        };
        touch("Celeste", 0o755);
        touch("lib64/libSDL2.so", 0o755);
        touch("zz-launcher.sh", 0o700);
        touch("Content/data.bin", 0o644);
        touch("tools/deep/er/still/hidden-by-depth", 0o755);
        touch(".hidden/run", 0o755);

        let found = find_executables(dir.path());

        // Programs at the top of the folder come first.
        assert_eq!(
            found,
            [
                Path::new("Celeste"),
                Path::new("zz-launcher.sh"),
                Path::new("lib64/libSDL2.so")
            ]
        );
    }

    fn touch_all(root: &Path, paths: &[&str]) {
        for path in paths {
            let path = root.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, "").unwrap();
        }
    }

    #[test]
    fn windows_programs_are_the_exe_files_with_uninstallers_last() {
        let dir = tempfile::tempdir().unwrap();
        touch_all(
            dir.path(),
            &[
                "unins000.exe",
                "Celeste.EXE",
                "Celeste.pdb",
                "Engine/Binaries/Win64/Celeste-Win64-Shipping.exe",
                "Engine/Binaries/Win64/too/deep.exe",
                ".backup/old.exe",
            ],
        );

        assert_eq!(
            find_windows_executables(dir.path()),
            [
                Path::new("Celeste.EXE"),
                Path::new("Engine/Binaries/Win64/Celeste-Win64-Shipping.exe"),
                Path::new("unins000.exe"),
            ]
        );
    }

    #[test]
    fn an_installer_leaves_its_programs_in_a_folder_they_share() {
        let prefix = tempfile::tempdir().unwrap();
        let drive = prefix.path().join("drive_c");
        touch_all(
            &drive,
            &[
                "windows/system32/notepad.exe",
                "Program Files/Internet Explorer/iexplore.exe",
            ],
        );
        let before = prefix_programs(prefix.path());
        assert_eq!(
            before,
            [drive.join("Program Files/Internet Explorer/iexplore.exe")]
        );
        touch_all(
            &drive,
            &[
                "Program Files (x86)/Celeste/unins000.exe",
                "Program Files (x86)/Celeste/tools/editor.exe",
                "Program Files (x86)/Celeste/Celeste.exe",
            ],
        );

        let installed = installed_programs(&before, &prefix_programs(prefix.path()));

        assert_eq!(
            installed,
            Some((
                drive.join("Program Files (x86)/Celeste"),
                vec![
                    PathBuf::from("Celeste.exe"),
                    PathBuf::from("tools/editor.exe"),
                    PathBuf::from("unins000.exe"),
                ]
            ))
        );
        assert_eq!(installed_programs(&before, &before), None);
    }

    #[test]
    fn adding_a_game_stores_it_with_its_command() {
        let (_dir, store) = temp_store();

        let id = add_game(&store, &form(), &defaults(), 100).unwrap();

        assert_eq!(id.source(), Source::Manual);
        let game = store.game(&id).unwrap().unwrap();
        assert_eq!(game.title, "Celeste");
        // Native games run in the Steam Linux Runtime unless the user picks the host.
        assert_eq!(game.launch_kind, LaunchKind::RuntimeNative);
        assert_eq!(game.platform, Some(Platform::Linux));
        assert!(game.installed);
        assert_eq!(
            game.install_path.as_deref(),
            Some(Path::new("/games/Celeste"))
        );
        assert_eq!(game.added_at, 100);
        let config = store.launch_config(&id).unwrap().unwrap();
        assert_eq!(config.executable, Path::new("/games/Celeste/bin/Celeste"));
        assert_eq!(config.arguments, ["--fullscreen", "--save dir"]);
        // Without a working folder, the game runs in its program's folder.
        assert_eq!(
            config.working_dir.as_deref(),
            Some(Path::new("/games/Celeste/bin"))
        );
    }

    #[test]
    fn a_native_game_runs_on_the_host_only_when_the_user_chooses_it() {
        let (_dir, store) = temp_store();
        let on_host = ManualGame {
            host: true,
            ..form()
        };

        let id = add_game(&store, &on_host, &defaults(), 100).unwrap();

        let game = store.game(&id).unwrap().unwrap();
        assert_eq!(game.launch_kind, LaunchKind::HostCommand);
        assert_eq!(game.platform, Some(Platform::Linux));
        assert_eq!(read_game(&store, &id).unwrap(), read_game_form(on_host));
        update_game(&store, &id, &form(), Path::new(PREFIXES)).unwrap();
        let game = store.game(&id).unwrap().unwrap();
        assert_eq!(game.launch_kind, LaunchKind::RuntimeNative);
        assert_eq!(read_game(&store, &id).unwrap(), read_game_form(form()));
    }

    /// A form as it reads back from the store: arguments quoted the way they are joined.
    fn read_game_form(form: ManualGame) -> Option<ManualGame> {
        Some(ManualGame {
            arguments: "--fullscreen '--save dir'".into(),
            ..form
        })
    }

    fn windows_form() -> ManualGame {
        ManualGame {
            folder: "/run/user/1000/doc/1a2b3c/Celeste".into(),
            executable: "Celeste.exe".into(),
            windows: Some(WindowsOptions::default()),
            ..form()
        }
    }

    #[test]
    fn a_windows_game_runs_through_proton_in_a_prefix_of_its_own() {
        let (_dir, store) = temp_store();
        let form = ManualGame {
            windows: Some(WindowsOptions {
                proton_version: Some("GE-Proton10-34".into()),
                prefix: None,
            }),
            ..windows_form()
        };

        let id = add_game(&store, &form, &defaults(), 100).unwrap();

        let game = store.game(&id).unwrap().unwrap();
        assert_eq!(game.launch_kind, LaunchKind::Proton);
        assert_eq!(game.platform, Some(Platform::Windows));
        let config = store.launch_config(&id).unwrap().unwrap();
        assert_eq!(
            config.executable,
            Path::new("/run/user/1000/doc/1a2b3c/Celeste/Celeste.exe")
        );
        assert_eq!(config.proton_version.as_deref(), Some("GE-Proton10-34"));
        assert_eq!(
            config.prefix_path,
            Some(Path::new(PREFIXES).join(id.native_id()))
        );
    }

    #[test]
    fn a_new_windows_game_starts_with_the_default_tools_and_a_native_one_without() {
        let (_dir, store) = temp_store();
        let defaults = Defaults {
            mangohud: true,
            gamemode: true,
            ..defaults()
        };

        let windows = add_game(&store, &windows_form(), &defaults, 100).unwrap();
        let native = add_game(&store, &form(), &defaults, 100).unwrap();

        let windows = store.launch_config(&windows).unwrap().unwrap();
        assert!(windows.mangohud && windows.gamemode);
        // The default stays the default: no build of its own.
        assert_eq!(windows.proton_version, None);
        let native = store.launch_config(&native).unwrap().unwrap();
        assert!(!native.mangohud && !native.gamemode);
    }

    #[test]
    fn two_games_with_the_same_title_get_their_own_ids() {
        let (_dir, store) = temp_store();

        let first = add_game(&store, &form(), &defaults(), 100).unwrap();
        let second = add_game(&store, &form(), &defaults(), 100).unwrap();

        assert_ne!(first, second);
    }

    #[test]
    fn an_installer_gets_a_new_prefix_in_the_prefixes_folder() {
        let prefixes = Path::new(PREFIXES);

        let first = new_prefix(prefixes, "Celeste");
        let second = new_prefix(prefixes, "Celeste");

        assert_eq!(first.parent(), Some(prefixes));
        assert_eq!(second.parent(), Some(prefixes));
        assert_ne!(first, second);
    }

    #[test]
    fn a_game_needs_a_title_and_a_program() {
        let (_dir, store) = temp_store();

        let untitled = ManualGame {
            title: "  ".into(),
            ..form()
        };
        let no_program = ManualGame {
            executable: String::new(),
            ..form()
        };
        let broken = ManualGame {
            arguments: "\"oops".into(),
            ..form()
        };

        assert_eq!(
            add_game(&store, &untitled, &defaults(), 1),
            Err(ManualError::NoTitle)
        );
        assert_eq!(
            add_game(&store, &no_program, &defaults(), 1),
            Err(ManualError::NoExecutable)
        );
        assert!(matches!(
            add_game(&store, &broken, &defaults(), 1),
            Err(ManualError::Arguments(_))
        ));
        assert!(store.games().unwrap().is_empty());
    }

    #[test]
    fn editing_keeps_the_options_set_elsewhere() {
        let (_dir, store) = temp_store();
        let id = add_game(&store, &form(), &defaults(), 100).unwrap();
        let mut config = store.launch_config(&id).unwrap().unwrap();
        config.gamemode = true;
        store.set_launch_config(&id, &config).unwrap();

        let edited = ManualGame {
            title: "Celeste Classic".into(),
            working_dir: "/tmp".into(),
            ..form()
        };
        update_game(&store, &id, &edited, Path::new(PREFIXES)).unwrap();

        assert_eq!(store.game(&id).unwrap().unwrap().title, "Celeste Classic");
        let config = store.launch_config(&id).unwrap().unwrap();
        assert_eq!(config.working_dir.as_deref(), Some(Path::new("/tmp")));
        assert!(config.gamemode);
    }

    #[test]
    fn a_stored_game_reads_back_as_its_form() {
        let (_dir, store) = temp_store();
        let id = add_game(&store, &form(), &defaults(), 100).unwrap();

        let read = read_game(&store, &id).unwrap();

        assert_eq!(read, read_game_form(form()));
    }

    #[test]
    fn an_edited_windows_game_keeps_its_prefix_and_a_native_one_drops_proton() {
        let (_dir, store) = temp_store();
        let id = add_game(&store, &windows_form(), &defaults(), 100).unwrap();
        let prefix = Path::new(PREFIXES).join(id.native_id());

        let read = read_game(&store, &id).unwrap().unwrap();
        assert_eq!(
            read.windows,
            Some(WindowsOptions {
                proton_version: None,
                prefix: Some(prefix.clone()),
            })
        );

        // A new build, and no prefix named: the game keeps its own.
        let newer = ManualGame {
            windows: Some(WindowsOptions {
                proton_version: Some("GE-Proton11-3".into()),
                prefix: None,
            }),
            ..windows_form()
        };
        update_game(&store, &id, &newer, Path::new("/elsewhere")).unwrap();
        let config = store.launch_config(&id).unwrap().unwrap();
        assert_eq!(config.proton_version.as_deref(), Some("GE-Proton11-3"));
        assert_eq!(config.prefix_path, Some(prefix));

        update_game(&store, &id, &form(), Path::new(PREFIXES)).unwrap();
        let game = store.game(&id).unwrap().unwrap();
        assert_eq!(game.launch_kind, LaunchKind::RuntimeNative);
        assert_eq!(game.platform, Some(Platform::Linux));
        let config = store.launch_config(&id).unwrap().unwrap();
        assert_eq!((config.proton_version, config.prefix_path), (None, None));
    }

    #[test]
    fn user_art_lives_in_the_data_folder_and_wins_over_source_art() {
        let (dir, store) = temp_store();
        let id = add_game(&store, &form(), &defaults(), 100).unwrap();
        let art_dir = dir.path().join("art");

        let path = set_user_art(&store, &art_dir, &id, ArtLayout::Cover, "png", b"bytes").unwrap();

        assert!(path.starts_with(&art_dir));
        assert_eq!(std::fs::read(&path).unwrap(), b"bytes");
        let art = store.artwork(&id).unwrap();
        assert_eq!(art.len(), 1);
        assert_eq!(art[0].origin, ArtOrigin::User);
        assert_eq!(art[0].path, path);

        remove_user_art(&store, &id, ArtLayout::Cover).unwrap();

        assert!(store.artwork(&id).unwrap().is_empty());
        assert!(!path.exists());
    }

    #[test]
    fn steamgriddb_art_is_kept_beside_user_art_and_replaced_when_fetched_again() {
        let (dir, store) = temp_store();
        let id = add_game(&store, &form(), &defaults(), 100).unwrap();
        let art_dir = dir.path().join("art");
        let user = set_user_art(&store, &art_dir, &id, ArtLayout::Cover, "png", b"mine").unwrap();
        let first =
            set_steamgriddb_art(&store, &art_dir, &id, ArtLayout::Cover, "jpg", b"one").unwrap();

        let second =
            set_steamgriddb_art(&store, &art_dir, &id, ArtLayout::Cover, "png", b"two").unwrap();

        assert_eq!(std::fs::read(&second).unwrap(), b"two");
        assert!(!first.exists());
        assert_eq!(std::fs::read(&user).unwrap(), b"mine");
        let mut origins: Vec<_> = store
            .artwork(&id)
            .unwrap()
            .into_iter()
            .map(|art| (art.origin, art.path))
            .collect();
        origins.sort();
        assert_eq!(
            origins,
            [(ArtOrigin::SteamGridDb, second), (ArtOrigin::User, user)]
        );
    }

    #[test]
    fn the_programs_own_icon_is_kept_as_the_games_icon() {
        let (dir, store) = temp_store();
        let id = add_game(&store, &windows_form(), &defaults(), 100).unwrap();
        let icon = Icon {
            bytes: b"\x89PNG icon".to_vec(),
            extension: "png",
        };

        let path = set_exe_icon(&store, &dir.path().join("art"), &id, &icon).unwrap();

        assert_eq!(std::fs::read(&path).unwrap(), icon.bytes);
        assert_eq!(path.extension(), Some("png".as_ref()));
        let art = store.artwork(&id).unwrap();
        assert_eq!(
            (art[0].layout, art[0].origin, &art[0].path),
            (ArtLayout::Icon, ArtOrigin::Source, &path)
        );
    }

    /// Adding a Windows game with its program's icon and a cover the user picked.
    fn adding_with_art() -> Change {
        Change {
            mode: Mode::Add,
            form: Some(windows_form()),
            icon: Some(Icon {
                bytes: b"icon".to_vec(),
                extension: "png",
            }),
            art: vec![(
                ArtLayout::Cover,
                ArtChange::Set {
                    extension: "png".into(),
                    bytes: b"cover".to_vec(),
                },
            )],
            details: None,
        }
    }

    fn manual_games(store: &Store) -> Vec<Game> {
        store
            .games()
            .unwrap()
            .into_iter()
            .filter(|game| game.source() == Source::Manual)
            .collect()
    }

    #[test]
    fn an_add_whose_art_cannot_be_written_leaves_no_game_so_saving_again_adds_one() {
        let (dir, store) = temp_store();
        // A file where the art folder should be: no art can be written below it.
        let blocked = dir.path().join("blocked");
        std::fs::write(&blocked, "").unwrap();

        let saved = save(&store, &blocked, &adding_with_art(), &defaults(), 100);

        assert!(matches!(saved, Err(ManualError::Io(_))), "{saved:?}");
        assert!(manual_games(&store).is_empty());

        // Saving again, once the art can be written, adds the game once.
        let art_dir = dir.path().join("art");
        let saved = save(&store, &art_dir, &adding_with_art(), &defaults(), 100);
        assert_eq!(saved, Ok(true));
        assert_eq!(manual_games(&store).len(), 1);
    }

    #[test]
    fn an_add_stores_the_game_with_its_icon_art_and_details() {
        let (dir, store) = temp_store();
        let art_dir = dir.path().join("art");
        let edited = Metadata {
            developer: Some("Maddy Makes Games".into()),
            ..Metadata::default()
        };
        let change = Change {
            details: Some((Metadata::default(), edited)),
            ..adding_with_art()
        };

        let saved = save(&store, &art_dir, &change, &defaults(), 100);

        assert_eq!(saved, Ok(true));
        let games = manual_games(&store);
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].title, "Celeste");
        let id = &games[0].id;
        let mut art = Vec::new();
        for stored in store.artwork(id).unwrap() {
            assert!(stored.path.starts_with(&art_dir));
            let bytes = std::fs::read(&stored.path).unwrap();
            art.push((stored.layout, stored.origin, bytes));
        }
        art.sort();
        assert_eq!(
            art,
            [
                (ArtLayout::Cover, ArtOrigin::User, b"cover".to_vec()),
                (ArtLayout::Icon, ArtOrigin::Source, b"icon".to_vec()),
            ]
        );
        let shown = metadata::resolve(&store.metadata_values(id).unwrap());
        assert_eq!(shown.developer.as_deref(), Some("Maddy Makes Games"));
    }

    #[test]
    fn adding_a_flatpak_game_runs_flatpak_with_its_installation_and_extra_arguments() {
        let (_dir, store) = temp_store();
        let flatpak = ManualGame {
            title: "Xmemlauncher".into(),
            folder: PathBuf::new(),
            executable: String::new(),
            arguments: "--play \"--profile my save\"".into(),
            working_dir: String::new(),
            host: false,
            windows: None,
            flatpak: Some(FlatpakOptions {
                app_id: "io.github.tim_van_oudheusden.Xmemlauncher".into(),
                installation: Some(crate::add_store::Installation::User),
            }),
        };

        let id = add_game(&store, &flatpak, &defaults(), 100).unwrap();

        let game = store.game(&id).unwrap().unwrap();
        assert_eq!(game.title, "Xmemlauncher");
        assert_eq!(game.launch_kind, LaunchKind::HostCommand);
        assert_eq!(game.platform, Some(Platform::Linux));
        assert!(game.installed);
        assert_eq!(game.install_path, None);
        let config = store.launch_config(&id).unwrap().unwrap();
        assert_eq!(config.executable, Path::new("flatpak"));
        assert_eq!(
            config.arguments,
            [
                "run",
                "--user",
                "io.github.tim_van_oudheusden.Xmemlauncher",
                "--play",
                "--profile my save",
            ]
        );
        assert_eq!(config.working_dir, None);
        assert_eq!(
            read_game(&store, &id).unwrap(),
            Some(ManualGame {
                arguments: "--play '--profile my save'".into(),
                ..flatpak
            })
        );
    }

    #[test]
    fn editable_arguments_keeps_the_flatpak_run_prefix_and_edits_only_what_follows_the_app_id() {
        let mut config = LaunchConfig {
            executable: PathBuf::from("flatpak"),
            arguments: vec![
                "run".into(),
                "--user".into(),
                "io.github.tim_van_oudheusden.Xmemlauncher".into(),
                "--play".into(),
            ],
            ..LaunchConfig::default()
        };

        assert_eq!(editable_arguments(&config), ["--play"]);
        set_editable_arguments(&mut config, vec!["--play".into(), "--fullscreen".into()]);
        assert_eq!(
            config.arguments,
            [
                "run",
                "--user",
                "io.github.tim_van_oudheusden.Xmemlauncher",
                "--play",
                "--fullscreen",
            ]
        );
        // `/usr/bin/flatpak` and `--system` or automatic installations work the same way.
        let mut system = LaunchConfig {
            executable: PathBuf::from("/usr/bin/flatpak"),
            arguments: vec![
                "run".into(),
                "--system".into(),
                "org.example.Game".into(),
                "--fast".into(),
            ],
            ..LaunchConfig::default()
        };
        assert_eq!(editable_arguments(&system), ["--fast"]);
        set_editable_arguments(&mut system, vec!["--safe".into()]);
        assert_eq!(
            system.arguments,
            ["run", "--system", "org.example.Game", "--safe"]
        );
        let mut auto = LaunchConfig {
            executable: PathBuf::from("flatpak"),
            arguments: vec!["run".into(), "org.example.Game".into(), "--hi".into()],
            ..LaunchConfig::default()
        };
        assert_eq!(editable_arguments(&auto), ["--hi"]);
        set_editable_arguments(&mut auto, vec![]);
        assert_eq!(auto.arguments, ["run", "org.example.Game"]);

        // Non-Flatpak configs (and non-`run` or invalid-ID flatpak commands) expose their
        // whole argument list.
        for (exe, args) in [
            ("flatpak", vec!["list".into(), "org.example.Game".into()]),
            ("flatpak", vec!["run".into(), "not-an-id".into()]),
            (
                "/games/Celeste/Celeste",
                vec!["run".into(), "org.example.Game".into()],
            ),
        ] {
            let other = LaunchConfig {
                executable: PathBuf::from(exe),
                arguments: args.clone(),
                ..LaunchConfig::default()
            };
            assert_eq!(editable_arguments(&other), args.as_slice());
        }
        let mut native = LaunchConfig {
            executable: PathBuf::from("/games/Celeste/Celeste"),
            arguments: vec!["--windowed".into()],
            ..LaunchConfig::default()
        };
        assert_eq!(editable_arguments(&native), ["--windowed"]);
        set_editable_arguments(&mut native, vec!["--fullscreen".into()]);
        assert_eq!(native.arguments, ["--fullscreen"]);
    }

    #[test]
    fn a_flatpak_game_needs_a_valid_app_id_and_supports_automatic_and_system_installations() {
        let (_dir, store) = temp_store();
        let make = |app_id: &str, installation| ManualGame {
            title: "Example".into(),
            folder: PathBuf::new(),
            executable: String::new(),
            arguments: String::new(),
            working_dir: String::new(),
            host: false,
            windows: None,
            flatpak: Some(FlatpakOptions {
                app_id: app_id.into(),
                installation,
            }),
        };

        assert_eq!(
            ManualError::InvalidFlatpakAppId.to_string(),
            "the Flatpak app ID is not valid"
        );
        for bad in ["", "   ", "not-an-id", "two.parts", "org.example.-bad"] {
            assert_eq!(
                add_game(&store, &make(bad, None), &defaults(), 1),
                Err(ManualError::InvalidFlatpakAppId),
                "{bad:?}"
            );
        }

        let with_tools = Defaults {
            mangohud: true,
            gamemode: true,
            ..defaults()
        };
        let auto = add_game(
            &store,
            &ManualGame {
                windows: Some(WindowsOptions::default()),
                ..make("org.example.Auto", None)
            },
            &with_tools,
            1,
        )
        .unwrap();
        let auto_config = store.launch_config(&auto).unwrap().unwrap();
        assert_eq!(auto_config.arguments, ["run", "org.example.Auto"]);
        assert!(!auto_config.mangohud && !auto_config.gamemode);
        assert_eq!(
            read_game(&store, &auto).unwrap(),
            Some(make("org.example.Auto", None))
        );

        let system = add_game(
            &store,
            &make("org.example.Sys", Some(Installation::System)),
            &defaults(),
            1,
        )
        .unwrap();
        assert_eq!(
            store.launch_config(&system).unwrap().unwrap().arguments,
            ["run", "--system", "org.example.Sys"]
        );
        assert_eq!(
            read_game(&store, &system).unwrap(),
            Some(make("org.example.Sys", Some(Installation::System)))
        );
        // Editing a Flatpak game keeps options set elsewhere and can switch to Native or Windows.
        let mut config = store.launch_config(&auto).unwrap().unwrap();
        config.gamemode = true;
        store.set_launch_config(&auto, &config).unwrap();
        update_game(
            &store,
            &auto,
            &ManualGame {
                arguments: "--fast".into(),
                ..make("org.example.Auto", Some(Installation::User))
            },
            Path::new(PREFIXES),
        )
        .unwrap();
        let edited = store.launch_config(&auto).unwrap().unwrap();
        assert_eq!(
            edited.arguments,
            ["run", "--user", "org.example.Auto", "--fast"]
        );
        assert!(edited.gamemode);

        // Switching a Windows game to Flatpak clears Proton and prefix.
        let win = add_game(&store, &windows_form(), &defaults(), 1).unwrap();
        update_game(
            &store,
            &win,
            &make("org.example.Moved", None),
            Path::new(PREFIXES),
        )
        .unwrap();
        let moved = store.game(&win).unwrap().unwrap();
        assert_eq!(moved.launch_kind, LaunchKind::HostCommand);
        assert_eq!(moved.platform, Some(Platform::Linux));
        assert_eq!(moved.install_path, None);
        let moved_config = store.launch_config(&win).unwrap().unwrap();
        assert_eq!(
            (moved_config.proton_version, moved_config.prefix_path),
            (None, None)
        );
    }

    #[test]
    fn read_icon_reads_png_and_svg_files_and_ignores_others() {
        let dir = tempfile::tempdir().unwrap();
        let png = dir.path().join("app.png");
        let svg = dir.path().join("app.SVG");
        let other = dir.path().join("app.txt");
        let folder = dir.path().join("folder.png");
        let at_limit = dir.path().join("limit.png");
        let over_limit = dir.path().join("huge.png");
        std::fs::write(&png, b"\x89PNG").unwrap();
        std::fs::write(&svg, b"<svg/>").unwrap();
        std::fs::write(&other, b"text").unwrap();
        std::fs::create_dir(&folder).unwrap();
        const FOUR_MIB: u64 = 4_194_304;
        std::fs::File::create(&at_limit)
            .unwrap()
            .set_len(FOUR_MIB)
            .unwrap();
        std::fs::File::create(&over_limit)
            .unwrap()
            .set_len(FOUR_MIB + 1)
            .unwrap();

        assert_eq!(
            read_icon(&png),
            Some(Icon {
                bytes: b"\x89PNG".to_vec(),
                extension: "png",
            })
        );
        assert_eq!(
            read_icon(&svg),
            Some(Icon {
                bytes: b"<svg/>".to_vec(),
                extension: "svg",
            })
        );
        assert_eq!(
            read_icon(&at_limit).map(|icon| icon.bytes.len()),
            Some(FOUR_MIB as usize)
        );
        assert_eq!(read_icon(&over_limit), None);
        assert_eq!(read_icon(&folder), None);
        assert_eq!(read_icon(&other), None);
        assert_eq!(read_icon(&dir.path().join("missing.png")), None);
    }

    #[test]
    fn a_flatpak_game_launches_on_the_host_and_round_trips_through_a_backup() {
        let (_dir, store) = temp_store();
        let flatpak = ManualGame {
            title: "Xmemlauncher".into(),
            folder: PathBuf::new(),
            executable: String::new(),
            arguments: "--play".into(),
            working_dir: String::new(),
            host: false,
            windows: None,
            flatpak: Some(FlatpakOptions {
                app_id: "io.github.tim_van_oudheusden.Xmemlauncher".into(),
                installation: Some(Installation::User),
            }),
        };
        let id = add_game(&store, &flatpak, &defaults(), 100).unwrap();

        let game = store.game(&id).unwrap().unwrap();
        let config = store.launch_config(&id).unwrap().unwrap();
        let Some(crate::launch::Route::HostSpawn(command)) =
            crate::launch::route(&game, Some(&config))
        else {
            panic!("expected a host spawn route for a Flatpak game");
        };
        assert_eq!(
            command.argv,
            [
                "flatpak",
                "run",
                "--user",
                "io.github.tim_van_oudheusden.Xmemlauncher",
                "--play",
            ]
        );
        assert!(crate::launch::tracks_sessions(&game));
        assert!(crate::permissions::needs_host_spawn(game.launch_kind));

        let exported = crate::backup::export(&store, 200).unwrap();
        let (_dir2, restored) = temp_store();
        let summary = crate::backup::import(&restored, &exported).unwrap();
        assert_eq!(summary.manual_games, 1);
        assert_eq!(read_game(&restored, &id).unwrap(), Some(flatpak));
    }
}
