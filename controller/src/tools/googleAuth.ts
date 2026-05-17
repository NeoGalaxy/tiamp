import { signIn, signOut, refreshToken, type TokenResponse } from '@choochmeque/tauri-plugin-google-auth-api';
import { err, ok, type Res } from './resultTypes';

// Sign in with Google
export async function authenticateUser(): Promise<Res<TokenResponse>> {
    console.log("starting auth");
    try {
        const response = await signIn({
            clientId: import.meta.env.VITE_CLIENT_ID, // Client id is a public information
            // clientSecret: import.meta.env.VITE_CLIENT_SECRET, // Required for desktop platforms
            scopes: ['https://www.googleapis.com/auth/youtube.readonly'],
            // hostedDomain: 'example.com', // Optional: restrict to specific domain
            // loginHint: 'user@example.com', // Optional: pre-fill email
            // redirectUri: 'http://localhost:8080', // Optional: specify custom redirect URI
            // successHtmlResponse: '<h1>Success!</h1>' // Optional: custom success message (desktop)
        })

        console.log(`Got token: ${response.accessToken}`);

        return ok(response);
    } catch (error) {
        console.error(`Failed auth`);
        return err(error);
    }
}

// Sign out
export async function logout(accessToken?: string): Promise<Res<undefined>> {
    try {
        // With token revocation (recommended)
        // await signOut({ accessToken, flowType: "native" });
        await signOut({ flowType: "native" });
        // Or local sign-out only
        // await signOut();
        console.log('Successfully signed out');
        return ok();
    } catch (error) {
        return err(error);
    }
}

// Refresh tokens
export async function refreshUserToken(storedRefreshToken: string) {
    try {
        const response = await refreshToken({
            refreshToken: storedRefreshToken,
            clientId: 'YOUR_GOOGLE_CLIENT_ID',
            clientSecret: 'YOUR_CLIENT_SECRET' // Required for desktop
        });
        console.log('New Access Token:', response.accessToken);
    } catch (error) {
        console.error('Token refresh failed:', error);
    }
}