<script lang="ts">
    import { commands, type YtChan } from "../../../../bindings";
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
    let error: String | null = $state(null);
    $effect(() => {
        commands.getChanDetails(params.chan_id).then((v) =>
            new R(v).match(
                (c) => {
                    channel = c;
                },
                (err) => {
                    error = JSON.stringify(err);
                },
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
</script>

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
    {channel == null ? "Loading..." : channel.description}
</aside>
<main class="container"></main>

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
</style>
