use serde::Serialize;
use specta::Type;
use tauri::{AppHandle, Emitter};
use tauri_specta::Event;

#[derive(Type, Event, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ChangeVidEvent {
    Youtube {
        code: String,
    }
}

impl ChangeVidEvent {
    pub fn send(&self, app: &AppHandle) {
        app.emit("change_vid", self).unwrap();
    }
}
