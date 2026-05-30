use crate::{
    app::{
        communication::{ReqClient, tiamc::TiampClient},
        login::LoginState,
        store::channels::ChannelsStore,
    },
    frontend::{commands, events},
};
use log::LevelFilter;
use specta_typescript::Typescript;
use tauri::{Manager, async_runtime::spawn};
use tauri_specta::{collect_commands, collect_events};

mod app;
mod frontend;

pub fn build_types() {
    let builder = tauri_specta::Builder::<tauri::Wry>::new()
        // Then register them (separated by a comma)
        .commands(collect_commands![
            commands::current_state,
            commands::login_successful,
            commands::access_token,
            commands::get_subs,
            commands::get_nb_subs,
            commands::get_chan_details,
            commands::get_chan_videos,
            commands::get_vid_details,
            commands::play_video,
            commands::is_player_connected,
            commands::get_playing_details,
            commands::get_playing_status,
            commands::set_play,
            commands::set_pause,
            commands::seek_relative,
            commands::seek_percent,
            commands::connect_updates,
            commands::list_player_connections,
            commands::connect_to_player,
        ])
        .events(collect_events![events::RenewTokenEvent]);

    #[cfg(debug_assertions)]
    builder
        .export(Typescript::default(), "../src/bindings.ts")
        .expect("Failed to export typescript bindings");
}

use android_logger::{Config, FilterBuilder};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    android_logger::init_once(
        Config::default()
            .with_max_level(LevelFilter::Info) // limit log level
            .with_tag("tiampcLog")
            .with_filter(FilterBuilder::new().parse("off,tiampc_lib=trace").build()),
    );
    log::info!("Starting");

    // State
    let login = LoginState::default();
    let client = ReqClient::new();
    let sub_store = ChannelsStore::new(login.clone(), client.clone());

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_google_auth::init())
        .invoke_handler(tauri::generate_handler![
            commands::current_state,
            commands::login_successful,
            commands::access_token,
            commands::get_subs,
            commands::get_nb_subs,
            commands::get_chan_details,
            commands::get_chan_videos,
            commands::get_vid_details,
            commands::play_video,
            commands::is_player_connected,
            commands::get_playing_details,
            commands::get_playing_status,
            commands::set_play,
            commands::set_pause,
            commands::seek_relative,
            commands::seek_percent,
            commands::connect_updates,
            commands::list_player_connections,
            commands::connect_to_player,
        ])
        .manage(login)
        .manage(client)
        .manage(sub_store)
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(|app, event| match event {
        tauri::RunEvent::Ready => {
            let app = app.clone();
            spawn(async move {
                let client = TiampClient::new().await;
                app.manage(client);
            });
        }
        tauri::RunEvent::WindowEvent { .. } => (),
        tauri::RunEvent::WebviewEvent { .. } => (),
        tauri::RunEvent::MainEventsCleared => (),
        // tauri::RunEvent::MenuEvent(_menu_event) => (),
        tauri::RunEvent::Resumed => (),
        tauri::RunEvent::ExitRequested { .. } => {}
        tauri::RunEvent::Exit => (),
        _ => (),
    });
}
