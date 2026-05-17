<script lang="ts">
    import { onMount } from "svelte";
    import { commands, type YtChan } from "../../../bindings";
    import { R } from "../../../tools/resultTypes";
    import type { Snapshot } from "./$types";

    let nb_subs = $state(0);
    let subs_index = $state(0);
    let subs: YtChan[] | undefined = $state(undefined);

    commands.getNbSubs().then((s) => (nb_subs = new R(s).unwrap_or(0)));

    let error: String | undefined = $state(undefined);
    let sub_width = $state(1);
    let sub_height = $state(1);
    let scroll_y = $state(0);

    let container_width = $state(0);
    let screen_height = $state(0);

    let left_margin = $derived((container_width - 2 * sub_width) / 4);
    let gap = $derived(left_margin);
    let nb_per_line = $derived(Math.floor(container_width / sub_width));
    let nb_lines = $derived(Math.ceil(nb_subs / nb_per_line));
    let container_height = $derived(
        subs === undefined ? undefined : nb_lines * (sub_height + gap) + gap,
    );

    export const snapshot: Snapshot<
        [number, number, YtChan[] | undefined, number | undefined, number]
    > = {
        capture: () => [nb_subs, subs_index, subs, container_height, scroll_y],
        restore: (value) => {
            nb_subs = value[0];
            subs_index = value[1];
            subs = value[2];
            container_height = value[3];
            setTimeout(() => {
                // hideous...
                scroll_y = value[4];
            }, 100);
        },
    };

    let running = false;
    let todo: [number, number] = [0, 0];

    // By-hand virtualization
    const updateLoop = async () => {
        let [start, end] = todo;
        await new R(await commands.getSubs(start, end - start)).match(
            (data) => {
                subs = data;
                subs_index = start;
                if (todo[0] != start || todo[1] != end) {
                    return updateLoop();
                }
                running = false;
            },
            async (err) => {
                running = false;
                if (err.kind == "not_found") {
                    error = "Ok something went wrong";
                } else if (err.err == "not_authenticated") {
                    error = err.err;
                } else {
                    error = err.err.api.kind;
                }
            },
        );
    };
    let updateSubs = (start: number, end: number) => {
        todo = [start, end];
        if (!running) {
            running = true;
            updateLoop();
        }
    };

    $effect(() => {
        const preload = 1;
        const y_start = Math.floor(scroll_y / (sub_height + gap));
        const y_end = Math.ceil(
            (scroll_y + (screen_height ?? 0)) / (sub_height + gap),
        );
        updateSubs(Math.max(0, (y_start - preload) * 2), (y_end + preload) * 2);
    });
</script>

<svelte:window bind:scrollY={scroll_y} bind:innerHeight={screen_height} />
<div>
    <header>
        <h1>Subscriptions</h1>
    </header>
    <main
        class="container"
        style:height={container_height === undefined
            ? "unset"
            : `${container_height}px`}
        bind:clientWidth={container_width}
    >
        <!-- golden_subscription is an invisible element to know the size of a subscription -->
        <div
            id="golden_subscription"
            bind:clientHeight={sub_height}
            bind:clientWidth={sub_width}
        ></div>
        {#if subs !== undefined}
            {#each subs as sub, i}
                <a
                    href="/yt/chan/{sub.chan_id}"
                    class="subscription"
                    style:top="{Math.floor((i + subs_index) / 2) *
                        (sub_height + gap)}px"
                    style:left="{((i + subs_index) % 2) *
                        (container_width / 2) +
                        left_margin}px"
                >
                    <img src={sub.thumbnail} alt="{sub.title} thumbnail" />
                    <p>{sub.title}</p>
                </a>
            {/each}
        {:else if error !== undefined}
            <p class="error">Error: {error}</p>
        {:else}
            <p>Loading...</p>
        {/if}
    </main>
</div>

<style>
    .container {
        position: relative;
    }

    .error {
        color: var(--red-tx);
    }

    .subscription,
    #golden_subscription {
        color: unset;
        text-decoration: unset;
        --height: min(10vw, 10vh);
        width: calc(var(--height) * 4 - var(--side-margin));
        height: var(--height);
        padding: calc(var(--height) / 4);
        border: 1.5px solid var(--main-side-fg);
        border-radius: 0.2em;
        display: flex;
        align-items: center;
        justify-content: flex-start;
        gap: 0.3em;
        overflow: hidden;
        position: absolute;
        img {
            width: var(--height);
            border-radius: 100%;
        }
        p {
            font-weight: 400;
            flex: 1;
            max-height: var(--height);
        }
    }
    #golden_subscription {
        position: absolute !important;
        visibility: hidden !important;
    }
</style>
