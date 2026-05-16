use serde::Serialize;
use specta::Type;
use tauri::{AppHandle, Emitter};
use tauri_specta::Event;

#[derive(Type, Event, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub struct RenewTokenEvent {
    refresh_token: String,
}

impl RenewTokenEvent {
    pub(crate) fn new(refresh_token: String) -> Self {
        Self { refresh_token }
    }

    pub fn send(&self, app: &AppHandle) {
        app.emit("renew_token", self).unwrap();
    }
}
