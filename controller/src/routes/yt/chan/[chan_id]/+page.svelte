<script lang="ts">
    import { commands, type Video, type YtChan } from "../../../../bindings";
    import VirtualList from "../../../../components/VirtualList.svelte";
    import { R } from "../../../../tools/resultTypes";
    import type { PageProps } from "./$types";

    let { params }: PageProps = $props();

    let header_width = $state(0);
    let title_width = $state(0);
    let max_shift = $derived(Math.max(0, title_width + 10 - header_width));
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
    let vlist: VirtualList<Video> | undefined = $state();
    let img_width = $state(1);
    let img_height = $state(1);
    let container = $state(undefined as HTMLElement | undefined);
    let container_width = $state(0);
    // let container_height = $derived(
    //     screen_height - (container?.getBoundingClientRect().top ?? 0),
    // );
    let container_height = $state(0);
    setInterval(() => {
        container_height =
            screen_height - (container?.getBoundingClientRect().top ?? 0);
    }, 100);

    let gap = $derived((container_width - 2 * img_width) / 4);

    const get_items = async (start: number, size: number) => {
        console.log("await");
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
</script>

<svelte:window bind:innerHeight={screen_height} />
<header>
    <img
        src={channel == null ? "" : channel.thumbnail}
        alt="Channel thumbnail"
    />
    <div bind:clientWidth={header_width}>
        <h1 bind:clientWidth={title_width} style:right="{shift}px">
            {channel == null ? "Loading..." : channel.title}
        </h1>
        <p>{channel == null ? "@~~~~~~~" : channel.details!.url_tag}</p>
        <p>
            {channel == null
                ? "????"
                : readable(
                      Number.parseInt(channel.details!.stats?.subscriberCount!),
                  )}
            subs - {channel == null
                ? "???"
                : readable(
                      Number.parseInt(channel.details!.stats?.videoCount!),
                  )}
            videos
        </p>
    </div>
</header>
<aside class="description">
    {#if channel == null}
        <p>Loading...</p>
    {:else}
        {#each channel.description.split("\n") as d}
            <p>{d}</p>
        {/each}
    {/if}
</aside>
<main
    class="container"
    bind:offsetWidth={container_width}
    style:height="{container_height}px"
    bind:this={container}
    style:padding="0 {gap / 2}px"
>
    <!-- golden_subscription is an invisible element to know the size of a subscription -->
    <div
        class="golden"
        bind:clientHeight={img_height}
        bind:clientWidth={img_width}
    >
        <img src="#" />
        <p>Lorem</p>
    </div>

    {#snippet loading_snip()}
        <p>Loading...</p>
    {/snippet}
    {#snippet item_snip(pos: { x: number; y: number }, item: Video)}
        <a
            href="/yt/chan/{item.id}"
            class="video"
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
        {loading_snip}
        {item_snip}
        item_size={{ width: img_width, height: img_height }}
        gap={{ x: gap, y: gap }}
        available_area={{ height: container_height, width: container_width }}
        scrolled={container}
    />
</main>

<style>
    header {
        display: flex;
        align-items: stretch;
        justify-content: flex-start;
        gap: 1em;
        height: 7em;
        img {
            flex: 0 0;
            border-radius: 100%;
            height: 90%;
        }
        > div {
            flex: 1;
            display: flex;
            flex-direction: column;
            justify-content: center;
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
        margin: 0;
    }

    aside.description {
        background-color: var(--colored-side-bg);
        padding: 0.5em 1.2em;
        border-radius: 0 0 1.2em 1.2em;
    }

    .container {
        overflow: scroll;
        margin-bottom: 0;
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
        justify-content: center;
        position: absolute;

        width: 40vw;
        height: 20vh;
        img {
            max-height: 15vh;
            max-width: 40vh;
        }
        p {
            flex: 1;
            text-align: center;
        }
    }
</style>
