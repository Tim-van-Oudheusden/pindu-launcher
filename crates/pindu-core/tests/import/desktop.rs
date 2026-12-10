use std::path::{Path, PathBuf};

use pindu_core::model::{ArtLayout, LaunchKind, Platform};
use pindu_core::sources::location::HostDirs;
use pindu_core::sources::{ImportedGame, Snapshot, desktop};

use crate::support::fixture;

/// The desktop fixture: a home, a host `/usr` and a system Flatpak installation.
fn desktop_dirs() -> (tempfile::TempDir, HostDirs) {
    let (dir, root) = fixture("desktop");
    let home = root.join("home");
    let dirs = HostDirs {
        data_home: home.join(".local/share"),
        config_home: home.join(".config"),
        host_usr: root.join("usr"),
        system_flatpak: root.join("var/lib/flatpak"),
        home,
    };
    (dir, dirs)
}

fn game<'a>(snapshot: &'a Snapshot, native_id: &str) -> &'a ImportedGame {
    snapshot
        .games
        .iter()
        .find(|game| game.native_id == native_id)
        .unwrap_or_else(|| panic!("no game {native_id} in {:?}", snapshot.games))
}

fn ids(snapshot: &Snapshot) -> Vec<&str> {
    let mut ids: Vec<_> = snapshot
        .games
        .iter()
        .map(|g| g.native_id.as_str())
        .collect();
    ids.sort_unstable();
    ids
}

#[test]
fn games_come_from_every_application_folder() {
    let (_dir, dirs) = desktop_dirs();

    let snapshot = desktop::import(&dirs);

    assert_eq!(
        ids(&snapshot),
        [
            "celeste",
            "net.supertuxkart.SuperTuxKart",
            "net.veloren.airshipper",
            "neverball",
            "supertux2",
        ]
    );
}

#[test]
fn the_folder_reading_order_matches_the_xdg_search_path() {
    let (_dir, dirs) = desktop_dirs();

    assert_eq!(
        desktop::application_dirs(&dirs),
        vec![
            dirs.data_home.join("applications"),
            dirs.data_home.join("flatpak/exports/share/applications"),
            dirs.system_flatpak.join("exports/share/applications"),
            dirs.host_usr.join("share/applications"),
        ]
    );
}

#[test]
fn an_entry_in_the_users_folder_overrides_the_system_one() {
    let (_dir, dirs) = desktop_dirs();

    let snapshot = desktop::import(&dirs);

    assert_eq!(game(&snapshot, "celeste").title, "Celeste");
    // A Hidden entry in the user's folder deletes the system entry of the same name.
    assert!(snapshot.games.iter().all(|game| game.native_id != "masked"));
}

#[test]
fn a_game_keeps_its_exec_line_for_host_spawn() {
    let (_dir, dirs) = desktop_dirs();

    let snapshot = desktop::import(&dirs);

    let celeste = game(&snapshot, "celeste");
    assert_eq!(celeste.launch_kind, LaunchKind::DesktopEntry);
    assert!(celeste.installed);
    let config = celeste.launch_config.as_ref().unwrap();
    assert_eq!(config.executable, Path::new("/opt/Celeste Game/Celeste"));
    assert!(config.arguments.is_empty());
    assert_eq!(
        config.working_dir.as_deref(),
        Some(Path::new("/opt/Celeste Game"))
    );
}

#[test]
fn flatpak_games_run_through_flatpak() {
    let (_dir, dirs) = desktop_dirs();

    let snapshot = desktop::import(&dirs);

    let airshipper = game(&snapshot, "net.veloren.airshipper");
    assert_eq!(airshipper.platform, Some(Platform::Linux));
    let config = airshipper.launch_config.as_ref().unwrap();
    assert_eq!(config.executable, Path::new("/usr/bin/flatpak"));
    assert_eq!(
        config.arguments,
        [
            "run",
            "--branch=stable",
            "--arch=x86_64",
            "--command=airshipper",
            "net.veloren.airshipper"
        ]
    );
}

#[test]
fn icons_are_found_by_name_largest_first() {
    let (_dir, dirs) = desktop_dirs();

    let snapshot = desktop::import(&dirs);

    let icon = |id: &str| -> Vec<(ArtLayout, PathBuf)> { game(&snapshot, id).artwork.clone() };
    assert_eq!(
        icon("celeste"),
        [(
            ArtLayout::Icon,
            dirs.data_home
                .join("icons/hicolor/256x256/apps/celeste.png")
        )]
    );
    assert_eq!(
        icon("supertux2"),
        [(
            ArtLayout::Icon,
            dirs.host_usr
                .join("share/icons/hicolor/scalable/apps/supertux2.svg")
        )]
    );
    assert_eq!(
        icon("net.veloren.airshipper"),
        [(
            ArtLayout::Icon,
            dirs.system_flatpak
                .join("exports/share/icons/hicolor/128x128/apps/net.veloren.airshipper.png")
        )]
    );
    assert_eq!(
        icon("neverball"),
        [(
            ArtLayout::Icon,
            dirs.host_usr.join("share/pixmaps/neverball.png")
        )]
    );
    // No icon file anywhere.
    assert!(icon("net.supertuxkart.SuperTuxKart").is_empty());
}

#[test]
fn launchers_and_their_game_shortcuts_are_skipped() {
    let (_dir, dirs) = desktop_dirs();

    let snapshot = desktop::import(&dirs);

    for skipped in [
        "steam",
        "Dota 2",
        "heroic-ut2004",
        "net.lutris.celeste-1",
        "net.lutris.Lutris",
        "bottles-epic",
        "faugus-hollow-knight",
        "com.heroicgameslauncher.hgl",
        "io.itch.itch",
        "io.github.tim_van_oudheusden.pindu-launcher",
    ] {
        assert!(
            snapshot.games.iter().all(|game| game.native_id != skipped),
            "{skipped}"
        );
    }
}

#[test]
fn non_games_hidden_entries_and_links_are_skipped() {
    let (_dir, dirs) = desktop_dirs();

    let snapshot = desktop::import(&dirs);

    for skipped in ["editor", "hidden-game", "link", "no-exec"] {
        assert!(
            snapshot.games.iter().all(|game| game.native_id != skipped),
            "{skipped}"
        );
    }
}

#[test]
fn a_game_with_a_broken_exec_line_is_reported() {
    let (_dir, dirs) = desktop_dirs();

    let snapshot = desktop::import(&dirs);

    assert_eq!(snapshot.errors.len(), 1, "{:?}", snapshot.errors);
    assert!(
        snapshot.errors[0].contains("broken.desktop"),
        "{:?}",
        snapshot.errors
    );
}

#[test]
fn missing_folders_give_an_empty_source() {
    let dir = tempfile::tempdir().unwrap();
    let dirs = HostDirs {
        home: dir.path().into(),
        data_home: dir.path().join("data"),
        config_home: dir.path().join("config"),
        host_usr: dir.path().join("usr"),
        system_flatpak: dir.path().join("flatpak"),
    };

    let snapshot = desktop::import(&dirs);

    assert!(snapshot.games.is_empty());
    assert!(snapshot.errors.is_empty());
}

#[test]
fn installed_flatpaks_lists_user_and_system_exports_including_non_games_and_skips_ours() {
    let (_dir, dirs) = desktop_dirs();
    // Add a non-game user Flatpak and a CLI-only user Flatpak (exports/bin only) plus
    // a copy of Pindu launcher in user exports to confirm it is skipped.
    let user_apps = dirs.data_home.join("flatpak/exports/share/applications");
    std::fs::write(
        user_apps.join("io.github.tim_van_oudheusden.Xmemlauncher.desktop"),
        "[Desktop Entry]\nType=Application\nName=Xmemlauncher\nX-Flatpak=io.github.tim_van_oudheusden.Xmemlauncher\nCategories=Utility;\n",
    )
    .unwrap();
    std::fs::write(
        user_apps.join("io.github.tim_van_oudheusden.pindu-launcher-devel.desktop"),
        "[Desktop Entry]\nType=Application\nName=Pindu launcher (Development)\nX-Flatpak=io.github.tim_van_oudheusden.pindu-launcher-devel\nCategories=Game;\n",
    )
    .unwrap();
    let user_bin = dirs.data_home.join("flatpak/exports/bin");
    std::fs::create_dir_all(&user_bin).unwrap();
    std::fs::write(user_bin.join("com.supermodel3.Supermodel"), "#!/bin/sh\n").unwrap();
    std::fs::write(
        user_bin.join("io.github.tim_van_oudheusden.pindu-launcher-devel"),
        "#!/bin/sh\n",
    )
    .unwrap();
    std::fs::write(user_bin.join("not-an-app-id"), "#!/bin/sh\n").unwrap();

    let found = desktop::installed_flatpaks(&dirs);

    let summary: Vec<(&str, pindu_core::add_store::Installation, &str, bool)> = found
        .iter()
        .map(|app| {
            (
                app.app_id.as_str(),
                app.installation,
                app.name.as_str(),
                app.icon.is_some(),
            )
        })
        .collect();
    assert_eq!(
        summary,
        [
            (
                "net.veloren.airshipper",
                pindu_core::add_store::Installation::System,
                "Airshipper",
                true,
            ),
            (
                "com.heroicgameslauncher.hgl",
                pindu_core::add_store::Installation::User,
                "Heroic Games Launcher",
                false,
            ),
            (
                "io.itch.itch",
                pindu_core::add_store::Installation::System,
                "itch",
                false,
            ),
            (
                "net.lutris.Lutris",
                pindu_core::add_store::Installation::System,
                "Lutris",
                false,
            ),
            (
                "com.supermodel3.Supermodel",
                pindu_core::add_store::Installation::User,
                "Supermodel",
                false,
            ),
            (
                "net.supertuxkart.SuperTuxKart",
                pindu_core::add_store::Installation::User,
                "SuperTuxKart",
                false,
            ),
            (
                "io.github.tim_van_oudheusden.Xmemlauncher",
                pindu_core::add_store::Installation::User,
                "Xmemlauncher",
                false,
            ),
        ]
    );
}

#[test]
fn installed_flatpaks_deduplicates_helper_entries_and_lists_both_user_and_system_copies() {
    let dir = tempfile::tempdir().unwrap();
    let dirs = HostDirs {
        home: dir.path().into(),
        data_home: dir.path().join("data"),
        config_home: dir.path().join("config"),
        host_usr: dir.path().join("usr"),
        system_flatpak: dir.path().join("var/lib/flatpak"),
    };
    let user_apps = dirs.data_home.join("flatpak/exports/share/applications");
    let system_apps = dirs.system_flatpak.join("exports/share/applications");
    std::fs::create_dir_all(&user_apps).unwrap();
    std::fs::create_dir_all(&system_apps).unwrap();
    // Helper entries before and after the exact app-ID entry lose to the exact entry,
    // and entries that are links, hidden, NoDisplay, nameless, or have an invalid app ID
    // are skipped; an existing desktop entry is not duplicated by exports/bin.
    let user_bin = dirs.data_home.join("flatpak/exports/bin");
    std::fs::create_dir_all(&user_bin).unwrap();
    std::fs::write(user_bin.join("org.example.Game"), "#!/bin/sh\n").unwrap();
    std::fs::write(
        user_apps.join("org.example.Game.AHelper.desktop"),
        "[Desktop Entry]\nType=Application\nName=Game Helper\nX-Flatpak=org.example.Game\n",
    )
    .unwrap();
    std::fs::write(
        user_apps.join("org.example.Game.desktop"),
        "[Desktop Entry]\nType=Application\nName=Example Game\nX-Flatpak=org.example.Game\n",
    )
    .unwrap();
    std::fs::write(
        user_apps.join("org.example.Game.ZHelper.desktop"),
        "[Desktop Entry]\nType=Application\nName=Game Late Helper\nX-Flatpak=org.example.Game\n",
    )
    .unwrap();
    std::fs::write(
        user_apps.join("org.example.Link.desktop"),
        "[Desktop Entry]\nType=Link\nName=Link\nX-Flatpak=org.example.Link\n",
    )
    .unwrap();
    std::fs::write(
        user_apps.join("org.example.Hidden.desktop"),
        "[Desktop Entry]\nType=Application\nName=Hidden\nHidden=true\nX-Flatpak=org.example.Hidden\n",
    )
    .unwrap();
    std::fs::write(
        user_apps.join("org.example.NoDisp.desktop"),
        "[Desktop Entry]\nType=Application\nName=NoDisp\nNoDisplay=true\nX-Flatpak=org.example.NoDisp\n",
    )
    .unwrap();
    std::fs::write(
        user_apps.join("org.example.Nameless.desktop"),
        "[Desktop Entry]\nType=Application\nName=   \nX-Flatpak=org.example.Nameless\n",
    )
    .unwrap();
    std::fs::write(
        user_apps.join("bad.desktop"),
        "[Desktop Entry]\nType=Application\nName=Bad\nX-Flatpak=bad\n",
    )
    .unwrap();
    std::fs::write(
        system_apps.join("org.example.Game.desktop"),
        "[Desktop Entry]\nType=Application\nName=Example Game\nX-Flatpak=org.example.Game\n",
    )
    .unwrap();
    // Same display name with a different app ID checks the app-ID tie-breaker.
    std::fs::write(
        user_apps.join("com.alpha.Game.desktop"),
        "[Desktop Entry]\nType=Application\nName=Example Game\nX-Flatpak=com.alpha.Game\n",
    )
    .unwrap();
    // When an app only exports non-exact desktop files, the first one alphabetically wins.
    std::fs::write(
        user_apps.join("org.example.TwoHelpers.AHelper.desktop"),
        "[Desktop Entry]\nType=Application\nName=First Helper\nX-Flatpak=org.example.TwoHelpers\n",
    )
    .unwrap();
    std::fs::write(
        user_apps.join("org.example.TwoHelpers.BHelper.desktop"),
        "[Desktop Entry]\nType=Application\nName=Second Helper\nX-Flatpak=org.example.TwoHelpers\n",
    )
    .unwrap();

    let found = desktop::installed_flatpaks(&dirs);

    let summary: Vec<(&str, pindu_core::add_store::Installation, &str)> = found
        .iter()
        .map(|app| (app.app_id.as_str(), app.installation, app.name.as_str()))
        .collect();
    assert_eq!(
        summary,
        [
            (
                "com.alpha.Game",
                pindu_core::add_store::Installation::User,
                "Example Game",
            ),
            (
                "org.example.Game",
                pindu_core::add_store::Installation::User,
                "Example Game",
            ),
            (
                "org.example.Game",
                pindu_core::add_store::Installation::System,
                "Example Game",
            ),
            (
                "org.example.TwoHelpers",
                pindu_core::add_store::Installation::User,
                "First Helper",
            ),
        ]
    );
    assert_eq!(
        desktop::flatpak_default_title("io.github.tim_van_oudheusden.Xmemlauncher"),
        "Xmemlauncher"
    );
    assert_eq!(
        desktop::flatpak_default_title("org.example."),
        "org.example."
    );
}
