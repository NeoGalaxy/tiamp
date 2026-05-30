use std::sync::Arc;

use tokio::{sync::RwLock, time::Instant};

use crate::frontend::types::CurrentState;

struct LoginStateInner {
    access_token: Option<String>,
    refresh_token: Option<String>,
    id_token: Option<String>,
    expires_at: Option<Instant>,
}

#[derive(Default, Clone)]
pub struct LoginState {
    inner: Arc<RwLock<Option<LoginStateInner>>>,
}

impl LoginState {
    pub async fn current_state(&self) -> CurrentState {
        let this = self.inner.read().await;
        if this.is_some() {
            CurrentState::Browsing
        } else {
            CurrentState::Unlogged
        }
    }

    pub async fn set(
        &self,
        access_token: String,
        refresh_token: Option<String>,
        id_token: Option<String>,
        expires_at: Option<Instant>,
    ) {
        let mut this = self.inner.write().await;
        *this = Some(LoginStateInner {
            access_token: Some(access_token),
            refresh_token,
            id_token,
            expires_at,
        });
    }

    pub async fn access_token(&self) -> Option<String> {
        let inner = self.inner.read().await;
        let inner = inner.as_ref()?;
        inner.access_token.clone()
    }

    pub fn api_key(&self) -> &'static str {
        include_str!("../api.key")
    }
}
