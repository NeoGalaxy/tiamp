<script lang="ts">
  import { onMount } from "svelte";
  import { MediaRemoteControl, type MediaDurationChangeEvent } from "vidstack";
  import type { MediaPlayerElement } from "vidstack/elements";
  import "vidstack/bundle";
  import { commands } from "../bindings";
  import { emit } from "@tauri-apps/api/event";

  let { vid_src = "", vid_title = "" } = $props();
  let player: MediaPlayerElement | undefined = $state();

  let notifier: number | undefined = undefined;

  $effect(() => {
    if (vid_src == "") {
      commands.finishPlaying();
      if (notifier !== undefined) {
        clearInterval(notifier);
        notifier = undefined;
      }
    }
    if (player != undefined) {
      console.log("play", vid_src);
      commands.updatePlaying(
        { kind: "youtube", code: vid_src },
        player?.state.duration,
      );
    }
  });
  // TODO: use source & source-change
  $effect(() => {
    if (!player) {
      commands.finishPlaying();
      if (notifier !== undefined) {
        clearInterval(notifier);
        notifier = undefined;
      }
      return;
    }
    if (notifier === undefined) {
      notifier = setInterval(() => {
        emit("progress", player?.state.currentTime);
        console.log("prog", player?.state.currentTime.toString());
      }, 200);
    }

    player.addEventListener("duration-change", (_) => {
      console.log("play", vid_src);
      commands.updatePlaying(
        { kind: "youtube", code: vid_src },
        player?.state.duration ?? 12.34,
      );
    });
    player.addEventListener("pause", (_) => {
      console.log("pause");
      emit("pause", "");
      emit("progress", player?.state.currentTime);
      if (notifier !== undefined) {
        clearInterval(notifier);
        notifier = undefined;
      }
    });
    player.addEventListener("play", (_) => {
      console.log("play");
      emit("play", "");
      if (notifier === undefined) {
        notifier = setInterval(() => {
          emit("progress", player?.state.currentTime);
          console.log("prog", player?.state.currentTime.toString());
        }, 200);
      }
    });
  });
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
