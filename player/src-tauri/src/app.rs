use tauri::AppHandle;

use crate::frontend::events::ChangeVidEvent;

#[derive(Default)]
pub struct AppState {}

impl AppState {
    pub fn start(&self, handle: &AppHandle) {
        // println!("Running");
        // ChangeVidEvent::Youtube {
        //     code: "lUCXQC0PdaY".to_owned(),
        // }
        // .send(handle);
        // println!("Sent change vid");
    }
}
