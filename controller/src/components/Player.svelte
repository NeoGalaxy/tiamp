<script lang="ts">
    let show = $state(false);
    setInterval(() => {
        show = true;
    }, 50);
    let progress = $state(0);
    let progress_bar: HTMLElement | undefined = $state();
    const new_progress = (event: MouseEvent) => {
        if (progress_bar) {
            const new_progress =
                (event.offsetX / progress_bar.clientWidth) * 100;
            progress = Math.max(0, Math.min(100, new_progress));
        }
    };
    const new_progress_touch = (event: TouchEvent) => {
        if (progress_bar) {
            const new_progress =
                ((event.touches[event.touches.length - 1].pageX -
                    progress_bar.getBoundingClientRect().x) /
                    progress_bar.clientWidth) *
                100;
            progress = Math.max(0, Math.min(100, new_progress));
        }
    };
</script>

<a class="player" class:show href="#">
    <button class="play">&gt;</button>
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <div class="center-zone">
        <p class="video-title">
            THIS IS A VIDEO TITLEEEEEEEEEEEEEEEEEEEEEEEEEE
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
            <div class="cursor" style:left="calc({progress}% - 0.7rem)"></div>
        </div>
    </div>
    <button class="time">
        <p>12:43</p>
        <div></div>
        <p>23:45</p>
    </button>
</a>

<style>
    a {
        text-decoration: inherit;
        color: inherit;
        &:active {
        }
    }
    .player {
        position: absolute;
        padding: 0 0.5rem 0 0.5rem;
        width: calc(90vw - 1rem);

        height: 4rem;
        background-color: var(--colored-bg);
        color: var(--rev-tx);
        border: 0.2rem solid var(--colored-side-bg);
        left: calc(5vw - 0.2rem);
        border-radius: 2em;
        bottom: -4rem;
        transition: bottom 0.4s;

        display: flex;
        flex-direction: row;
        align-items: center;

        &.show {
            bottom: 2rem;
        }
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
