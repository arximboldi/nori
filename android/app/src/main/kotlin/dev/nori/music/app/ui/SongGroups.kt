package dev.nori.music.app.ui

import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import dev.nori.music.app.vm.CardItem
import dev.nori.music.ffi.library.SongArtist
import dev.nori.music.ffi.library.SongGroups
import dev.nori.music.ffi.library.SongsView

/*
 * A genre's or a decade's page shows its songs by album, under a shelf of their artists, or as songs
 * (`browse::SongsView`): the core groups them (`Core::song_groups`) and keeps the choice. Play and Shuffle
 * play every song whatever the view; an album card opens the whole album, an artist the whole artist.
 */

/**
 * The page's two views as the pills of its list head: each says how many it holds ("48 albums",
 * "312 songs"), the one shown raised. They are the list's caption, so the head keeps its height.
 */
@Composable
internal fun SongsViewPills(views: List<SongsView>, shown: SongsView, groups: SongGroups, onPick: (SongsView) -> Unit) {
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
        for (view in views) {
            val label = remember(view, groups) {
                when (view) {
                    SongsView.ALBUMS -> say.albums(groups.albums.size)
                    SongsView.SONGS -> say.songs(groups.songs.toInt())
                }
            }
            BarPill(view == shown, { onPick(view) }, Modifier.semantics { role = Role.Tab; selected = view == shown }) { Text(label, style = BAR_TEXT, maxLines = 1) }
        }
    }
}

/** Where an artist of the shelf stands: a little under a search's artists, so the shelf reads as one that scrolls. */
private val SHELF_ARTIST = 96.dp

/**
 * The Albums view of a page's songs: their artists' shelf, whose title opens them all ([onArtists]), the
 * albums two across, and a row for the songs on no album, which shows them in the Songs view ([onLoose]).
 */
internal fun LazyListScope.songGroupItems(groups: SongGroups, cover: (String?, Int) -> String?, onArtists: () -> Unit, onLoose: () -> Unit) {
    if (groups.artists.isNotEmpty()) item(key = "artists", contentType = "artists") {
        val nav = LocalNav.current
        val cardMenu = LocalCardMenu.current
        // The grid's rows keep half their gap above them: the rest of a section's room is the shelf's.
        Column(itemMotion().padding(bottom = 10.dp)) {
            SectionTitle(say.artists, onMore = onArtists)
            LazyRow(
                Modifier.remoteRestores().bleedsToEdges(), rememberShelfState(groups.artists.firstOrNull()?.artist?.id),
                contentPadding = edgePadding(horizontal = Space.gutter), horizontalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                items(groups.artists, key = { it.artist.rowKey }, contentType = { "artist" }) { a ->
                    val artist = a.artist
                    ArtistCard(
                        artist.name, remember(a.songs) { say.songs(a.songs.toInt()) }, cover(artist.coverArt, CoverSize.ROW), SHELF_ARTIST,
                        onClick = { nav.artist(artist.id, artist) }, modifier = itemMotion(), remote = artist.isExternal,
                        onLongClick = { cardMenu(CardItem.OfArtist(artist)) }, mark = artist.source,
                    )
                }
            }
        }
    }
    items(groups.albums.chunked(2), key = { "albums-" + it.first().rowKey }, contentType = { "albums" }) { row ->
        val nav = LocalNav.current
        Row(itemMotion().fillMaxWidth().padding(horizontal = Space.gutter, vertical = GRID_GAP / 2), horizontalArrangement = Arrangement.spacedBy(GRID_GAP)) {
            row.forEach { album -> AlbumCard(album, cover(album.coverArt, CoverSize.CARD), PRINT, { nav.album(album.id, album) }, Modifier.weight(1f), fill = true) }
            if (row.size == 1) Spacer(Modifier.weight(1f))
        }
    }
    if (groups.loose > 0u) item(key = "loose", contentType = "loose") {
        NavRow(say.songsWithoutAlbum, onLoose, itemMotion().padding(top = 8.dp), trailing = "${groups.loose}", chevron = true)
    }
}

/**
 * Every artist of a page's songs, A–Z, each with how many of the songs are theirs: the shelf's title
 * opened ([songGroupItems]). Find narrows them by name.
 */
@Composable
internal fun SongArtistsList(artists: List<SongArtist>, cover: (String?) -> String?) {
    val nav = LocalNav.current
    val cardMenu = LocalCardMenu.current
    var find by rememberSaveable { mutableStateOf("") }
    val named = remember(artists) { dev.nori.music.ffi.library.songArtistsByName(artists) }
    val index = remember(named) { dev.nori.music.ffi.library.TextIndex(named.map { listOf(it.artist.name) }) }
    val shown = remember(index, find) { if (find.isBlank()) named else index.view(find).rows.map { named[it.toInt()] } }
    val scroll = rememberLazyListState()
    Column {
        LargeTitle(say.artists)
        if (named.size > 1) SearchField(find, { find = it }, say.filter, Modifier.padding(horizontal = Space.gutter, vertical = 4.dp))
        LazyColumn(Modifier.remoteRestores().fadesUnderTitle(scroll), scroll, contentPadding = PaddingValues(bottom = LocalChromeInset.current)) {
            if (shown.isEmpty()) item(key = "none") { EmptyNote(say.nothingMatches, icon = Iconoir.Search) }
            items(shown, key = { it.artist.rowKey }, contentType = { "artist" }) { a ->
                val artist = a.artist
                Column(itemMotion()) {
                    Row(
                        Modifier.fillMaxWidth()
                            .combinedClickable(onClick = { nav.artist(artist.id, artist) }, onLongClick = { cardMenu(CardItem.OfArtist(artist)) })
                            .padding(horizontal = Space.gutter, vertical = 7.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Cover(cover(artist.coverArt), 48.dp, radius = 24.dp, mark = artist.source)
                        Column(Modifier.padding(start = 12.dp)) {
                            RemoteLine(artist.name, artist.isExternal, MaterialTheme.typography.bodyLarge, color = MaterialTheme.colorScheme.onSurface)
                            Text(remember(a.songs) { say.songs(a.songs.toInt()) }, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                    }
                    Hairline(startIndent = Space.gutter + 60.dp, endIndent = Space.gutter)
                }
            }
        }
    }
}
