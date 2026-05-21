<script lang="ts">
    import { commands } from "../bindings";
    import Play from "./Play.svelte";
    import Pause from "./Pause.svelte";

    let show = $state(false);
    let playing = $state(true);
    let progress = $state(0);
    let curr_time = $state("");
    let tot_time = $state("");
    let title = $state("");
    let progress_bar: HTMLElement | undefined = $state();

    function time_to_str(time: number): string {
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

    // TODO: remove polling
    setInterval(async () => {
        let details = await commands.getDetails();
        if (details.status == "error") {
            show = false;
            console.log("details error:", details.error);
            return;
        }
        let data = details.data;
        if (data.yt_id === null) {
            show = false;
            return;
        }
        show = true;
        playing = data.status.playing;
        title = "";
        progress = data.status.time_percent ?? 0;
        curr_time =
            data.status.time_abs === null
                ? "00:00"
                : time_to_str(data.status.time_abs);
        tot_time =
            data.status.time_end === null
                ? "00:00"
                : time_to_str(data.status.time_end);
        let vid_details = await commands.getVidDetails(data.yt_id);
        if (vid_details.status == "error") {
            title = "???";
            console.log("vid_details error:", vid_details.error);
            return;
        }
        title = vid_details.data.title;
    }, 500);

    const send_change_playing = async () => {
        let cmd = playing ? commands.setPause : commands.setPlay;
        let res = await cmd();
        if (res.status == "error") {
            console.log("Can't toggle playing:", res.error);
        }
    };
    const set_progress = async (prog_percent: number) => {
        progress = Math.max(0, Math.min(100, prog_percent));
        let res = await commands.seekPercent(progress);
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
</script>

<div class="container">
    <a class="player" class:show href="#">
        <button class="play" onclick={send_change_playing}>
            {#if playing}
                <Pause />
            {:else}
                <Play />
            {/if}
        </button>
        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <div class="center-zone">
            <p class="video-title">
                {title}
            </p>
            <div
                bind:this={progress_bar}
                class="progress"
                onclick={new_progress}
                ontouchmove={new_progress_touch}
                role="slider"
                aria-valuemin="0"
                aria-valuemax="100"
                aria-valuenow={progress}
                tabindex="0"
            >
                <div class="line"></div>
                <div
                    class="cursor"
                    style:left="calc({progress}% - 0.7rem)"
                ></div>
            </div>
        </div>
        <button class="time">
            <p>{curr_time}</p>
            <div></div>
            <p>{tot_time}</p>
        </button>
    </a>
</div>

<style>
    .container {
        position: absolute;
        width: 100vw;

        height: 6rem;
        overflow: hidden;
        bottom: 0;

        /* display: flex;
        flex-direction: row;
        align-items: center; */
    }
    .player {
        position: relative;
        padding: 0 0.5rem 0 0.5rem;
        width: calc(90vw - 1rem);

        height: 4rem;
        background-color: var(--colored-bg);
        color: var(--rev-tx);
        border: 0.2rem solid var(--colored-side-bg);
        left: calc(5vw - 0.2rem);
        border-radius: 2em;
        bottom: -7rem;
        transition: bottom 0.4s;

        display: flex;
        flex-direction: row;
        align-items: center;

        &.show {
            bottom: 0rem;
        }
    }
    a {
        text-decoration: inherit;
        color: inherit;
    }
    button {
        border: unset;
        background: unset;
        margin: 0;
        padding: 0;
    }

    .play {
        flex: 0 0 2.5rem;
        width: 2.5rem;
        height: 2.5rem;
        border: 0.15rem solid var(--colored-side-bg);
        background-color: var(--rev-bg);
        color: var(--rev-tx);
        border-radius: 100%;
        font-size: 1rem;
        font-weight: bolder;
        display: flex;
        justify-content: center;
        align-items: center;
        z-index: 2;
    }

    .center-zone {
        flex: 1 1 0px;
        width: 0px;
        display: flex;
        flex-direction: column;
        align-items: center;
        margin: 0 1rem;

        .video-title {
            color: var(--secondary-tx);
            font-weight: 600;
            text-wrap: nowrap;
            overflow: hidden;
            width: 100%;
        }
        .progress {
            position: relative;
            display: flex;
            align-items: center;
            height: 1.7rem;
            width: 100%;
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
    }

    .time {
        /* border: 0.15rem solid var(--colored-side-bg); */
        /* background-color: var(--main-tx); */
        border-radius: 100%;
        color: var(--main-tx);
        flex: 0 0 2.5rem;
        /* width: 2.5rem; */
        height: 2.5rem;
        font-size: 0.75rem;
        font-weight: 600;
        margin-right: 0.6rem;
        div {
            height: 0.1rem;
            width: 100%;
            background-color: var(--main-tx);
            margin: 0.1rem 0;
        }
    }
</style>
