<script lang="ts">
    import Connected from "./Connected.svelte";
    import Load from "./Load.svelte";

    let {
        connected,
        show_connection_manager = $bindable(false),
    }: { connected: boolean; show_connection_manager: boolean } = $props();
    let show = $state(false);
    let small = $state(false);
    let timer: undefined | NodeJS.Timeout = undefined;

    let refresh = () => {
        if (!connected && !show) {
            show = true;
            small = false;
        }
        if (connected && small) {
            small = false;
        }
        clearTimeout(timer);
        timer = setTimeout(() => {
            if (!connected) {
                small = true;
            }
            if (connected) {
                show = false;
            }
        }, 3500);
    };

    $effect(refresh);

    let onclick = () => {
        if (small == true || show == false) {
            small = false;
            show = true;
            refresh();
        } else {
            show_connection_manager = true;
        }
    };
</script>

<button class="container" class:show class:small {onclick}>
    {#if connected}
        <Connected />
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
        padding: 0 0.5rem 0 0.5rem;

        font-size: inherit;

        width: 10rem;
        height: 3rem;

        background-color: var(--colored-bg);
        color: var(--rev-tx);
        border: 0.2rem solid var(--colored-side-bg);
        border-radius: 1rem 0 0 1rem;

        display: flex;
        flex-direction: row;
        align-items: center;
        justify-content: flex-start;
        gap: 0.5rem;

        overflow: hidden;

        top: 0;
        right: -7.7rem;
        transition: right 0.4s;

        &.show.small {
            right: -7rem;
        }

        &.show {
            right: 0;
        }

        p {
            color: var(--main-tx);
            font-weight: 700;
        }
    }
</style>
