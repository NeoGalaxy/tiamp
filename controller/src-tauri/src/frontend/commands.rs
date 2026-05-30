use std::time::Duration;

use tokio::time::Instant;

use crate::{
    app::{
        communication::tiamc::{
            PlayerAddr, PlayingStatus, TiampClient, TiampConnectionError, VideoDetails,
        },
        login::LoginState,
        store::channels::{ChannelsStore, Video, YtChan},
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
    channels: tauri::State<'_, ChannelsStore>,
    start_index: u32,
    size: u32,
) -> Result<Vec<YtChan>, CommandError> {
    log::debug!("get_subs from {start_index} of size {size}");
    Ok(channels.get_subs(start_index as usize, size as usize).await)
}

#[tauri::command]
#[specta::specta]
pub async fn get_nb_subs(channels: tauri::State<'_, ChannelsStore>) -> Result<u32, CommandError> {
    Ok(channels.get_nb_subs().await as u32)
}

#[tauri::command]
#[specta::specta]
pub async fn get_chan_details(
    channels: tauri::State<'_, ChannelsStore>,
    chan_id: String,
) -> Result<YtChan, CommandError> {
    channels
        .get_chan_details(chan_id)
        .await
        .ok_or(CommandError::NotFound)
}

#[tauri::command]
#[specta::specta]
pub async fn get_chan_videos(
    channels: tauri::State<'_, ChannelsStore>,
    start_index: u32,
    size: u32,
    chan_id: String,
) -> Result<Vec<Video>, CommandError> {
    log::debug!("Get vids for id {chan_id}");
    channels
        .get_chan_vids(chan_id, start_index as usize, size as usize)
        .await
        .ok_or(CommandError::NotFound)
}

#[tauri::command]
#[specta::specta]
pub async fn get_vid_details(
    channels: tauri::State<'_, ChannelsStore>,
    vid_id: String,
) -> Result<Video, CommandError> {
    log::debug!("get_vid_details cmd: '{vid_id}'");
    channels
        .get_vid_details(vid_id)
        .await
        .ok_or(CommandError::NotFound)
}

#[tauri::command]
#[specta::specta]
pub async fn play_video(
    tiamp_client: tauri::State<'_, TiampClient>,
    video_id: String,
) -> Result<(), TiampConnectionError> {
    log::debug!("Play video cmd: '{video_id}'");
    Ok(tiamp_client.play_yt_video(video_id).await?)
}

#[tauri::command]
#[specta::specta]
pub async fn is_player_connected(
    tiamp_client: tauri::State<'_, TiampClient>,
) -> Result<bool, TiampConnectionError> {
    Ok(tiamp_client.is_connected().await?)
}

#[tauri::command]
#[specta::specta]
pub async fn list_player_connections(
    tiamp_client: tauri::State<'_, TiampClient>,
) -> Result<Vec<PlayerAddr>, TiampConnectionError> {
    Ok(tiamp_client.players().await?)
}

#[tauri::command]
#[specta::specta]
pub async fn connect_to_player(
    tiamp_client: tauri::State<'_, TiampClient>,
    player_id: Option<String>,
) -> Result<bool, TiampConnectionError> {
    Ok(tiamp_client.select_player(player_id).await?)
}

#[tauri::command]
#[specta::specta]
pub async fn get_playing_details(
    tiamp_client: tauri::State<'_, TiampClient>,
) -> Result<VideoDetails, TiampConnectionError> {
    Ok(tiamp_client.get_details().await?)
}
#[tauri::command]
#[specta::specta]
pub async fn get_playing_status(
    tiamp_client: tauri::State<'_, TiampClient>,
) -> Result<PlayingStatus, TiampConnectionError> {
    Ok(tiamp_client.get_status().await?)
}
#[tauri::command]
#[specta::specta]
pub async fn set_play(
    tiamp_client: tauri::State<'_, TiampClient>,
) -> Result<(), TiampConnectionError> {
    Ok(tiamp_client.set_play().await?)
}
#[tauri::command]
#[specta::specta]
pub async fn set_pause(
    tiamp_client: tauri::State<'_, TiampClient>,
) -> Result<(), TiampConnectionError> {
    Ok(tiamp_client.set_pause().await?)
}
#[tauri::command]
#[specta::specta]
pub async fn seek_relative(
    tiamp_client: tauri::State<'_, TiampClient>,
    time: f64,
) -> Result<(), TiampConnectionError> {
    Ok(tiamp_client.seek_relative(time).await?)
}
#[tauri::command]
#[specta::specta]
pub async fn seek_percent(
    tiamp_client: tauri::State<'_, TiampClient>,
    pos: f64,
) -> Result<(), TiampConnectionError> {
    Ok(tiamp_client.seek_percent(pos).await?)
}
#[tauri::command]
#[specta::specta]
pub async fn connect_updates(
    tiamp_client: tauri::State<'_, TiampClient>,
) -> Result<(), TiampConnectionError> {
    Ok(tiamp_client.connect_updates().await?)
}
