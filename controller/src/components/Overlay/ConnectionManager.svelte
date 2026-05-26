<script lang="ts">
    import { commands, type PlayerAddr } from "../../bindings";
    import { R } from "../../tools/resultTypes";

    let devices: PlayerAddr[] | undefined = $state();

    let refresh = async () => {
        devices = new R(await commands.listPlayerConnections()).unwrap();
        setTimeout(refresh, 500);
    };
    refresh();
</script>

<section>
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <main onclick={(e) => e.stopPropagation()}>
        <h1>Available devices</h1>
        {#each devices as d}
            <div class="device" class:connected={d.selected}>
                <p>{d.name}</p>
                <p>IP: {d.ips[0]}</p>
                <button
                    onclick={() =>
                        commands.connectToPlayer(d.selected ? null : d.id)}
                >
                    {#if d.selected}
                        Disonnect
                    {:else}
                        Connect
                    {/if}
                </button>
            </div>
        {/each}
    </main>
</section>

<style>
    section {
        height: 100%;
        width: 100%;
        background-color: #0004;
        display: flex;
        align-items: center;
        justify-content: center;
    }
    main {
        height: calc(90% - 6rem);
        width: calc(70% - 2rem);
        background-color: var(--colored-side-bg);
        overflow: scroll;
        border-radius: 1rem;
        display: flex;
        flex-direction: column;
        align-items: center;
        justify-content: flex-start;
        padding: 3rem 1rem;
        gap: 1rem;
        h1 {
            text-align: center;
        }
    }
    .device {
        padding: 0.5rem;
        button {
            border-color: var(--main-tx);
            border-radius: 0.5rem;
            padding: 0.3rem;
            background-color: var(--colored-bg);
        }
        &.connected {
            border-left: var(--green-tx) solid 2px;
        }
    }
</style>
