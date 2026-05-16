pub mod events;

pub mod commands {
    use tauri::AppHandle;

    use crate::app::AppState;

    // remember to call `.manage(MyState::default())`
    #[tauri::command]
    #[specta::specta]
    pub async fn ready(app: tauri::State<'_, AppState>, handle: AppHandle) -> Result<(), String> {
        app.start(&handle);
        Ok(())
    }
}
