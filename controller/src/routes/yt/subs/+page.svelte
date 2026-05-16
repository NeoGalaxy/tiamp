<script lang="ts">
    import { onMount } from "svelte";
    import { commands } from "../../../bindings";
    import { logout } from "../../../tools/googleAuth";

    let res = "requesting...";

    onMount(async () => {
        const r = await commands.getSubs(0, 5);
        console.log(r);
        if (r.status == "ok") {
            res = JSON.stringify(r.data);
        } else {
            res = JSON.stringify(r.error.err);
        }
        logout(
            ((await commands.accessToken()) as { status: "ok"; data: string })
                .data,
        );
    });
</script>

<main class="container">
    <p>{res}</p>
</main>

<style>
</style>
