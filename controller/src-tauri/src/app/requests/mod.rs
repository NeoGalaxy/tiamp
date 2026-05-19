use crate::app::requests::yt::YtClient;

pub mod grpc;
pub mod yt;

#[derive(Debug, Clone)]
pub struct ReqClient {
    inner: reqwest::Client,
}

impl ReqClient {
    pub fn yt(&self) -> YtClient<'_> {
        YtClient { inner: &self.inner }
    }

    pub(crate) fn new() -> Self {
        Self {
            inner: reqwest::Client::new(),
        }
    }
}
