<script lang="ts">
    import Load from "./Load.svelte";
    import Valid from "./Valid.svelte";

    let { connected }: { connected: boolean } = $props();
    let show = $state(true);
    let timer: undefined | NodeJS.Timeout = undefined;

    $effect(() => {
        if (!connected && !show) {
            show = true;
        }
        if (connected && show) {
            if (timer !== undefined) {
                clearTimeout(timer);
            }
            timer = setTimeout(() => {
                show = false;
            }, 3500);
        }
    });
</script>

<button class="container" class:show>
    {#if connected}
        <Valid />
        <p>Connected</p>
    {:else}
        <Load />
        <p>Connecting...</p>
    {/if}
</button>

<style>
    .container {
        z-index: 1;
        position: absolute;
        padding: 0 0.5rem 0 1rem;

        font-size: inherit;

        width: 12rem;
        height: 4rem;

        background-color: var(--colored-bg);
        color: var(--rev-tx);
        border: 0.2rem solid var(--colored-side-bg);
        border-radius: 2rem;
        transition: right 0.4s;
        right: -12rem;

        display: flex;
        flex-direction: row;
        align-items: center;
        justify-content: flex-start;
        gap: 0.7rem;

        overflow: hidden;

        &.show {
            right: calc(5vw - 0.2rem);
        }

        p {
            color: var(--main-tx);
            font-weight: 700;
        }
    }
</style>
