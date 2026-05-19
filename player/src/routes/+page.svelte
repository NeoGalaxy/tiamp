<script lang="ts">
  import Player from "../components/Player.svelte";
  import listers from "../lib/listers";
  import { commands } from "../bindings";
  import { onMount } from "svelte";

  let vid_src = $state("");

  onMount(() => {
    listers.changeVid((event) => {
      console.log("Changing vid");
      if (event.payload.kind == "youtube") {
        vid_src = "youtube/" + event.payload.code;
        console.log(`playing '${vid_src}'`);
      }
    });

    setTimeout(() => {
      vid_src = "youtube/" + "lUCXQC0PdaY";
    }, 500);
  });
</script>

<main class="container">
  <Player {vid_src} vid_title="Video" />
</main>

<style>
  :global(body) {
    margin: 0;
    height: 100vh;
    width: 100vw;
  }

  :root {
    font-family: Inter, Avenir, Helvetica, Arial, sans-serif;
    font-size: 16px;
    line-height: 24px;
    font-weight: 400;
    margin: 0;

    height: 100vh;
    width: 100vw;
    overflow: hidden;

    color: #0f0f0f;
    background-color: #f6f6f6;

    font-synthesis: none;
    text-rendering: optimizeLegibility;
    -webkit-font-smoothing: antialiased;
    -moz-osx-font-smoothing: grayscale;
    -webkit-text-size-adjust: 100%;
  }

  .container {
    margin: 0;
    /* padding-top: 10vh; */
    display: flex;
    flex-direction: column;
    justify-content: center;
    text-align: center;
    height: 100%;
  }

  @media (prefers-color-scheme: dark) {
    :root {
      color: #f6f6f6;
      background-color: #2f2f2f;
    }
  }
</style>
