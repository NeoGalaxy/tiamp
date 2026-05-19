<script lang="ts">
  import { onMount } from "svelte";
  import { MediaRemoteControl } from "vidstack";
  import type { MediaPlayerElement } from "vidstack/elements";
  import "vidstack/bundle";

  let { vid_src = "", vid_title = "" } = $props();

  let player: MediaPlayerElement | undefined = $state();
  // $effect(() => {
  //   if (player != undefined) {
  //     player.enterFullscreen();
  //   }
  // });
  $inspect(player);
</script>

<div class="container">
  {#if vid_src != ""}
    <media-player bind:this={player} title={vid_src} src={vid_src} autoplay>
      <media-provider></media-provider>
      <media-video-layout></media-video-layout>
    </media-player>
  {:else}
    <p class="no_vid">Waiting for a video to play....</p>
  {/if}
</div>

<style>
  .container {
    width: 100%;
    height: 100%;
    display: flex;
    flex-direction: column;
    justify-content: center;
    text-align: center;
    align-items: center;

    background-color: #000;

    .no_vid {
      color: white;
      font-weight: 800;
      font-size: min(50vh, 6vw);
      font-family: "Gill Sans", "Gill Sans MT", Calibri, "Trebuchet MS",
        sans-serif;
    }
  }
</style>
