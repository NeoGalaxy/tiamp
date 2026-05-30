use std::vec;

use reqwest::{
    Method,
    header::{ACCEPT, AUTHORIZATION},
};
use serde::{Serialize, de::DeserializeOwned};
use specta::Type;

use crate::app::{
    communication::yt::{
        channels::GetChansRes,
        playlist_items::GetPlaylistItemsRes,
        subscriptions::{DetailedSubRes, GetSubsOrder, GetSubsRes, SubRes},
        video_details::GetVideoDetailsRes,
    },
    login::LoginState,
};

pub mod channels;
pub mod playlist_items;
pub mod subscriptions;
pub mod video_details;

#[derive(Type, Serialize, Debug)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ApiReqError {
    SendError { err: String },
    ReceptionError { err: String },
    ParsingError { err: String },
    Other { code: u16, detail: String },
    NoToken,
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
    async fn call_no_auth<T: DeserializeOwned>(
        &self,
        method: Method,
        url: &str,
        login: &LoginState,
        query: impl ToOwned<Owned = Vec<(&str, &str)>>,
    ) -> Result<T, ApiReqError> {
        let mut query = query.to_owned();
        query.push(("key", login.api_key()));
        let res = self
            .inner
            .request(method, url)
            .header(ACCEPT, "application/json")
            .query(&query)
            .send()
            .await
            .map_err(|err| ApiReqError::SendError {
                err: err.without_url().to_string(),
            })?;
        if !res.status().is_success() {
            return Err(ApiReqError::from_res(res).await);
        }
        let bytes = res
            .bytes()
            .await
            .map_err(|err| ApiReqError::ReceptionError {
                err: err.without_url().to_string(),
            })?;
        Ok(serde_json::from_slice::<'_, T>(&bytes).map_err(|err| {
            log::debug!("Error parsing {}", String::from_utf8_lossy(&bytes));
            ApiReqError::ParsingError {
                err: err.to_string(),
            }
        })?)
    }
    async fn call<T: DeserializeOwned>(
        &self,
        method: Method,
        url: &str,
        login: &LoginState,
        query: &[(&str, &str)],
    ) -> Result<T, ApiReqError> {
        let token = login.access_token().await.ok_or(ApiReqError::NoToken)?;
        let res = self
            .inner
            .request(method, url)
            .header(AUTHORIZATION, format!("Bearer {token}"))
            .header(ACCEPT, "application/json")
            .query(query)
            .send()
            .await
            .map_err(|err| ApiReqError::SendError {
                err: err.without_url().to_string(),
            })?;
        if !res.status().is_success() {
            return Err(ApiReqError::from_res(res).await);
        }
        let bytes = res
            .bytes()
            .await
            .map_err(|err| ApiReqError::ReceptionError {
                err: err.without_url().to_string(),
            })?;
        Ok(serde_json::from_slice::<'_, T>(&bytes).map_err(|err| {
            log::debug!("Error parsing {}", String::from_utf8_lossy(&bytes));
            ApiReqError::ParsingError {
                err: err.to_string(),
            }
        })?)
    }

    pub async fn list_subs<S: SubRes + DeserializeOwned>(
        &self,
        access_token: &LoginState,
        page_token: Option<&str>,
        order: GetSubsOrder,
    ) -> Result<GetSubsRes<S>, ApiReqError> {
        let mut query = vec![
            ("part", S::part_query()),
            ("mine", "true"),
            ("order", order.to_str()),
            ("maxResults", "50"),
        ];
        if let Some(t) = page_token.as_ref() {
            query.push(("pageToken", &t));
        }
        self.call(
            Method::GET,
            "https://www.googleapis.com/youtube/v3/subscriptions",
            access_token,
            &query,
        )
        .await
    }

    pub async fn get_subs_details(
        &self,
        access_token: &LoginState,
        subs_ids: &[&str],
        page_token: Option<&str>,
    ) -> Result<GetSubsRes<DetailedSubRes>, ApiReqError> {
        let ids = subs_ids.join(",");
        let mut query = vec![
            ("part", DetailedSubRes::part_query()),
            ("order", GetSubsOrder::Alphabetical.to_str()),
            ("id", &ids),
        ];
        if let Some(t) = page_token.as_ref() {
            query.push(("pageToken", &t));
        }
        self.call(
            Method::GET,
            "https://www.googleapis.com/youtube/v3/subscriptions",
            access_token,
            &query,
        )
        .await
    }

    pub async fn get_chans_details(
        &self,
        access_token: &LoginState,
        channels_ids: &[&str],
        page_token: Option<&str>,
    ) -> Result<GetChansRes, ApiReqError> {
        let ids = channels_ids.join(",");
        let mut query = vec![
            (
                "part",
                "brandingSettings,contentDetails,contentOwnerDetails,id,localizations,snippet,statistics,status,topicDetails",
            ),
            ("id", &ids), // or "forHandle" or "forUsername"
            ("maxResults", "50"),
        ];
        if let Some(t) = page_token.as_ref() {
            query.push(("pageToken", &t));
        }
        self.call(
            Method::GET,
            "https://content-youtube.googleapis.com/youtube/v3/channels",
            access_token,
            &query,
        )
        .await
    }

    pub async fn get_vid_details(
        &self,
        access_token: &LoginState,
        videos_ids: &[&str],
        page_token: Option<&str>,
    ) -> Result<GetVideoDetailsRes, ApiReqError> {
        let ids = videos_ids.join(",");
        let mut query = vec![("part", "snippet"), ("id", &ids), ("maxResults", "50")];
        if let Some(t) = page_token.as_ref() {
            query.push(("pageToken", &t));
        }
        self.call_no_auth(
            Method::GET,
            "https://www.googleapis.com/youtube/v3/videos",
            access_token,
            query,
        )
        .await
    }

    pub async fn list_playlist(
        &self,
        access_token: &LoginState,
        playlist_id: &str,
        page_token: Option<&str>,
    ) -> Result<GetPlaylistItemsRes, ApiReqError> {
        log::debug!("list_playlist {playlist_id}, {page_token:?}");
        let mut query = vec![
            ("playlistId", playlist_id),
            ("part", "id,snippet,contentDetails"),
            ("maxResults", "25"),
        ];
        if let Some(t) = page_token.as_ref() {
            query.push(("pageToken", &t));
        }
        self.call(
            Method::GET,
            "https://www.googleapis.com/youtube/v3/playlistItems",
            access_token,
            &query,
        )
        .await
    }
}
