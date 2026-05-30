<script lang="ts">
    import Player from "./Overlay/Player.svelte";

    import { commands } from "../bindings";
    import PlayerConnection from "./Overlay/PlayerConnection.svelte";
    import ConnectionManager from "./Overlay/ConnectionManager.svelte";

    let { hide_player = $bindable(false) } = $props();

    let show_connection_manager = $state(false);
    let connected = $state(true);
    let player_info:
        | undefined
        | {
              playing: boolean;
              curr_time: number;
              tot_time: number;
              time_percent: number;
              title: string;
          } = $state();

    let update = async () => {
        let connected_result = await commands.isPlayerConnected();
        if (connected_result.status == "error") {
            console.log("Connection error:", connected_result.error);
            return;
        }
        connected = connected_result.data;
        let details = await commands.getPlayingDetails();
        if (details.status == "error") {
            player_info = undefined;
            // console.log("details error:", details.error);
            return;
        }
        let data = details.data;
        if (data.yt_id === null) {
            player_info = undefined;
            return;
        }
        player_info = {
            playing: data.status.playing,
            title: "Loading...",
            time_percent: data.status.time_percent ?? 0,
            curr_time: data.status.time_abs ?? 0,
            tot_time: data.status.time_end ?? 0,
        };
        let vid_details = await commands.getVidDetails(data.yt_id);
        if (vid_details.status == "error") {
            player_info.title = "???";
            console.log("vid_details error:", vid_details.error);
            return;
        }
        player_info.title = vid_details.data.title;
    };
    update();
    setInterval(update, 500);
</script>

<div class="container">
    {#if !hide_player}
        <Player {player_info} />
    {/if}
    <PlayerConnection {connected} bind:show_connection_manager />
    <div
        class="connection-manager"
        class:show={show_connection_manager}
        onclick={() => (show_connection_manager = false)}
        onkeyup={(e) => {
            if (e.key == "Escape") {
                show_connection_manager = false;
            }
        }}
        role="button"
        tabindex="0"
    >
        <ConnectionManager />
    </div>
</div>

<style>
    .container {
        z-index: 10;
        position: absolute;
        width: 100vw;
        height: calc(100vh - var(--top-margin));
        bottom: 0;
        left: 0;

        overflow: hidden;

        pointer-events: none;
        :global(> *) {
            pointer-events: auto;
        }

        & > div {
            width: 100%;
            height: 100%;
            display: flex;
            flex-direction: column;
            align-items: center;
            justify-content: center;
        }
    }

    .connection-manager {
        position: absolute;
        bottom: -100vh;
        transition: bottom 0.7s ease;
        &.show {
            bottom: 0;
        }
    }
</style>
