<script lang="ts">
    import { onMount } from "svelte";
    import { commands } from "../../../bindings";
    import { logout } from "../../../tools/googleAuth";

    let res = "requesting...";
    console.log("AA");

    onMount(async () => {
        console.log("blblbl");
        const r = await commands.getSubs();
        console.log(r);
        if (r.status == "ok") {
            res = r.data;
        } else {
            res = r.error.err;
        }
    });
</script>

<main class="container">
    <p>{res}</p>
</main>

<style>
</style>
