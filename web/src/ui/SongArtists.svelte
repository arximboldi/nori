<script lang="ts">
  import { keyAt } from "../state/keys";
  // Every artist of a genre's or a decade's songs, A–Z (the core's `song_artists_by_name`), each with how many
  // of the songs are theirs: the Albums view's artists' shelf opened (SongGroupsPage), as Android's. A row each,
  // its picture round, opening its page; the field narrows them by name (the core's `filter_rows`).
  import { read } from "../rpc";
  import { found } from "../state/find.svelte";
  import { know } from "../state/known";
  import { reading } from "../state/library.svelte";
  import { itemMark } from "../state/menus";
  import { itemHref, itemKey } from "../state/route.svelte";
  import { sources } from "../state/sources.svelte";
  import type { GroupedSongs } from "../state/types";
  import { W } from "../words";
  import Cover from "./Cover.svelte";
  import FindField from "./FindField.svelte";
  import Icon from "./Icon.svelte";
  import Page from "./Page.svelte";

  let { top, asks }: { top: string; asks: () => Record<string, unknown> } = $props();
  // The page's name for a check: it does not change while the page is shown.
  // svelte-ignore state_referenced_locally
  const page = reading(top, () => asks(), (asked) => read<GroupedSongs>(asked));
  const named = $derived.by(() => {
    const d = page.data;
    return d ? d.byName.map((at) => d.artists[at]) : [];
  });
  let filter = $state("");
  const kept = found(() => named, (a) => [a.artist.name], () => filter);
</script>

<Page title={W.artists} back narrow sketch="Artists" ready={!!page.data} error={page.error}>
  {#snippet head()}
    {#if named.length > 1}<FindField bind:value={filter} label={W.filter} />{/if}
  {/snippet}
  {#if !kept.rows.length && filter.trim()}
    <p class="empty"><Icon name="search" />{W.nothingMatches(filter.trim())}</p>
  {:else}
    <ul class="rows">
      {#each kept.rows as a, ki (keyAt(kept.rows, ki, (a) => itemKey(a.artist.id, a.artist)))}
        {@const line = W.songCount(a.songs)}
        <li>
          <a class="row" href={itemHref("artist", a.artist.id, a.artist)} onclick={() => know("artist", a.artist)} {...itemMark("artist", a.artist.id, { title: a.artist.name, line, cover: a.artist.cover }, a.artist)}>
            <span class="art"><Cover src={a.artist.cover} round fallback="user" mark={sources.mark(a.artist)} /></span>
            <span class="words"><span class="clip">{#if a.artist.isExternal}<Icon name="cloud-download" inline />{/if}{a.artist.name}</span><span class="sub">{line}</span></span>
          </a>
        </li>
      {/each}
    </ul>
  {/if}
</Page>

<style>
  /* As the Artists page's rows on a phone: a hairline between them from the words' edge. */
  .rows {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .row {
    position: relative;
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 7px 0;
  }
  .rows li + li .row::before {
    content: "";
    position: absolute;
    top: 0;
    left: 60px;
    right: 0;
    height: var(--hairline);
    background: var(--hair);
  }
  .row:hover .clip {
    text-decoration: underline;
  }
  .art {
    width: 48px;
    flex: none;
  }
  .words {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    font-size: 16px;
  }
  .sub {
    font-size: 13px;
    color: var(--ink2);
  }
</style>
