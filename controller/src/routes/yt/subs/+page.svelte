<script lang="ts">
    import { onMount } from "svelte";
    import { commands, type RequestError, type YtSub } from "../../../bindings";
    import { R } from "../../../tools/resultTypes";

    let nb_subs = $state(0);
    commands.getNbSubs().then((s) => (nb_subs = new R(s).unwrap_or(0)));

    let subs_index = $state(0);
    let subs: YtSub[] | undefined = $state(undefined);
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
                    console.log(
                        `list changed: (${start}, ${end}) -> (${todo[0]}, ${todo[1]})`,
                    );
                    return updateLoop();
                }
                running = false;
            },
            async (err) => {
                running = false;
                if (err.err == "not_authenticated") {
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
                <div
                    class="subscription"
                    style:top="{Math.floor((i + subs_index) / 2) *
                        (sub_height + gap)}px"
                    style:left="{((i + subs_index) % 2) *
                        (container_width / 2) +
                        left_margin}px"
                >
                    <img src={sub.thumbnail} alt="{sub.title} thumbnail" />
                    <p>{sub.title}</p>
                </div>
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
        margin: 0;
        /* display: flex; */
        /* flex-direction: row; */
        /* flex-wrap: wrap; */
        /* justify-content: center; */
        /* align-items: center; */
        /* text-align: center; */
        /* height: 100vh; */
        /* gap: 1em; */

        width: calc(100vw - var(--side-margin) * 2);

        margin: 0 var(--side-margin) var(--bottom-margin);
    }
    header {
        padding: var(--top-margin) var(--side-margin) 0.5em;
        background-color: var(--colored-bg);
        color: var(--colored-bg-tx);
        margin-bottom: 1em;
        h1 {
            font-family: "AkayaKanadaka";
            font-size: 2.4rem;
        }
        position: sticky;
        top: 0;
        z-index: 1;
    }

    .error {
        color: var(--red-tx);
    }

    .subscription,
    #golden_subscription {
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
