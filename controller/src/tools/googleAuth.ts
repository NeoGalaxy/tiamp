import { signIn, signOut, refreshToken } from '@choochmeque/tauri-plugin-google-auth-api';

// Sign in with Google
export async function authenticateUser() {
    try {
        console.log('Authentificating...');
        const response = await signIn({
            clientId: import.meta.env.VITE_CLIENT_ID, // Client id is a public information
            clientSecret: import.meta.env.VITE_CLIENT_SECRET, // Required for desktop platforms
            scopes: ['openid'],
            // hostedDomain: 'example.com', // Optional: restrict to specific domain
            // loginHint: 'user@example.com', // Optional: pre-fill email
            // redirectUri: 'http://localhost:8080', // Optional: specify custom redirect URI
            // successHtmlResponse: '<h1>Success!</h1>' // Optional: custom success message (desktop)
        })
        console.log('Done.');

        console.log('ID Token:', response.idToken);
        console.log('Access Token:', response.accessToken);
        console.log('Refresh Token:', response.refreshToken);
        if (response.expiresAt !== undefined) {
            console.log('Expires at:', new Date(response.expiresAt * 1000));
        }

        logout(response.accessToken);
    } catch (error) {
        console.log('Failed.');
        console.error('Authentication failed:', error);
    }
}

// Sign out
export async function logout(accessToken?: string) {
    try {
        // With token revocation (recommended)
        await signOut({ accessToken });
        // Or local sign-out only
        // await signOut();
        console.log('Successfully signed out');
    } catch (error) {
        console.error('Sign out failed:', error);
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