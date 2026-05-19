use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::{AppHandle, Emitter};
use tauri_specta::Event;

#[derive(Type, Event, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ChangeVidEvent {
    Youtube { code: String },
}

impl ChangeVidEvent {
    pub fn send(&self, app: &AppHandle) {
        app.emit("change_vid", self).unwrap();
    }
}

#[derive(Type, Event, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SetPlayingEvent {
    Play,
    Pause,
}

impl SetPlayingEvent {
    pub fn send(&self, app: &AppHandle) {
        app.emit("set_playing", self).unwrap();
    }
}

#[derive(Type, Event, Serialize)]
#[serde(tag = "kind", content = "amount", rename_all = "snake_case")]
pub enum SeekEvent {
    Percent(f64),
    Forwards(f64),
    Backwards(f64),
    FromStart(f64),
    FromEnd(f64),
}

impl SeekEvent {
    pub fn send(&self, app: &AppHandle) {
        app.emit("set_playing", self).unwrap();
    }
}
