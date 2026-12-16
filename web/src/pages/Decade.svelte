<script lang="ts">
  // A decade's songs (the core's `decade_songs`, by year), by album or as songs (SongGroupsPage); with
  // `artists`, every artist of them.
  import { href } from "../state/route.svelte";
  import { W } from "../words";
  import SongArtists from "../ui/SongArtists.svelte";
  import SongGroupsPage from "../ui/SongGroupsPage.svelte";

  let { start, artists = false }: { start: number; artists?: boolean } = $props();
  const asks = () => ({ kind: "decade", start });
</script>

{#if artists}<SongArtists top="decade" {asks} />
{:else}<SongGroupsPage top="decade" title={W.decade(start)} {asks} kind="Songs" id="" artistsHref={`${href("decade", String(start))}/artists`} />{/if}
