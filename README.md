<div align="center">

<img src="docs/brand/readme-banner.webp" alt="Pindu launcher: play all your games. Every PC game on your machine in one library, at your desk or from the couch. Beside the name, the desktop window shows the library, and a television in front of it shows fullscreen mode.">

[Install](#installing) · [Features](#features) · [Fullscreen mode](#fullscreen-mode) ·
[Report a bug](https://github.com/Tim-van-Oudheusden/pindu-launcher/issues/new) ·
[Roadmap](https://github.com/Tim-van-Oudheusden/pindu-launcher/milestones)

[![CI](https://github.com/Tim-van-Oudheusden/pindu-launcher/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Tim-van-Oudheusden/pindu-launcher/actions/workflows/ci.yml)
[![Version](https://img.shields.io/github/v/tag/Tim-van-Oudheusden/pindu-launcher?label=version)](https://github.com/Tim-van-Oudheusden/pindu-launcher/tags)
[![GNOME 51](https://img.shields.io/badge/GNOME-51-4A86CF?logo=gnome&logoColor=white)](#building-from-source)
[![Flatpak](https://img.shields.io/badge/Flatpak-x86__64%20%7C%20aarch64-4A90D9?logo=flatpak&logoColor=white)](#installing)
[![Rust 1.93+](https://img.shields.io/badge/Rust-1.93%2B-CE422B?logo=rust&logoColor=white)](#tech-stack)
[![Licence](https://img.shields.io/github/license/Tim-van-Oudheusden/pindu-launcher)](LICENSE)
[![Last commit](https://img.shields.io/github/last-commit/Tim-van-Oudheusden/pindu-launcher)](https://github.com/Tim-van-Oudheusden/pindu-launcher/commits/main)

</div>

<p align="center">
  <img src="docs/screenshots/desktop-1-library.webp" width="820" alt="Desktop library of free and open-source games, with a sidebar for library views, the Steam, Heroic, Lutris, Faugus and Desktop sources with their launcher icons and the Racing, Strategy Nights and LAN Party collections, a header bar with search, view, sort, Fullscreen Mode and main menu buttons, filter chips above the cover grid, and a Jump Back In row with SuperTuxKart, Mindustry, Luanti and Battle for Wesnoth">
</p>

<p align="center">
  <img src="docs/screenshots/desktop-2-game-page.webp" width="405" alt="Mindustry's game page with its logo over the banner art, a Play button, 129 hours of Steam playtime and About details from Steam">
  <img src="docs/screenshots/desktop-3-play-history.webp" width="405" alt="Play History with the games played today, this week and earlier, each with its last-played date, playtime and launcher">
  <br>
  <img src="docs/screenshots/desktop-4-collection.webp" width="405" alt="The Strategy Nights collection with covers for Mindustry, Battle for Wesnoth, 0 A.D., Warzone 2100, OpenTTD and MegaGlest, which is not installed">
  <img src="docs/screenshots/desktop-5-game-page-dark.webp" width="405" alt="Battle for Wesnoth's game page in dark style, with its logo over the banner art and its game details">
</p>

## Status

Pindu launcher is in early development and runs on Linux only. Each
[GitHub release](https://github.com/Tim-van-Oudheusden/pindu-launcher/releases) has a Flatpak bundle and native
packages for Fedora 45, Debian testing and Ubuntu 26.10 ([Installing](#installing)). A Flathub listing will come
later. The [milestones](https://github.com/Tim-van-Oudheusden/pindu-launcher/milestones) track progress.

## About

Pindu launcher puts every game on your computer in one library, whichever launcher installed it. On the desktop you
browse your covers, pick up where you left off and start a game with one click. Fullscreen mode does the same from the
couch with a controller. Both modes show the same library and use stock GTK 4 and libadwaita widgets, so the app looks
and behaves like the rest of GNOME.

## Features

- Games from Steam, Heroic, Lutris, Bottles, Faugus, Legendary and itch, games installed as apps (Flatpaks included)
  and games you add yourself sit side by side in one library ([Game sources](#game-sources)). The library syncs again
  when a launcher's files change.
- Store games start through their own launcher, which keeps their settings, updates and playtime. Pindu launcher reads
  the launchers' files and never writes to them.
- You can add a Windows game, or its installer, by hand. It runs with Proton through
  [umu](https://github.com/Open-Wine-Components/umu-launcher) in a prefix of its own. Preferences and fullscreen mode's
  Quick Access download GE-Proton and Proton-CachyOS builds, and MangoHud and GameMode can be turned on per game.
  An installed Flatpak, a game or not, can be added by hand too, with launch arguments of your own.
- **Start Safely**, in a game's page menu or in fullscreen mode's options, starts a game Pindu runs itself once without
  its wrappers, MangoHud, GameMode or its own environment variables. It keeps a log, as **Play with Logs** does, so you
  can tell a broken overlay or wrapper from a broken game. The game's saved settings do not change. When the last
  launch failed, the game's page says why and offers Start Safely with the other next steps the game has.
- Fullscreen mode is made for the couch and a controller. It has its own Home, library and game pages, a Quick Access
  panel, an on-screen keyboard for search, and navigation sounds. You can switch between its designs and add your own
  CSS ([Fullscreen mode](#fullscreen-mode)).
- The desktop window shows your covers in a grid, or in a list with each game's source, install state, last played
  date and playtime. Both layouts can be searched, sorted and filtered by installed, favourite, Windows or native,
  category or never played. You can group games into your own collections, or save a filter and search as a collection
  that keeps itself up to date: **Save Filter…** sits beside the filters, and its arrow suggests ones such as installed
  and never played. Recent games are a click away in Jump Back In, and games you never play can be hidden.
- The **Select** button in the header bar picks several games at once, in the grid or the list. You can then
  favourite them, hide them, add them to a collection or remove them from one in one go, with a toast to undo, or merge
  them into one game.
- When the same game comes from two launchers, **Merge With…** in its menu (or in its options sheet in fullscreen mode)
  makes it one game with several copies. Its **Preferred Copy** menu, or its page, chooses the copy Play starts, and
  **Split Into Separate Games** separates them again for good. A Lutris entry that links to a Steam, GOG or Epic game
  in the library is grouped with that game when the library syncs. Copies that only share a title are suggested under
  **Duplicates**, in the main menu and in fullscreen mode's Quick Access, where you group them or say they are not the
  same game. Groups made automatically can be undone ([Game identity](docs/game-identity.md)).
- Play history shows when you played and for how long, including the playtime your launchers recorded.
- A Steam game's page menu, and its options sheet in fullscreen mode, open the game's
  [ProtonDB](https://www.protondb.com) and [PCGamingWiki](https://www.pcgamingwiki.com) pages in your browser. Pindu
  launcher only passes the address on and fetches nothing from either site. In both modes the game's page also shows
  its Steam Deck rating (Verified, Playable, Unsupported or Unknown) as Steam's own files record it.
- Covers, banners and logos come from your launchers, from your own image files or web addresses, or from
  [SteamGridDB](https://www.steamgriddb.com) with your own API key, which is kept in the system keyring. **Change
  Artwork** on a game's page, in both modes, pages through every SteamGridDB image of each kind.
- **Edit…** in a game's page menu sets the game's title, developer, categories, release year and description. Your
  changes survive the next import, and clearing a field brings back the launcher's value. Its Artwork rows, which Add
  Game has too, take an image file, an image from SteamGridDB or a web address. A web address must be `http` or
  `https` and lead to the image itself (PNG, JPEG, WebP, GIF, AVIF, SVG or ICO, up to 32 MiB); the image is downloaded
  once and kept with your library.
- Metadata from [Wikidata](https://www.wikidata.org) is optional. Turn on **Get Metadata From Wikidata** in Preferences
  (or in Quick Access's Manage section), then choose **Refresh Metadata** in the main menu or under that switch. Pindu
  launcher looks your games up on Wikidata by their Steam app ID and keeps their developer, labelled in your language
  where Wikidata has it, and the categories their genres fit, such as Strategy for a 4X game. The lookup is off by
  default and runs only when you ask, never during an import; you can cancel it in Activity. Wikidata's details are
  shown over your launchers', which stay stored underneath. Wikidata's categories are added to your launcher's instead
  of replacing them, and details you enter yourself come before both. A game's page marks each detail from Wikidata
  with **Wikidata** and the date it was fetched, and on the desktop a button beside the detail opens the game's
  Wikidata page.
- The native packages can find games on Flathub and install, play and remove them, in fullscreen mode with a
  controller and in the desktop window ([Get Games](#get-games)).
- Typing a game's name in the GNOME Shell Activities overview starts it.
- The library works without a network. Pindu launcher goes online only for the artwork, metadata and Proton builds you
  ask for, and for Get Games' catalogue, screenshots and installs.
- You can export your collections, saved filters, favourites, hidden games, the games pinned to Jump Back In, games
  added by hand and how they run, the launch settings you set on launchers' games, tracked playtime, groups of copies
  and the game details you set to a file, and import them again. Before an update changes the library's format, Pindu
  launcher saves a copy of the library beside it, named for the format it had (such as `library.db.v5.bak`), and keeps
  the two newest copies. An older Pindu launcher, after a rollback, leaves a library from a newer version as it is and
  says so; it offers to start from the newest kept copy it can open, setting the newer library aside unchanged as
  `library.db.v<N>.newer`.
- When a Windows game you added by hand quits normally, Pindu launcher copies its saves out of the game's prefix into
  `~/Games/pindu-launcher/save-snapshots`. It leaves out caches, runtimes, screenshots and stored logins, and keeps the
  last five snapshots. Any game can have save folders as well: add them with the file chooser under **Save
  Snapshots…** in the game page's menu. Its snapshots then hold those folders, taken when a game Pindu launcher starts
  quits normally or when you choose **Take Snapshot Now**. If the app cannot reach a folder, the list says why.
- **Save Snapshots…**, or Save Snapshots in fullscreen mode's options sheet, lists a game's snapshots with their time,
  size and every file they hold. Restoring one first keeps the current saves in a snapshot of their own. A restore
  never runs while the game does, and it writes only into the prefix's user folders and the game's save folders
  ([Save snapshots](docs/save-snapshots.md)). To keep a second copy, pick a folder under Preferences → Windows → Save
  Snapshots, such as one that Syncthing, Nextcloud or a drive keeps, and each new snapshot is copied there too. If that
  folder is gone, Pindu launcher reports it, and the game is not affected.

## Game sources

| Source | Games | How they start |
| --- | --- | --- |
| Steam, native or Flatpak | Installed games, and games still downloading as not installed, with their playtime and Steam Deck rating | Through Steam |
| Heroic, native or Flatpak | Epic Games, GOG, Amazon and sideloaded games, installed or not | Through Heroic |
| Lutris, native or Flatpak | Lutris games | Through Lutris |
| Bottles, native or Flatpak | Programs in your bottles | Through Bottles |
| Faugus Launcher, native or Flatpak | Faugus games | On the host ([needs host access](#starting-games-on-the-host)) |
| Legendary, the standalone client, native only | Installed Epic Games Store games that Heroic does not already list | On the host with `legendary launch` ([needs host access](#starting-games-on-the-host)) |
| itch, native or Flatpak | Games installed through the itch app, with their playtime | Through the itch app |
| Desktop entries and Flatpaks | Games installed as apps | On the host ([needs host access](#starting-games-on-the-host)) |
| Added by hand | Native programs, Windows games or installers, and installed Flatpaks | Native ones in the Steam Linux Runtime in the sandbox, or on the host if you choose; Windows ones with Proton in the sandbox; Flatpaks with `flatpak run` on the host ([needs host access](#starting-games-on-the-host)) |

[Source claims](docs/source-claims.md) lists each claim this section makes and the test or check that covers it.

The importers only read each launcher's data, and never its credentials. From the itch app's database, for example,
they read its installs and games, never the profiles that hold your itch.io key. Preferences → Sources shows, for each
source, the folder it was found in (for desktop entries and Flatpaks, which come from every application folder,
**Application folders**), when it last synced and the problems that sync ran into. Its **Copy Order** decides which
copy Play starts when a game has copies from several sources and you have not chosen one: the installed copy from the
source highest in the list, with native copies still ahead of Windows ones. **Move Up** and **Move Down** change the
order.

A game's page shows the details its launcher keeps offline. Heroic gives the developer, categories and description;
Steam's own app cache gives the developer, release year, categories and whether the game has full or partial
controller support; Lutris and Heroic's Amazon library give the release year. The launchers and Wikidata call
categories genres. All categories come from one set based on Steam's: Action, Strategy, RPG, Casual, Racing, Sports,
Indie, Adventure, Simulation and Massively Multiplayer, plus Shooter, Platformer, Puzzle and Fighting. Heroic's store
genres and Wikidata's are mapped onto that set, so they never add categories of their own. Categories you type in
**Edit…** can be anything.

The Flatpak has no permission for Legendary's `~/.config/legendary` or the itch app's folder (`~/.config/itch`, or
`~/.var/app/io.itch.itch/config/itch` for the itch Flatpak), and does not ask for one. Preferences → Sources says so,
and **Choose…** in the source's row imports a folder you pick in the file chooser. Native packages find these folders
themselves.

### External importers (experimental)

An external importer is a small program, kept outside Pindu, that reads a launcher Pindu has no importer for. It
speaks the protocol in [`docs/external-importers.md`](docs/external-importers.md), which may still change in any
release. Pindu finds importers in its own data folder, under `pindu-launcher/importers/` (in the Flatpak,
`~/.var/app/io.github.tim_van_oudheusden.pindu-launcher/data/pindu-launcher/importers/`), one folder each. Preferences →
Sources and fullscreen mode's Sources list them after the built-in sources, each **off** until you turn it on, marked
Experimental, with where it runs, the folders it reads and the links it opens games through. In the Flatpak an
importer runs in a sandbox of its own, without network, and sees only those folders; one that asks to run on the host,
and every importer of a native package, **runs with your permissions**, like any program you install. Their games are
listed under **External Importers**, and their problems show as a built-in source's do.

**Install External Importer…** at the end of Preferences → Sources installs one from a `.tar.gz` you choose: Pindu
checks the archive (only plain files and folders, at most 16 MiB, unpacking to at most 64 MiB and 1,000 files) and
its `importer.json`, then shows its name and version, where it runs, the folders it reads and the links it opens games
through, and installs it only once you confirm. Pindu never downloads or updates an importer. An archive with the ID of
an installed importer replaces it; the replacement is turned off again if it runs, reads or opens games differently.
**Remove…** in an importer's row deletes it; its games leave the library and come back, with their play history, if
you install it again. A folder copied into the importers folder by hand works the same, which helps while writing one.

## Installing

Pick one of the ways below. The [support policy](docs/support-policy.md) says, for each of them and for Pindu OS, which
versions get fixes, how updates arrive and until when each runtime and distribution release is supported.

### Flatpak bundle from a release

Each [release](https://github.com/Tim-van-Oudheusden/pindu-launcher/releases/latest) has a
`pindu-launcher-<version>-x86_64.flatpak` bundle, a `pindu-launcher-<version>-aarch64.flatpak` bundle for 64-bit ARM,
and a `SHA256SUMS` file. The bundle needs the GNOME 51 runtime, which Flatpak installs from Flathub, so add the Flathub
remote first:

```sh
flatpak remote-add --if-not-exists --user flathub https://dl.flathub.org/repo/flathub.flatpakrepo
flatpak install --user ./pindu-launcher-*-x86_64.flatpak
flatpak run io.github.tim_van_oudheusden.pindu-launcher
```

A bundle does not update itself. To update, install the next release's bundle the same way, from a folder that holds
only that bundle; each release's notes repeat this. To hear about new releases, use **Watch → Custom → Releases** at
the top of this repository's page.

### Native package

Fedora 45, Debian testing and Ubuntu 26.10 ship GTK 4.24 and libadwaita 1.10, and each release has a package for them:
`pindu-launcher-<version>-1.fc45.<arch>.rpm` (`x86_64` or `aarch64`), and
`pindu-launcher-<version>-debian-testing-<arch>.deb` and `pindu-launcher-<version>-ubuntu-26.10-<arch>.deb` (`amd64`
or `arm64`). Install the one for your system with `sudo dnf install ./<file>` or `sudo apt install ./<file>`.

Native packages run without the Flatpak sandbox and do not update themselves. Windows games need
[umu-launcher](https://github.com/Open-Wine-Components/umu-launcher#installing), which these distros do not package,
and the MangoHud switch needs your distro's `mangohud` package.

### Development bundle from CI

Every CI run uploads development bundles of the latest code as the `pindu-launcher-devel-x86_64.flatpak` and
`pindu-launcher-devel-aarch64.flatpak` artifacts. Open a recent run of the
[`CI` workflow](https://github.com/Tim-van-Oudheusden/pindu-launcher/actions/workflows/ci.yml) (you must be signed in
to GitHub), download the artifact for your machine and unzip it. Like a release bundle, it needs the GNOME 51 runtime
from Flathub:

```sh
flatpak remote-add --if-not-exists --user flathub https://dl.flathub.org/repo/flathub.flatpakrepo
flatpak install --user ./pindu-launcher-devel.flatpak
flatpak run io.github.tim_van_oudheusden.pindu-launcher-devel
```

The development build has its own app ID and nightly icon, and installs beside a stable one.

To build the app yourself, see [Building from source](#building-from-source).

### Starting games on the host

Store games start through the OpenURI portal and always work. Games that start as a program on the host (desktop
entries, Flatpak games, Faugus and Legendary games, and native games added by hand to run on the host) need the app to
reach the host through `org.freedesktop.Flatpak`, which Pindu launcher never asks for itself. Until you grant that
access, those games say what is missing instead of failing, and **Preferences → Permissions** shows the command that
grants it:

```sh
flatpak override --user --talk-name=org.freedesktop.Flatpak io.github.tim_van_oudheusden.pindu-launcher
```

> [!WARNING]
> Granting this access is a sandbox escape you choose to make. Access to `org.freedesktop.Flatpak` lets Pindu
> launcher run any command on your host as your user, outside the sandbox. Grant it only if you accept that.

Restart Pindu launcher afterwards. To take the access back:

```sh
flatpak override --user --no-talk-name=org.freedesktop.Flatpak io.github.tim_van_oudheusden.pindu-launcher
```

For the development build, use `io.github.tim_van_oudheusden.pindu-launcher-devel` in both commands.

## Fullscreen mode

Fullscreen mode shows the same library laid out for a controller, on the couch, on a TV or on a Steam Deck.

To open it, click **Fullscreen Mode** in the header bar, press <kbd>F11</kbd>, start the app with `--fullscreen`, or
turn on **Start in Fullscreen Mode** in Preferences. In a narrow window the button moves into the header bar's **View
Options** menu, next to the grid and list layouts and the sort order.

Quick Access → **Design** switches between four looks: the three designs that ship with the app, and Adwaita, the look
with no design ([Styling fullscreen mode](#styling-fullscreen-mode)).

<table>
  <tr>
    <th colspan="2">Lobby, the default design</th>
  </tr>
  <tr>
    <td align="center"><img src="docs/screenshots/fullscreen-lobby-home.webp" width="405" alt="Lobby's Home: labelled section tiles across the top over the red animated background, among them Favourites, Installed, Categories and the Steam, Heroic, Lutris and Faugus sources, with Recently Played focused and its six covers previewed below"><br><sub>Home</sub></td>
    <td align="center"><img src="docs/screenshots/fullscreen-lobby-library.webp" width="405" alt="Lobby's Library: All, Installed and Favourites tabs and a tab per collection over a grid of covers sorted by Last Played, with Play on SuperTuxKart"><br><sub>Library</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/screenshots/fullscreen-lobby-menu.webp" width="405" alt="The menu drawer open over Lobby's Home: Home (focused, the page under the menu), Library with its 20 games and Search, the Racing, Strategy Nights and LAN Party collections under a Collections heading, and at the foot the power dock's round buttons: Exit Fullscreen Mode and Exit Pindu Launcher, then Suspend, Restart and Power Off"><br><sub>Menu (Start)</sub></td>
    <td align="center"><img src="docs/screenshots/fullscreen-lobby-quick-access.webp" width="405" alt="Quick Access open over Lobby's Home on its Quick section: the clock, the strip of six sections with Quick shown, and Lobby's tiles in three columns, Bluetooth (focused, Blocked), Network (Wired), Surprise Me, Refresh Library and Add a Game"><br><sub>Quick Access (R3, or Guide + A)</sub></td>
  </tr>
  <tr>
    <th colspan="2">Marquee</th>
  </tr>
  <tr>
    <td align="center"><img src="docs/screenshots/fullscreen-marquee-home.webp" width="405" alt="Marquee's Home: SuperTuxKart's art across the screen under Jump Back In, its logo and details, and a row of recent games then section tiles"><br><sub>Home</sub></td>
    <td align="center"><img src="docs/screenshots/fullscreen-marquee-library.webp" width="405" alt="Marquee's Library: a grid of covers sorted by Last Played, with Play on SuperTuxKart"><br><sub>Library</sub></td>
  </tr>
  <tr>
    <th colspan="2">Shelves</th>
  </tr>
  <tr>
    <td align="center"><img src="docs/screenshots/fullscreen-shelves-home.webp" width="405" alt="Shelves' Home: SuperTuxKart's logo and details at the top, then a Jump Back In row of wide cards and a Favourites row of covers"><br><sub>Home</sub></td>
    <td align="center"><img src="docs/screenshots/fullscreen-shelves-library.webp" width="405" alt="Shelves' Library: a grid of covers sorted by Last Played, with Play on SuperTuxKart"><br><sub>Library</sub></td>
  </tr>
  <tr>
    <th colspan="2">Adwaita (no design)</th>
  </tr>
  <tr>
    <td align="center"><img src="docs/screenshots/fullscreen-adwaita-home.webp" width="405" alt="Adwaita's Home: Home and Library tabs in the middle of the top bar, a banner for SuperTuxKart with Play, a row of section and collection tiles and a Favourites row of covers"><br><sub>Home</sub></td>
    <td align="center"><img src="docs/screenshots/fullscreen-adwaita-library.webp" width="405" alt="Adwaita's Library: pill tabs for All, Installed, Favourites and each collection over a grid of covers, with Play on SuperTuxKart"><br><sub>Library</sub></td>
  </tr>
</table>

### Getting around

- Move with the D-pad or left stick, open with A and go back with B.
- Categories are on Home. Lobby and Marquee put them behind a **Categories** tile right after Installed, which opens a
  screen of categories, each leading to its games. Shelves and Adwaita show them as rows: one for each of the eight
  categories with the most games, and a **More Categories** row for the rest, each opening the library filtered to that
  category. **Categories on Home**, in Quick Access → Design or in Preferences, turns them off.
- A game page shows the game's developer, categories, release year, controller support, Steam Deck rating and
  description below its buttons. When a long description has focus, Down scrolls through it, and Up scrolls back to
  its start before focus moves on.
- The hint bar at the bottom names the buttons that work on each screen, drawn with the app's own glyphs for the
  controller you are holding.
- **What Each Button Does**, in Quick Access → Controller, lists everything the buttons do, grouped into moving, the
  library, the panels and launching. It shows the glyphs of the controller in use and the keys that do the same,
  including actions the hint bar leaves out, such as holding B to cancel a launch. Without a controller it lists only
  the keys.

### Collections

A game's options (View or X) add it to collections or take it out of them, and **New Collection…** creates one. The
menu drawer (Start or Guide) starts with its places: **Home**, **Library** with its number of games, and **Search**,
which starts a search with the on-screen keyboard as Y does. Under them it lists your first five collections, each with
its number of games, and **All Collections** lists every collection when you have more. A opens a collection's tab in
the library. View or X on a collection offers **Rename…**, **Move Up**, **Move Down** and **Delete…**, as the
collection menu in the desktop sidebar does.

- You type names with the on-screen keyboard, where capitals and symbols are a key away. Start or Done saves, and B on
  an empty name cancels.
- Delete asks first, with Cancel selected, so one stray press cannot delete a collection. The collection's games stay
  in the library.

### Power

The power dock is a row of round buttons at the bottom of the menu drawer (Start or Guide), always in view.
**Exit Fullscreen Mode**, **Exit Pindu Launcher** and similar buttons sit at its start, and **Suspend**, **Restart** and
**Power Off** at its end, so you can turn off a console that has no keyboard with a controller. Pressing Up at the top
of the menu wraps to the dock and lands on Suspend, so Suspend is Start, Up, A. Left and Right move along the dock, and
a line above it names the focused button.

- An action the system does not allow stays in the dock, dimmed. It takes focus, the line says why, and A does
  nothing. An action the machine cannot do at all is left out.
- While a game Pindu started is running, Restart and Power Off ask first, since the game's unsaved progress would be
  lost. Suspend does not ask, because the game carries on when the machine wakes.
- With **Hold to Confirm** on, in Quick Access → Controller or in Preferences, Restart and Power Off act only once the
  confirm button has been held down for a second.
- When a program is keeping the machine on (an update installing, for example), a notification names it.
- Over a running game, the menu has no dock.

The Flatpak has no access to the system bus, so it reaches the host's logind through
[host access](#starting-games-on-the-host). Without that access, Suspend, Restart and Power Off are dimmed and say that
Preferences can grant it. In a [gamescope-session-plus session](#a-gamescope-session-plus-session) the dock also has
**Switch to Desktop**, in the Flatpak as well. In the launcher's own session (`--session`, or a `--steam` gamescope
whose login session is named after gamescope or Pindu), the dock leaves out Exit Pindu Launcher, since quitting would
leave an empty screen.

### Quick Access

Open Quick Access with Guide + A (hold the Guide button and press the bottom face button, whatever its label), a right
stick click, the Steam Deck's "…" button, or <kbd>Ctrl</kbd>+<kbd>2</kbd>. Guide on its own acts when you release it,
so Guide + A never also opens the menu drawer.

Quick Access has six sections, shown as a strip of icons under its status header: **Quick**, **Notifications**,
**Design**, **Controller**, **System** and **Manage**. LB and RB, or <kbd>Ctrl</kbd>+<kbd>Page Up</kbd> and
<kbd>Ctrl</kbd>+<kbd>Page Down</kbd>, switch sections and wrap around; the pointer or a touch can press a section's
icon too. Quick Access opens on Quick, or on Notifications while a notification is unread. Each section remembers the
item you were on for as long as Quick Access stays open. [Fullscreen menus](docs/fullscreen-menus.md) lists what each
section holds; in short:

- The status header shows the time, the battery, whether you are offline, and the game you are playing with how long
  it has been running.
- **Quick** holds the Playing Now cards and a card for what the page underneath offers: **Filters** on the library,
  naming the filters that are on, and **Performance** for a game Pindu runs. Below them are tiles for Sound Output,
  Bluetooth, Network, Surprise Me, Refresh Library and Add a Game. While something runs in the background, a strip
  shows its progress and leads to Notifications.
- **Notifications** lists this session's events: games a sync added or found missing, artwork fetched or not, metadata
  refreshed or not, Proton downloads, games that need a permission, a Bluetooth device that failed to pair, connect,
  disconnect or be forgotten, a rollback or restart the system refused, a network that could not be joined, and a
  program that kept the machine from suspending, restarting or powering off.
- While something runs, **Running** at the top of Notifications shows its progress: a library sync, a SteamGridDB
  artwork fetch, a Wikidata metadata refresh, a Proton download, a store install from Add a Store, or a save snapshot
  or restore. Artwork fetches, metadata refreshes, Proton downloads and store installs can be cancelled. A cancelled
  download leaves nothing behind, and a cancelled refresh keeps what it had already stored.
- **Refresh Library** reads your launchers again, offline like every sync.
- **Surprise Me** opens the page of an installed game picked at random, never the same one twice in a row, so you
  still decide whether to play.
- **Design** switches the fullscreen design ([Styling fullscreen mode](#styling-fullscreen-mode)) and holds these
  settings:
  - **Cover Size** picks small, medium or large covers.
  - **Text Size** shows fullscreen text at its default size, or at Large, Larger or Largest, each step about a quarter
    of the default larger. Preferences has the same choice. An install that had the former Larger Text setting on
    starts at Large.
  - **Reduce Motion** holds Home's background still and changes art without a fade. Both also happen when the system's
    animations are off.
  - **Button Hints** shows the hint bar at the bottom of fullscreen mode and is on by default. Turning it off hides the
    bar, over a running game too, and changes nothing the buttons do. Preferences → Fullscreen has the same switch.
- **Controller** has **Hold to Confirm** (off by default) after Swap Confirm and Back. With it on, Power Off, Restart,
  Forget and Stop need the controller's confirm button held down for a second. A popover over the entry fills as you
  hold; letting go early or pressing another button does nothing, and the hint bar shows **Hold to Confirm** on those
  entries. The keyboard and the pointer still act at once.
- **System** ends with **Navigation Sounds**, which has a volume slider (Left and Right change it, here or in
  Preferences), and **Exit After Launching** in a list of their own, followed by **Diagnostics Report**.
- **Duplicates** lists copies that look like one game, with the reason and how certain the match is. A on one offers
  **Group** and **Not the Same Game**; a pair marked as not the same game is never suggested again. Groups the sync
  made from a Lutris store link appear there too, with **Undo Grouping**. The desktop window has the same list under
  **Duplicates** in the main menu.
- **Sources** lists every source Pindu imports from, says whether each was found on this computer, and has its
  **Import** switch, the same setting as in Preferences → Sources. A source turned off is no longer read, and changing
  a switch syncs the library, as it does in Preferences. A source's folder and its sidebar row are set only in
  Preferences. Below the sources, **Copy Order** lists them in the order a game's copies follow; Right on a source
  reaches its **Move Up** and **Move Down**.
- **Manage** has two groups after its entries:
  - **Artwork** holds your SteamGridDB key. You type it hidden with the on-screen keyboard (Show reveals it), and it is
    kept in the system keyring, never in settings or files. The row says whether a key is stored, or that the keyring
    cannot be used and why. Once a key is saved, missing art is fetched. **Prefer SteamGridDB Art** is here as well.
  - **Metadata** has **Get Metadata From Wikidata**, the same switch as in Preferences. While it is on, **Refresh
    Metadata** sits right under it and asks Wikidata for your games' developer and categories.
- **Sound Output**, subtitled with the output in use, lists the outputs PipeWire has (speakers, a television over HDMI,
  a receiver, a Bluetooth headset) and checks the one in use. Choosing one makes it the default. WirePlumber keeps the
  choice after a restart, and games that follow the default move to it. The entry reads the outputs with `pw-dump` and
  sets the default with `wpctl`, which the native packages pull in. The Flatpak has neither, so it does not show the
  entry.

### Filters

On the library page, **Filters** narrows every tab to installed or not installed games, to Windows or native games, or
to games never played, and can also show hidden games. **Category** narrows it to one of the library's categories, or
**Any Category**. A **Filtered** chip beside the tabs shows that a filter is on, and **Clear Filters** brings back the
whole tab. These filters are separate from the desktop window's filter row and last until the app quits.

**Save Filter…** saves the current tab, its filters and the search as a collection of its own, which gets a tab, a
Home section and a drawer entry. **Save Native Games**, **Save Windows Games** and **Save Installed and Never Played**
save those shelves in one press.

### Performance

For a game Pindu runs itself, **Performance** turns its **Performance Overlay** (MangoHud) and **GameMode** on or off
from the next launch. It is there while the game has focus or its page is open, and the game's options sheet (View or
X) has the same switches.

For a Windows game Pindu runs through Proton, Performance also chooses its **Proton** build from a list: the default
from Preferences, then the builds on this machine, newest first. This is the same setting as the Proton row on the
desktop game page, and it applies the next time the game starts.

- Store games have neither setting, since their launcher keeps their settings. Games that do not run through Proton
  have no Proton list.
- While the game is running, the panel says a change waits for its next start.
- In the Flatpak, Windows games and games in the Steam Linux Runtime get MangoHud from the
  `org.freedesktop.Platform.VulkanLayer.MangoHud` extension, which Flathub builds for x86_64 only. Games started on the
  host, and every game in a native package, use the system's `mangohud`. Without the extension, a Windows or Steam
  Runtime game's switch is greyed out and says MangoHud is not installed; the game keeps its setting.

### Network

Where NetworkManager runs, Quick Access → System has a **Network** entry, repeated in Quick. Its subtitle is the
connection in use: `Wired`, the Wi-Fi network's name, or `Offline`.

- Its level shows each wired and Wi-Fi device with its state (connected, connecting, disconnected, cable unplugged),
  the Wi-Fi switch, and the Wi-Fi networks in range, strongest first. Opening the level scans for networks. The network
  in use is checked, and saved networks say **Saved**.
- Selecting a new network joins it. An open network joins at once. A WPA/WPA2 or WPA3 personal network first asks for
  its passphrase, which you type with the on-screen keyboard (capitals and symbols are a key away, and Show reveals
  what you typed) or with a keyboard. The connection is saved, passphrase included, for every user of the machine, so
  it comes back after a restart before anyone logs in. A wrong passphrase is asked for again, and the connection it
  made is deleted.
- A saved network offers **Connect** and **Forget**. Forget asks first, then deletes the connection.
- Enterprise (802.1X) networks are listed but greyed out; set them up on another device. Hidden networks, static
  addresses, VPNs and proxies are not offered.
- If the system does not let the session change the network, the entry is greyed out and says so. Without a Wi-Fi
  device, the level shows only the wired state.

The Flatpak has no access to the system bus, so it does not show the entry.

### Bluetooth

Where [BlueZ](https://www.bluez.org/) runs and the machine has a Bluetooth adapter, Quick Access → System has a
**Bluetooth** entry, repeated in Quick. Its subtitle names the connected devices, or says that Bluetooth is off or
blocked. Its level lets you pair a wireless controller or headset using only a controller.

- A switch turns Bluetooth on or off. When airplane mode or a hardware switch blocks the radio, the level says so
  instead.
- **Paired Devices** come first. Each offers **Connect** or **Disconnect**, and **Forget**, which asks first because a
  forgotten device has to be paired again.
- **Found Devices** lists nearby devices while the level is open; the search stops when it closes. Selecting a device
  pairs it, trusts it so that it reconnects by itself after a restart, and connects it.
- When a device asks you to compare a code, the code is shown: A pairs and B refuses. A keyboard gets a code to type
  on it. When a device asks for a PIN or passkey, you type it with the on-screen keyboard, which opens on the digits,
  or with a keyboard.
- If something fails, a notification says why.

The Flatpak has no access to the system bus, so it does not show the entry; use the desktop's Bluetooth settings
instead.

### System Update

On [Pindu OS](https://github.com/Tim-van-Oudheusden/pindu-os), Quick Access → System has a **System Update** entry. Its
subtitle is the installed version, or "Update ready" once an update has downloaded. Pindu OS installs updates when the
console restarts, so the entry never restarts the console by itself.

- **Restart to Update** restarts into the waiting update.
- **Roll Back to *version*** asks first, then goes back to the previous version: the console restarts into it, and the
  version it was running stays installed so you can return to it. An update waiting at that moment is discarded.
- With a rollback queued, the entry says the previous version starts next time and offers **Restart**.
- If the system refuses to roll back or restart, a notification says why.

The entry does not show on other distributions or in the Flatpak.

### Library Health in Quick Access

Quick Access → Manage has a **Library Health** entry, subtitled with how many problems need attention. Its level shows
the same report as the desktop's Library Health page (**Sources**, **Launching**, **Artwork** and **Library Data**),
and you can read it with a controller alone. Each row takes focus. A problem's row names its next step and takes it on
A, closing Quick Access: it opens Preferences at Sources, Preferences at the host access command, or umu-launcher's
install instructions.

- Over a running game, the rows say the step is taken once the game has ended, since Preferences and web pages open
  over the launcher.
- A gamescope session has no browser, so there umu-launcher's row shows the address to open on another device.
- Rows that cannot apply to the session, such as host access outside the Flatpak, are left out rather than shown as
  errors.

### After the first sync

When the library's first sync finishes, **Your Library Is Ready** sums up what it found: the launchers, the games
imported and what needs attention. **Open Library Health** opens the Library Health page on the desktop, or Quick
Access at Library Health in fullscreen mode, where you can read and close the summary with a controller alone. The
summary shows only once; after you close it, it never comes back. A sync that finds no launcher and no game shows
nothing, so a new console starts on the Get Started checklist alone; its summary waits for its first games.

### Get Started

When fullscreen mode starts with no games and no store installed, as on a fresh Pindu OS install, Home shows a
**Get Started** checklist in place of its tiles, in the order a new console needs:

- **Connect a Controller**: opens Quick Access's Bluetooth to pair one, or its Controller section where the system has
  no Bluetooth to offer. Plug a first controller in with a cable, or use a keyboard, to get this far.
- **Join a Network**: opens Quick Access's Network, where the system offers it.
- **Choose a Design**: opens Quick Access's Design section; gone once a design was picked.
- **Add a Store**: opens Add a Store.
- **Sign In**: opens the installed store to sign in: Steam in Big Picture, Heroic or Lutris in their own window. The
  Flatpak opens Heroic and Lutris only with [host access](#starting-games-on-the-host); without it, the row says to
  open the store on a desktop and sign in there.

Each step is marked done from what is true now: a controller connected, the machine online, a store installed. None is
forced, and they go in any order; closing Quick Access comes back to the list. **Hide This List** hides it, and Quick
Access → Manage → **Set-Up Checklist** brings it back. Once a game is in the library, it is gone for good. The desktop
window does not show it.

### Apps

Home has an **Apps** tile while applications that are not games are installed: game launchers such as Steam and
Heroic, and apps such as a browser. Each opens with one press (A with a controller); in a gamescope `--steam` session it
comes to the front, the launcher comes back when it closes, and the menu drawer offers Exit for it. Games are not listed
there, and apps never enter the library. The list follows apps installed or removed while the launcher runs. The
desktop window's sidebar has an **Apps** item too once you turn off **Hide Apps in the Sidebar** in Preferences, which
is on by default, as a desktop already lists its apps. Details in [`docs/apps.md`](docs/apps.md).

### Add a Store

A library with no games, such as a fresh Pindu OS install, offers **Add a Store** on its empty page, both in
fullscreen mode and on the desktop, and Quick Access → Manage has it at any time. It lists Steam, Heroic and Lutris
with a line on what each is for, marks the ones already installed, and installs the one you pick from Flathub, all
with a controller alone.

- The native packages run `flatpak` themselves. They install into the system installation when it has a `flathub`
  remote (Pindu OS ships one, and lets the console's user install without a password), and otherwise into your user
  installation, after adding Flathub to it. The install shows its progress here and in Activity, and can be cancelled.
- The Flatpak cannot install apps and gets no permission to, so it opens the store's page in your software centre and
  says so.
- Stores install from the internet. While the machine is offline, Add a Store says so and the stores wait; in fullscreen
  mode on Pindu OS its **Network** action opens Quick Access's Network level, and B from there leads back to Add a
  Store, where the stores are ready once the machine is online. An install that fails because Flathub cannot be
  reached says that, rather than `flatpak`'s own error, and offers Network next to Try Again.
- Once a store is installed, the library refreshes. Sign in to the store and its games appear: the library watches
  where each store it has not found yet keeps its library, so a store's first sign-in brings its games in without
  Refresh Library. In fullscreen mode, **Open Steam** (or Heroic, or Lutris) comes first once the store is installed,
  and so does its Installed notification: they close Quick Access and open the store, so its sign-in happens with a
  controller. Steam opens in Big Picture, as Home's tile does; on its first start [Setting Up
  Steam](#setting-up-steam) shows over Add a Store instead, and Quick Access closes once Steam's sign-in is there.
  Heroic and Lutris open their own window through their Flatpak or the host's package, whichever is installed; in a
  `gamescope --steam` session it takes the app's place, as a game handed to its store does, until its last window
  closes.
- Add a Store does not start Steam by itself once Steam is installed: Steam's set-up downloads several hundred MB and
  starts its client, so it waits until you choose Open or Sign In.

### Get Games

The native packages have **Get Games**, a catalogue of the games on Flathub plus a few extras, which you browse, install
and remove with a controller alone. Home has a **Get Games** tile, and the desktop window's sidebar has a Get Games item
that shows the same catalogue for the mouse. The Flatpak cannot run `flatpak` on the host, so it has neither.

- The catalogue is the one Flatpak already downloads from Flathub, read from the installation that installs go to. When
  it is missing or more than a day old, Get Games asks Flatpak for a new one and shows the old one meanwhile. With no
  catalogue and no network it says so and offers Try Again.
- It shows shelves of cards: picks, the launchers, one shelf per category that has games, More for the games in none,
  and the extras. LB and RB jump between shelves, and an installed app's card says Installed. Y searches with the
  search keyboard by name, summary and keywords; the desktop page has a search field.
- A game's page shows its icon, summary, licence, age rating and sizes, screenshots that LB and RB turn, and its
  description. Its main button follows the game's state: **Install**, **Cancel** while it installs, **Play** once it is
  installed, or **Open** for an extra. **Remove** asks first and offers **Delete Its Data**, off by default.
- Installs and removals run one at a time and show in Activity, where an install can be cancelled; each ends in a
  notification. An install that would not fit says how much space it needs. Steam, Heroic and Lutris install through
  [Add a Store](#add-a-store)'s flow.
- A game installed this way joins the library when the install ends; an extra appears under [Apps](#apps). A game
  installed as a Flatpak app also offers **Uninstall…** in its library page's menu (**Uninstall** in the options sheet
  in fullscreen mode), and the installed marks follow installs and removals made outside the launcher.

Details in [`docs/get-games.md`](docs/get-games.md).

### Setting Up Steam

A Steam that has never run downloads its own client update, unpacks and installs it, and only then shows its sign-in,
which takes minutes. When Home's Big Picture tile, the Get Started checklist's Sign In or Add a Store's Open starts
such a Steam (one whose library folder the app has not found), the app shows **Setting Up Steam** over the window:
what Steam is doing (starting, looking for its update, downloading it with how much of it is done, unpacking,
installing, opening the sign-in), read every second from the lines Steam writes to `logs/bootstrap_log.txt` in its
folder (`~/.local/share/Steam`, or the Steam Flatpak's `~/.var/app/com.valvesoftware.Steam/.local/share/Steam` or
`…/data/Steam`). A Steam that has run before opens as it always did, without the screen.

- **Cancel** (or B, or Escape) returns to where you were: Home, the checklist or Add a Store. Steam goes on setting
  itself up in the background, and the next Big Picture or Sign In finds it further along.
- The screen never runs out while Steam's log moves: it says **Steam Is Not Responding** only after 5 minutes without
  a new line, or 10 minutes before the first. A failed download says so, **No Internet Connection** when Steam reached
  none of its servers. Both offer **Try Again**, which starts Steam again with the wait from the start.
- In a `gamescope --steam` session the screen stays until Steam's sign-in window takes the app's place; Steam's own
  small update windows stay behind it.
- Anywhere else (a plain gamescope, as Pindu OS runs today, or a desktop) the app cannot see Steam's windows, so the
  screen goes once Steam's log says its update is installed and its client starts (or that it was up to date), and
  Steam's windows show as gamescope or the desktop places them, its update window over the screen included.
- The native packages follow the log as above. The Flatpak does not show a never-run Steam's progress: its sandbox
  sees a Steam folder only if it was there when the app started, which a Steam that never ran has not made yet, so
  the screen shows Starting Steam… without progress until the sign-in or the 10 minutes. This is by design: the
  Flatpak gets no extra permission or host command for it.

### Proton

Quick Access → Manage → **Proton** does what the Windows and Proton pages in Preferences do for Proton, with a
controller alone.

- **Defaults** sets the Proton build Windows games run with unless their page names one (**Newest** follows the newest
  build on the machine), and whether games added from now on start with **MangoHud** and **GameMode**. These are the
  same settings as in Preferences. The default prefix folder and the folder save snapshots are copied to need a folder
  chooser, so they are set only in Preferences.
- **Downloaded Builds** lists the builds in the launcher's tools folder. Select one to remove it; the launcher asks
  first.
- **Check for Releases** lists the newest GE-Proton and Proton-CachyOS releases from GitHub. This is the only time the
  level goes online. Select a release to download and install it. Its row shows the progress, and the download is a
  task in Activity, where you can cancel it; selecting its row again also stops it. A notification says how it ended.

### Add a Game

**Add a Game** in Quick Access (in Quick and in Manage) adds a game by hand without leaving fullscreen mode, with a
controller alone. Choose a native game, an installed Windows game, a Windows installer or a Flatpak, then:

- Pick the game's folder, or the installer, in a picker that fullscreen mode draws itself. It starts at the Games
  folder, your home folder and the drives the system has mounted under `/run/media/<user>`, and lists only folders
  and, for an installer, Windows programs. It shows only what the launcher can already read, and says so. The Flatpak
  gets no new permission, so there it reaches `~/Games` and the folders it already reads, but no drive. Mounting drives
  is the system's job.
- An installer runs through umu with the default Proton build in a new prefix. When it finishes, pick the program it
  installed.
- Pick the game's program from the ones found in its folder. The title is filled in from the program's name, and you
  can change it with the on-screen keyboard.
- For a Flatpak, pick one of the apps installed for you or for the system, or type its app ID. Choose the Automatic,
  User or System installation, and type any arguments to pass after the app ID. The game runs on the host with
  `flatpak run`, which needs [host access](#starting-games-on-the-host).

The last step picks a Windows game's Proton build from the same list as Performance: the default first, then the
builds on this machine, newest first. The game runs through umu, as on the desktop. A native or Windows game's
arguments, working folder, host spawn, a prefix of your choice and art are set in the desktop's Add Game and Edit
dialogs, which also add Flatpaks.

### Controllers

- The **Controller** section of Quick Access lists the controllers it sees, with the glyphs each one shows and its
  battery level where the system reports one. Select a controller to make it rumble, so you can tell which is which.
- **Button Prompts** (there or in Preferences) picks the glyphs instead of following the controller: letters, shapes,
  or letters with A on the right. This helps under Steam Input, where every controller looks like Steam's own.
- **Swap Confirm and Back** makes the right button confirm and the bottom button go back everywhere in fullscreen
  mode.
- **Repeat Delay**, **Repeat Rate** and **Stick Dead Zone**, also in Quick Access → Controller, set how soon and how
  fast a held direction keeps moving focus, and how far the left stick must move before it does. A long delay suits a
  hand that lets go late, and a large dead zone suits a stick that drifts. These settings change only how the launcher
  moves its own focus; games receive the controller unchanged. When you hold a direction across many items, focus
  keeps that pace and stops where you let go. Home's art and the covers focus passes over wait until it stops, and the
  navigation sound plays every so often instead of on every step. A held arrow key behaves the same way.
- **Change Buttons** in Quick Access → Controller lists what the buttons can do (Select, Back, Search, Game Options,
  Menu, Quick Access and the tab and sort switches) with the button for each. Choose a function and press the button
  to give it; the function that had that button takes the old one. Guide, or five seconds without a press, leaves the
  function as it was. The choice is kept, and the hint bar, the menu's Search and What Each Button Does follow it at
  once. **Reset to Defaults** restores the usual buttons. Guide, the D-pad, the left stick and the keys never change.
  With Swap Confirm and Back on, a button is named by where it sits after the swap. Quick Access over a running game
  leaves out Change Buttons.

### Running in gamescope

For a couch setup, run fullscreen mode inside [gamescope](https://github.com/ValveSoftware/gamescope):

```sh
gamescope -f -- flatpak run --nosocket=wayland io.github.tim_van_oudheusden.pindu-launcher --fullscreen
```

- The app runs as an X11 client on gamescope's Xwayland, and its window fills gamescope's screen. A game window that
  opens takes gamescope's focus, and the app gets focus back when the game quits.
- `--nosocket=wayland` matters when gamescope starts from a desktop session. Without it, Flatpak gives the app the
  desktop's Wayland display, and the window opens on the desktop instead of in gamescope.
- Games the app starts on the host get the app's display rather than the desktop's: its `DISPLAY`, and with
  `--nosocket=wayland` an empty `WAYLAND_DISPLAY`. A game that would use Wayland therefore falls back to X11 in
  gamescope.
- `-f` makes gamescope's window fullscreen when it runs nested in a desktop session.
- Under X11 the app draws at scale 1. On a 4K screen, let gamescope upscale a smaller picture
  (`gamescope -W 3840 -H 2160 -w 1920 -h 1080 -f -- …`) or scale the app (`flatpak run --env=GDK_SCALE=2 …`).
- `--expose-wayland` is not recommended. With it the app runs as a Wayland client, but gamescope does not make its
  window fullscreen: the window keeps its desktop size, and gamescope scales it up to the screen.
- Once the app starts a game, the controller belongs to the game. The app responds only to Guide and to Quick Access
  through Guide + A or the Steam Deck's "…" (a right stick click stays with the game), and its hint bar shows only
  Guide, "Back to Pindu". The app takes the controller back on Guide, on Guide + A, when its window regains focus after
  losing it, on a key press in fullscreen mode, or when the last game it runs ends. A nested gamescope needs this most,
  because there the app's window keeps gamescope's focus while a game plays on the desktop.
- In a gamescope nested in a desktop session, a store game opens wherever its store's launcher runs. The desktop starts
  Steam, Heroic or Lutris through the OpenURI portal, so they and their games open on the desktop, not in gamescope,
  and a Steam client starting from a `steam://` link also shows its own window first. A gamescope session has no such
  desktop and keeps them in gamescope.

gamescope's `--steam` mode, which gamescope-session-plus and SteamOS-like sessions use, shows only windows that carry
an app ID, and only those named in the focus list on the root window. The app then takes Steam's place, so this works
too:

```sh
gamescope -f --steam -- flatpak run --nosocket=wayland io.github.tim_van_oudheusden.pindu-launcher --fullscreen
```

- The app detects `--steam` mode by itself (gamescope's `GAMESCOPE_FOCUSED_APP` on the root). Only then does it mark
  its window as app 769, Steam's ID, and write the focus list (`GAMESCOPECTRL_BASELAYER_APPID`). In a plain gamescope
  or on a desktop it writes nothing.
- A game the app starts gets an app ID of its own on its window (`STEAM_GAME`): its Steam app ID for a Steam game, and
  otherwise a stable ID with the high bit set. The app recognises the game's window by the window class it gives the
  game, by its process when the app is not sandboxed, or as the only new window while one game runs. The game comes to
  the front when it starts, and the app when it ends.
- Pressing and releasing Guide during play, without pressing another button, opens the menu drawer over the running
  game, just as Guide opens Steam's menu. The drawer is a see-through window of its own that gamescope draws above the
  game (`STEAM_OVERLAY`), and the game stays in front behind it. The drawer holds the game's Playing Now card (Return
  closes the drawer, and Stop ends a game the app started), Home, Library and the collections, which bring the app to
  the front; Search, leaving fullscreen mode and Power are left out. Guide again, or B, closes the drawer and gives
  input back to the game.
- When the game has more than one window gamescope could show (`GAMESCOPE_FOCUSABLE_WINDOWS`), such as its own
  launcher's and the game's, the drawer lists them by title under its card. Picking one pins it
  (`GAMESCOPECTRL_BASELAYER_WINDOW`) while the game is in front. When that window closes, gamescope shows the game's
  other window again.
- Guide + A, or the Steam Deck's "…", during play opens Quick Access over the running game in the same window. Either
  one again, or B, closes it, and Guide switches from it to the menu drawer. R3 stays with the game. The game also sees
  the A of Guide + A, because the app reads controllers alongside games and cannot take a press away from them.
- Over a game, Quick Access shows the levels that need no library page and no flow in the app's window. Performance
  applies to the game, Playing Now's Return and Stop work, and Surprise Me, Add a Store and Change Buttons are left
  out. Network's passphrase and Bluetooth's PIN, code and confirmation are asked for over the game and answered there
  with the controller. A passphrase still unanswered when Quick Access closes moves to the app's window and returns
  when Quick Access opens again. Closing Quick Access while pairing refuses the pairing, as leaving Bluetooth does. The
  controller still reaches the game while Quick Access is open.
- When `MANGOHUD_CONFIGFILE` names a file the app can write, as gamescope-session-plus and
  `gamescope --steam --mangoapp` set it, the Performance Overlay switch drives their MangoApp instead of wrapping games
  in `mangohud`. The app rewrites the file in place with `preset=2` or `no_display` for the game in front, both when
  the game comes to the front and when its switch flips in Quick Access or the options sheet. MangoApp hides itself
  while the app is in front. The Flatpak cannot reach `/tmp/mangohud.*` or `$XDG_RUNTIME_DIR/gamescope-mangoapp-*`, so
  point the variable at a file under `$XDG_RUNTIME_DIR/app/io.github.tim_van_oudheusden.pindu-launcher/` that holds
  `no_display` before gamescope starts. Otherwise games keep their own MangoHud.
- A game the app hands to its store's launcher (Steam, Heroic, Lutris, Bottles, Faugus, itch) is expected in front from
  the moment the store opens. Its windows, and any untagged window another app opens meanwhile, such as Steam's update
  or sign-in window, get the game's app ID and come to the front. When the last of those windows closes, the game
  counts as exited 2 seconds later unless another one opens. The app then returns to the front, and stops expecting
  the game 10 seconds after that window closed; a window of the game that opens before then brings the game back to
  the front. Until the game's first window opens, the app stays in front, and after a minute it stops waiting. Guide
  over the game opens the menu drawer, as with other games.
- From its first window until it exits, such a game counts as playing. Its page offers Return instead of Play, its
  options sheet offers Return and Stop, and it has a Playing Now card with Return and Stop. Return, or Play from
  anywhere else, brings it back to the front without handing it to the store again. The app cannot signal a process
  outside its sandbox, so Stop asks every window with the game's app ID, its store launcher's included, to close
  (`WM_DELETE_WINDOW`), and 5 seconds later ends the X11 clients of any windows still open (`XKillClient`). The Steam
  client itself keeps running.
- With [host access granted](#starting-games-on-the-host), Play hands a Steam game to Steam on the host as
  `steam -silent steam://rungameid/<id>` (`flatpak run com.valvesoftware.Steam -silent …` for a library from the Steam
  Flatpak) instead of through the OpenURI portal. A Steam client that is not running yet then starts without its
  library window, and one that is already running gets the link as before. Steam's prompts still show. Without host
  access, the link goes through the portal.
- A Steam client that a Steam game starts inside the session tags its own windows as app 769, as the app's window is
  tagged, and writes the focus list itself. In a `--steam` gamescope it runs as Big Picture, in one window. The app
  therefore pins its own window (`GAMESCOPECTRL_BASELAYER_WINDOW`) whenever it should be in front, including while a
  game it wants in front has no window yet. When another client changes the focus list or the pin, the app writes its
  own back, at most ten times in 10 seconds. Its games come to the front as usual.
- Where Steam is installed, or a Steam folder was found, Home has a **Big Picture** tile that hands
  `steam://open/bigpicture` to Steam the way Play hands it a Steam game: to the Steam Flatpak or the host's `steam`,
  whichever has the library, or else whichever the desktop shows, so the tile is there before Steam's first start. In
  this session Big Picture then takes the app's place: the Steam client's newest window is pinned, a game Steam starts
  comes to the front, and the app leaves the controller to Steam while Steam's window or that game is in front,
  including after Steam hides its window for the game. Once Big Picture's last window has closed and no game Steam
  started is running, the app is back in front with the controller at once. A Steam window that opens in the next 10
  seconds, such as Big Picture's after an update window on a cold start, takes its place again. Until Steam's first
  window shows, the app keeps the controller and the tile says Opening…. Choosing the tile again gives up, and so does
  a minute with no window. On Steam's first start the [Setting Up Steam](#setting-up-steam) screen waits instead, with
  no time-out of its own, and keeps Steam's small update windows behind it: only Steam's web helper window, its
  sign-in, takes the app's place.
  a minute with no window, or 10 minutes on Steam's first start, which downloads the client's update first.
- Under gamescope Steam runs as its console interface: its menu has Switch to Desktop instead of Exit Big Picture, and
  its window closes only when Steam quits. Two ways lead back to the app while Steam keeps running, so a download
  started in Big Picture goes on and the tile shows Steam's window again at once:
  - **Guide + Y**: hold Guide and press the top face button (Y, Triangle on PlayStation, X on Nintendo), with the
    controller alone. The app reads it while Steam has the controller. Steam leaves this chord alone: a press of
    Guide opens Steam's menu, holding it shows Steam's list of chords, and Steam's chords take A, B, X, the shoulders,
    the triggers, the sticks and the D-pad's left, right and down. Steam still sees the Y. When Big Picture's window
    first shows, the app's overlay window draws the chord's glyphs and "Back to Pindu" over it for 8 seconds, leaving
    the input to Steam.
  - The application action **`leave-big-picture`**, with no parameter, on the session bus, for a distribution to put
    behind Steam's Switch to Desktop (`steamos-session-select`):

    ```sh
    gdbus call --session --timeout 5 \
      --dest io.github.tim_van_oudheusden.pindu-launcher \
      --object-path /io/github/tim_van_oudheusden/pindu_launcher \
      --method org.freedesktop.Application.ActivateAction leave-big-picture '[]' '{}'
    ```

    Outside a Big Picture session the call succeeds and changes nothing, so a script can call it whenever the app owns
    the name (check with `NameHasOwner` first: calling a name nobody owns starts a second app). A build with
    `-Dprofile=development` answers as `io.github.tim_van_oudheusden.pindu-launcher-devel` at
    `/io/github/tim_van_oudheusden/pindu_launcher_devel`.
  - A Steam game that Steam started and that still runs when you leave keeps running behind the app, as a game handed
    to its store does: it has a Playing Now card whose Return brings it back to the front and whose Stop closes it, and
    the app stays in front when it ends. A game Steam started that is no Steam game, such as a shortcut added to
    Steam, stays Steam's: open Big Picture again to return to it.
- While a Steam store launch waits for the game's window, the Steam client's windows are pinned in the app's place,
  newest first, so you can answer what Steam asks. Big Picture shows sign-in, install, launch option and cloud conflict
  prompts inside its window. The launch does not time out while one of these windows is open; once the last one
  closes, the app is back and waits another minute for the game. Guide over such a window brings the app back and
  stops waiting. Steam windows that open after the game has shown (such as a cloud sync when it ends) stay hidden, and
  a launch through another store never shows Steam.
- This was tested with gamescope 3.17.0 (`gamescope --backend headless --steam --xwayland-count 2`). gamescope's
  `--steam` protocol is undocumented and may change between releases.

#### A gamescope-session-plus session

On ChimeraOS, Bazzite and other distributions with
[gamescope-session-plus](https://github.com/ChimeraOS/gamescope-session), fullscreen mode can be a session of its own
at login, next to "Steam Big Picture". The native packages install it: pick **Pindu launcher** in the login screen's
session menu. A build from source installs it with `meson setup -Dgamescope-session=true _build`, which puts the client
file in `share/gamescope-session-plus/sessions.d/pindu` and the login entry in
`share/wayland-sessions/gamescope-session-pindu.desktop`. The entry only shows where `gamescope-session-plus` is
installed.

- The session runs `pindu-launcher --fullscreen --session`. `--session` tells the app that it is the session's client.
  The session ends when the app quits, so closing the app's window does nothing, and the power dock has no Exit Pindu
  Launcher. Switch to Desktop, Restart and Power Off leave the session.
- **Switch to Desktop** in the power dock runs `/usr/lib/os-session-select desktop`, the distribution's script for
  switching to the desktop session, and then quits. It asks first while a game Pindu started is running. Where the
  distribution has no `os-session-select`, the button is left out.
- The client file points `MANGOHUD_CONFIGFILE` at `$XDG_RUNTIME_DIR/pindu-launcher/mangohud.conf`, which holds
  `no_display`. It falls back to the desktop (`short_session_recover`) after five sessions in a row that each ended
  within a minute.

The Flatpak installs no session files. To use the Flatpak as the session's client, create
`~/.config/gamescope-session-plus/sessions.d/pindu` yourself:

```sh
CLIENTCMD="flatpak run --nosocket=wayland io.github.tim_van_oudheusden.pindu-launcher --fullscreen --session"
MANGOHUD_CONFIGFILE="$XDG_RUNTIME_DIR/app/io.github.tim_van_oudheusden.pindu-launcher/mangohud.conf"
mkdir -p "$XDG_RUNTIME_DIR/app/io.github.tim_van_oudheusden.pindu-launcher"
echo no_display >"$MANGOHUD_CONFIGFILE"
```

- `$XDG_RUNTIME_DIR/app/<app-id>/` is the only folder in the runtime directory that the sandbox shares with the host,
  so the app can reach the MangoApp settings there.
- The login entry is for the distribution to add, as a `/usr/share/wayland-sessions/gamescope-session-pindu.desktop`
  with `Exec=gamescope-session-plus pindu` and `DesktopNames=gamescope`. Without it, start the session with
  `gamescope-session-plus pindu`.
- The Flatpak sees the host's `os-session-select` at `/run/host/usr/lib/os-session-select`. Switch to Desktop runs it
  on the host, which needs the access described in [Starting games on the host](#starting-games-on-the-host). Without
  that access, the button is greyed out.

### Styling fullscreen mode

Three designs ship with the app. Lobby, the default, has labelled section tiles over the animated background, with a
preview of the focused section. Marquee opens Home on your recent games over the focused game's art, with the sections
at the end of the same row. Shelves puts every section on one screen, each as a row of its games.

Adwaita is the look with no design, and the one shown in high contrast. It follows GNOME Software's Explore page in
libadwaita's own colours: a header bar with the Home and Library tabs in the middle, a carousel of your recent games
with Play and Details on each page, a row of section tiles, then a row of covers for each section. Quick Access floats
as a rounded card of pill-shaped rows, like GNOME Shell's quick settings, and the menu drawer is a plain sidebar.

Ribbon and Panorama no longer ship. If you used either, fullscreen mode opens in Lobby.

Quick Access → Design switches designs. A design can come in variants, picked under the design. The same level sets
the blur and the dimming of Home's background (Off, Low or High for each), chooses the animated background for a
design that offers the choice (Lobby), and turns **My Stylesheet**, your own CSS, on and off.
[`docs/fullscreen-style.md`](docs/fullscreen-style.md) says where the files go and lists the `theme.json` fields and
the CSS names designs can rely on.

## Building from source

The build needs GTK 4.24, libadwaita 1.10, libmanette 0.2.10, libsoup 3, SQLite, fontconfig and libseccomp (the last
two for the glycin crate), blueprint-compiler, Meson, gettext, desktop-file-utils, AppStream (`appstreamcli`) and Rust
1.93 or newer. The `org.gnome.Sdk//51` runtime with the `rust-stable` extension provides all of them, and Fedora 45,
Debian testing and Ubuntu 26.10 ship them too. The package recipes name the exact packages: `BuildRequires` in
`build-aux/rpm/pindu-launcher.spec` for Fedora, and `Build-Depends` in `build-aux/deb/debian/control` for Debian and
Ubuntu.

To run, the app also needs glycin's image loaders and bubblewrap, which sandboxes them (`glycin-loaders` and
`bubblewrap` on Fedora, Debian and Ubuntu). The app decodes every image through them, so without them no cover art
shows.

It also needs GStreamer's good plug-ins (`gstreamer1-plugins-good` on Fedora,
`gstreamer1.0-plugins-good` on Debian and Ubuntu). Fullscreen mode's Home background is VP9 video in Matroska and the
navigation sounds are WAV, and GTK plays both through its GStreamer backend. Without the plug-ins the background stays
black and the sounds are silent. The Flatpak runtime and the native packages include them.

Home's background is VP9, which GStreamer decodes in hardware where it has a decoder for the GPU (its VA plug-in, in
the bad plug-ins, with a VA-API driver such as Mesa's) and on the CPU otherwise. While it plays, the app watches the
window's frame rate: when it stays well under what the video needs for a few seconds, the background holds its first
frame for the rest of the session, so an older machine stays responsive. It also pauses while a panel is open over
Home.

```sh
git clone https://github.com/Tim-van-Oudheusden/pindu-launcher.git
cd pindu-launcher
meson setup _build
meson compile -C _build
meson test -C _build
```

Each release also has `pindu-launcher-X.Y.Z.tar.xz`, made by `meson dist`. It holds the sources with every crate
vendored, so the same Meson commands build it without a network, as distribution package builds require.

| Command | What it does |
| --- | --- |
| `cargo fmt --all --check` | Formatting check |
| `cargo clippy --workspace --all-targets -- -D warnings` | Lints (the Rust for Linux set in `Cargo.toml`), with warnings as errors |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` | Rustdoc lints and documentation on every public item |
| `cargo test --workspace` | Unit tests; the core crate's tests need no display |
| `meson test -C _build` | Meson tests, including the translation file checks |
| `meson compile -C _build pindu-launcher-pot` | Refreshes the translation template |

### Development Flatpak

The development manifest builds the app with the `development` profile, which installs it as
`io.github.tim_van_oudheusden.pindu-launcher-devel` beside the stable app, with the nightly icon:

```sh
flatpak-builder --user --install --force-clean _flatpak \
  build-aux/flatpak/io.github.tim_van_oudheusden.pindu-launcher-devel.yml
flatpak run io.github.tim_van_oudheusden.pindu-launcher-devel
```

CI builds the same manifest, runs the tests in it (including a UI smoke test under xvfb), lints the manifest and the
build with `flatpak-builder-lint`, and uploads the bundle. Each lint exception in
`build-aux/flatpak/lint-exceptions.json` gives its reason.

The release manifest, `build-aux/flatpak/io.github.tim_van_oudheusden.pindu-launcher.yml`, builds the stable app that
GitHub releases ship. It has the same permissions and modules as the development manifest, which a Meson test checks,
and CI builds it on every pull request too. [`docs/releasing.md`](docs/releasing.md) explains how to cut a release.

## Translating

Translations are gettext `.po` files in `po/`, one for each language listed in `po/LINGUAS`, made from the template
`po/pindu-launcher.pot`. After changing translatable strings, refresh the template:

```sh
meson compile -C _build pindu-launcher-pot
```

Every file with translatable strings must be listed in `po/POTFILES.in`, which `meson test` checks. CI also runs
`po/check-pot.sh _build`, which fails when the template's strings differ from the code's, ignoring locations and dates.

Translations come in through [Weblate](https://hosted.weblate.org/projects/pindu-launcher/), which opens pull requests
and never pushes to `main`, so translate there. [`docs/translating.md`](docs/translating.md) has the Weblate component
settings (gettext PO, file mask `po/*.po`, template `po/pindu-launcher.pot`, the "Update LINGUAS file" and msgmerge
add-ons) and explains how to start a translation by hand.

## Tech stack

| Part | Built with |
| --- | --- |
| App | Rust (edition 2024), GTK 4.24 and libadwaita 1.10 through gtk4-rs, UI layout in Blueprint |
| Libraries | rusqlite for the library database, oo7 for the keyring, glycin for images, libsoup 3 for downloads, libmanette for controllers (through bindings in `crates/manette`) |
| Windows games | umu-launcher and Proton, with GameMode and MangoHud |
| Build and packaging | Meson driving cargo, Flatpak on `org.gnome.Platform//51` |
| CI | GitHub Actions. Every pull request runs rustfmt, clippy, the tests, the Flatpak build with a UI smoke test, and `flatpak-builder-lint`. After each merge and nightly, CI builds the release and aarch64 Flatpaks, the source tarball and the native packages, with their own smoke tests |

## Architecture

```mermaid
flowchart LR
  launchers["Steam, Heroic, Lutris,<br/>Bottles, Faugus, Legendary,<br/>itch, desktop entries, Flatpaks"]

  subgraph core["pindu-core: no GTK"]
    importers["Importers<br/>sources/"] --> store[("Library<br/>SQLite")]
    logic["Launch plans, playtime,<br/>Proton, art cache,<br/>themes, navigation"]
  end

  subgraph ui["pindu-ui: GTK shells"]
    services["Services<br/>import, artwork, launch,<br/>gamepad, search provider"] --> models["GObject list models"]
    models --> desktop["Desktop shell"]
    models --> fullscreen["Fullscreen shell"]
  end

  launchers -->|"read-only"| importers
  store --> services
  logic --> services
  services -->|"OpenURI portal,<br/>host spawn, umu"| games["Games"]
  services -.->|"only when asked"| online["SteamGridDB, Wikidata,<br/>Proton releases"]
```

Everything that can be decided without GTK lives in `crates/pindu-core` and is tested with plain `cargo test`. The
shells never read files or spawn processes. They observe the models and send the user's intents back to the services,
so fullscreen mode is a second presentation of the same library.

Bottles is read by `pindu-import-bottles`, the first importer that runs as a separate program over the
[external importer protocol](docs/external-importers.md). Every package installs it in
`<libexecdir>/pindu-launcher/importers/bottles/` with its `importer.json`, and in the Flatpak it runs in a sandbox of its
own with no network that sees only the Bottles folders.

## Documentation

| Document | Covers |
| --- | --- |
| [`docs/Adwaita Game Library — Main Spec.pdf`](docs/) | The product spec: scope, design and the issue plan, as exported; the spec amendments below win where they differ |
| [`docs/Research — *.pdf`](docs/) | Research behind the spec: Cartridges, Heroic, Faugus, OpenGamepadUI, the Xbox game library UI, Flatpak and Flathub, the GNOME platform |
| [`docs/Research — Custom CSS for fullscreen mode.md`](docs/Research%20%E2%80%94%20Custom%20CSS%20for%20fullscreen%20mode.md) | Research behind custom fullscreen CSS: Bazaar's curated CSS, GTK's CSS providers, keeping it to fullscreen mode, and the Flatpak sandbox |
| [`docs/Research — Fullscreen designs and quick access menu.md`](docs/Research%20%E2%80%94%20Fullscreen%20designs%20and%20quick%20access%20menu.md) | Research behind the fullscreen designs and Quick Access: the ps5-menu-es-de theme, a console dashboard and Steam's Quick Access Menu |
| [`docs/spec-amendments.md`](docs/spec-amendments.md) | What has changed since the spec PDF was exported: the revised non-goals, gamescope and handhelds, releases, and the spec's backlog mapped to issues |
| [`docs/product-analysis.md`](docs/product-analysis.md) | The product and feature analysis behind milestones M6 to M10: workstreams, milestones and the decisions taken |
| [`docs/game-identity.md`](docs/game-identity.md) | Game identity: grouping one game's copies across sources, with a preferred copy |
| [`docs/library-health.md`](docs/library-health.md) | Library Health: one report on sources, launching, artwork and library data, and the first-run summary |
| [`docs/diagnostics.md`](docs/diagnostics.md) | Diagnostics: the debugging report in About, the bug form and fullscreen mode |
| [`docs/controller-parity.md`](docs/controller-parity.md) | Controller parity: what a console needs that only the desktop window can do today |
| [`docs/shelves-and-metadata.md`](docs/shelves-and-metadata.md) | Shelves and metadata: saved filters, offline metadata, values with their origin, an online provider |
| [`docs/launch-outcomes.md`](docs/launch-outcomes.md) | Launch outcomes and safe start: how each launch ended, failed-launch help, Start Safely |
| [`docs/save-snapshots.md`](docs/save-snapshots.md) | Save snapshots of Windows games in managed prefixes and of save folders added by hand, and restoring them |
| [`docs/accessibility-polish.md`](docs/accessibility-polish.md) | Accessibility polish: text sizes, held buttons, high contrast, screen reader, navigation settings |
| [`docs/emulation.md`](docs/emulation.md) | Emulation: what a first version would be and cost, and a recommendation; the decision is the maintainer's |
| [`docs/get-games.md`](docs/get-games.md) | Get Games: the spec for a catalogue of Flathub's games inside the launcher, and its work packages (#884 to #889), which have shipped; the native build has it, the Flatpak build does not |
| [`docs/external-importers.md`](docs/external-importers.md) | External importers: a versioned JSON protocol for sources kept outside the core, adopted on 2026-11-23, and how a helper is installed from Preferences |
| [`docs/source-claims.md`](docs/source-claims.md) | What the README's Game sources section claims for each source, and the test or check that covers each claim |
| [`docs/fullscreen-style.md`](docs/fullscreen-style.md) | The fullscreen style contract: design folders, `theme.json`, CSS names |
| [`docs/fullscreen-menus.md`](docs/fullscreen-menus.md) | Fullscreen mode's menu drawer and Quick Access: how each is arranged and what it holds |
| [`docs/system-panel.md`](docs/system-panel.md) | The system panel: power, network, Bluetooth, audio output and OS updates from fullscreen mode, and the system service each uses |
| [`docs/apps.md`](docs/apps.md) | Apps: the list of installed applications, where it shows and what counts as an app |
| [`docs/releasing.md`](docs/releasing.md) | How to cut a release: versions, notes, the tag and the Release workflow |
| [`docs/support-policy.md`](docs/support-policy.md) | The support policy: which versions get fixes, how each install type updates, and until when |
| [`docs/hardware.md`](docs/hardware.md) | The hardware 1.0 is checked on, the flows checked on each, and the matrix of hardware reports |
| [`docs/ai-ops-runbook.md`](docs/ai-ops-runbook.md) | Watching, pausing and reverting agent work; CI and Release failures; the `main` ruleset |
| [`docs/translating.md`](docs/translating.md) | How translations are laid out, the Weblate settings, and translating without Weblate |
| [`docs/agent-tasks/README.md`](docs/agent-tasks/README.md) | How each change traces to its issue: branch, commit, pull request and merge |
| [`docs/risk-tiers.md`](docs/risk-tiers.md) | The risk tier each pull request gets from the paths it changes, what each tier needs before it merges, and how to change the rules |
| [`docs/multi-agent.md`](docs/multi-agent.md) | Who works on the repository, how work moves between agents, and how changes merge |
| [`data/screenshots/CREDITS.md`](data/screenshots/CREDITS.md) | Where the store screenshots' game art comes from, and its licences |
| [`docs/screenshots/CREDITS.md`](docs/screenshots/CREDITS.md) | Where the README screenshots' game art comes from, and its licences |
| [`docs/brand/README.md`](docs/brand/README.md) | The README banner and the social preview image, and how to render them |
| [`docs/metrics/README.md`](docs/metrics/README.md) | The gates every change passes, what each measures and how to run it |
| [`docs/reflections/README.md`](docs/reflections/README.md) | Lessons from past sessions and incidents, and how to write one |
| [`CONTRIBUTING.md`](CONTRIBUTING.md) | How to build, find work and get a change merged |
| [`SECURITY.md`](SECURITY.md) | How to report a vulnerability, privately |
| [`docs/security/SECURITY-AI.md`](docs/security/SECURITY-AI.md) | Trust boundaries and safety rules for AI agents |
| [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md) | How we treat each other, and how to report a problem |
| [`AGENTS.md`](AGENTS.md) | How AI agents work in this repository |
| [`AI_DISCLOSURE.md`](AI_DISCLOSURE.md) | Which parts of the project had AI assistance |

## Contributing

Work is tracked in [GitHub issues](https://github.com/Tim-van-Oudheusden/pindu-launcher/issues), grouped into
[milestones](https://github.com/Tim-van-Oudheusden/pindu-launcher/milestones). Bug reports are welcome; report security
problems privately, as [`SECURITY.md`](SECURITY.md) describes. Before writing code, read
[`CONTRIBUTING.md`](CONTRIBUTING.md), which covers building, picking an issue, working test-first and opening a pull
request that passes the quality gates. AI agents follow [`AGENTS.md`](AGENTS.md), and everyone follows the
[Code of Conduct](CODE_OF_CONDUCT.md).

### Reporting a bug

Open **About Pindu launcher** from the main menu, then **Troubleshooting → Debugging Information**, and copy or save the
report into the issue. The report names the version, how the app was installed, your distribution and session, each
source's state and game count, the sandbox permissions, the tools found, the library's schema version and the last
sync's problems. It holds no game titles and writes your home folder as `~`. Nothing is sent anywhere.

Fullscreen mode cannot copy text, so there you open Quick Access → System → **Diagnostics Report**. It shows the same
report in large text, one page at a time ("Page 1 of 3"), for a phone to photograph. LB and RB, or **Previous Page**
and **Next Page**, turn the pages, and Up and Down scroll a page that does not fit on the screen. Each time the report
opens, a copy is saved to `~/.local/share/pindu-launcher/reports/` (in the Flatpak,
`~/.var/app/io.github.tim_van_oudheusden.pindu-launcher/data/pindu-launcher/reports/`), named after the date and time.
The newest ten copies are kept, and the screen says where the copy went.

When a game misbehaves, add its newest log from **Play with Logs**. On the desktop, use **Debugging Information with
Log** in the game's **More Actions** menu; in fullscreen mode, use **Add a Game's Log** in the Diagnostics Report. The
report then includes that game's title, but still no other title and no home folder.

All other starts of a game Pindu runs itself keep a short log beside those: the last 64 KiB of the game's output, in
`~/.local/share/pindu-launcher/logs/<game>/` as `<date and time>.short.log`, with the newest five kept per game. Pindu
also records how each of a game's last five launches ended ([Launch outcomes](docs/launch-outcomes.md)). When the last
one failed, the game's page says why and lists the next steps that exist for the game: **How to Enable**, **How to
Install umu-launcher**, **Choose Another Proton Build**, **Start Safely** and **Open Log**, which opens that launch's
log. In fullscreen mode, the game's options list them.

### Reporting your hardware

Tried Pindu launcher on a handheld, a television PC or any other machine? File a
[Hardware report](https://github.com/Tim-van-Oudheusden/pindu-launcher/issues/new?template=hardware-report.yml) with
the machine, its GPU, the OS, the version and which checks passed. Each report becomes a row of the public matrix in
[`docs/hardware.md`](docs/hardware.md), which also lists the machines every release is checked on.

## Acknowledgments

- [Cartridges](https://codeberg.org/kramo/cartridges) by kramo, the GNOME game launcher that showed how a libadwaita
  game library can look. Pindu launcher uses its Lutris, Bottles and Legendary icons.
- [Heroic Games Launcher](https://github.com/Heroic-Games-Launcher/HeroicGamesLauncher),
  [Lutris](https://github.com/lutris/lutris), [Bottles](https://github.com/bottlesdevs/Bottles),
  [Faugus Launcher](https://github.com/Faugus/faugus-launcher), [Legendary](https://github.com/legendary-gl/legendary)
  and [itch](https://github.com/itchio/itch), whose libraries Pindu launcher reads.
- [OpenGamepadUI](https://github.com/ShadowBlip/OpenGamepadUI), for how a couch-first game library behaves.
- [umu-launcher](https://github.com/Open-Wine-Components/umu-launcher),
  [GE-Proton](https://github.com/GloriousEggroll/proton-ge-custom) and
  [Proton-CachyOS](https://github.com/CachyOS/proton-cachyos), which run the Windows games.
- [SteamGridDB](https://www.steamgriddb.com), for community artwork.
- [Wikidata](https://www.wikidata.org), for game metadata (CC0).

## Disclaimer

Pindu launcher is not affiliated with Valve, Epic Games, GOG, Amazon or any launcher it imports from. Product names and
trademarks belong to their owners. Steam and the Steam logo are trademarks and/or registered trademarks of Valve
Corporation in the U.S. and/or other countries.

## Contact

- [GitHub](https://github.com/Tim-van-Oudheusden)
- [LinkedIn](https://www.linkedin.com/in/tim-van-oudheusden)
- [buildwithtim.dev](https://buildwithtim.dev)
- Other projects: [Dailies](https://github.com/Tim-van-Oudheusden/Dailies), daily guessing games in one GNOME app, and
  [MinimalUI](https://github.com/Tim-van-Oudheusden/MinimalUI), a minimal Android launcher for keyboard-centric phones

## Licence

| Path | Licence |
| --- | --- |
| Code and everything not listed below | [GNU General Public License v3.0 or later](LICENSE) |
| `data/io.github.tim_van_oudheusden.pindu-launcher.metainfo.xml.in` | [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) |
| `data/home/` (fullscreen Home's art) | [GPL-3.0-or-later](data/home/LICENSE) |
| `data/icons/sources/` (launcher icons) | Each icon's own terms, listed in [`LICENSE`](data/icons/sources/LICENSE): the Steam logo (Simple Icons, CC0 1.0, used under Valve's branding guidelines), Cartridges' Lutris, Bottles and Legendary icons (GPL-3.0-or-later), Faugus Launcher's logo (MIT) and the itch.io logo (itch.io press kit) |
| `docs/brand/` | [GPL-3.0-or-later](LICENSE); the text in the images is set in [Inter](https://github.com/rsms/inter), SIL Open Font License 1.1, and the game art in the screenshots they show keeps each game's own licence ([`CREDITS.md`](docs/screenshots/CREDITS.md)) |
| Game art in `data/screenshots/` | Each game's own licence, listed in [`CREDITS.md`](data/screenshots/CREDITS.md) |
| Game art in `docs/screenshots/` | Each game's own licence, listed in [`CREDITS.md`](docs/screenshots/CREDITS.md) |
