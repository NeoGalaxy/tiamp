<script lang="ts">
  import type { MediaPlayerElement } from "vidstack/elements";
  import "vidstack/bundle";
  import { commands, type ChangeVidEvent } from "../bindings";
  import { emit } from "@tauri-apps/api/event";
  import listers from "$lib/listers";

  let {
    vid_src = undefined,
    vid_title = "",
  }: {
    vid_src: ChangeVidEvent | undefined;
    vid_title: string;
  } = $props();
  let player: MediaPlayerElement | undefined = $state();

  let notifier: number | undefined = undefined;

  $effect(() => {
    if (vid_src === undefined) {
      commands.finishPlaying();
      if (notifier !== undefined) {
        clearInterval(notifier);
        notifier = undefined;
      }
    } else if (player !== undefined) {
      console.log("play", vid_src);
      player.enterFullscreen();
      commands.updatePlaying(vid_src, player.state.duration);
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
      if (vid_src !== undefined) {
        console.log("play", vid_src);
        commands.updatePlaying(vid_src, player?.state.duration ?? 12.34);
      }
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

  listers.setPlaying((event) => {
    if (player !== undefined) {
      player.paused = event.payload === "pause";
    }
  });
  listers.seek((event) => {
    if (player !== undefined && event.payload.amount !== null) {
      switch (event.payload.kind) {
        case "percent":
          player.currentTime =
            (player.state.duration * event.payload.amount) / 100;
          break;
        case "forwards":
          player.currentTime = player.state.currentTime + event.payload.amount;
          break;
        case "backwards":
          player.currentTime = player.state.currentTime - event.payload.amount;
          break;
        case "from_start":
          player.currentTime = event.payload.amount;
          break;
        case "from_end":
          player.currentTime = player.state.duration - event.payload.amount;
          break;
        default:
          let _: never = event.payload; // Check exhaustivity
      }
    }
  });

  let title_from_event = (e: ChangeVidEvent) => e.code;
  let src_from_event = (e: ChangeVidEvent) => "youtube/" + e.code;
</script>

<div class="container">
  {#if vid_src !== undefined}
    <media-player
      bind:this={player}
      title={title_from_event(vid_src)}
      src={src_from_event(vid_src)}
      autoplay
    >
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
