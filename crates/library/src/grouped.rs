//! A genre's or a decade's page: its songs and how they group (`pages::SongGroups`), held for the page's
//! life, and each of its views' rows in the order and narrowed as the listener chose, with the Library's
//! own bar: an order, the Filter (Favorites and the metadata the page's songs carry) and Find. The page
//! holds all it shows, so this happens here, the same for a profile with an offline index or without.
//! The filter keeps what the index's would ([`LibraryFilter`] in the core's `songs_filtered` and
//! `albums_filtered`), and offers what the page's items carry ([`LibraryFacets`]).

use std::cmp::Ordering;
use std::collections::HashMap;
use std::sync::Arc;

use nori_model::model::{Album, Artist, Song};
use nori_model::{ItemKey, Keyed};

use crate::browse::{album_sort_direction, canonical_release_types, song_sort_direction, split_unique_tokens, AlbumSort, LibraryFacets, LibraryFilter, ListPref, SongsView, SortDirection, SONG_SORTS};
use crate::pages::{Find, SongGroups};

/// An order of an artists view: those with the most of the page's songs first, or by name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "ffi", derive(uniffi::Enum))]
pub enum SongArtistSort {
    MostSongs,
    ByName,
}

impl SongArtistSort {
    fn name(self) -> &'static str {
        match self {
            SongArtistSort::MostSongs => "songs",
            SongArtistSort::ByName => "name",
        }
    }
}

/// An order of one of a page's views: an album order, an artist order, or a song order by its name in
/// [`SONG_SORTS`] (as the Library's songs list keeps it).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "ffi", derive(uniffi::Enum))]
pub enum GroupedSort {
    Album { sort: AlbumSort },
    Artist { sort: SongArtistSort },
    Song { name: String },
}

impl GroupedSort {
    fn name(&self) -> String {
        match self {
            GroupedSort::Album { sort } => sort.name().into(),
            GroupedSort::Artist { sort } => sort.name().into(),
            GroupedSort::Song { name } => name.clone(),
        }
    }
}

/// A view's order and whether it runs against its own way.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ffi", derive(uniffi::Record))]
pub struct GroupedOrder {
    pub sort: GroupedSort,
    pub reversed: bool,
}

/// What a view shows of the page: in `order`, only the favorites with `favorites`, narrowed by `filter`
/// and by `find`, the text typed in its Find field.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ffi", derive(uniffi::Record))]
pub struct GroupedAsk {
    pub order: GroupedOrder,
    pub favorites: bool,
    pub filter: LibraryFilter,
    pub find: String,
}

/// The album orders a page's albums offer: those its albums carry (no server's recent or random).
const ALBUM_SORTS: [AlbumSort; 5] = [AlbumSort::ByArtist, AlbumSort::ByName, AlbumSort::ByYear, AlbumSort::Newest, AlbumSort::Frequent];

/// The orders `view` offers, in their order; the client names each.
#[cfg_attr(feature = "ffi", uniffi::export)]
pub fn grouped_sorts(view: SongsView) -> Vec<GroupedSort> {
    match view {
        SongsView::Albums => ALBUM_SORTS.iter().map(|&sort| GroupedSort::Album { sort }).collect(),
        SongsView::Artists => [SongArtistSort::MostSongs, SongArtistSort::ByName].iter().map(|&sort| GroupedSort::Artist { sort }).collect(),
        SongsView::Songs => SONG_SORTS.iter().map(|(name, _, _)| GroupedSort::Song { name: (*name).into() }).collect(),
    }
}

/// The way `sort` runs before it is turned around.
fn natural_way(sort: &GroupedSort) -> SortDirection {
    match sort {
        GroupedSort::Album { sort } => album_sort_direction(*sort),
        GroupedSort::Artist { sort: SongArtistSort::MostSongs } => SortDirection::Descending,
        GroupedSort::Artist { sort: SongArtistSort::ByName } => SortDirection::Ascending,
        GroupedSort::Song { name } => song_sort_direction(name.clone()),
    }
}

/// The way a view in `order` runs, for its order pill's arrow.
#[cfg_attr(feature = "ffi", uniffi::export)]
pub fn grouped_order_way(order: &GroupedOrder) -> SortDirection {
    crate::browse::sort_way(natural_way(&order.sort), order.reversed)
}

fn keys(view: SongsView) -> (String, String) {
    (format!("grouped.{}.sort", view.name()), format!("grouped.{}.reversed", view.name()))
}

/// The order `view` was left in on any genre's or decade's page: by artist, by most songs and by
/// artist the first time, as a genre's songs come.
#[cfg_attr(feature = "ffi", uniffi::export)]
pub fn grouped_order_saved(prefs: HashMap<String, String>, view: SongsView) -> GroupedOrder {
    let (sort_key, reversed_key) = keys(view);
    let offered = grouped_sorts(view);
    let first = match view {
        SongsView::Songs => GroupedSort::Song { name: "ARTIST".into() },
        _ => offered[0].clone(),
    };
    let sort = prefs.get(&sort_key).and_then(|n| offered.iter().find(|s| s.name() == *n).cloned()).unwrap_or(first);
    GroupedOrder { sort, reversed: prefs.get(&reversed_key).is_some_and(|v| v == "1") }
}

/// The order after `picked` is tapped in `order`: the same order turns around, another starts its own way.
#[cfg_attr(feature = "ffi", uniffi::export)]
pub fn grouped_order_picked(order: GroupedOrder, picked: GroupedSort) -> GroupedOrder {
    let reversed = picked == order.sort && !order.reversed;
    GroupedOrder { sort: picked, reversed }
}

/// The list settings that remember `view`'s `order`.
#[cfg_attr(feature = "ffi", uniffi::export)]
pub fn grouped_order_kept(view: SongsView, order: &GroupedOrder) -> Vec<ListPref> {
    let (sort_key, reversed_key) = keys(view);
    vec![ListPref { key: sort_key, value: order.sort.name() }, ListPref { key: reversed_key, value: if order.reversed { "1" } else { "0" }.into() }]
}

/// A genre's or a decade's page held for its life: its songs, how they group, and which of its songs are
/// each album's and each artist's, so a view is ordered and narrowed without asking again.
#[cfg_attr(feature = "ffi", derive(uniffi::Object))]
pub struct GroupedPage {
    pub songs: Vec<Song>,
    pub groups: SongGroups,
    album_songs: Vec<Vec<usize>>,
    artist_songs: Vec<Vec<usize>>,
}

impl GroupedPage {
    /// The page of `songs` grouped as `groups` (`Core::song_groups`).
    pub fn of(songs: Vec<Song>, groups: SongGroups) -> Self {
        let mut album_songs = vec![Vec::new(); groups.albums.len()];
        let mut artist_songs = vec![Vec::new(); groups.artists.len()];
        let albums: HashMap<ItemKey, usize> = groups.albums.iter().enumerate().map(|(i, a)| (a.key(), i)).collect();
        let artists: HashMap<ItemKey, usize> = groups.artists.iter().enumerate().map(|(i, a)| (a.artist.key(), i)).collect();
        for (at, song) in songs.iter().enumerate() {
            if let Some(id) = song.album_id.clone().filter(|id| !id.is_empty()) {
                if let Some(&i) = albums.get(&ItemKey { source: song.source.clone(), id }) {
                    album_songs[i].push(at);
                }
            }
            if let Some(id) = song.artist_id.clone().filter(|id| !id.is_empty()) {
                if let Some(&i) = artists.get(&ItemKey { source: song.source.clone(), id }) {
                    artist_songs[i].push(at);
                }
            }
        }
        GroupedPage { songs, groups, album_songs, artist_songs }
    }

    /// Whether song `at` is one `filter` keeps: as the index's songs list narrows.
    fn keeps_song(&self, at: usize, favorites: bool, filter: &LibraryFilter) -> bool {
        let s = &self.songs[at];
        (!favorites || s.starred)
            && filter.genre.as_ref().is_none_or(|g| song_genres(s).any(|sg| sg.eq_ignore_ascii_case(g)))
            && (filter.year_to == 0 || (filter.year_from..=filter.year_to).contains(&s.year))
            && filter.grouping.as_ref().is_none_or(|g| s.grouping.as_deref().is_some_and(|sg| sg.eq_ignore_ascii_case(g)))
            && filter.mood.as_ref().is_none_or(|m| s.moods.iter().any(|sm| sm.eq_ignore_ascii_case(m)))
    }

    /// Whether album `i` is one `filter` keeps: as the index's albums list narrows, its grouping and mood
    /// found on the album or on any of its songs here.
    fn keeps_album(&self, i: usize, favorites: bool, filter: &LibraryFilter) -> bool {
        let a = &self.groups.albums[i];
        let songs = || self.album_songs[i].iter().map(|&at| &self.songs[at]);
        (!favorites || a.starred)
            && filter.genre.as_ref().is_none_or(|g| a.genre.as_deref().is_some_and(|ag| ag.eq_ignore_ascii_case(g)))
            && (filter.year_to == 0 || (filter.year_from..=filter.year_to).contains(&a.year))
            && filter.grouping.as_ref().is_none_or(|g| {
                a.grouping.as_deref().is_some_and(|ag| ag.eq_ignore_ascii_case(g)) || songs().any(|s| s.grouping.as_deref().is_some_and(|sg| sg.eq_ignore_ascii_case(g)))
            })
            && filter.mood.as_ref().is_none_or(|m| a.moods.iter().chain(songs().flat_map(|s| s.moods.iter())).any(|am| am.eq_ignore_ascii_case(m)))
            && filter.compilation.is_none_or(|c| a.is_compilation == c)
            && filter.release_type.as_ref().is_none_or(|t| album_is_of_type(a, t))
    }
}

#[cfg_attr(feature = "ffi", uniffi::export)]
impl GroupedPage {
    #[cfg_attr(feature = "ffi", uniffi::constructor)]
    pub fn new(songs: Vec<Song>, groups: SongGroups) -> Arc<Self> {
        Arc::new(Self::of(songs, groups))
    }

    pub fn songs(&self) -> Vec<Song> {
        self.songs.clone()
    }

    pub fn groups(&self) -> SongGroups {
        self.groups.clone()
    }

    /// The rows `view` shows as `ask` has it: places in [`Self::songs`], the groups' `albums` or their
    /// `artists`. An artist stays while one of their songs here does: the filter's tags are their songs'.
    pub fn rows(&self, view: SongsView, ask: GroupedAsk) -> Vec<u32> {
        let find = Find::new(&ask.find);
        let mut rows: Vec<usize> = match view {
            SongsView::Songs => (0..self.songs.len()).filter(|&at| self.keeps_song(at, ask.favorites, &ask.filter) && find.keeps_song(&self.songs[at])).collect(),
            SongsView::Albums => (0..self.groups.albums.len())
                .filter(|&i| self.keeps_album(i, ask.favorites, &ask.filter) && find.keeps(&[&self.groups.albums[i].name, &self.groups.albums[i].artist]))
                .collect(),
            SongsView::Artists => (0..self.groups.artists.len())
                .filter(|&i| {
                    let a = &self.groups.artists[i].artist;
                    (!ask.favorites || a.starred) && find.keeps(&[&a.name]) && (ask.filter.is_empty() || self.artist_songs[i].iter().any(|&at| self.keeps_song(at, false, &ask.filter)))
                })
                .collect(),
        };
        // Stable: rows alike in the order stay as the page has them.
        match &ask.order.sort {
            GroupedSort::Album { sort } => {
                if let Some(cmp) = crate::merged::album_order(*sort) {
                    rows.sort_by(|&x, &y| cmp(&self.groups.albums[x], &self.groups.albums[y]));
                }
            }
            GroupedSort::Artist { sort } => {
                let artists = &self.groups.artists;
                match sort {
                    SongArtistSort::MostSongs => rows.sort_by(|&x, &y| artists[y].songs.cmp(&artists[x].songs).then_with(|| by_name(&artists[x].artist, &artists[y].artist))),
                    SongArtistSort::ByName => rows.sort_by(|&x, &y| by_name(&artists[x].artist, &artists[y].artist)),
                }
            }
            GroupedSort::Song { name } => rows.sort_by(|&x, &y| song_order(name, &self.songs[x], &self.songs[y])),
        }
        if ask.order.reversed {
            rows.reverse();
        }
        rows.into_iter().map(|i| i as u32).collect()
    }

    /// What `view`'s Filter offers: the tags its items carry, as the Library's facets are the index's.
    pub fn facets(&self, view: SongsView) -> LibraryFacets {
        let songs = &self.songs;
        let albums = &self.groups.albums;
        let mut genres: Vec<String> = Vec::new();
        let mut years: Vec<u32> = Vec::new();
        let mut groupings: Vec<String> = Vec::new();
        let mut moods: Vec<String> = Vec::new();
        let add = |list: &mut Vec<String>, v: &str| {
            let v = v.trim();
            if !v.is_empty() && !list.iter().any(|x| x.eq_ignore_ascii_case(v)) {
                list.push(v.to_string());
            }
        };
        if view == SongsView::Albums {
            for a in albums {
                a.genre.as_deref().into_iter().for_each(|g| add(&mut genres, g));
                if a.year > 0 && !years.contains(&a.year) {
                    years.push(a.year);
                }
                a.grouping.as_deref().into_iter().for_each(|g| add(&mut groupings, g));
                a.moods.iter().for_each(|m| add(&mut moods, m));
            }
            // An album's grouping and moods are its songs' too.
            for (i, _) in albums.iter().enumerate() {
                for &at in &self.album_songs[i] {
                    songs[at].grouping.as_deref().into_iter().for_each(|g| add(&mut groupings, g));
                    songs[at].moods.iter().for_each(|m| add(&mut moods, m));
                }
            }
        } else {
            for s in songs {
                song_genres(s).for_each(|g| add(&mut genres, g));
                if s.year > 0 && !years.contains(&s.year) {
                    years.push(s.year);
                }
                s.grouping.as_deref().into_iter().for_each(|g| add(&mut groupings, g));
                s.moods.iter().for_each(|m| add(&mut moods, m));
            }
        }
        for list in [&mut genres, &mut groupings, &mut moods] {
            list.sort_by(|a, b| nori_db::natural_cmp(a, b));
        }
        years.sort_unstable_by(|a, b| b.cmp(a));
        let (release_types, has_compilations) = if view == SongsView::Albums {
            let has = albums.iter().any(|a| a.is_compilation);
            let raw: Vec<String> = albums.iter().map(|a| a.release_types.join("\u{1e}")).collect();
            let mut types = canonical_release_types(&raw);
            if has && !types.iter().any(|t| t.eq_ignore_ascii_case("Compilation")) {
                types.push("Compilation".into());
                crate::browse::sort_release_types(&mut types);
            }
            (types, has)
        } else {
            (Vec::new(), false)
        };
        LibraryFacets { genres, years, groupings, moods, release_types, has_compilations }
    }
}

/// A song's genres: every one it names, else the one.
fn song_genres(s: &Song) -> impl Iterator<Item = &str> {
    let all: Vec<&str> = if s.genres.is_empty() { s.genre.as_deref().into_iter().collect() } else { s.genres.iter().map(String::as_str).collect() };
    all.into_iter()
}

/// Whether album `a` is of release type `t`, as the index's albums filter has it: an untyped album is an
/// Album unless a compilation, a compilation is one whatever its types say.
fn album_is_of_type(a: &Album, t: &str) -> bool {
    let tokens = split_unique_tokens(&[a.release_types.join("\u{1e}")]);
    let typed = tokens.iter().any(|x| x.eq_ignore_ascii_case(t));
    if t.eq_ignore_ascii_case("Album") {
        typed || (tokens.is_empty() && !a.is_compilation)
    } else if t.eq_ignore_ascii_case("Compilation") {
        typed || a.is_compilation
    } else {
        typed
    }
}

fn by_name(a: &Artist, b: &Artist) -> Ordering {
    nori_db::natural_cmp(&a.name, &b.name)
}

/// Two songs in the songs list's order `name` ([`SONG_SORTS`]), each in its own way: names from A, the
/// rest from the most (the newest, the longest); a song never played after those played.
fn song_order(name: &str, a: &Song, b: &Song) -> Ordering {
    let place = |s: &Song| (s.disc_number, s.track);
    let by_album = |a: &Song, b: &Song| nori_db::natural_cmp(&a.album, &b.album).then_with(|| place(a).cmp(&place(b)));
    match name {
        "TITLE" => nori_db::natural_cmp(&a.title, &b.title),
        "ARTIST" => nori_db::natural_cmp(&a.artist, &b.artist).then_with(|| by_album(a, b)),
        "ALBUM" => by_album(a, b),
        "YEAR" => b.year.cmp(&a.year).then_with(|| by_album(a, b)),
        "ADDED" => b.created.cmp(&a.created),
        "RECENT" => match (&a.played, &b.played) {
            (Some(x), Some(y)) => y.cmp(x),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => Ordering::Equal,
        },
        "PLAYS" => b.play_count.cmp(&a.play_count),
        "LONGEST" => b.duration.cmp(&a.duration),
        _ => Ordering::Equal,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song(id: &str, title: &str, artist: &str, album: &str, year: u32, genres: &[&str]) -> Song {
        Song {
            id: id.into(),
            title: title.into(),
            artist: artist.into(),
            artist_id: Some(format!("ar-{artist}")),
            album: album.into(),
            album_id: Some(format!("al-{album}")),
            year,
            genres: genres.iter().map(|g| g.to_string()).collect(),
            duration: 100,
            ..Default::default()
        }
    }

    fn page() -> GroupedPage {
        let mut songs = vec![
            song("1", "Blue", "Miles", "Kind", 1959, &["Jazz"]),
            song("2", "So What", "Miles", "Kind", 1959, &["Jazz", "Modal"]),
            song("3", "Naima", "Coltrane", "Giant", 1960, &["Jazz"]),
            song("4", "Alone", "Bill", "Waltz", 1961, &["Jazz"]),
        ];
        songs[2].starred = true;
        songs[3].moods = vec!["Calm".into()];
        let mut groups = crate::pages::song_groups(&songs);
        groups.albums[1].starred = true;
        groups.albums[2].release_types = vec!["live".into()];
        GroupedPage::of(songs, groups)
    }

    fn ask(sort: GroupedSort) -> GroupedAsk {
        GroupedAsk { order: GroupedOrder { sort, reversed: false }, favorites: false, filter: LibraryFilter::default(), find: String::new() }
    }

    #[test]
    fn each_view_orders_as_picked() {
        let p = page();
        let album = |sort| ask(GroupedSort::Album { sort });
        assert_eq!(p.rows(SongsView::Albums, album(AlbumSort::ByArtist)), [2, 1, 0], "Bill, Coltrane, Miles");
        assert_eq!(p.rows(SongsView::Albums, album(AlbumSort::ByYear)), [2, 1, 0], "the newest first");
        let mut turned = album(AlbumSort::ByName);
        turned.order.reversed = true;
        assert_eq!(p.rows(SongsView::Albums, turned), [2, 0, 1], "Waltz, Kind, Giant");
        let artists = |sort| ask(GroupedSort::Artist { sort });
        assert_eq!(p.rows(SongsView::Artists, artists(SongArtistSort::MostSongs)), [0, 2, 1], "Miles has two, then by name");
        assert_eq!(p.rows(SongsView::Artists, artists(SongArtistSort::ByName)), [2, 1, 0]);
        let songs = |name: &str| ask(GroupedSort::Song { name: name.into() });
        assert_eq!(p.rows(SongsView::Songs, songs("TITLE")), [3, 0, 2, 1]);
        assert_eq!(p.rows(SongsView::Songs, songs("ARTIST")), [3, 2, 0, 1]);
    }

    #[test]
    fn each_view_narrows_as_the_librarys_lists_do() {
        let p = page();
        let mut favorites = ask(GroupedSort::Song { name: "TITLE".into() });
        favorites.favorites = true;
        assert_eq!(p.rows(SongsView::Songs, favorites.clone()), [2]);
        assert_eq!(p.rows(SongsView::Albums, GroupedAsk { order: GroupedOrder { sort: GroupedSort::Album { sort: AlbumSort::ByName }, reversed: false }, ..favorites }), [1]);
        let mut modal = ask(GroupedSort::Song { name: "TITLE".into() });
        modal.filter.genre = Some("modal".into());
        assert_eq!(p.rows(SongsView::Songs, modal.clone()), [1], "any of a song's genres");
        assert_eq!(p.rows(SongsView::Artists, GroupedAsk { order: GroupedOrder { sort: GroupedSort::Artist { sort: SongArtistSort::ByName }, reversed: false }, ..modal }), [0], "an artist with such a song");
        let mut calm = ask(GroupedSort::Album { sort: AlbumSort::ByName });
        calm.filter.mood = Some("calm".into());
        assert_eq!(p.rows(SongsView::Albums, calm), [2], "an album's mood is its songs' too");
        let mut live = ask(GroupedSort::Album { sort: AlbumSort::ByName });
        live.filter.release_type = Some("Live".into());
        assert_eq!(p.rows(SongsView::Albums, live.clone()), [2]);
        live.filter.release_type = Some("Album".into());
        assert_eq!(p.rows(SongsView::Albums, live), [1, 0], "an untyped album is an Album");
        let mut years = ask(GroupedSort::Song { name: "TITLE".into() });
        years.filter.year_from = 1960;
        years.filter.year_to = 1969;
        years.find = "a".into();
        assert_eq!(p.rows(SongsView::Songs, years), [3, 2], "Alone and Naima: the sixties, with an a");
    }

    #[test]
    fn the_filter_offers_what_the_page_carries() {
        let p = page();
        let songs = p.facets(SongsView::Songs);
        assert_eq!((songs.genres.as_slice(), songs.years.as_slice(), songs.moods.as_slice()), (&["Jazz".to_string(), "Modal".into()][..], &[1961, 1960, 1959][..], &["Calm".to_string()][..]));
        let albums = p.facets(SongsView::Albums);
        assert_eq!((albums.release_types.as_slice(), albums.moods.as_slice()), (&["Live".to_string()][..], &["Calm".to_string()][..]));
    }

    #[test]
    fn an_order_is_kept_per_view_and_turns_when_picked_again() {
        let none = HashMap::new();
        assert_eq!(grouped_order_saved(none.clone(), SongsView::Albums).sort, GroupedSort::Album { sort: AlbumSort::ByArtist });
        assert_eq!(grouped_order_saved(none.clone(), SongsView::Artists).sort, GroupedSort::Artist { sort: SongArtistSort::MostSongs });
        assert_eq!(grouped_order_saved(none, SongsView::Songs).sort, GroupedSort::Song { name: "ARTIST".into() });
        let year = GroupedSort::Album { sort: AlbumSort::ByYear };
        let picked = grouped_order_picked(grouped_order_saved(HashMap::new(), SongsView::Albums), year.clone());
        assert_eq!(picked, GroupedOrder { sort: year.clone(), reversed: false });
        let again = grouped_order_picked(picked, year.clone());
        assert!(again.reversed);
        assert_eq!(grouped_order_way(&again), SortDirection::Ascending, "the oldest first");
        let prefs: HashMap<String, String> = grouped_order_kept(SongsView::Albums, &again).into_iter().map(|p| (p.key, p.value)).collect();
        assert_eq!(grouped_order_saved(prefs.clone(), SongsView::Albums), again);
        assert_eq!(grouped_order_saved(prefs, SongsView::Songs).sort, GroupedSort::Song { name: "ARTIST".into() }, "each view its own");
    }
}
