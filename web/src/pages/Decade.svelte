<script lang="ts">
  // A decade's songs (the core's `decade_songs`, by year), by album, by artist or as songs (SongGroupsPage).
  import { W } from "../words";
  import SongGroupsPage from "../ui/SongGroupsPage.svelte";

  let { start }: { start: number } = $props();
  const asks = () => ({ kind: "decade", start });
</script>

<SongGroupsPage top="decade" title={W.decade(start)} {asks} kind="Songs" id="" />
