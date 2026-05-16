use std::time::{Duration, Instant};

use reqwest::header::{ACCEPT, AUTHORIZATION};

use crate::{
    app::LoginState,
    frontend::types::{CommandError, CurrentState, RequestError},
};

#[tauri::command]
#[specta::specta]
pub async fn current_state(
    login_st: tauri::State<'_, LoginState>,
) -> Result<CurrentState, CommandError> {
    Ok(login_st.current_state().await)
}

#[tauri::command]
#[specta::specta]
pub async fn login_successful(
    login_st: tauri::State<'_, LoginState>,
    access_token: String,
    mut refresh_token: Option<String>,
    mut id_token: Option<String>,
    expires_at: Option<i32>,
) -> Result<(), CommandError> {
    log::debug!("Expire at: {}", expires_at.unwrap_or_default());
    login_st
        .set(
            access_token,
            refresh_token.take_if(|t| !t.is_empty()),
            id_token.take_if(|t| !t.is_empty()),
            expires_at.map(|e| Instant::now() + Duration::from_secs(e as _)),
        )
        .await;
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn access_token(
    login_st: tauri::State<'_, LoginState>,
) -> Result<Option<String>, CommandError> {
    Ok(login_st.access_token().await)
}

#[tauri::command]
#[specta::specta]
pub async fn get_subs(login_st: tauri::State<'_, LoginState>) -> Result<String, CommandError> {
    let token = login_st.access_token().await.ok_or(CommandError::Request {
        err: RequestError::NotAuthenticated,
    })?;
    let client = reqwest::Client::new();
    let subs = client
        .get("https://www.googleapis.com/youtube/v3/subscriptions")
        .header(AUTHORIZATION, format!("Bearer {token}"))
        .header(ACCEPT, "application/json")
        .query(&[
            ("part", "contentDetails,id,snippet,subscriberSnippet"),
            ("mine", "true"),
        ])
        .send()
        .await
        .map_err(|e| CommandError::Other {
            err: format!("Can't send: {}", dbg!(e)),
        })?;

    return dbg!(subs.text().await).map_err(|e| CommandError::Other {
        err: format!("Err during rcp: {}", e),
    });
}
