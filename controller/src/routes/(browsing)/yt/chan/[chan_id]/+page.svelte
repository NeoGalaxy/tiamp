<script lang="ts">
    import { commands, type Video, type YtChan } from "../../../../../bindings";
    import VirtualList from "../../../../../components/VirtualList.svelte";
    import { R } from "../../../../../tools/resultTypes";
    import type { PageProps } from "./$types";

    let { params }: PageProps = $props();

    let header_width = $state(0);
    let title_width = $state(0);
    let shift = $state(0);
    let going_right = true;
    let wait = 0;
    setInterval(() => {
        if (wait > 0) {
            wait -= 1;
            return;
        }
        if (going_right) {
            let new_shift = shift + 0.5;
            let max_shift = Math.max(0, title_width + 10 - header_width);
            if (new_shift >= max_shift) {
                new_shift = max_shift;
                wait = 70;
                going_right = false;
            }
            shift = new_shift;
        } else {
            let new_shift = shift - 0.5;
            if (new_shift <= 0) {
                new_shift = 0;
                wait = 70;
                going_right = true;
            }
            shift = new_shift;
        }
    }, 25);

    let channel: YtChan | null = $state(null);
    let resolver: (val: YtChan) => void = (_) => {
        console.error("Promise didn't setup yet");
    };
    let channel_promise: Promise<YtChan> = new Promise((res) => {
        resolver = res;
    });
    $effect(() => {
        commands.getChanDetails(params.chan_id).then((v) =>
            new R(v).match(
                (c) => {
                    channel = c;
                    console.log("found channel:", c);
                    resolver(channel);
                },
                (_) => {},
            ),
        );
    });

    let readable = (val: number): string => {
        if (val > 1_000_000_000) {
            return Math.round((val / 1_000_000_000) * 100) / 100 + "G";
        }
        if (val > 1_000_000) {
            return Math.round((val / 1_000_000) * 100) / 100 + "M";
        }
        if (val > 1_000) {
            return Math.round((val / 1_000) * 100) / 100 + "k";
        }
        return val.toString();
    };

    // virtual list

    let screen_height = $state(0);
    let img_width = $state(1);
    let img_height = $state(1);
    let container = $state(undefined as HTMLElement | undefined);
    let container_width = $state(0);
    let container_height = $state(0);

    let gap = $derived(img_width / 10);

    const get_items = async (start: number, size: number) => {
        return await new R(
            await commands.getChanVideos(
                start,
                size,
                channel?.chan_id ?? (await channel_promise).chan_id,
            ),
        ).match(
            async (v) => {
                return v as Video[] | undefined;
            },
            async (e) => {
                console.error("Can't get video:", e);
                return undefined;
            },
        );
    };

    let scrolling = $state(false);
    $effect(() => {
        container?.addEventListener("scroll", (_) => {
            let scroll_y = container!.scrollTop;
            scrolling = scroll_y > 20;
        });
    });
</script>

<svelte:window bind:innerHeight={screen_height} />
<header class:small={scrolling}>
    <img
        src={channel == null ? "" : channel.thumbnail}
        alt="Channel thumbnail"
    />
    <div bind:clientWidth={header_width}>
        <h1 bind:clientWidth={title_width} style:right="{shift}px">
            {channel == null ? "Loading..." : channel.title}
        </h1>
        <p>{channel == null ? "@~~~~~~~" : channel.details?.url_tag}</p>
        <p>
            {channel?.details?.stats?.subscriberCount != undefined
                ? readable(
                      Number.parseInt(channel.details.stats.subscriberCount),
                  )
                : "????"}
            subs - {channel?.details?.stats?.subscriberCount != undefined
                ? readable(Number.parseInt(channel.details.stats.videoCount))
                : "???"}
            videos
        </p>
    </div>
</header>
<aside class="description" class:small={scrolling}>
    {#if channel == null}
        <p>Loading...</p>
    {:else}
        {#each channel.description.split("\n") as d}
            <p>{d}</p>
        {/each}
    {/if}
</aside>
<div class="space"></div>
<main
    class="container"
    bind:offsetWidth={container_width}
    bind:offsetHeight={container_height}
    bind:this={container}
    style:padding="0 {gap / 2}px"
>
    <!-- golden_subscription is an invisible element to know the size of a subscription -->
    <div
        class="golden"
        bind:clientHeight={img_height}
        bind:clientWidth={img_width}
    >
        <img src="#" alt="" />
        <p>Lorem</p>
    </div>

    {#snippet loading_snip()}
        <p>Loading...</p>
    {/snippet}
    {#snippet item_snip(pos: { x: number; y: number }, item: Video)}
        <button
            type="button"
            class="video"
            style:top="{pos.y}px"
            style:left="{pos.x}px"
            onclick={() => {
                commands
                    .playVideo(item.id)
                    .then(console.log)
                    .catch(console.error);
            }}
        >
            <img src={item.thumbnail} alt="{item.title} thumbnail" />
            <p>{item.title}</p>
        </button>
    {/snippet}
    <VirtualList
        {get_items}
        {loading_snip}
        {item_snip}
        item_size={{ width: img_width, height: img_height }}
        gap={{ x: gap, y: gap }}
        available_area={{ height: container_height, width: container_width }}
        scrolled={container}
    />
</main>

<style>
    :global(body) {
        height: 100vh;
        display: flex;
        flex-direction: column;
    }
    header {
        display: flex;
        align-items: stretch;
        justify-content: flex-start;
        gap: 1em;
        height: 7em;
        margin: 0;
        transition: height 0.2s;
        &.small {
            height: 3em;
        }
        img {
            flex: 0 0;
            border-radius: 100%;
            height: 90%;
        }
        > div {
            flex: 1;
            display: flex;
            flex-direction: column;
            justify-content: flex-start;
            align-items: flex-start;
            overflow: hidden;
            h1 {
                text-wrap: nowrap;
                position: relative;
            }
            p {
                color: var(--secondary-tx);
                font-weight: 400;
            }
        }
    }

    aside.description {
        background-color: var(--colored-side-bg);
        padding: 0.5em 1.2em;
        border-radius: 0 0 1.2em 1.2em;
        max-height: 2.3em;
        overflow: hidden;
        transition:
            max-height 0.2s,
            padding 0.2s;
        &.small {
            max-height: 0em;
            padding: 0;
        }
    }

    .container {
        overflow: scroll;
        margin-bottom: 0;
        flex: 1;
        &::before {
            visibility: hidden !important;
            content: "This is a custom padding :D";
            font-size: 1em; /* the height of the custom padding */
        }
    }

    .golden {
        position: absolute !important;
        visibility: hidden !important;
    }

    .video,
    .golden {
        color: unset;
        text-decoration: unset;
        display: flex;
        flex-direction: column;
        justify-content: flex-start;
        position: absolute;
        background-color: unset;
        padding: 0;
        border-radius: 0.3em;
        overflow: hidden;
        border: solid var(--main-outline) 1px;

        --width: min(40vw, 40vh);
        width: var(--width);
        height: var(--width);

        &:active {
            background-color: var(--colored-side-bg);
            border-color: var(--secondary-tx);
        }

        img {
            width: calc(var(--width) - 2px);
            border-radius: 0.3em;
        }
        p {
            padding: 0.3em;
            flex: 1;
            text-align: center;
        }
    }
</style>
