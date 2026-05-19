use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU32, Ordering},
};

use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::{
    AppHandle, Listener,
    async_runtime::{RwLock, spawn},
};

#[derive(Debug, Clone, Type, Serialize, Deserialize)]
pub enum PlayingResource {
    Yt(String),
}

pub const PROGRESS_DIVIDER: f64 = 100.0;

#[derive(Clone)]
pub struct PlayerState {
    resource: Arc<RwLock<Option<PlayingResource>>>,
    running: Arc<AtomicBool>,
    progress: Arc<AtomicU32>,
    total_length: Arc<AtomicU32>,
}

impl std::fmt::Debug for PlayerState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PlayerState")
            .field("resource", &self.resource)
            .field("running", &self.running)
            .field("progress", &self.progress)
            .field("total", &self.total_length)
            .finish()
    }
}

impl Default for PlayerState {
    fn default() -> Self {
        Self {
            resource: Default::default(),
            running: Default::default(),
            progress: Default::default(),
            total_length: Default::default(),
        }
    }
}

impl PlayerState {
    pub fn add_listeners(&self, app: &AppHandle) {
        let running = self.running.clone();
        app.listen("play", move |_| {
            let running = running.clone();
            println!("->> play");
            running.store(true, Ordering::Relaxed);
        });
        let running = self.running.clone();
        app.listen("pause", move |_| {
            let running = running.clone();
            println!("->> pause");
            running.store(false, Ordering::Relaxed);
        });

        let progress = self.progress.clone();
        app.listen("progress", move |event| {
            let progress = progress.clone();
            let Ok(value): Result<f64, _> = event.payload().parse() else {
                eprintln!("Can't parse progress from front {:?}", event.payload());
                return;
            };
            println!("->> progress {value}");
            let value = (value * PROGRESS_DIVIDER) as u32;
            spawn(async move { progress.store(value, Ordering::Relaxed) });
        });
    }
    pub async fn update_playing(&self, resource: Option<PlayingResource>, length: f64) {
        println!("->> Now playing {resource:?}");
        *self.resource.write().await = resource;
        let length = (length * PROGRESS_DIVIDER) as u32;
        self.total_length.store(length, Ordering::Relaxed);
    }
    pub async fn current_resource(&self) -> Option<PlayingResource> {
        self.resource.read().await.clone()
    }
    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }
    pub fn progress_time(&self) -> f64 {
        self.progress.load(Ordering::Relaxed) as f64 / PROGRESS_DIVIDER
    }
    pub fn progress_percent(&self) -> f64 {
        self.progress.load(Ordering::Relaxed) as f64
            / self.total_length.load(Ordering::Relaxed) as f64
    }
    pub fn total_length(&self) -> f64 {
        self.total_length.load(Ordering::Relaxed) as f64 / PROGRESS_DIVIDER
    }
}
