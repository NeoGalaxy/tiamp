<script lang="ts">
    import { goto } from "$app/navigation";
    import { commands } from "../../../bindings";
    import { authenticateUser } from "../../../tools/googleAuth";

    let output = "";
    let outputKind: "success" | "info" | "err" = "info";
    async function auth() {
        outputKind = "info";
        output = "Logging in...";
        const authRes = await authenticateUser();

        if (!authRes.success) {
            output = "Login failed.";
            outputKind = "err";
            console.log("Auth failed:", authRes.err);
            return;
        }
        console.log(authRes.val);
        output = "Successfully logged-in.";
        outputKind = "success";
        commands.loginSuccessful(
            authRes.val.accessToken,
            authRes.val.refreshToken ?? null,
            authRes.val.idToken ?? null,
            authRes.val.expiresAt ?? null,
        );
        goto("/yt/subs");
    }
</script>

<main class="container">
    <h1>TiampCtl</h1>
    <p>Control your Tiam Player</p>
    <button onclick={auth}>Login to Youtube</button>
    <p
        class={[
            "output",
            {
                success: outputKind == "success",
                info: outputKind == "info",
                err: outputKind == "err",
            },
        ]}
    >
        {output}
    </p>
</main>

<style>
    .container {
        margin: 0;
        display: flex;
        flex-direction: column;
        justify-content: center;
        align-items: center;
        text-align: center;
        height: 100vh;
        width: 100vw;

        gap: 1em;
    }

    h1 {
        text-align: center;
        font-family: "AkayaKanadaka";
        font-size: 4rem;
    }

    p {
        margin: 0.7em;
    }

    button {
        border-radius: 8px;
        border: 2px solid transparent;
        padding: 0.6em 1.2em;
        font-size: 1em;
        font-weight: 500;
        font-family: inherit;
        color: var(--rev-tx);
        background-color: var(--rev-bg);
        transition: border-color 0.25s;
        width: 60vw;
        cursor: pointer;
    }

    button:hover {
        border-color: var(--sep-main-rev-outline-visible);
    }
    button:active {
        border-color: var(--sep-main-rev-outline-visible);
        background-color: var(--rev-secondary-bg);
    }

    .output {
        font-weight: 500;

        &.info {
            color: var(--blue-tx);
        }

        &.success {
            color: var(--green-tx);
        }

        &.err {
            color: var(--red-tx);
        }
    }
</style>
