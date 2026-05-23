use serde::{Deserialize, Serialize};
use specta::Type;
use tauri_specta::Event;

use crate::app::communication::yt::ApiReqError;

#[derive(Type, Event, Serialize, Deserialize)]
pub enum CurrentState {
    Unlogged,
    Browsing,
}

#[derive(Type, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CommandError {
    NotFound,
    Request { err: RequestError },
    Other { err: String },
}

impl From<RequestError> for CommandError {
    fn from(err: RequestError) -> Self {
        CommandError::Request { err }
    }
}

impl From<ApiReqError> for CommandError {
    fn from(err: ApiReqError) -> Self {
        CommandError::Request { err: err.into() }
    }
}

#[derive(Type, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RequestError {
    NotAuthenticated,
    Api(ApiReqError),
}

impl From<ApiReqError> for RequestError {
    fn from(err: ApiReqError) -> Self {
        RequestError::Api(err)
    }
}
