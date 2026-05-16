use crate::app::requests::yt::YtClient;

pub mod yt;

pub struct ReqClient {
    inner: reqwest::Client,
}

impl ReqClient {
    pub fn yt(&self) -> YtClient<'_> {
        YtClient { inner: &self.inner }
    }
}
