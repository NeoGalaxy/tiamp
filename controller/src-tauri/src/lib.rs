// use tauri::async_runtime::spawn;

// use crate::remote::login;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_google_auth::init())
        .invoke_handler(tauri::generate_handler![greet])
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
