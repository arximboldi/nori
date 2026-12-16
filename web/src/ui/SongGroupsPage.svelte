<script lang="ts">
  // A genre's or a decade's page (Genre, Decade), as Android's: its songs by album under a shelf of their
  // artists, or as songs (the core's `SongsView`). The two views are pills over them, each saying how many it
  // holds, the one shown raised; one choice for every such page, kept by the core (`songs_view`). Songs on no
  // album have no page view of their own: a row under the albums shows them in the Songs view. A page whose
  // songs are on no album has no pills, only its songs. Play, Shuffle and ⋯ take every song in either view
  // (`kind`, `id`: where they play from). While it reads, the view it was left in sketches.
  import { ask, read } from "../rpc";
  import { addToPlaylist } from "../state/menus";
  import { reading } from "../state/library.svelte";
  import { player } from "../state/player.svelte";
  import type { GroupedSongs, SongsView } from "../state/types";
  import { W } from "../words";
  import Cards from "./Cards.svelte";
  import Icon from "./Icon.svelte";
  import Page from "./Page.svelte";
  import SectionTitle from "./SectionTitle.svelte";
  import SongList from "./SongList.svelte";

  let { top, title, asks, kind, id, artistsHref }: { top: string; title: string; asks: () => Record<string, unknown>; kind: string; id: string; /** The page of every artist of the songs. */ artistsHref: string } = $props();
  // The page's name for a check: it does not change while the page is shown.
  // svelte-ignore state_referenced_locally
  const page = reading(top, () => asks(), (asked) => read<GroupedSongs>(asked));
  /** The view these pages were left in; unknown until the worker says. */
  let saved = $state<SongsView>();
  void ask<SongsView>("songs_view").then((v) => (saved = v));
  async function pick(view: SongsView) {
    saved = view;
    saved = await ask<SongsView>("songs_view", view);
  }
  const songs = $derived(page.data?.songs ?? []);
  // As the core's `songs_view_shown`: the view left where the page offers it, else its songs.
  const shown = $derived<SongsView>(saved && page.data?.views.includes(saved) ? saved : "songs");
  const count = (view: SongsView) => (view === "albums" ? W.albumCount(page.data?.albums.length ?? 0) : W.songCount(page.data?.songCount ?? 0));
</script>

<Page {title} back sketch={saved === "songs" ? "Songs" : "Grouped"} known ready={!!page.data && !!saved} error={page.error}>
  {#snippet head()}
    <div class="actions">
      <button class="pill small" onclick={() => void player.play(songs, 0, false, kind, id)}><Icon name="play-solid" />{W.play}</button>
      <button class="pill small quiet" onclick={() => void player.play(songs, 0, true, kind, id)}><Icon name="shuffle" />{W.shuffle}</button>
      <span class="grow"></span>
      <!-- Its songs into a playlist, a new one or another, as an album's ⋯ offers. -->
      <button class="glyph" aria-label={W.more} title={W.more} onclick={() => void addToPlaylist(songs)}><Icon name="more-horiz" /></button>
    </div>
  {/snippet}
  {#if page.data?.views.length}
    <div class="views" role="tablist" aria-label={title}>
      {#each page.data.views as v (v)}<button class="chip" class:on={v === shown} role="tab" aria-selected={v === shown} data-view={v} onclick={() => void pick(v)}>{count(v)}</button>{/each}
    </div>
  {/if}
  {#if page.data && shown === "albums"}
    {@const { albums, artists, loose } = page.data}
    {#if artists.length}
      <section class="artists">
        <SectionTitle title={W.artists} href={artistsHref} />
        <Cards artists={artists.map((a) => a.artist)} artistSub={(_, at) => W.songCount(artists[at].songs)} row />
      </section>
    {/if}
    <div class="albums"><Cards {albums} /></div>
    {#if loose}
      <button class="loose" onclick={() => void pick("songs")}><span class="clip">{W.songsWithoutAlbum}</span><span class="count">{loose}</span><Icon name="nav-arrow-right" /></button>
    {/if}
  {:else}
    <SongList {songs} {kind} {id} />
  {/if}
</Page>

<style>
  .actions {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .grow {
    flex: 1;
  }
  /* As the order bar over the Songs page's list: the room under it as under a page's head. */
  .views {
    display: flex;
    gap: 8px;
    margin: 0 0 8px;
  }
  .views .chip {
    cursor: pointer;
  }
  .views .chip:not(.on):hover {
    color: var(--ink);
  }
  /* The shelf's title sits where the views leave off, not a section's room under them. */
  .artists :global(.section-title) {
    padding-top: var(--gap-row);
  }
  .albums {
    margin-top: var(--gap-section);
  }
  /* As AlbumGrid's artist name: the words, how many at the end, quiet, and the way on. */
  .loose {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    margin-top: var(--gap-section);
    padding: 12px 0;
    border-top: var(--hairline) solid var(--hair);
    font-size: 16px;
    line-height: 21px;
    text-align: start;
  }
  .loose .clip {
    flex: 1;
    min-width: 0;
  }
  .loose .count {
    color: var(--ink2);
    font-size: 14px;
    font-variant-numeric: tabular-nums;
  }
  .loose :global(.icon) {
    width: 20px;
    height: 20px;
    color: var(--ink2);
  }
  .loose:hover .clip {
    text-decoration: underline;
  }
</style>
