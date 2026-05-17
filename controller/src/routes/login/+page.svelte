<script lang="ts">
    import { goto } from "$app/navigation";
    import { commands } from "../../bindings";
    import { authenticateUser } from "../../tools/googleAuth";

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
    <button onclick={auth}>Login</button>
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
        border: 1px solid transparent;
        padding: 0.6em 1.2em;
        font-size: 1em;
        font-weight: 500;
        font-family: inherit;
        color: #0f0f0f;
        background-color: #ffffff;
        transition: border-color 0.25s;
        box-shadow: 0 2px 2px rgba(0, 0, 0, 0.2);
        width: 60vw;
    }

    button {
        cursor: pointer;
    }

    button:hover {
        border-color: #396cd8;
    }
    button:active {
        border-color: #396cd8;
        background-color: #e8e8e8;
    }

    button {
        outline: none;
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
