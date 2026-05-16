use specta_typescript::Typescript;
use tauri::Manager;
use tauri_specta::{collect_commands, collect_events};

use crate::{
    app::AppState,
    frontend::{commands, events::ChangeVidEvent},
};

mod frontend;
mod app {
    use tauri::AppHandle;

    use crate::frontend::events::ChangeVidEvent;

    #[derive(Default)]
    pub struct AppState {}

    impl AppState {
        pub fn start(&self, handle: &AppHandle) {
            println!("Running");
            ChangeVidEvent::Youtube {
                code: "lUCXQC0PdaY".to_owned(),
            }
            .send(handle);
            println!("Sent change vid");
        }
    }
}

pub fn build_types() {
    let builder = tauri_specta::Builder::<tauri::Wry>::new()
        // Then register them (separated by a comma)
        .commands(collect_commands![commands::ready])
        .events(collect_events![ChangeVidEvent]);

    #[cfg(debug_assertions)]
    builder
        .export(Typescript::default(), "../src/bindings.ts")
        .expect("Failed to export typescript bindings");
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    build_types();

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![commands::ready])
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.manage(AppState::default());

    app.run(|_app, event| match event {
        tauri::RunEvent::Ready => {}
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
