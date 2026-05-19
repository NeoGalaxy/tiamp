pub mod events;

pub mod commands {
    use crate::{
        app::{PlayerState, PlayingResource},
        frontend::events::ChangeVidEvent,
    };

    #[tauri::command]
    #[specta::specta]
    pub async fn update_playing(
        app: tauri::State<'_, PlayerState>,
        resource: ChangeVidEvent,
        length: f64,
    ) -> Result<(), String> {
        app.update_playing(
            Some(match resource {
                ChangeVidEvent::Youtube { code } => PlayingResource::Yt(code),
            }),
            length,
        )
        .await;
        Ok(())
    }

    #[tauri::command]
    #[specta::specta]
    pub async fn finish_playing(app: tauri::State<'_, PlayerState>) -> Result<(), String> {
        app.update_playing(None, 100.0).await;
        Ok(())
    }
}
