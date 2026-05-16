use serde::{Deserialize, Serialize};
use specta::Type;
use tauri_specta::Event;

#[derive(Type, Event, Serialize, Deserialize)]
pub enum CurrentState {
    Unlogged,
    Browsing,
}

#[derive(Type, Event, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CommandError {
    Request { err: RequestError },
    Other { err: String },
}

#[derive(Type, Event, Serialize, Deserialize)]
pub enum RequestError {
    NotAuthenticated,
}
