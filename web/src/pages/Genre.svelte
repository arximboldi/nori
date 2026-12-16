<script lang="ts">
  // A genre's songs, by album, by artist or as songs (SongGroupsPage).
  import SongGroupsPage from "../ui/SongGroupsPage.svelte";

  let { name }: { name: string } = $props();
  const asks = () => ({ kind: "genre", name });
</script>

<SongGroupsPage top="genre" title={name} {asks} kind="Genre" id={name} />
