<script lang="ts">
  import { goto } from "$app/navigation";
  import { onMount } from "svelte";
  import { commands } from "../bindings";

  onMount(async () => {
    let state = await commands.currentState();
    if (state.status == "error") {
      console.error("Current state returned an error:", state.error);
    } else {
      switch (state.data) {
        case "Browsing":
          goto("/yt/subs");
          return;
        case "Unlogged":
          goto("/login");
          return;
      }
    }
    goto("/login");
  });
</script>

<style>
</style>
