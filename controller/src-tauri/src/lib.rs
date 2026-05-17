use crate::{
    app::{login::LoginState, requests::ReqClient, store::channels::ChannelsStore},
    frontend::{commands, events},
};
use log::LevelFilter;
use specta_typescript::Typescript;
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
            .with_max_level(LevelFilter::Debug) // limit log level
            .with_tag("tiampcLog")
            .with_filter(FilterBuilder::new().parse("off,tiampc_lib=trace").build()),
    );
    log::info!("Starting");

    // State
    let login = LoginState::default();
    let client = ReqClient::new();
    let sub_store = ChannelsStore::new(login.clone(), client.clone());

    let app = tauri::Builder::default()
        // .plugin(
        //     tauri_plugin_log::Builder::new()
        //         .level(tauri_plugin_log::log::LevelFilter::Info)
        //         .build(),
        // )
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
        ])
        .manage(login)
        .manage(client)
        .manage(sub_store)
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(|_app, event| match event {
        tauri::RunEvent::Ready => {
            // spawn(login());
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
