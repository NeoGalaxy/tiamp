<script lang="ts">
    import Player from "./Overlay/Player.svelte";

    import { commands } from "../bindings";
    import PlayerConnection from "./Overlay/PlayerConnection.svelte";
    // let connected = true;
    let connected = $state(false);
    let player_info:
        | undefined
        | {
              playing: boolean;
              curr_time: number;
              tot_time: number;
              time_percent: number;
              title: string;
          } = $state();

    setInterval(async () => {
        let connected_result = await commands.isPlayerConnected();
        if (connected_result.status == "error") {
            console.log("Connection error:", connected_result.error);
            return;
        }
        console.log("Connected");
        connected = connected_result.data;
        let details = await commands.getPlayingDetails();
        if (details.status == "error") {
            player_info = undefined;
            console.log("details error:", details.error);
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
    }, 500);
</script>

<div class="container">
    <Player {player_info} />
    <PlayerConnection {connected} />
</div>

<style>
    .container {
        position: absolute;
        width: 100vw;

        height: 6rem;
        overflow: hidden;
        bottom: 0;
    }
</style>
