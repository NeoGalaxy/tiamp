<script lang="ts">
  import PlayerOverlay from "../../components/PlayerOverlay.svelte";

  let { children } = $props();
</script>

{@render children?.()}
<PlayerOverlay hide_player />

<style>
</style>
