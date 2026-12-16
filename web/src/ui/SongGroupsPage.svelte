<script lang="ts">
  // A genre's or a decade's page (Genre, Decade), as Android's: under its head (the cover of its album with the
  // most songs, its name, Play, Shuffle and ⋯, which take every song of the page), its views as pills, each
  // saying how many it holds, the one shown raised (the core's `SongsView`: one choice for every such page,
  // kept by the core, `songs_view`). Each view has the Library's list bar: its order (kept per view by the
  // core, `grouped_order`), the Filter (Favorites and the tags of the page's own items) and Find, the last two
  // the page's own. The Albums view is the albums' grid, with a row under it that shows the songs on no album
  // in the Songs view; the Artists view, every artist as a grid of round cards with how many of the songs are
  // theirs; the Songs view, the songs, a click playing them as shown. A page whose songs are on no album and
  // by no known artist has no pills, only its songs.
  //
  // The worker holds the page while it shows (`grouped_read`, closed with `grouped_close`) and answers each
  // view's rows (`grouped_rows`) and filter choices (`grouped_facets`) as places in it, so the songs do not
  // travel again for each key typed. A worker that took over no longer holds it: the page is read again.
  import { ask } from "../rpc";
  import { addToPlaylist } from "../state/menus";
  import { reading } from "../state/library.svelte";
  import { player } from "../state/player.svelte";
  import type { GroupedPage, LibraryFacets, LibraryFilter, SongsView } from "../state/types";
  import { ui } from "../state/ui.svelte";
  import { W } from "../words";
  import Cards from "./Cards.svelte";
  import FilterDialog, { filterChips, filterEmpty, NO_FACETS, removeFilterField } from "./FilterDialog.svelte";
  import FindField from "./FindField.svelte";
  import Hero from "./Hero.svelte";
  import Icon from "./Icon.svelte";
  import Page from "./Page.svelte";
  import SongList from "./SongList.svelte";

  let { top, title, asks, kind, id }: { top: string; title: string; asks: () => Record<string, unknown>; kind: string; id: string } = $props();

  /** Read again when the worker no longer holds the page. */
  let again = $state(0);
  // The page's name for a check: it does not change while the page is shown.
  // svelte-ignore state_referenced_locally
  const page = reading(top, () => ({ of: asks(), again }), async ({ of }) => JSON.parse(await ask<string>("grouped_read", JSON.stringify(of))) as GroupedPage);
  const data = $derived(page.data);
  // The worker lets go of a page once another read takes its place or the page goes.
  $effect(() => {
    const held = data?.page;
    if (held !== undefined) return () => void ask("grouped_close", held).catch(() => {});
  });

  /** The view these pages were left in; unknown until the worker says. */
  let saved = $state<SongsView>();
  void ask<SongsView>("songs_view").then((v) => (saved = v));
  async function pick(view: SongsView) {
    saved = view;
    saved = await ask<SongsView>("songs_view", view);
  }
  // As the core's `songs_view_shown`: the view left where the page offers it, else its songs.
  const shown = $derived<SongsView>(saved && data?.views.includes(saved) ? saved : "songs");
  const count = (view: SongsView) => (view === "albums" ? W.albumCount(data?.albums.length ?? 0) : view === "artists" ? W.artistCount(data?.artists.length ?? 0) : W.songCount(data?.songCount ?? 0));

  /** Each view's order as the core keeps it, read when the view first shows. */
  type Order = { name: string; reversed: boolean; way: string; all: string[] };
  let orders = $state<Partial<Record<SongsView, Order>>>({});
  $effect(() => {
    const view = shown;
    if (orders[view]) return;
    void ask<string>("grouped_order", view).then((o) => (orders[view] = JSON.parse(o)));
  });
  async function choose(view: SongsView, name: string) {
    orders[view] = JSON.parse(await ask<string>("grouped_order", view, name));
  }
  const labels: Record<SongsView, Record<string, string>> = { albums: W.albumSorts, artists: W.genreSorts, songs: W.songSorts };

  /** What each view keeps of the page: the favorites only, the filter and the text found. */
  type Narrowed = { favorites: boolean; filter: LibraryFilter; find: string };
  const narrowed = $state<Record<SongsView, Narrowed>>({
    albums: { favorites: false, filter: {}, find: "" },
    artists: { favorites: false, filter: {}, find: "" },
    songs: { favorites: false, filter: {}, find: "" },
  });
  const now = $derived(narrowed[shown]);
  const chips = $derived(filterChips(now.filter));
  const filtered = $derived(now.favorites || !filterEmpty(now.filter));
  let filterOpen = $state(false);

  /** The rows the view shows, as places in the page's songs, albums or artists, for the page and view asked. */
  let rows = $state.raw<{ page: number; view: SongsView; at: number[] }>();
  $effect(() => {
    const [held, view, order, { favorites, filter, find }] = [data?.page, shown, orders[shown], now];
    if (held === undefined || !order) return;
    const asked = JSON.stringify({ sort: order.name, reversed: order.reversed, favorites, filter, find });
    let gone = false;
    void ask<string>("grouped_rows", held, view, asked).then((r) => {
      if (gone) return;
      const at = JSON.parse(r) as number[] | null;
      if (at) rows = { page: held, view, at };
      else again++;
    }, (e) => !gone && ui.say(W.pageFailed(e)));
    return () => {
      gone = true;
    };
  });
  const at = $derived(rows && rows.page === data?.page && rows.view === shown ? rows.at : undefined);

  /** What the view's Filter offers: the tags of the page's own items, read as the view shows so the Filter
   * opens whole. */
  let facets = $state.raw<{ page: number; view: SongsView; of: LibraryFacets }>();
  $effect(() => {
    const [held, view] = [data?.page, shown];
    if (held === undefined || (facets?.page === held && facets.view === view)) return;
    void ask<string>("grouped_facets", held, view).then((f) => {
      const of = JSON.parse(f) as LibraryFacets | null;
      if (of) facets = { page: held, view, of };
    });
  });

  const songs = $derived(data?.songs ?? []);
  const shownSongs = $derived(shown === "songs" && at ? at.map((i) => songs[i]) : []);
  const shownAlbums = $derived(shown === "albums" && at && data ? at.map((i) => data.albums[i]) : []);
  const shownArtists = $derived(shown === "artists" && at && data ? at.map((i) => data.artists[i]) : []);
  const seconds = $derived(songs.reduce((n, s) => n + (s.duration ?? 0), 0));
  const order = $derived(orders[shown]);
</script>

<Page back sketch={saved === "songs" ? "Mix" : "Grouped"} ready={!!data && !!saved} error={page.error}>
  {#if data}
    <Hero cover={data.covers[0]} {title} label={songs.length ? W.listCaption(songs.length, seconds) : ""} playable={songs.length > 0} onplay={(shuffle) => void player.play(songs, 0, shuffle, kind, id)} lead={data.views.length ? views : undefined}>
      {#snippet actions()}
        <!-- Its songs into a playlist, a new one or another, as an album's ⋯ offers. -->
        {#if songs.length}<button class="glyph" aria-label={W.more} title={W.more} onclick={() => void addToPlaylist(songs)}><Icon name="more-horiz" /></button>{/if}
      {/snippet}
    </Hero>
    {#if order}
      <div class="bar">
        <button
          class="chip on order"
          aria-label="{W.sortBy} {labels[shown][order.name] ?? order.name}"
          onclick={(e) => ui.drop(e, order.all.map((s) => ({ label: labels[shown][s] ?? s, chosen: s === order.name, run: () => void choose(shown, s) })))}
        >
          {labels[shown][order.name] ?? order.name}
          {#if order.way === "up"}<Icon name="arrow-up" />{:else if order.way === "down"}<Icon name="arrow-down" />{/if}
          <Icon name="nav-arrow-down" />
        </button>
        <button class="chip filter" class:on={filtered} aria-pressed={filtered} onclick={() => (filterOpen = true)}>
          <Icon name="filter-list" />{W.filter}
        </button>
        {#if now.favorites}
          <button class="chip on active-filter" onclick={() => (now.favorites = false)}>
            <Icon name="sealed" />{W.favorites}<Icon name="xmark" />
          </button>
        {/if}
        {#each chips as c (c.field)}
          <button class="chip on active-filter" onclick={() => (now.filter = removeFilterField(now.filter, c.field))}>
            {c.label}<Icon name="xmark" />
          </button>
        {/each}
        <span class="grow"></span>
        <FindField bind:value={now.find} label={W.find} />
      </div>
    {/if}
    {#if at}
      {#if !at.length}
        <p class="empty">{#if now.find.trim()}<Icon name="search" />{W.nothingMatches(now.find.trim())}{:else}<Icon name="filter-list" />{W.nothingMatchesFilter}{/if}</p>
      {:else if shown === "albums"}
        <div class="albums"><Cards albums={shownAlbums} /></div>
      {:else if shown === "artists"}
        <div class="artists"><Cards artists={shownArtists.map((a) => a.artist)} artistSub={(_, i) => W.songCount(shownArtists[i].songs)} /></div>
      {:else}
        <SongList songs={shownSongs} {kind} {id} />
      {/if}
      {#if shown === "albums" && data.loose}
        <button class="loose" onclick={() => void pick("songs")}><span class="clip">{W.songsWithoutAlbum}</span><span class="count">{data.loose}</span><Icon name="nav-arrow-right" /></button>
      {/if}
    {/if}
  {/if}
  {#if filterOpen}
    <FilterDialog albums={shown === "albums"} facets={facets?.page === data?.page && facets?.view === shown ? facets.of : NO_FACETS} filter={now.filter} onchange={(next) => (now.filter = next)} favorites={now.favorites} onfavorites={(on) => (now.favorites = on)} close={() => (filterOpen = false)} />
  {/if}
</Page>

{#snippet views()}
  <div class="views" role="tablist" aria-label={title}>
    {#each data?.views ?? [] as v (v)}<button class="chip" class:on={v === shown} role="tab" aria-selected={v === shown} data-view={v} onclick={() => void pick(v)}>{count(v)}</button>{/each}
  </div>
{/snippet}

<style>
  .views {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .views .chip {
    cursor: pointer;
  }
  .views .chip:not(.on):hover {
    color: var(--ink);
  }
  /* As the Library's Albums and Songs pages' bar: the order raised, the filter quiet until it is on, Find at
     the end. */
  .bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    margin: 0 0 18px;
  }
  .bar .chip {
    gap: 6px;
  }
  .bar .chip :global(svg) {
    width: 15px;
    height: 15px;
  }
  .bar .filter {
    border: var(--hairline) solid var(--hair);
  }
  .bar .filter.on :global(svg) {
    color: var(--accent);
  }
  .grow {
    flex: 1;
  }
  @media (min-width: 720px) {
    .bar {
      margin-bottom: 22px;
    }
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
