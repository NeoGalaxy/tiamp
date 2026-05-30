<script lang="ts">
    import { commands, type PlayingStatus, type Video } from "../../bindings";
    import Pause from "../../components/Overlay/Pause.svelte";
    import Play from "../../components/Overlay/Play.svelte";
    import Rewind from "../../components/Overlay/Rewind.svelte";
    import Skip from "../../components/Overlay/Skip.svelte";

    let progress_bar: HTMLElement | undefined = $state();

    let status: PlayingStatus | undefined = $state();
    let vid: Video | undefined | null = $state();

    function time_to_str(time: number | undefined): string | undefined {
        if (time === undefined) {
            return undefined;
        }
        function lead_zero(time: string): string {
            let nb_leading = time.indexOf(".");
            if (nb_leading == -1) {
                nb_leading = time.length;
            }
            if (nb_leading == 0) {
                return "00" + time;
            }
            if (nb_leading == 1) {
                return "0" + time;
            }
            return time;
        }
        let mins = Math.floor(time / 60);

        if (mins < 60) {
            return (
                mins.toString() +
                ":" +
                lead_zero(Math.floor(time % 60).toString())
            );
        }
        let hours = Math.floor(mins / 60);
        return (
            hours.toString() +
            ":" +
            lead_zero(Math.floor(mins % 60).toString()) +
            ":" +
            lead_zero(Math.floor(time % 60).toString())
        );
    }

    const skip = async (amount: number) => {
        let res = await commands.seekRelative(amount);
        if (res.status == "error") {
            console.log(`Can't skip ${amount}:`, res.error);
        }
    };
    const send_change_playing = async () => {
        let cmd = status?.playing ? commands.setPause : commands.setPlay;
        let res = await cmd();
        if (res.status == "error") {
            console.log("Can't toggle playing:", res.error);
        }
    };
    const set_progress = async (prog_percent: number) => {
        if (status === undefined) return;
        status.time_percent = Math.max(0, Math.min(100, prog_percent));
        let res = await commands.seekPercent(status.time_percent);
        if (res.status == "error") {
            console.log("Can't toggle playing:", res.error);
        }
    };
    const new_progress = (event: MouseEvent) => {
        if (progress_bar) {
            const prog = (event.offsetX / progress_bar.clientWidth) * 100;
            set_progress(prog);
        }
    };
    const new_progress_touch = (event: TouchEvent) => {
        if (progress_bar) {
            const prog =
                ((event.touches[event.touches.length - 1].pageX -
                    progress_bar.getBoundingClientRect().x) /
                    progress_bar.clientWidth) *
                100;
            set_progress(prog);
        }
    };

    let update = async () => {
        let details = await commands.getPlayingDetails();
        if (details.status == "error") {
            vid = undefined;
            return;
        }
        let data = details.data;
        if (data.yt_id === null) {
            vid = undefined;
            return;
        }
        status = data.status;
        let vid_details = await commands.getVidDetails(data.yt_id);
        if (vid_details.status == "error") {
            vid = null;
            console.log("vid_details error:", vid_details.error);
            return;
        }
        vid = vid_details.data;
    };
    update();
    setInterval(update, 500);
</script>

<!-- <header></header> -->
<div class="container">
    <div class="thumbnail">
        <img src={vid?.thumbnail ?? "#"} alt="" />
    </div>
    <p class="video-title">
        {vid?.title ?? "???"}
    </p>
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <div
        bind:this={progress_bar}
        class="progress"
        onclick={new_progress}
        ontouchmove={new_progress_touch}
        role="slider"
        aria-valuemin="0"
        aria-valuemax="100"
        aria-valuenow={status?.time_percent ?? 0}
        tabindex="0"
    >
        <div class="line"></div>
        <div
            class="cursor"
            style:left="calc({status?.time_percent ?? 0}% - 0.7rem)"
        ></div>
    </div>
    <div class="control-buttons">
        <button class="skip" onclick={() => skip(-10)}>
            <Rewind />
        </button>
        <button class="play" onclick={send_change_playing}>
            {#if status?.playing}
                <Pause />
            {:else}
                <Play />
            {/if}
        </button>
        <button class="skip" onclick={() => skip(10)}>
            <Skip />
        </button>
    </div>
</div>

<style>
    .container {
        padding: var(--top-margin) 2em 2em 2em;

        width: calc(100% - 2em - 2em);
        height: calc(100vh - var(--top-margin) - 2em);

        row-gap: 2rem;

        display: flex;
        align-items: center;
        justify-content: center;
        flex-direction: column;
        flex-wrap: wrap;
    }

    .thumbnail {
        height: calc(min(80vw, 80vh));
        width: calc(min(80vw, 80vh));
        display: flex;
        justify-content: center;
        align-items: center;
        img {
            max-width: 100%;
            max-height: 100%;
        }
    }

    .video-title {
        max-width: calc(min(80vw, 80vh));
        font-size: 2rem;
        text-align: center;
    }

    .control-buttons {
        flex: 0 0 4rem;
        display: flex;
        /* width: 100%; */
        flex-direction: row;
        align-items: center;
        justify-content: center;
        gap: 1rem;
    }

    .play {
        width: 4rem;
        height: 4rem;
        border: 0.15rem solid var(--colored-side-bg);
        background-color: var(--rev-bg);
        color: var(--rev-tx);
        border-radius: 100%;
        font-size: 1rem;
        font-weight: bolder;
        display: flex;
        justify-content: center;
        align-items: center;
        /* z-index: 2; */
    }

    .skip {
        width: 4rem;
        height: 4rem;
        /* border: 0.15rem solid var(--colored-side-bg); */
        /* background-color: var(--rev-bg); */
        /* color: var(--rev-tx); */
        /* border-radius: 100%; */
        /* font-size: 1rem; */
        /* font-weight: bolder; */
        display: flex;
        justify-content: center;
        align-items: center;
        /* z-index: 2; */
    }

    .progress {
        position: relative;
        display: flex;
        align-items: center;
        height: 1.7rem;
        width: calc(min(80vw, 80vh));
        .line {
            background-color: var(--colored-side-bg);
            height: 0.3rem;
            border-radius: 0.15rem;
            width: 100%;
        }
        .cursor {
            position: absolute;
            width: 0.7rem;
            height: 0.7rem;
            /* background-color: var(--colored-side-bg); */
            /* border: 0.15rem solid var(--rev-bg); */
            background-color: var(--rev-bg);
            border: 0.2rem solid var(--colored-side-bg);
            border-radius: 100%;
        }
    }
</style>
