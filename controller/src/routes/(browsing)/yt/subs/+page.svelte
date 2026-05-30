<script lang="ts">
    import {
        commands,
        type CommandError,
        type YtChan,
    } from "../../../../bindings";
    import VirtualList, {
        type SnapContent as VListSnapContent,
    } from "../../../../components/VirtualList.svelte";
    import { R } from "../../../../tools/resultTypes";
    import type { Snapshot } from "./$types";

    let nb_subs = $state(0);
    commands.getNbSubs().then((s) => (nb_subs = new R(s).unwrap_or(0)));

    let error: String | undefined = $state(undefined);
    let sub_width = $state(1);
    let sub_height = $state(1);

    let screen_height = $state(0);
    let container = $state(undefined as HTMLElement | undefined);
    let container_width = $state(0);
    let container_height = $state(0);
    // let container_height = $derived(
    //     screen_height - (container?.getBoundingClientRect().top ?? 0),
    // );

    let gap = 10;

    let vlist: VirtualList<YtChan> | undefined = $state();

    const get_items = async (start: number, size: number) => {
        return await new R(await commands.getSubs(start, size)).match(
            async (v) => {
                return v as YtChan[] | undefined;
            },
            async (err) => {
                let x = vlist!.getName;
                if (err.kind == "not_found") {
                    error = "Ok something went wrong";
                } else if (err.err == "not_authenticated") {
                    error = err.err;
                } else if (typeof err.err == "string") {
                    error = err.err;
                } else if ("api" in err.err) {
                    error = err.err.api.kind;
                } else {
                    let _: never = err.err;
                }
                return undefined;
            },
        );
    };

    export const snapshot: Snapshot<VListSnapContent<YtChan>> = {
        capture: () => vlist!.capture(),
        restore: (value) => vlist!.restore(value),
    };
</script>

<svelte:window bind:innerHeight={screen_height} />

<header>
    <h1>Subscriptions</h1>
</header>
<main
    class="container"
    bind:offsetHeight={container_height}
    bind:offsetWidth={container_width}
    // style:height="{container_height}px"
    bind:this={container}
>
    <!-- golden_subscription is an invisible element to know the size of a subscription -->
    <div
        class="golden_subscription"
        bind:clientHeight={sub_height}
        bind:clientWidth={sub_width}
    ></div>

    {#if error === undefined}
        {#snippet loading_snip()}
            <p>Loading...</p>
        {/snippet}
        {#snippet item_snip(pos: { x: number; y: number }, item: YtChan)}
            <a
                href="/yt/chan/{item.chan_id}"
                class="subscription"
                style:top="{pos.y}px"
                style:left="{pos.x}px"
            >
                <img src={item.thumbnail} alt="{item.title} thumbnail" />
                <p>{item.title}</p>
            </a>
        {/snippet}
        <VirtualList
            bind:this={vlist}
            {get_items}
            nb_items={nb_subs}
            {loading_snip}
            {item_snip}
            item_size={{ width: sub_width, height: sub_height }}
            gap={{ x: gap, y: gap }}
            available_area={{
                height: container_height,
                width: container_width,
            }}
            scrolled={container}
        />
    {:else}
        <p class="error">Error: {error}</p>
    {/if}
</main>

<style>
    :global(body) {
        height: 100vh;
        display: flex;
        flex-direction: column;
    }

    .container {
        position: relative;
        overflow: scroll;
        margin-bottom: 0;
        flex: 1;
    }

    .error {
        color: var(--red-tx);
    }

    .subscription,
    .golden_subscription {
        color: unset;
        text-decoration: unset;
        --height: min(10vw, 10vh);
        width: calc(var(--height) * 4 - var(--side-margin));
        height: var(--height);
        padding: calc(var(--height) / 4);
        border: 1.5px solid var(--main-outline);
        border-radius: 0.2em;
        display: flex;
        align-items: center;
        justify-content: flex-start;
        gap: 0.3em;
        overflow: hidden;
        position: absolute;
        &:active {
            background-color: var(--colored-side-bg);
            border-color: var(--secondary-tx);
        }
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
    .golden_subscription {
        position: absolute !important;
        visibility: hidden !important;
    }
</style>
