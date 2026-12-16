<script lang="ts">
  // A genre's songs, by album or as songs (SongGroupsPage); with `artists`, every artist of them.
  import { href } from "../state/route.svelte";
  import SongArtists from "../ui/SongArtists.svelte";
  import SongGroupsPage from "../ui/SongGroupsPage.svelte";

  let { name, artists = false }: { name: string; artists?: boolean } = $props();
  const asks = () => ({ kind: "genre", name });
</script>

{#if artists}<SongArtists top="genre" {asks} />
{:else}<SongGroupsPage top="genre" title={name} {asks} kind="Genre" id={name} artistsHref={`${href("genre", name)}/artists`} />{/if}
