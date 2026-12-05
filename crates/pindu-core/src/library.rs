//! The library as the shells see it: games with their art, and their ordering and
//! matching, shared by both shells' list models.

use std::cmp::{Ordering, Reverse};
use std::collections::HashMap;
use std::path::PathBuf;

use crate::art;
use crate::game_groups::{self, CopyPlaytime};
use crate::model::{
    ArtLayout, Artwork, Game, GameGroup, GameId, Platform, Source, SourceDetails, Timestamp,
};
use crate::saved_filters;
use crate::search::{self, Query};
use crate::store::{self, Store};

/// The image chosen for each layout of a game.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ArtSet {
    /// The portrait cover.
    pub cover: Option<PathBuf>,
    /// The wide hero banner.
    pub hero: Option<PathBuf>,
    /// The logo.
    pub logo: Option<PathBuf>,
    /// The icon.
    pub icon: Option<PathBuf>,
    /// The square grid.
    pub square: Option<PathBuf>,
}

impl ArtSet {
    fn from(artwork: &[Artwork], prefer_steamgriddb: bool) -> Self {
        let path =
            |layout| art::best(artwork, layout, prefer_steamgriddb).map(|art| art.path.clone());
        Self {
            cover: path(ArtLayout::Cover),
            hero: path(ArtLayout::Hero),
            logo: path(ArtLayout::Logo),
            icon: path(ArtLayout::Icon),
            square: path(ArtLayout::Square),
        }
    }
}

/// A game with its art and total playtime, as the library views show it. A group of
/// copies shows as one entry: the copy Play starts, under its preferred copy's title and
/// art (see [`load`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibraryEntry {
    /// The game; for a group, the copy Play starts, as the group shows it.
    pub game: Game,
    /// The image chosen for each layout.
    pub art: ArtSet,
    /// Total playtime in seconds; 0 when never played.
    pub playtime_secs: i64,
    /// Where the playtime comes from; `None` when the game was never played.
    pub playtime_origin: Option<PlaytimeOrigin>,
    /// IDs of the collections holding the game, ascending.
    pub collections: Vec<i64>,
    /// A group's copies, the preferred one first, then in the default copy order
    /// ([`game_groups::copy_order`]); empty for a game in no group.
    pub copies: Vec<GameCopy>,
}

/// One copy of a grouped game, as the game page lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameCopy {
    /// The copy's own record.
    pub game: Game,
    /// The copy's own playtime in seconds; 0 when never played.
    pub playtime_secs: i64,
    /// Where the copy's playtime comes from; `None` when it was never played.
    pub playtime_origin: Option<PlaytimeOrigin>,
}

/// Whose playtime a game shows: its source's own total, our sessions, or a group's copies
/// played apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaytimeOrigin {
    /// The total the source tracks itself.
    Source(Source),
    /// The sum of our own play sessions.
    Sessions,
    /// The sum across this many copies of a group, each played apart.
    Copies(usize),
}

/// Every stored game with its best art per layout (see [`art::best`]) and its playtime:
/// the source's own total when it tracks one, else the sum of our sessions.
///
/// A group of copies ([`Store::game_groups`]) is one entry, after the games in no group:
/// the copy Play starts ([`game_groups::copy_to_play`], with `source_order`, the user's
/// [`game_groups::source_order`]) under its preferred copy's title, with every copy in
/// [`LibraryEntry::copies`]. Its collections include the saved filters holding it
/// ([`saved_filters`]), matched on the entry as shown.
pub fn load(
    store: &Store,
    prefer_steamgriddb: bool,
    source_order: &[Source],
) -> store::Result<Vec<LibraryEntry>> {
    let mut artwork: HashMap<GameId, Vec<Artwork>> = HashMap::new();
    for art in store.all_artwork()? {
        artwork.entry(art.game_id.clone()).or_default().push(art);
    }
    let session_totals = store.session_totals()?;
    let imported_totals = store.imported_totals()?;
    let saved = store.saved_filters()?;
    let mut memberships = store.collection_memberships()?;
    let entries = store.games()?.into_iter().map(|mut game| {
        if let Some(title) = game.custom_title.take() {
            game.sort_title.clone_from(&title);
            game.title = title;
        }
        let art = artwork
            .get(&game.id)
            .map_or_else(ArtSet::default, |art| ArtSet::from(art, prefer_steamgriddb));
        let (playtime_secs, playtime_origin) =
            match (imported_totals.get(&game.id), session_totals.get(&game.id)) {
                (Some(&total), _) => (total, Some(PlaytimeOrigin::Source(game.source()))),
                (None, Some(&total)) => (total, Some(PlaytimeOrigin::Sessions)),
                (None, None) => (0, None),
            };
        LibraryEntry {
            collections: memberships.remove(&game.id).unwrap_or_default(),
            game,
            art,
            playtime_secs,
            playtime_origin,
            copies: Vec::new(),
        }
    });
    let groups = store.game_groups()?;
    let mut entries = if groups.is_empty() {
        entries.collect()
    } else {
        let details = store.all_source_details()?;
        collapse_groups(entries, &groups, &details, source_order)
    };
    saved_filters::add_members(&mut entries, &saved);
    Ok(entries)
}

/// Replaces the copies of each group with one entry, after the games in no group.
fn collapse_groups(
    entries: impl Iterator<Item = LibraryEntry>,
    groups: &[GameGroup],
    details: &HashMap<GameId, SourceDetails>,
    source_order: &[Source],
) -> Vec<LibraryEntry> {
    let group_of: HashMap<&GameId, usize> = groups
        .iter()
        .enumerate()
        .flat_map(|(index, group)| group.members.iter().map(move |id| (id, index)))
        .collect();
    let mut copies: Vec<Vec<LibraryEntry>> = vec![Vec::new(); groups.len()];
    let mut collapsed = Vec::new();
    for entry in entries {
        match group_of.get(&entry.game.id) {
            Some(&index) => copies[index].push(entry),
            None => collapsed.push(entry),
        }
    }
    collapsed.extend(
        groups
            .iter()
            .zip(copies)
            .filter_map(|(group, copies)| group_entry(group, copies, details, source_order)),
    );
    collapsed
}

/// One group as one entry; `None` when none of its copies is stored.
fn group_entry(
    group: &GameGroup,
    mut copies: Vec<LibraryEntry>,
    details: &HashMap<GameId, SourceDetails>,
    order: &[Source],
) -> Option<LibraryEntry> {
    if copies.len() < 2 {
        return copies.pop();
    }
    let games = || copies.iter().map(|copy| &copy.game);
    let preferred = game_groups::preferred_copy(group, games(), order)?
        .id
        .clone();
    let play = game_groups::copy_to_play(group, games(), order)?.id.clone();
    copies.sort_by(|a, b| {
        (a.game.id != preferred)
            .cmp(&(b.game.id != preferred))
            .then_with(|| game_groups::copy_order(&a.game, &b.game, order))
    });
    let games = || copies.iter().map(|copy| &copy.game);
    let shown = &copies[0];
    let started = copies.iter().find(|copy| copy.game.id == play)?;
    let mut game = started.game.clone();
    game.title.clone_from(&shown.game.title);
    game.sort_title.clone_from(&shown.game.sort_title);
    // A change on the group's tile is written to every copy, so they agree; until then,
    // the group is a favourite or pinned when any copy is, and hidden or out of the
    // library only when every copy is.
    game.favourite = games().any(|copy| copy.favourite);
    game.pin_order = games().filter_map(|copy| copy.pin_order).min();
    game.hidden = games().all(|copy| copy.hidden);
    game.user_removed = games().all(|copy| copy.user_removed);
    if games().any(|copy| copy.missing_since.is_none()) {
        game.missing_since = None;
    }
    game.last_played_at = game_groups::group_last_played(games());
    game.added_at = games().map(|copy| copy.added_at).min()?;
    let mut collections: Vec<i64> = copies
        .iter()
        .flat_map(|copy| copy.collections.iter().copied())
        .collect();
    collections.sort_unstable();
    collections.dedup();
    let playtime = game_groups::group_playtime(
        &copies
            .iter()
            .map(|copy| CopyPlaytime {
                game: &copy.game,
                secs: copy.playtime_secs,
                runner: details
                    .get(&copy.game.id)
                    .and_then(|details| details.runner.as_deref()),
            })
            .collect::<Vec<_>>(),
    );
    let playtime_origin = match (playtime.played_copies, &playtime.from) {
        (0, _) => None,
        (1, Some(from)) => copies
            .iter()
            .find(|copy| copy.game.id == *from)
            .and_then(|copy| copy.playtime_origin),
        (played, _) => Some(PlaytimeOrigin::Copies(played)),
    };
    // The preferred copy's art; a layout it lacks comes from the next copy that has it.
    let art = |layout: fn(&ArtSet) -> &Option<PathBuf>| {
        copies.iter().find_map(|copy| layout(&copy.art).clone())
    };
    let art = ArtSet {
        cover: art(|set| &set.cover),
        hero: art(|set| &set.hero),
        logo: art(|set| &set.logo),
        icon: art(|set| &set.icon),
        square: art(|set| &set.square),
    };
    Some(LibraryEntry {
        game,
        art,
        playtime_secs: playtime.secs,
        playtime_origin,
        collections,
        copies: copies
            .into_iter()
            .map(|copy| GameCopy {
                game: copy.game,
                playtime_secs: copy.playtime_secs,
                playtime_origin: copy.playtime_origin,
            })
            .collect(),
    })
}

/// The groups of the Play history page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum HistoryGroup {
    /// Played today.
    Today,
    /// Played in the six days before today.
    ThisWeek,
    /// Played before that.
    Earlier,
}

/// The Play history group of a game last played at `last_played`: by local calendar
/// day, with `utc_offset` seconds east of UTC. This week is the six days before today.
pub fn history_group(last_played: Timestamp, now: Timestamp, utc_offset: i64) -> HistoryGroup {
    let day = |time: Timestamp| (time + utc_offset).div_euclid(86_400);
    match day(now) - day(last_played) {
        ..=0 => HistoryGroup::Today,
        1..=6 => HistoryGroup::ThisWeek,
        _ => HistoryGroup::Earlier,
    }
}

/// How many games the "Jump back in" row shows.
pub const JUMP_BACK_IN_SIZE: usize = 6;
/// How many games of the "Jump back in" row can be pinned.
pub const MAX_PINS: u8 = 3;

/// The "Jump back in" row: pinned games in their pin order, then the most recently
/// played, up to [`JUMP_BACK_IN_SIZE`]. Hidden and missing games never show.
pub fn jump_back_in<'a>(games: impl IntoIterator<Item = &'a Game>) -> Vec<&'a Game> {
    let shown: Vec<&Game> = games
        .into_iter()
        .filter(|game| game.in_library() && !game.hidden)
        .collect();
    let mut pinned: Vec<&Game> = shown
        .iter()
        .copied()
        .filter(|game| game.pin_order.is_some())
        .collect();
    pinned.sort_by_key(|game| game.pin_order);
    let mut recent: Vec<&Game> = shown
        .into_iter()
        .filter(|game| game.pin_order.is_none() && game.last_played_at.is_some())
        .collect();
    recent.sort_by_key(|game| Reverse(game.last_played_at));
    pinned
        .into_iter()
        .chain(recent)
        .take(JUMP_BACK_IN_SIZE)
        .collect()
}

/// The first free pin place, or `None` when [`MAX_PINS`] games are pinned already.
pub fn next_pin<'a>(games: impl IntoIterator<Item = &'a Game>) -> Option<u8> {
    let taken: Vec<u8> = games
        .into_iter()
        .filter(|game| game.in_library())
        .filter_map(|game| game.pin_order)
        .collect();
    (1..=MAX_PINS).find(|place| !taken.contains(place))
}

/// Surprise Me's pick: a game in the library that is installed and not hidden, the one at
/// `random` (any number; the caller's random source) among them, never `previous` while
/// there is another to pick. `None` when no game is installed.
pub fn surprise_me<'a>(
    games: impl IntoIterator<Item = &'a Game>,
    previous: Option<&GameId>,
    random: u64,
) -> Option<&'a Game> {
    // The games the Installed view shows: in the library, installed and not hidden.
    let mut candidates: Vec<&Game> = games
        .into_iter()
        .filter(|game| View::Installed.shows(game, &[]))
        .collect();
    if candidates.len() > 1 {
        candidates.retain(|game| Some(&game.id) != previous);
    }
    // No index at all when nothing is installed.
    let index = random.checked_rem(u64::try_from(candidates.len()).ok()?)?;
    candidates.get(usize::try_from(index).ok()?).copied()
}

/// The library sort orders, as offered in the sort menu.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SortMode {
    /// Most recently played first; games never played follow by name.
    #[default]
    LastPlayed,
    /// By name, A to Z.
    NameAscending,
    /// By name, Z to A.
    NameDescending,
    /// Newest first.
    RecentlyAdded,
    /// Most played first.
    Playtime,
}

impl SortMode {
    /// Every order, as the sort menu lists them.
    pub const ALL: [Self; 5] = [
        Self::LastPlayed,
        Self::NameAscending,
        Self::NameDescending,
        Self::RecentlyAdded,
        Self::Playtime,
    ];

    /// The order after this one in the sort menu, or before it, going round: what the
    /// triggers step to in fullscreen mode.
    pub fn cycled(self, forward: bool) -> Self {
        let count = Self::ALL.len();
        let index = Self::ALL.iter().position(|&mode| mode == self).unwrap_or(0);
        let step = if forward { 1 } else { count - 1 };
        Self::ALL[(index + step) % count]
    }
}

/// What sorting needs from a game, computed once so comparisons stay cheap in big
/// libraries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SortKey {
    name: String,
    last_played_at: Option<Timestamp>,
    added_at: Timestamp,
    playtime_secs: i64,
    id: String,
}

impl SortKey {
    /// The sort key of `game`, with its total playtime in seconds.
    pub fn new(game: &Game, playtime_secs: i64) -> Self {
        Self {
            name: search::sort_name(&game.sort_title),
            last_played_at: game.last_played_at,
            added_at: game.added_at,
            playtime_secs,
            id: game.id.as_str().to_owned(),
        }
    }
}

/// Compares two games for `mode`; ties fall back to the name, then the ID, so the order is
/// total and stable.
pub fn compare(mode: SortMode, a: &SortKey, b: &SortKey) -> Ordering {
    let by_name = || a.name.cmp(&b.name).then_with(|| a.id.cmp(&b.id));
    match mode {
        SortMode::LastPlayed => Reverse(a.last_played_at)
            .cmp(&Reverse(b.last_played_at))
            .then_with(by_name),
        SortMode::NameAscending => by_name(),
        SortMode::NameDescending => b.name.cmp(&a.name).then_with(|| a.id.cmp(&b.id)),
        SortMode::RecentlyAdded => b.added_at.cmp(&a.added_at).then_with(by_name),
        SortMode::Playtime => b.playtime_secs.cmp(&a.playtime_secs).then_with(by_name),
    }
}

/// A game title prepared for searching, computed once per title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchKey(String);

impl SearchKey {
    /// The search key of `title`.
    pub fn new(title: &str) -> Self {
        Self(search::normalize(title))
    }
}

/// How a filter changed, so list models can re-check only the games that can change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterChange {
    /// The same games show as before.
    Unchanged,
    /// Only games shown before can be dropped.
    MoreStrict,
    /// Only games hidden before can appear.
    LessStrict,
    /// Any game can appear or be dropped.
    Different,
}

/// The library views of the sidebar.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum View {
    /// Every game in the library but the hidden ones.
    #[default]
    All,
    /// Installed games.
    Installed,
    /// The user's favourites.
    Favourites,
    /// Games that have been played.
    PlayHistory,
    /// Games from one source.
    Source(Source),
    /// A user collection, by ID.
    Collection(i64),
    /// Games the user hid (Ctrl+H); the only view that shows them.
    Hidden,
}

impl View {
    fn includes(self, game: &Game, collections: &[i64]) -> bool {
        match self {
            Self::All => true,
            Self::Installed => game.installed,
            Self::Favourites => game.favourite,
            Self::PlayHistory => game.last_played_at.is_some(),
            Self::Source(source) => game.source() == source,
            Self::Collection(id) => collections.contains(&id),
            Self::Hidden => game.hidden,
        }
    }

    /// Whether the view shows `game`, held by the collections `collections`, before any
    /// toggles or search: in the library, hidden only in the Hidden view, and in the view.
    pub fn shows(self, game: &Game, collections: &[i64]) -> bool {
        self.shows_hidden(game, collections, false)
    }

    /// [`Self::shows`], with hidden games in every view too when `hidden` (fullscreen
    /// mode's Show hidden games).
    fn shows_hidden(self, game: &Game, collections: &[i64], hidden: bool) -> bool {
        game.in_library()
            && (game.hidden == (self == Self::Hidden) || hidden && game.hidden)
            && self.includes(game, collections)
    }
}

/// Fullscreen mode's library tabs: All, Installed, Favourites, then each collection in
/// the user's order.
pub fn fullscreen_tabs(collections: impl IntoIterator<Item = i64>) -> Vec<View> {
    [View::All, View::Installed, View::Favourites]
        .into_iter()
        .chain(collections.into_iter().map(View::Collection))
        .collect()
}

/// Whether a library tile shows its title under the cover: as the `show-titles` setting
/// asks on the desktop, and never in fullscreen mode, where the cover alone fills the tile.
pub fn tile_shows_title(show_titles: bool, fullscreen: bool) -> bool {
    show_titles && !fullscreen
}

/// How the desktop library lays out its games: covers in a grid, or rows in a list.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LibraryLayout {
    /// Cover tiles in a grid.
    #[default]
    Grid,
    /// One row per game, with its source, install state, last played and playtime.
    List,
}

impl LibraryLayout {
    /// From the `library-layout` setting; anything unknown is the grid.
    pub fn from_setting(value: &str) -> Self {
        match value {
            "list" => Self::List,
            _ => Self::Grid,
        }
    }

    /// The layout the library shows: this one on the desktop, and always the grid in
    /// fullscreen mode, which the controller moves through cover by cover.
    pub fn shown(self, fullscreen: bool) -> Self {
        if fullscreen { Self::Grid } else { self }
    }
}

/// What a library tile's state badge and a list row's State column show about a game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameState {
    /// A game the launcher started is running.
    Playing,
    /// The sandbox cannot reach the game's files yet.
    NeedsPermission,
    /// The game is not installed.
    NotInstalled,
    /// The game is installed and ready to play.
    Installed,
}

impl GameState {
    /// The state that matters most: playing first, then needing permission, then whether
    /// the game is installed.
    pub fn of(playing: bool, needs_permission: bool, installed: bool) -> Self {
        if playing {
            Self::Playing
        } else if needs_permission {
            Self::NeedsPermission
        } else if installed {
            Self::Installed
        } else {
            Self::NotInstalled
        }
    }
}

/// The tab after `current`, or before it, which the shoulder buttons switch to: none past
/// either end, and the first tab from a view without one.
pub fn step_tab(tabs: &[View], current: View, forward: bool) -> Option<View> {
    let Some(index) = tabs.iter().position(|&tab| tab == current) else {
        return tabs.first().copied();
    };
    let next = if forward {
        index + 1
    } else {
        index.checked_sub(1)?
    };
    tabs.get(next).copied()
}

/// The stacking filters of the library page, and of fullscreen mode's Quick Access.
/// Toggles of one kind widen each other (Installed and Not installed together show both);
/// kinds narrow each other, and so does the genre.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Filters {
    /// Installed games.
    pub installed: bool,
    /// Games that are not installed.
    pub not_installed: bool,
    /// Only the user's favourites.
    pub favourites: bool,
    /// Windows games, run through Proton.
    pub windows: bool,
    /// Native Linux games.
    pub native: bool,
    /// Games never played: no last played time.
    pub never_played: bool,
    /// Only games of this genre, matched ignoring case; `None` for any genre.
    pub genre: Option<String>,
    /// Hidden games too, in whichever view (fullscreen mode's Show hidden games); the
    /// desktop window shows them in their own view instead.
    pub hidden: bool,
}

/// A filter that is on, as fullscreen mode's Filters level names it; the shell turns each
/// into its translated label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FilterName {
    /// Installed.
    Installed,
    /// Not Installed.
    NotInstalled,
    /// Windows.
    Windows,
    /// Native.
    Native,
    /// Never Played.
    NeverPlayed,
    /// Show Hidden Games.
    HiddenGames,
    /// The genre chosen, as the library spells it.
    Genre(String),
}

impl Filters {
    /// Whether any filter is on.
    pub fn any(&self) -> bool {
        *self != Self::default()
    }

    /// The filters that are on, in the order fullscreen mode's Filters level lists them:
    /// its switches, then the genre. That level has no Favourites (fullscreen mode has a
    /// Favourites tab instead), so Favourites is not named.
    pub fn names_on(&self) -> Vec<FilterName> {
        [
            (self.installed, FilterName::Installed),
            (self.not_installed, FilterName::NotInstalled),
            (self.windows, FilterName::Windows),
            (self.native, FilterName::Native),
            (self.never_played, FilterName::NeverPlayed),
            (self.hidden, FilterName::HiddenGames),
        ]
        .into_iter()
        .filter_map(|(on, name)| on.then_some(name))
        .chain(self.genre.clone().map(FilterName::Genre))
        .collect()
    }

    fn includes(&self, game: &Game) -> bool {
        let install_state = (!self.installed && !self.not_installed)
            || (self.installed && game.installed)
            || (self.not_installed && !game.installed);
        let platform = (!self.windows && !self.native)
            || (self.windows && game.platform == Some(Platform::Windows))
            || (self.native && game.platform == Some(Platform::Linux));
        install_state
            && platform
            && (!self.favourites || game.favourite)
            && (!self.never_played || game.last_played_at.is_none())
            && self
                .genre
                .as_deref()
                .is_none_or(|genre| game.genres.iter().any(|own| same_genre(own, genre)))
    }
}

/// Whether two genre names are the same, ignoring case: sources spell them differently.
pub(crate) fn same_genre(a: &str, b: &str) -> bool {
    fold_genre(a).eq(fold_genre(b))
}

/// The key two genre names share exactly when [`same_genre`] says they are the same. Fold
/// genres with this wherever they are grouped or looked up, so every site agrees with the
/// genre filter.
pub(crate) fn genre_key(genre: &str) -> String {
    fold_genre(genre).collect()
}

/// A genre name's characters as genres are compared: lowercased one by one, with the
/// word-final sigma `ς` as `σ`, since a capital `Σ` lowercases to `σ` wherever it stands.
fn fold_genre(genre: &str) -> impl Iterator<Item = char> {
    genre
        .chars()
        .flat_map(char::to_lowercase)
        .map(|c| if c == 'ς' { 'σ' } else { c })
}

/// The genres to filter the library by: each genre of a game in the library once, hidden
/// games' too, in alphabetical order ignoring case. Spellings that differ only in case are
/// one genre, named as first seen.
pub fn genres<'a>(games: impl IntoIterator<Item = &'a Game>) -> Vec<String> {
    let mut genres: Vec<(String, &str)> = Vec::new();
    for game in games.into_iter().filter(|game| game.in_library()) {
        for genre in &game.genres {
            let key = genre_key(genre);
            if let Err(index) = genres.binary_search_by(|(other, _)| other.cmp(&key)) {
                genres.insert(index, (key, genre));
            }
        }
    }
    genres
        .into_iter()
        .map(|(_, genre)| genre.to_owned())
        .collect()
}

/// Which games the library views show.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LibraryFilter {
    view: View,
    filters: Filters,
    search: Query,
}

impl LibraryFilter {
    /// The sidebar view shown.
    pub fn view(&self) -> View {
        self.view
    }

    /// The filters on.
    pub fn filters(&self) -> &Filters {
        &self.filters
    }

    /// The search, normalised; empty for none.
    pub fn search(&self) -> &str {
        self.search.as_str()
    }

    /// Shows only the games of `view`.
    pub fn set_view(&mut self, view: View) -> FilterChange {
        let change = match (self.view, view) {
            (old, new) if old == new => FilterChange::Unchanged,
            // Hidden games are in no other view, so this view is not a subset of All.
            (View::Hidden, _) | (_, View::Hidden) => FilterChange::Different,
            (View::All, _) => FilterChange::MoreStrict,
            (_, View::All) => FilterChange::LessStrict,
            _ => FilterChange::Different,
        };
        self.view = view;
        change
    }

    /// Shows only the games the toggles allow.
    pub fn set_filters(&mut self, filters: Filters) -> FilterChange {
        let change = if filters == self.filters {
            FilterChange::Unchanged
        } else {
            FilterChange::Different
        };
        self.filters = filters;
        change
    }

    /// Shows only games matching `text` (see [`search`]); empty shows all.
    pub fn set_search(&mut self, text: &str) -> FilterChange {
        let query = Query::new(text);
        let (old, new) = (self.search.as_str(), query.as_str());
        let change = if new == old {
            FilterChange::Unchanged
        } else if new.contains(old) {
            FilterChange::MoreStrict
        } else if old.contains(new) {
            FilterChange::LessStrict
        } else {
            FilterChange::Different
        };
        self.search = query;
        change
    }

    /// Whether a game shows: in the library, hidden only in the Hidden view unless the
    /// toggles show hidden games, in the view, allowed by the toggles and matching the
    /// search. `collections` are the IDs of the collections holding the game.
    pub fn matches(&self, game: &Game, collections: &[i64], key: &SearchKey) -> bool {
        self.view
            .shows_hidden(game, collections, self.filters.hidden)
            && self.filters.includes(game)
            && self.search.matches(&key.0)
    }
}

/// How many games each view shows, before any search.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Counts(HashMap<View, u32>);

impl Counts {
    /// Counts games, each with the IDs of the collections holding it.
    pub fn of<'a>(games: impl IntoIterator<Item = (&'a Game, &'a [i64])>) -> Self {
        let mut counts = HashMap::new();
        for (game, collections) in games.into_iter().filter(|(game, _)| game.in_library()) {
            if game.hidden {
                *counts.entry(View::Hidden).or_default() += 1;
                continue;
            }
            let views = [
                View::All,
                View::Installed,
                View::Favourites,
                View::PlayHistory,
                View::Source(game.source()),
            ]
            .into_iter()
            .chain(collections.iter().map(|&id| View::Collection(id)));
            for view in views.filter(|view| view.includes(game, collections)) {
                *counts.entry(view).or_default() += 1;
            }
        }
        Self(counts)
    }

    /// How many games `view` shows.
    pub fn get(&self, view: View) -> u32 {
        self.0.get(&view).copied().unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use std::cmp::Ordering;

    use super::*;
    use crate::model::{Game, GameId, LaunchKind, Source};

    #[test]
    fn fullscreen_tabs_are_all_installed_favourites_then_each_collection_in_order() {
        assert_eq!(
            fullscreen_tabs([3, 1]),
            [
                View::All,
                View::Installed,
                View::Favourites,
                View::Collection(3),
                View::Collection(1)
            ]
        );
    }

    #[test]
    fn a_games_state_is_playing_first_then_needing_permission_then_whether_it_is_installed() {
        assert_eq!(GameState::of(true, true, false), GameState::Playing);
        assert_eq!(
            GameState::of(false, true, false),
            GameState::NeedsPermission
        );
        assert_eq!(GameState::of(false, false, false), GameState::NotInstalled);
        assert_eq!(GameState::of(false, false, true), GameState::Installed);
    }

    #[test]
    fn the_library_layout_follows_the_setting_on_the_desktop_and_is_a_grid_in_fullscreen_mode() {
        assert_eq!(LibraryLayout::from_setting("list"), LibraryLayout::List);
        assert_eq!(LibraryLayout::from_setting("grid"), LibraryLayout::Grid);
        assert_eq!(LibraryLayout::from_setting("unknown"), LibraryLayout::Grid);

        assert_eq!(LibraryLayout::List.shown(false), LibraryLayout::List);
        assert_eq!(LibraryLayout::List.shown(true), LibraryLayout::Grid);
        assert_eq!(LibraryLayout::Grid.shown(false), LibraryLayout::Grid);
    }

    #[test]
    fn tiles_show_titles_as_the_setting_asks_but_never_in_fullscreen_mode() {
        assert!(tile_shows_title(true, false));
        assert!(!tile_shows_title(false, false));
        assert!(!tile_shows_title(true, true));
        assert!(!tile_shows_title(false, true));
    }

    #[test]
    fn the_shoulders_step_to_the_next_tab_and_stop_at_either_end() {
        let tabs = fullscreen_tabs([7]);

        assert_eq!(step_tab(&tabs, View::All, true), Some(View::Installed));
        assert_eq!(
            step_tab(&tabs, View::Favourites, true),
            Some(View::Collection(7))
        );
        assert_eq!(step_tab(&tabs, View::Collection(7), true), None);
        assert_eq!(step_tab(&tabs, View::Installed, false), Some(View::All));
        assert_eq!(step_tab(&tabs, View::All, false), None);
        // A view without a tab (a source, play history) steps onto the first tab.
        assert_eq!(
            step_tab(&tabs, View::Source(Source::Steam), true),
            Some(View::All)
        );
        assert_eq!(step_tab(&tabs, View::Hidden, false), Some(View::All));
    }

    #[test]
    fn the_triggers_cycle_the_sort_orders_of_the_sort_menu_round() {
        assert_eq!(SortMode::LastPlayed.cycled(true), SortMode::NameAscending);
        assert_eq!(SortMode::RecentlyAdded.cycled(true), SortMode::Playtime);
        assert_eq!(SortMode::Playtime.cycled(true), SortMode::LastPlayed);
        assert_eq!(SortMode::LastPlayed.cycled(false), SortMode::Playtime);
        assert_eq!(
            SortMode::NameDescending.cycled(false),
            SortMode::NameAscending
        );
    }

    fn game(id: &str, title: &str, last_played_at: Option<i64>, added_at: i64) -> Game {
        let mut game = Game::new(
            GameId::new(Source::Steam, id),
            title,
            LaunchKind::StoreUri,
            added_at,
        );
        game.last_played_at = last_played_at;
        game
    }

    fn sorted(mode: SortMode, games: Vec<Game>) -> Vec<String> {
        let mut keyed: Vec<_> = games
            .into_iter()
            .map(|game| (SortKey::new(&game, 0), game.title))
            .collect();
        keyed.sort_by(|(a, _), (b, _)| compare(mode, a, b));
        keyed.into_iter().map(|(_, title)| title).collect()
    }

    #[test]
    fn last_played_puts_recent_games_first_and_unplayed_ones_last_by_name() {
        let games = vec![
            game("1", "Beta", None, 0),
            game("2", "Old", Some(100), 0),
            game("3", "Alpha", None, 0),
            game("4", "Recent", Some(500), 0),
        ];

        assert_eq!(
            sorted(SortMode::LastPlayed, games),
            ["Recent", "Old", "Alpha", "Beta"]
        );
    }

    #[test]
    fn name_sorts_ignore_case_and_go_both_ways() {
        let games = || {
            vec![
                game("1", "beta", None, 0),
                game("2", "Alpha", None, 0),
                game("3", "Gamma", None, 0),
            ]
        };

        assert_eq!(
            sorted(SortMode::NameAscending, games()),
            ["Alpha", "beta", "Gamma"]
        );
        assert_eq!(
            sorted(SortMode::NameDescending, games()),
            ["Gamma", "beta", "Alpha"]
        );
    }

    #[test]
    fn recently_added_puts_the_newest_first() {
        let games = vec![game("1", "First", None, 10), game("2", "Second", None, 20)];

        assert_eq!(sorted(SortMode::RecentlyAdded, games), ["Second", "First"]);
    }

    #[test]
    fn equal_games_fall_back_to_their_id_so_the_order_is_stable() {
        let a = SortKey::new(&game("1", "Same", None, 0), 0);
        let b = SortKey::new(&game("2", "Same", None, 0), 0);

        assert_eq!(compare(SortMode::NameAscending, &a, &b), Ordering::Less);
        assert_eq!(compare(SortMode::NameAscending, &b, &a), Ordering::Greater);
    }

    fn shows(filter: &LibraryFilter, game: &Game) -> bool {
        filter.matches(game, &[], &SearchKey::new(&game.title))
    }

    #[test]
    fn the_filter_drops_hidden_missing_and_removed_games() {
        let filter = LibraryFilter::default();
        let visible = game("1", "Visible", None, 0);
        let mut hidden = game("2", "Hidden", None, 0);
        hidden.hidden = true;
        let mut missing = game("3", "Missing", None, 0);
        missing.missing_since = Some(1);
        let mut removed = game("4", "Removed", None, 0);
        removed.user_removed = true;

        assert!(shows(&filter, &visible));
        assert!(!shows(&filter, &hidden));
        assert!(!shows(&filter, &missing));
        assert!(!shows(&filter, &removed));
    }

    #[test]
    fn search_keeps_titles_containing_the_text_in_any_case() {
        let mut filter = LibraryFilter::default();
        filter.set_search("RING");

        assert!(shows(&filter, &game("1", "Elden Ring", None, 0)));
        assert!(!shows(&filter, &game("2", "Dota 2", None, 0)));
    }

    #[test]
    fn changing_the_search_reports_how_the_filter_changed() {
        let mut filter = LibraryFilter::default();

        assert_eq!(filter.set_search("ri"), FilterChange::MoreStrict);
        assert_eq!(filter.set_search("rin"), FilterChange::MoreStrict);
        assert_eq!(filter.set_search("rin"), FilterChange::Unchanged);
        assert_eq!(filter.set_search("r"), FilterChange::LessStrict);
        assert_eq!(filter.set_search("dota"), FilterChange::Different);
    }

    fn sample() -> Vec<Game> {
        let mut installed = game("1", "Installed", Some(10), 0);
        installed.installed = true;
        let mut favourite = game("2", "Favourite", None, 0);
        favourite.favourite = true;
        let mut heroic = Game::new(
            GameId::new(Source::HeroicGog, "3"),
            "Heroic",
            LaunchKind::StoreUri,
            0,
        );
        heroic.installed = true;
        let mut hidden = game("4", "Hidden", Some(20), 0);
        hidden.hidden = true;
        hidden.installed = true;
        let mut missing = game("5", "Missing", None, 0);
        missing.missing_since = Some(1);
        vec![installed, favourite, heroic, hidden, missing]
    }

    fn shown(view: View) -> Vec<String> {
        let mut filter = LibraryFilter::default();
        filter.set_view(view);
        sample()
            .into_iter()
            .filter(|game| shows(&filter, game))
            .map(|game| game.title)
            .collect()
    }

    #[test]
    fn each_view_shows_its_games() {
        assert_eq!(shown(View::All), ["Installed", "Favourite", "Heroic"]);
        assert_eq!(shown(View::Installed), ["Installed", "Heroic"]);
        assert_eq!(shown(View::Favourites), ["Favourite"]);
        assert_eq!(shown(View::PlayHistory), ["Installed"]);
        assert_eq!(shown(View::Source(Source::HeroicGog)), ["Heroic"]);
    }

    #[test]
    fn the_hidden_view_shows_only_hidden_games() {
        assert_eq!(shown(View::Hidden), ["Hidden"]);
        let games = sample();
        let counts = Counts::of(games.iter().map(|game| (game, &[][..])));
        assert_eq!(counts.get(View::Hidden), 1);
    }

    #[test]
    fn switching_to_or_from_hidden_games_is_a_different_filter() {
        // Hidden games are not a part of All Games, so All → Hidden is not narrower.
        let mut filter = LibraryFilter::default();

        assert_eq!(filter.set_view(View::Hidden), FilterChange::Different);
        assert_eq!(filter.set_view(View::All), FilterChange::Different);
    }

    #[test]
    fn removed_games_show_in_no_view() {
        let mut removed = game("1", "Removed", Some(5), 0);
        removed.user_removed = true;
        removed.hidden = true;

        for view in [View::All, View::Hidden, View::PlayHistory] {
            let mut filter = LibraryFilter::default();
            filter.set_view(view);
            assert!(!shows(&filter, &removed), "{view:?}");
        }
    }

    #[test]
    fn changing_the_view_is_reported() {
        let mut filter = LibraryFilter::default();

        assert_eq!(filter.set_view(View::All), FilterChange::Unchanged);
        assert_eq!(filter.set_view(View::Installed), FilterChange::MoreStrict);
        assert_eq!(filter.set_view(View::All), FilterChange::LessStrict);
        filter.set_view(View::Installed);
        assert_eq!(filter.set_view(View::Favourites), FilterChange::Different);
    }

    #[test]
    fn counts_cover_only_games_the_views_show() {
        let games = sample();
        let counts = Counts::of(games.iter().map(|game| (game, &[][..])));

        assert_eq!(counts.get(View::All), 3);
        assert_eq!(counts.get(View::Installed), 2);
        assert_eq!(counts.get(View::Favourites), 1);
        assert_eq!(counts.get(View::PlayHistory), 1);
        assert_eq!(counts.get(View::Source(Source::Steam)), 2);
        assert_eq!(counts.get(View::Source(Source::HeroicGog)), 1);
        assert_eq!(counts.get(View::Source(Source::Lutris)), 0);
    }

    fn played(id: &str, at: i64) -> Game {
        game(id, id, Some(at), 0)
    }

    fn ids(games: &[&Game]) -> Vec<String> {
        games
            .iter()
            .map(|game| game.id.native_id().to_owned())
            .collect()
    }

    #[test]
    fn jump_back_in_shows_pins_first_then_the_most_recently_played() {
        let mut pinned_second = played("p2", 1);
        pinned_second.pin_order = Some(2);
        let mut pinned_first = game("p1", "p1", None, 0);
        pinned_first.pin_order = Some(1);
        let games = [
            played("old", 10),
            played("new", 30),
            pinned_second,
            game("never", "never", None, 0),
            played("mid", 20),
            pinned_first,
        ];

        let row = jump_back_in(games.iter());

        assert_eq!(ids(&row), ["p1", "p2", "new", "mid", "old"]);
    }

    #[test]
    fn jump_back_in_holds_six_games_and_skips_hidden_or_missing_ones() {
        let mut games: Vec<Game> = (0..8).map(|n| played(&format!("g{n}"), n)).collect();
        games[7].hidden = true;
        games[6].missing_since = Some(1);

        let row = jump_back_in(games.iter());

        assert_eq!(ids(&row), ["g5", "g4", "g3", "g2", "g1", "g0"]);
    }

    #[test]
    fn a_new_pin_takes_the_first_free_place_of_three() {
        let mut games: Vec<Game> = (0..4).map(|n| played(&format!("g{n}"), n)).collect();
        assert_eq!(next_pin(&games), Some(1));

        games[0].pin_order = Some(1);
        games[1].pin_order = Some(3);
        assert_eq!(next_pin(&games), Some(2));

        games[2].pin_order = Some(2);
        assert_eq!(next_pin(&games), None);
    }

    #[test]
    fn surprise_me_picks_only_installed_games_in_the_library_and_not_hidden() {
        let mut games = sample();
        let mut removed = game("6", "Removed", None, 0);
        removed.installed = true;
        removed.user_removed = true;
        let mut gone = game("7", "Gone", None, 0);
        gone.installed = true;
        gone.missing_since = Some(1);
        games.extend([removed, gone]);

        let picks: Vec<&str> = (0..4)
            .filter_map(|random| surprise_me(&games, None, random))
            .map(|game| game.title.as_str())
            .collect();

        assert_eq!(picks, ["Installed", "Heroic", "Installed", "Heroic"]);
    }

    #[test]
    fn surprise_me_never_picks_the_previous_game_again_while_there_is_another() {
        let games = sample();
        let installed = &games[0].id;
        let heroic = &games[2].id;

        for random in 0..8 {
            let after_installed = surprise_me(&games, Some(installed), random).map(|g| &g.id);
            assert_eq!(after_installed, Some(heroic), "random {random}");
            let after_heroic = surprise_me(&games, Some(heroic), random).map(|g| &g.id);
            assert_eq!(after_heroic, Some(installed), "random {random}");
        }

        // The only game installed is picked again; a previous pick no longer installed
        // rules nothing out.
        let only: Vec<Game> = games[..2].to_vec();
        assert_eq!(
            surprise_me(&only, Some(installed), 5).map(|g| &g.id),
            Some(installed)
        );
        let picks: Vec<&str> = (0..2)
            .filter_map(|random| surprise_me(&games, Some(&games[3].id), random))
            .map(|game| game.title.as_str())
            .collect();
        assert_eq!(picks, ["Installed", "Heroic"]);
    }

    #[test]
    fn surprise_me_picks_nothing_when_no_game_is_installed() {
        assert_eq!(surprise_me(&[], None, 3), None);

        let mut games = sample();
        games.retain(|game| !game.installed || game.hidden);
        assert_eq!(surprise_me(&games, None, 0), None);
        assert_eq!(surprise_me(&games, Some(&games[0].id), 1), None);
    }

    #[test]
    fn history_groups_by_local_day() {
        // Wednesday 2024-03-06 12:00 UTC; the local time zone is UTC+1.
        let now = 1_709_726_400;
        let offset = 3600;
        let hours = |h: i64| now - h * 3600;

        assert_eq!(history_group(hours(1), now, offset), HistoryGroup::Today);
        // 23:30 local yesterday: another day, so this week.
        assert_eq!(
            history_group(hours(13) - 1800, now, offset),
            HistoryGroup::ThisWeek
        );
        // Six days back is still this week, seven is not.
        assert_eq!(
            history_group(hours(6 * 24), now, offset),
            HistoryGroup::ThisWeek
        );
        assert_eq!(
            history_group(hours(7 * 24), now, offset),
            HistoryGroup::Earlier
        );
        // 00:30 local today counts as today, though it is still yesterday in UTC.
        assert_eq!(
            history_group(hours(13) + 1800, now, offset),
            HistoryGroup::Today
        );
    }

    #[test]
    fn loading_names_where_playtime_comes_from() {
        use crate::model::ImportedPlaytime;
        use crate::store::Store;

        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(&dir.path().join("library.db")).unwrap();
        let imported = game("1", "Imported", None, 0);
        let ours = Game::new(
            GameId::new(Source::Desktop, "ours"),
            "Ours",
            LaunchKind::DesktopEntry,
            0,
        );
        let never = game("3", "Never", None, 0);
        for game in [&imported, &ours, &never] {
            store.insert_game(game).unwrap();
        }
        store
            .set_imported_playtime(&ImportedPlaytime {
                game_id: imported.id.clone(),
                source: Source::Steam,
                total_secs: 60,
                last_played_at: None,
            })
            .unwrap();
        store.add_play_session(&ours.id, 10, 70).unwrap();

        let entries = load(&store, false, game_groups::DEFAULT_SOURCE_ORDER).unwrap();

        let origin = |id: &GameId| {
            entries
                .iter()
                .find(|entry| entry.game.id == *id)
                .unwrap()
                .playtime_origin
        };
        assert_eq!(
            origin(&imported.id),
            Some(PlaytimeOrigin::Source(Source::Steam))
        );
        assert_eq!(origin(&ours.id), Some(PlaytimeOrigin::Sessions));
        assert_eq!(origin(&never.id), None);
    }

    #[test]
    fn a_collection_view_shows_only_its_members() {
        let mut filter = LibraryFilter::default();
        filter.set_view(View::Collection(7));
        let member = game("1", "Member", None, 0);
        let other = game("2", "Other", None, 0);

        assert!(filter.matches(&member, &[3, 7], &SearchKey::new("member")));
        assert!(!filter.matches(&other, &[3], &SearchKey::new("other")));
    }

    #[test]
    fn counts_cover_each_collection() {
        let games = sample();
        let collections: [&[i64]; 5] = [&[1], &[1, 2], &[2], &[1], &[1]];

        let counts = Counts::of(games.iter().zip(collections));

        // Hidden and missing games do not count, in collections either.
        assert_eq!(counts.get(View::Collection(1)), 2);
        assert_eq!(counts.get(View::Collection(2)), 2);
        assert_eq!(counts.get(View::Collection(3)), 0);
    }

    #[test]
    fn loading_lists_each_games_collections() {
        use crate::store::Store;

        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(&dir.path().join("library.db")).unwrap();
        let member = game("1", "Member", None, 0);
        let loner = game("2", "Loner", None, 0);
        store.insert_game(&member).unwrap();
        store.insert_game(&loner).unwrap();
        let first = store.create_collection("First").unwrap();
        let second = store.create_collection("Second").unwrap();
        store.add_to_collection(second.id, &member.id).unwrap();
        store.add_to_collection(first.id, &member.id).unwrap();

        let entries = load(&store, false, game_groups::DEFAULT_SOURCE_ORDER).unwrap();

        let collections = |id: &GameId| {
            entries
                .iter()
                .find(|entry| entry.game.id == *id)
                .map(|entry| entry.collections.clone())
                .unwrap()
        };
        assert_eq!(collections(&member.id), [first.id, second.id]);
        assert!(collections(&loner.id).is_empty());
    }

    #[test]
    fn loading_pairs_each_game_with_its_best_art() {
        use crate::model::{ArtLayout, ArtOrigin, Artwork};
        use crate::store::Store;

        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(&dir.path().join("library.db")).unwrap();
        let with_art = game("1", "With Art", None, 0);
        let without_art = game("2", "Without Art", None, 0);
        store.insert_game(&with_art).unwrap();
        store.insert_game(&without_art).unwrap();
        let set = |layout, origin, path: &str| {
            store
                .set_artwork(&Artwork {
                    game_id: with_art.id.clone(),
                    layout,
                    origin,
                    path: path.into(),
                })
                .unwrap();
        };
        set(ArtLayout::Cover, ArtOrigin::Source, "/source-cover.jpg");
        set(ArtLayout::Cover, ArtOrigin::User, "/user-cover.png");
        set(ArtLayout::Icon, ArtOrigin::Source, "/icon.jpg");

        let entries = load(&store, false, game_groups::DEFAULT_SOURCE_ORDER).unwrap();

        assert_eq!(entries.len(), 2);
        let first = entries
            .iter()
            .find(|entry| entry.game.id == with_art.id)
            .unwrap();
        assert_eq!(
            first.art.cover.as_deref(),
            Some(std::path::Path::new("/user-cover.png"))
        );
        assert_eq!(
            first.art.icon.as_deref(),
            Some(std::path::Path::new("/icon.jpg"))
        );
        assert_eq!(first.art.hero, None);
        let second = entries
            .iter()
            .find(|entry| entry.game.id == without_art.id)
            .unwrap();
        assert_eq!(second.art, ArtSet::default());
    }

    fn shown_with(filters: Filters, games: &[Game]) -> Vec<String> {
        let mut filter = LibraryFilter::default();
        filter.set_filters(filters);
        games
            .iter()
            .filter(|game| shows(&filter, game))
            .map(|game| game.title.clone())
            .collect()
    }

    fn platform_games() -> Vec<Game> {
        use crate::model::Platform;
        let mut native = game("1", "Native Installed", None, 0);
        native.platform = Some(Platform::Linux);
        native.installed = true;
        let mut windows = game("2", "Windows Favourite", None, 0);
        windows.platform = Some(Platform::Windows);
        windows.favourite = true;
        let mut both = game("3", "Windows Installed Favourite", None, 0);
        both.platform = Some(Platform::Windows);
        both.installed = true;
        both.favourite = true;
        vec![native, windows, both]
    }

    #[test]
    fn filters_of_different_kinds_narrow_together() {
        let games = platform_games();
        let filters = Filters {
            installed: true,
            favourites: true,
            ..Filters::default()
        };

        assert_eq!(shown_with(filters, &games), ["Windows Installed Favourite"]);
    }

    #[test]
    fn filters_of_the_same_kind_widen_each_other() {
        let games = platform_games();
        let both_states = Filters {
            installed: true,
            not_installed: true,
            ..Filters::default()
        };
        let both_platforms = Filters {
            windows: true,
            native: true,
            ..Filters::default()
        };
        let windows = Filters {
            windows: true,
            ..Filters::default()
        };
        let not_installed = Filters {
            not_installed: true,
            ..Filters::default()
        };

        assert_eq!(shown_with(both_states, &games).len(), 3);
        assert_eq!(shown_with(both_platforms, &games).len(), 3);
        assert_eq!(
            shown_with(windows, &games),
            ["Windows Favourite", "Windows Installed Favourite"]
        );
        assert_eq!(shown_with(not_installed, &games), ["Windows Favourite"]);
    }

    #[test]
    fn no_filters_means_no_filtering() {
        assert!(!Filters::default().any());
        assert!(
            Filters {
                native: true,
                ..Filters::default()
            }
            .any()
        );
        assert_eq!(shown_with(Filters::default(), &platform_games()).len(), 3);
    }

    #[test]
    fn the_filters_on_are_named_in_the_filters_level_s_order() {
        assert_eq!(Filters::default().names_on(), []);
        let native = Filters {
            native: true,
            ..Filters::default()
        };
        assert_eq!(native.names_on(), [FilterName::Native]);
        let several = Filters {
            hidden: true,
            genre: Some("RPG".to_owned()),
            never_played: true,
            windows: true,
            not_installed: true,
            installed: true,
            native: true,
            ..Filters::default()
        };
        assert_eq!(
            several.names_on(),
            [
                FilterName::Installed,
                FilterName::NotInstalled,
                FilterName::Windows,
                FilterName::Native,
                FilterName::NeverPlayed,
                FilterName::HiddenGames,
                FilterName::Genre("RPG".to_owned()),
            ]
        );
    }

    #[test]
    fn never_played_shows_only_games_without_a_last_played_time() {
        let games = [
            game("1", "Played", Some(1_700_000_000), 0),
            game("2", "Never Played", None, 0),
        ];
        let never_played = Filters {
            never_played: true,
            ..Filters::default()
        };

        assert!(never_played.any());
        assert_eq!(shown_with(never_played, &games), ["Never Played"]);
    }

    #[test]
    fn a_genre_shows_only_games_of_that_genre_whatever_its_case() {
        let mut rpg = game("1", "RPG", None, 0);
        rpg.genres = vec!["Action".to_owned(), "RPG".to_owned()];
        let mut puzzle = game("2", "Puzzle", None, 0);
        puzzle.genres = vec!["Puzzle".to_owned()];
        let unknown = game("3", "No Genres", None, 0);
        let rpgs = Filters {
            genre: Some("rpg".to_owned()),
            ..Filters::default()
        };

        assert!(rpgs.any());
        assert_eq!(shown_with(rpgs, &[rpg, puzzle, unknown]), ["RPG"]);
    }

    #[test]
    fn the_genres_to_filter_by_are_each_library_genre_once_in_order() {
        // Hidden games count: fullscreen mode can show them, and the Hidden view does.
        let mut rpg = game("1", "RPG", None, 0);
        rpg.genres = vec!["RPG".to_owned(), "action".to_owned()];
        let mut action = game("2", "Action", None, 0);
        action.genres = vec!["Action".to_owned(), "Puzzle".to_owned()];
        let mut hidden = game("3", "Hidden", None, 0);
        hidden.genres = vec!["Horror".to_owned()];
        hidden.hidden = true;
        let mut removed = game("4", "Removed", None, 0);
        removed.genres = vec!["Racing".to_owned()];
        removed.user_removed = true;

        assert_eq!(
            genres(&[rpg, action, hidden, removed]),
            ["action", "Horror", "Puzzle", "RPG"]
        );
    }

    #[test]
    fn the_genre_list_and_the_genre_filter_agree_on_a_word_final_capital_sigma() {
        let mut upper = game("1", "Upper", None, 0);
        upper.genres = vec!["ΔΡΑΣΗΣ".to_owned()];
        let mut lower = game("2", "Lower", None, 0);
        lower.genres = vec!["δρασης".to_owned()];
        let games = [upper, lower];

        assert!(same_genre("ΔΡΑΣΗΣ", "δρασης"));
        assert_eq!(genre_key("ΔΡΑΣΗΣ"), genre_key("δρασης"));
        let listed = genres(&games);
        assert_eq!(listed, ["ΔΡΑΣΗΣ"]);
        let filter = Filters {
            genre: Some(listed[0].clone()),
            ..Filters::default()
        };
        assert_eq!(shown_with(filter, &games), ["Upper", "Lower"]);
    }

    /// The games a fullscreen tab shows with `filters` on, each held by the collections
    /// beside it.
    fn tab_with(view: View, filters: Filters, games: &[(Game, &[i64])]) -> Vec<String> {
        let mut filter = LibraryFilter::default();
        filter.set_view(view);
        filter.set_filters(filters);
        games
            .iter()
            .filter(|(game, collections)| {
                filter.matches(game, collections, &SearchKey::new(&game.title))
            })
            .map(|(game, _)| game.title.clone())
            .collect()
    }

    /// Platform games, plus a hidden installed Windows favourite, each with the
    /// collections holding it.
    fn tab_games() -> Vec<(Game, &'static [i64])> {
        use crate::model::Platform;
        let mut hidden = game("4", "Hidden Windows Installed Favourite", None, 0);
        hidden.platform = Some(Platform::Windows);
        hidden.installed = true;
        hidden.favourite = true;
        hidden.hidden = true;
        let collections: [&[i64]; 4] = [&[5], &[], &[5], &[5]];
        platform_games()
            .into_iter()
            .chain([hidden])
            .zip(collections)
            .collect()
    }

    #[test]
    fn filters_narrow_each_tab_view() {
        let games = tab_games();
        let windows = Filters {
            windows: true,
            ..Filters::default()
        };
        let not_installed = Filters {
            not_installed: true,
            ..Filters::default()
        };
        let native = Filters {
            native: true,
            ..Filters::default()
        };

        assert_eq!(
            tab_with(View::All, windows.clone(), &games),
            ["Windows Favourite", "Windows Installed Favourite"]
        );
        assert_eq!(
            tab_with(View::Installed, windows, &games),
            ["Windows Installed Favourite"]
        );
        assert!(tab_with(View::Installed, not_installed.clone(), &games).is_empty());
        assert_eq!(
            tab_with(View::Favourites, not_installed, &games),
            ["Windows Favourite"]
        );
        assert_eq!(
            tab_with(View::Collection(5), native, &games),
            ["Native Installed"]
        );
    }

    #[test]
    fn show_hidden_games_brings_the_tabs_hidden_games_in() {
        let games = tab_games();
        let hidden = Filters {
            hidden: true,
            ..Filters::default()
        };
        let hidden_native = Filters {
            hidden: true,
            native: true,
            ..Filters::default()
        };

        assert!(hidden.any());
        assert_eq!(tab_with(View::All, hidden.clone(), &games).len(), 4);
        assert_eq!(
            tab_with(View::Installed, hidden.clone(), &games),
            [
                "Native Installed",
                "Windows Installed Favourite",
                "Hidden Windows Installed Favourite"
            ]
        );
        assert_eq!(
            tab_with(View::Collection(5), hidden.clone(), &games),
            [
                "Native Installed",
                "Windows Installed Favourite",
                "Hidden Windows Installed Favourite"
            ]
        );
        // The other toggles still narrow the hidden games.
        assert_eq!(
            tab_with(View::All, hidden_native, &games),
            ["Native Installed"]
        );
        // The Hidden view shows hidden games only, either way.
        assert_eq!(
            tab_with(View::Hidden, hidden, &games),
            ["Hidden Windows Installed Favourite"]
        );
    }

    #[test]
    fn filters_stay_across_tabs_and_clearing_restores_each_whole_tab() {
        let games = tab_games();
        let mut filter = LibraryFilter::default();
        filter.set_filters(Filters {
            windows: true,
            hidden: true,
            ..Filters::default()
        });
        filter.set_view(View::Favourites);
        let shown = |filter: &LibraryFilter| -> Vec<String> {
            games
                .iter()
                .filter(|(game, collections)| {
                    filter.matches(game, collections, &SearchKey::new(&game.title))
                })
                .map(|(game, _)| game.title.clone())
                .collect()
        };

        assert_eq!(shown(&filter).len(), 3);

        assert_eq!(
            filter.set_filters(Filters::default()),
            FilterChange::Different
        );
        for view in fullscreen_tabs([5]) {
            filter.set_view(view);
            assert_eq!(shown(&filter), tab_with(view, Filters::default(), &games));
        }
        assert_eq!(
            tab_with(View::Favourites, Filters::default(), &games),
            ["Windows Favourite", "Windows Installed Favourite"]
        );
    }

    #[test]
    fn search_ignores_accents_and_a_leading_the() {
        let mut filter = LibraryFilter::default();
        filter.set_search("witcher wild");

        assert!(shows(
            &filter,
            &game("1", "The Witcher 3: Wild Hunt", None, 0)
        ));
        filter.set_search("pokemon");
        assert!(shows(&filter, &game("2", "Pokémon Snap", None, 0)));
    }

    #[test]
    fn playtime_sorts_the_most_played_first() {
        let keys = [
            SortKey::new(&game("1", "Little", None, 0), 60),
            SortKey::new(&game("2", "Lots", None, 0), 36_000),
            SortKey::new(&game("3", "None", None, 0), 0),
        ];
        let mut order: Vec<_> = keys.iter().collect();
        order.sort_by(|a, b| compare(SortMode::Playtime, a, b));

        let ids: Vec<_> = order.iter().map(|key| key.id.as_str()).collect();
        assert_eq!(ids, ["steam:2", "steam:1", "steam:3"]);
    }

    #[test]
    fn name_sorts_ignore_a_leading_the() {
        let games = vec![
            game("1", "The Witcher", None, 0),
            game("2", "Valheim", None, 0),
            game("3", "Abzu", None, 0),
        ];

        assert_eq!(
            sorted(SortMode::NameAscending, games),
            ["Abzu", "Valheim", "The Witcher"]
        );
    }

    #[test]
    fn loading_totals_playtime_from_the_source_or_from_sessions() {
        use crate::model::ImportedPlaytime;
        use crate::store::Store;

        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(&dir.path().join("library.db")).unwrap();
        let imported = game("1", "Imported", None, 0);
        let tracked = game("2", "Tracked", None, 0);
        let unplayed = game("3", "Unplayed", None, 0);
        for game in [&imported, &tracked, &unplayed] {
            store.insert_game(game).unwrap();
        }
        store
            .set_imported_playtime(&ImportedPlaytime {
                game_id: imported.id.clone(),
                source: Source::Steam,
                total_secs: 7_200,
                last_played_at: None,
            })
            .unwrap();
        store.add_play_session(&tracked.id, 0, 600).unwrap();
        store.add_play_session(&tracked.id, 1_000, 1_900).unwrap();

        let entries = load(&store, false, game_groups::DEFAULT_SOURCE_ORDER).unwrap();

        let playtime = |id: &GameId| {
            entries
                .iter()
                .find(|entry| entry.game.id == *id)
                .unwrap()
                .playtime_secs
        };
        assert_eq!(playtime(&imported.id), 7_200);
        assert_eq!(playtime(&tracked.id), 1_500);
        assert_eq!(playtime(&unplayed.id), 0);
    }

    fn group_store() -> (tempfile::TempDir, crate::store::Store) {
        let dir = tempfile::tempdir().unwrap();
        let store = crate::store::Store::open(&dir.path().join("library.db")).unwrap();
        (dir, store)
    }

    fn copy(source: Source, title: &str, installed: bool) -> Game {
        let mut game = Game::new(
            GameId::new(source, "celeste"),
            title,
            LaunchKind::StoreUri,
            0,
        );
        game.installed = installed;
        game
    }

    fn entry_of<'a>(entries: &'a [LibraryEntry], id: &GameId) -> &'a LibraryEntry {
        entries.iter().find(|entry| entry.game.id == *id).unwrap()
    }

    #[test]
    fn loading_shows_a_group_as_one_game_that_starts_an_installed_copy() {
        let (_dir, store) = group_store();
        let steam = copy(Source::Steam, "Celeste", false);
        let gog = copy(Source::HeroicGog, "Celeste (GOG)", true);
        let loner = game("2", "Loner", None, 0);
        for game in [&steam, &gog, &loner] {
            store.insert_game(game).unwrap();
        }
        let group = store
            .create_group(&[steam.id.clone(), gog.id.clone()])
            .unwrap();
        store.set_preferred_copy(group, Some(&steam.id)).unwrap();

        let entries = load(&store, false, game_groups::DEFAULT_SOURCE_ORDER).unwrap();

        assert_eq!(entries.len(), 2);
        // The preferred copy is not installed, so Play starts the GOG copy, under the
        // preferred copy's title.
        let celeste = entry_of(&entries, &gog.id);
        assert_eq!(celeste.game.title, "Celeste");
        let copies: Vec<&GameId> = celeste.copies.iter().map(|copy| &copy.game.id).collect();
        assert_eq!(copies, [&steam.id, &gog.id]);
        assert!(entry_of(&entries, &loner.id).copies.is_empty());
    }

    #[test]
    fn a_group_with_no_preferred_copy_starts_the_copy_the_source_order_puts_first() {
        let (_dir, store) = group_store();
        let steam = copy(Source::Steam, "Celeste", true);
        let gog = copy(Source::HeroicGog, "Celeste", true);
        for game in [&steam, &gog] {
            store.insert_game(game).unwrap();
        }
        store
            .create_group(&[steam.id.clone(), gog.id.clone()])
            .unwrap();

        let by_default = load(&store, false, game_groups::DEFAULT_SOURCE_ORDER).unwrap();
        let gog_first = load(&store, false, &[Source::HeroicGog, Source::Steam]).unwrap();

        assert_eq!(by_default[0].game.id, steam.id);
        assert_eq!(gog_first[0].game.id, gog.id);
    }

    #[test]
    fn a_group_carries_what_its_copies_carry() {
        let (_dir, store) = group_store();
        let mut steam = copy(Source::Steam, "Celeste", true);
        steam.hidden = true;
        steam.last_played_at = Some(50);
        steam.added_at = 20;
        let mut gog = copy(Source::HeroicGog, "Celeste", false);
        gog.favourite = true;
        gog.pin_order = Some(2);
        gog.last_played_at = Some(90);
        gog.added_at = 10;
        gog.user_removed = true;
        for game in [&steam, &gog] {
            store.insert_game(game).unwrap();
        }
        store
            .create_group(&[steam.id.clone(), gog.id.clone()])
            .unwrap();
        let first = store.create_collection("First").unwrap();
        let second = store.create_collection("Second").unwrap();
        store.add_to_collection(second.id, &steam.id).unwrap();
        store.add_to_collection(first.id, &gog.id).unwrap();
        store.add_to_collection(second.id, &gog.id).unwrap();

        let entries = load(&store, false, game_groups::DEFAULT_SOURCE_ORDER).unwrap();

        let celeste = entry_of(&entries, &steam.id);
        // Favourite and pinned when any copy is; hidden or removed only when every copy is.
        assert!(celeste.game.favourite);
        assert_eq!(celeste.game.pin_order, Some(2));
        assert!(!celeste.game.hidden);
        assert!(celeste.game.in_library());
        assert_eq!(celeste.game.last_played_at, Some(90));
        assert_eq!(celeste.game.added_at, 10);
        assert_eq!(celeste.collections, [first.id, second.id]);
    }

    #[test]
    fn a_group_totals_playtime_across_copies_and_shows_its_preferred_copys_art() {
        use crate::model::{ArtLayout, ArtOrigin, Artwork, ImportedPlaytime};

        let (_dir, store) = group_store();
        let steam = copy(Source::Steam, "Celeste", true);
        let lutris = copy(Source::Lutris, "Celeste", true);
        let gog = copy(Source::HeroicGog, "Celeste", false);
        let desktop = copy(Source::Desktop, "Celeste", true);
        let manual = copy(Source::Manual, "Celeste", false);
        for game in [&steam, &lutris, &gog, &desktop, &manual] {
            store.insert_game(game).unwrap();
        }
        store
            .set_source_details(
                &lutris.id,
                &SourceDetails {
                    runner: Some("steam".into()),
                    ..SourceDetails::default()
                },
            )
            .unwrap();
        let imported = |game: &Game, source, total_secs| {
            store
                .set_imported_playtime(&ImportedPlaytime {
                    game_id: game.id.clone(),
                    source,
                    total_secs,
                    last_played_at: None,
                })
                .unwrap();
        };
        imported(&steam, Source::Steam, 10 * 3600);
        imported(&lutris, Source::Lutris, 2 * 3600);
        store.add_play_session(&gog.id, 0, 3 * 3600).unwrap();
        store
            .create_group(&[steam.id.clone(), lutris.id.clone(), gog.id.clone()])
            .unwrap();
        store.add_play_session(&desktop.id, 0, 60).unwrap();
        store
            .create_group(&[desktop.id.clone(), manual.id.clone()])
            .unwrap();
        let art = |game: &Game, layout, path: &str| {
            store
                .set_artwork(&Artwork {
                    game_id: game.id.clone(),
                    layout,
                    origin: ArtOrigin::Source,
                    path: path.into(),
                })
                .unwrap();
        };
        art(&steam, ArtLayout::Cover, "/steam-cover.jpg");
        art(&lutris, ArtLayout::Cover, "/lutris-cover.jpg");
        art(&lutris, ArtLayout::Hero, "/lutris-hero.jpg");

        let entries = load(&store, false, game_groups::DEFAULT_SOURCE_ORDER).unwrap();

        // Steam and the Lutris copy that only starts Steam timed the same sessions: 10 h,
        // plus 3 h of the GOG copy played apart.
        let celeste = entry_of(&entries, &steam.id);
        assert_eq!(celeste.playtime_secs, 13 * 3600);
        assert_eq!(celeste.playtime_origin, Some(PlaytimeOrigin::Copies(2)));
        // Each copy keeps its own figure.
        let own: Vec<i64> = celeste
            .copies
            .iter()
            .map(|copy| copy.playtime_secs)
            .collect();
        assert_eq!(own, [10 * 3600, 2 * 3600, 3 * 3600]);
        // The preferred copy's art, and a layout it lacks from the next copy.
        assert_eq!(
            celeste.art.cover.as_deref(),
            Some("/steam-cover.jpg".as_ref())
        );
        assert_eq!(
            celeste.art.hero.as_deref(),
            Some("/lutris-hero.jpg".as_ref())
        );
        // One copy played: its figure and origin.
        let other = entry_of(&entries, &desktop.id);
        assert_eq!(other.playtime_secs, 60);
        assert_eq!(other.playtime_origin, Some(PlaytimeOrigin::Sessions));
    }
}
