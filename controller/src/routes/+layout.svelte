<script lang="ts">
  import PlayerOverlay from "../components/PlayerOverlay.svelte";

  let { children } = $props();

  const currTheme = "th-deep";
  const themes = ["th-light", "th-deep"];
  let body: HTMLCanvasElement;
  $effect(() => {
    body.classList.remove(...themes);
    body.classList.add(currTheme);
  });
</script>

<svelte:body bind:this={body} />
{@render children?.()}
<PlayerOverlay />

<style>
  :root {
    /* font-family: Inter, Avenir, Helvetica, Arial, sans-serif; */
    font-family: AtkinsonNext;
    font-size: 16px;
    /* line-height: 24px; */
    font-weight: 200;

    font-synthesis: none;
    text-rendering: optimizeLegibility;
    -webkit-font-smoothing: antialiased;
    -moz-osx-font-smoothing: grayscale;
    -webkit-text-size-adjust: 100%;
    max-width: 100vw;
    overflow: hidden;
    user-select: none;
  }
  :global(*) {
    user-select: auto;
  }

  :global(header) {
    padding: var(--top-margin) var(--side-margin) 0.5em;
    background-color: var(--colored-bg);
    color: var(--colored-bg-tx);
    margin-bottom: 1em;
    :global(h1) {
      font-family: "AkayaKanadaka";
      font-size: 2.4rem;
    }
    position: sticky;
    top: 0;
    z-index: 1;
  }

  :global(main) {
    width: calc(100vw - var(--side-margin) * 2);
    margin: 0 var(--side-margin) var(--bottom-margin);
  }

  :global(h1) {
    margin: 0;
  }

  :global(p) {
    margin: 0;
  }

  :global(body) {
    margin: 0;

    /* display: flex;
    flex-direction: column;
    justify-content: center;
    align-items: center; */

    color: var(--main-tx);
    background-color: var(--main-bg);
    --top-margin: 50px;
    --side-margin: 17px;
    --bottom-margin: 30px;
    font-weight: var(--text-weight);
    overflow: hidden;
  }

  :global(.th-light) {
    --main-tx: #0e1836;
    --secondary-tx: #46515f;
    --main-bg: #f6f6f6;
    --main-outline: #2c56a4;

    --colored-bg: #adbbc6;
    --colored-bg-tx: #000000;

    --red-tx: #a42600;
    --orange-tx: #c87e18;
    --green-tx: #03b500;
    --blue-tx: #007ad1;

    --text-weight: 300;
  }

  :global(.th-deep) {
    --main-tx: #ffffff;
    --secondary-tx: #c0cfec;
    --main-bg: #161d2a;
    --main-outline: #8099c7;

    --colored-bg: #4279a1;
    --colored-side-bg: #30546d;
    --colored-bg-tx: #ffffff;

    --rev-tx: var(--main-bg);
    --rev-bg: var(--main-tx);
    --rev-secondary-bg: var(--secondary-tx);

    --sep-main-rev-outline-sublte: #5470a1;
    --sep-main-rev-outline-visible: var(--blue-tx);

    --red-tx: #ff3a00;
    --orange-tx: #ffaa30;
    --green-tx: #00ff50;
    --blue-tx: #33aaff;

    --text-weight: 200;
  }

  :global(button) {
    border: 2px solid transparent; /* To be able to use `button:active { border-color: ...; }` */
    background: unset;
    margin: unset;
    outline: none;
    padding: unset;
    color: inherit;
    -webkit-tap-highlight-color: transparent;
  }

  :global(a) {
    text-decoration: inherit;
    color: inherit;
    outline: none;
    -webkit-tap-highlight-color: transparent;
  }

  @font-face {
    font-family: "AkayaKanadaka";
    font-style: normal;
    font-weight: 500;
    src: url("/fonts/AkayaKanadaka-Regular.ttf") format("truetype");
  }

  @font-face {
    font-family: "AtkinsonNext";
    font-style: normal;
    font-variation-settings: "wght" 200 300 400 500 600 700 800;
    src: url("/fonts/Atkinson_Hyperlegible_Next/AtkinsonHyperlegibleNext-VariableFont_wght.ttf")
      format("truetype");
  }
  @font-face {
    font-family: "AtkinsonNext";
    font-style: italic;
    font-weight: normal;
    font-variation-settings: "wght" 200 300 400 500 600 700 800;
    src: url("/fonts/Atkinson_Hyperlegible_Next/AtkinsonHyperlegibleNext-Italic-VariableFont_wght.ttf")
      format("truetype");
  }
</style>
