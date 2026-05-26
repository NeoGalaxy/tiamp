<script lang="ts">
    import { commands } from "../../bindings";
    import Play from "./Play.svelte";
    import Pause from "./Pause.svelte";

    let progress_bar: HTMLElement | undefined = $state();
    let {
        player_info,
    }: {
        player_info:
            | undefined
            | {
                  playing: boolean;
                  curr_time: number;
                  tot_time: number;
                  time_percent: number;
                  title: string;
              };
    } = $props();
    // let player_info = {
    //     playing: true,
    //     curr_time: 74,
    //     tot_time: 148,
    //     title: "Hello",
    //     time_percent: 30,
    // };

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

    const send_change_playing = async () => {
        let cmd = player_info?.playing ? commands.setPause : commands.setPlay;
        let res = await cmd();
        if (res.status == "error") {
            console.log("Can't toggle playing:", res.error);
        }
    };
    const set_progress = async (prog_percent: number) => {
        if (player_info === undefined) return;
        player_info.time_percent = Math.max(0, Math.min(100, prog_percent));
        let res = await commands.seekPercent(player_info.time_percent);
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

<a class="player" class:show={player_info !== undefined} href="#top">
    <button class="play" onclick={send_change_playing}>
        {#if player_info?.playing}
            <Pause />
        {:else}
            <Play />
        {/if}
    </button>
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <div class="center-zone">
        <p class="video-title">
            {player_info?.title ?? "???"}
        </p>
        <div
            bind:this={progress_bar}
            class="progress"
            onclick={new_progress}
            ontouchmove={new_progress_touch}
            role="slider"
            aria-valuemin="0"
            aria-valuemax="100"
            aria-valuenow={player_info?.time_percent ?? 0}
            tabindex="0"
        >
            <div class="line"></div>
            <div
                class="cursor"
                style:left="calc({player_info?.time_percent ?? 0}% - 0.7rem)"
            ></div>
        </div>
    </div>
    <button class="time">
        <p>{time_to_str(player_info?.curr_time) ?? "???"}</p>
        <div></div>
        <p>{time_to_str(player_info?.tot_time) ?? "???"}</p>
    </button>
</a>

<style>
    .player {
        position: absolute;
        padding: 0 0.5rem 0 0.5rem;
        width: calc(90vw - 1rem);

        height: 4rem;
        background-color: var(--colored-bg);
        color: var(--rev-tx);
        border: 0.2rem solid var(--colored-side-bg);
        border-radius: 2em;

        display: flex;
        flex-direction: row;
        align-items: center;

        bottom: -7rem;
        left: calc(5vw - 0.2rem);
        transition: top 0.4s;

        &.show {
            bottom: 1rem;
        }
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
