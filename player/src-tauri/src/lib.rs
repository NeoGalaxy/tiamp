use specta_typescript::Typescript;
use tauri::{Manager, async_runtime::spawn};
use tauri_specta::{collect_commands, collect_events};

use crate::{
    app::PlayerState,
    communication::MyPlayer,
    frontend::{
        commands,
        events::{ChangeVidEvent, SeekEvent, SetPlayingEvent},
    },
};

mod app;
mod communication;
mod frontend;

pub fn build_types() {
    let builder = tauri_specta::Builder::<tauri::Wry>::new()
        // Then register them (separated by a comma)
        .commands(collect_commands![
            commands::update_playing,
            commands::finish_playing
        ])
        .events(collect_events![ChangeVidEvent, SetPlayingEvent, SeekEvent]);

    #[cfg(debug_assertions)]
    builder
        .export(Typescript::default(), "../src/bindings.ts")
        .expect("Failed to export typescript bindings");
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    build_types();

    let state = PlayerState::default();

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::update_playing,
            commands::finish_playing
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.manage(state.clone());

    app.run(move |app, event| match event {
        tauri::RunEvent::Ready => {
            state.add_listeners(app);
            spawn(MyPlayer::new(app.clone(), state.clone()).run("[::]:50051".parse().unwrap()));
        }
        tauri::RunEvent::WindowEvent { .. } => (),
        tauri::RunEvent::WebviewEvent { .. } => (),
        tauri::RunEvent::MainEventsCleared => (),
        tauri::RunEvent::MenuEvent(_menu_event) => (),
        tauri::RunEvent::Resumed => (),
        tauri::RunEvent::ExitRequested { .. } => {}
        tauri::RunEvent::Exit => (),
        _ => (),
    });
}
