use reqwest::header::{ACCEPT, AUTHORIZATION};
use serde::Serialize;
use specta::Type;

#[derive(Type, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ApiReqError {
    SendError { err: String },
    ReceptionError { err: String },
    Other { code: u16, detail: String },
}

impl ApiReqError {
    async fn from_res(value: reqwest::Response) -> Self {
        Self::Other {
            code: value.status().as_u16(),
            detail: value
                .text()
                .await
                .unwrap_or_else(|e| format!("Can't read body: {e}")),
        }
    }
}

pub struct YtClient<'a> {
    pub(super) inner: &'a reqwest::Client,
}

impl YtClient<'_> {
    pub async fn get_subs(&self, access_token: String) -> Result<String, ApiReqError> {
        let res = self
            .inner
            .get("https://www.googleapis.com/youtube/v3/subscriptions")
            .header(AUTHORIZATION, format!("Bearer {access_token}"))
            .header(ACCEPT, "application/json")
            .query(&[("part", "contentDetails,id,snippet"), ("mine", "true")])
            .send()
            .await
            .map_err(|err| ApiReqError::SendError {
                err: err.without_url().to_string(),
            })?;

        if !res.status().is_success() {
            return Err(ApiReqError::from_res(res).await);
        }
        return Ok(res
            .text()
            .await
            .map_err(|err| ApiReqError::ReceptionError {
                err: err.without_url().to_string(),
            })?);
    }
}
