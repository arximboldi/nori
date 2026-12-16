package dev.nori.music.app.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.nori.music.app.vm.ActionsViewModel
import dev.nori.music.app.vm.CardItem
import dev.nori.music.app.vm.GroupedViewModel
import dev.nori.music.app.vm.emptyLibraryFilter
import dev.nori.music.ffi.library.GroupedAsk
import dev.nori.music.ffi.library.LibraryFacets
import dev.nori.music.ffi.library.SongArtist
import dev.nori.music.ffi.library.SongGroups
import dev.nori.music.ffi.library.SongsView
import dev.nori.music.ffi.model.Album
import dev.nori.music.ffi.model.PageOrigin
import dev.nori.music.ffi.model.Song

/*
 * A genre's or a decade's page: its picture the covers of its biggest albums, and its songs shown by album,
 * by artist or as songs (`browse::SongsView`), each view with the Library's bar. The core groups the songs
 * (`Core::song_groups`), orders and narrows each view (`GroupedPage::rows`) and keeps the choices. Play and
 * Shuffle play every song whatever the view; an album opens the whole album, an artist the whole artist.
 */

/**
 * A genre's or a decade's page titled [title]: [vm] reads it, [from] is the queue its songs start, and
 * [afterPlay] stands after Play with the page's songs.
 */
@Composable
internal fun GroupedScreen(title: String, from: PageOrigin, actions: ActionsViewModel, vm: GroupedViewModel, afterPlay: @Composable RowScope.(List<Song>) -> Unit = {}) {
    val load by vm.ui.collectAsStateWithLifecycle()
    val saved by vm.view.collectAsStateWithLifecycle()
    val asks by vm.asks.collectAsStateWithLifecycle()
    val shown by vm.shown.collectAsStateWithLifecycle()
    val list = rememberSongListState(actions)
    val rules = LocalRules.current
    var filterOpen by remember { mutableStateOf(false) }
    val reading = if (saved == SongsView.SONGS) dev.nori.music.ffi.library.Reading.MIX else dev.nori.music.ffi.library.Reading.GROUPED
    LoadBox(load, sketch = { PageSketch(reading) }) { page ->
        val groups = page.groups
        val views = remember(groups) { dev.nori.music.ffi.library.songsViews(groups) }
        // Until the rows of a change are worked out, the view and rows it shows are those of the last.
        val now = shown
        val view = now?.view ?: remember(saved, groups) { dev.nori.music.ffi.library.songsViewShown(saved, groups) }
        val ask = asks.getValue(view)
        val rows = now?.rows?.takeIf { now.view == view }
        val songs = remember(page, rows, view) { if (view == SongsView.SONGS && rows != null) rows.map { page.songs[it.toInt()] } else page.songs }
        val whole = rememberPageWhole(songs, list.downloaded)
        val sealed = rememberSealed(songs, actions)
        val covers = remember(groups) { groups.covers.mapNotNull { vm.cover(it, CoverSize.FULL) } }
        SongListPage(
            title, page.songs, list.downloaded, from, actions,
            mosaic = covers,
            afterPlay = { afterPlay(page.songs) },
            headLead = if (views.isEmpty()) null else { { SongsViewPills(views, view, groups, vm::pickView) } },
        ) {
            item(key = "bar", contentType = "bar") { GroupedBar(view, ask, now?.facets, vm) { filterOpen = true } }
            val filtered = ask.favorites || ask.find.isNotBlank() || !dev.nori.music.ffi.library.libraryFilterEmpty(ask.filter)
            if (rows != null && rows.isEmpty() && filtered) item(key = "none") { EmptyNote(say.nothingMatchesFilter, icon = Iconoir.FilterList) }
            when (view) {
                SongsView.ALBUMS -> {
                    albumItems(rows.orEmpty().map { groups.albums[it.toInt()] }) { vm.cover(it, CoverSize.CARD) }
                    if (groups.loose > 0u && !filtered) item(key = "loose", contentType = "loose") {
                        NavRow(say.songsWithoutAlbum, { vm.pickView(SongsView.SONGS) }, itemMotion().padding(top = 8.dp), trailing = "${groups.loose}", chevron = true)
                    }
                }
                SongsView.ARTISTS -> artistItems(rows.orEmpty().map { groups.artists[it.toInt()] }) { vm.cover(it, CoverSize.ROW) }
                SongsView.SONGS -> if (rows != null) songRows(sealed, actions, list, cover = { vm.cover(it.coverArt, CoverSize.ROW) }, from = from, pageWhole = whole)
            }
        }
        val facets = now?.facets
        FilterSheet(
            filterOpen, albums = view == SongsView.ALBUMS, facets = facets?.takeIf { !dev.nori.music.ffi.library.libraryFacetsEmpty(it) }, filter = ask.filter,
            onChange = { vm.setFilter(view, it) }, onClear = { vm.setFilter(view, emptyLibraryFilter()) }, onDismiss = { filterOpen = false },
            favorites = ask.favorites.takeIf { rules.stars }, onFavorites = { vm.setFavorites(view, it) },
        )
    }
}

/**
 * The page's views as the pills of its list head: each says how many it holds ("48 albums", "12 artists",
 * "312 songs"), the one shown raised. They are the list's caption, so the head keeps its height.
 */
@Composable
internal fun SongsViewPills(views: List<SongsView>, shown: SongsView, groups: SongGroups, onPick: (SongsView) -> Unit) {
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
        for (view in views) {
            val label = remember(view, groups) {
                when (view) {
                    SongsView.ALBUMS -> say.albums(groups.albums.size)
                    SongsView.ARTISTS -> say.artistCount(groups.artists.size)
                    SongsView.SONGS -> say.songs(groups.songs.toInt())
                }
            }
            BarPill(view == shown, { onPick(view) }, Modifier.semantics { role = Role.Tab; selected = view == shown }) { Text(label, style = BAR_TEXT, maxLines = 1) }
        }
    }
}

/** The shown view's bar, the Library lists' own: its order, the Filter (Favorites and the page's tags) and Find. */
@Composable
private fun GroupedBar(view: SongsView, ask: GroupedAsk, facets: LibraryFacets?, vm: GroupedViewModel, onFilter: () -> Unit) {
    val rules = LocalRules.current
    val sorts = remember(view) { dev.nori.music.ffi.library.groupedSorts(view) }
    val names = remember(sorts) { sorts.map(say::groupedSort) }
    val tagged = facets?.let { !dev.nori.music.ffi.library.libraryFacetsEmpty(it) } == true || !dev.nori.music.ffi.library.libraryFilterEmpty(ask.filter)
    ListBar(
        names, sorts.indexOf(ask.order.sort).coerceAtLeast(0), dev.nori.music.ffi.library.groupedOrderWay(ask.order), { vm.pickOrder(view, sorts[it]) },
        shuffle = null,
        metaOffered = rules.stars || tagged,
        metaChips = filterChips(ask.filter, ask.favorites, say),
        onMetaOpen = onFilter,
        onMetaRemove = { if (it == FilterField.FAVORITES) vm.setFavorites(view, false) else vm.setFilter(view, removeFilterField(ask.filter, it)) },
        find = ask.find, onFind = { vm.setFind(view, it) },
    )
}

/** Albums two across, each opening the whole album. */
private fun LazyListScope.albumItems(albums: List<Album>, cover: (String?) -> String?) {
    items(albums.chunked(2), key = { "albums-" + it.first().rowKey }, contentType = { "albums" }) { row ->
        val nav = LocalNav.current
        Row(itemMotion().fillMaxWidth().padding(horizontal = Space.gutter, vertical = GRID_GAP / 2), horizontalArrangement = Arrangement.spacedBy(GRID_GAP)) {
            row.forEach { album -> AlbumCard(album, cover(album.coverArt), PRINT, { nav.album(album.id, album) }, Modifier.weight(1f), fill = true) }
            if (row.size == 1) Spacer(Modifier.weight(1f))
        }
    }
}

/** How many artists stand in a row of the Artists view: round prints about a search shelf's size on a phone. */
private const val ARTISTS_ACROSS = 3

/** Artists three across as round prints, each with how many of the page's songs are theirs, opening the whole artist. */
private fun LazyListScope.artistItems(artists: List<SongArtist>, cover: (String?) -> String?) {
    items(artists.chunked(ARTISTS_ACROSS), key = { "artists-" + it.first().artist.rowKey }, contentType = { "artists" }) { row ->
        val nav = LocalNav.current
        val cardMenu = LocalCardMenu.current
        Row(itemMotion().fillMaxWidth().padding(horizontal = Space.gutter, vertical = GRID_GAP / 2), horizontalArrangement = Arrangement.spacedBy(GRID_GAP)) {
            row.forEach { a ->
                val artist = a.artist
                BoxWithConstraints(Modifier.weight(1f), contentAlignment = Alignment.TopCenter) {
                    ArtistCard(
                        artist.name, remember(a.songs) { say.songs(a.songs.toInt()) }, cover(artist.coverArt), maxWidth,
                        onClick = { nav.artist(artist.id, artist) }, remote = artist.isExternal,
                        onLongClick = { cardMenu(CardItem.OfArtist(artist)) }, mark = artist.source,
                    )
                }
            }
            repeat(ARTISTS_ACROSS - row.size) { Box(Modifier.weight(1f)) }
        }
    }
}
