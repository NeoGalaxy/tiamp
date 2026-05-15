<script lang="ts">
  let { children } = $props();

  const currTheme = "th-dark";
  const themes = ["th-light", "th-dark"];
  let body: HTMLCanvasElement;
  $effect(() => {
    body.classList.remove(...themes);
    body.classList.add(currTheme);
  });
</script>

<svelte:body bind:this={body} />
{@render children?.()}

<style>
  :root {
    /* font-family: Inter, Avenir, Helvetica, Arial, sans-serif; */
    font-family: AtkinsonNext;
    font-size: 18px;
    /* line-height: 24px; */
    font-weight: 200;

    min-height: 100vh;
    min-width: 100vw;

    font-synthesis: none;
    text-rendering: optimizeLegibility;
    -webkit-font-smoothing: antialiased;
    -moz-osx-font-smoothing: grayscale;
    -webkit-text-size-adjust: 100%;
  }

  :global(body) {
    margin: 0;
    min-height: 100vh;
    min-width: 100vw;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;

    color: var(--main-tx);
    background-color: var(--main-bg);
  }

  :global(.th-light) {
    --main-tx: #0f0f0f;
    --main-bg: #f6f6f6;
  }

  :global(.th-dark) {
    --main-tx: #ffffff;
    --red-tx: #ff3a00;
    --orange-tx: #ffaa30;
    --green-tx: #00ff50;
    --blue-tx: #33aaff;
    --main-bg: #161d2a;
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
