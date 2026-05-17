use std::time::Duration;

use tokio::time::Instant;

use crate::{
    app::{
        login::LoginState,
        store::subs::{SubscriptionsStore, YtSub},
    },
    frontend::types::{CommandError, CurrentState},
};

use super::types::RequestError;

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
pub async fn access_token(login_st: tauri::State<'_, LoginState>) -> Result<String, CommandError> {
    login_st.access_token().await.ok_or(CommandError::Request {
        err: RequestError::NotAuthenticated,
    })
}

#[tauri::command]
#[specta::specta]
pub async fn get_subs(
    subscriptions: tauri::State<'_, SubscriptionsStore>,
    start_index: u32,
    size: u32,
) -> Result<Vec<YtSub>, CommandError> {
    log::info!("get_subs from {start_index} of size {size}");
    Ok(subscriptions
        .get_subs(start_index as usize, size as usize)
        .await)
}

#[tauri::command]
#[specta::specta]
pub async fn get_nb_subs(
    subscriptions: tauri::State<'_, SubscriptionsStore>,
) -> Result<u32, CommandError> {
    Ok(subscriptions.get_nb_subs().await as u32)
}
