use reqwest::header::{ACCEPT, AUTHORIZATION};
use serde::{Serialize, de::DeserializeOwned};
use specta::Type;

use crate::app::requests::yt::subscriptions::{DetailedSubRes, GetSubsRes, SubRes};

#[derive(Type, Serialize, Debug)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ApiReqError {
    SendError { err: String },
    ReceptionError { err: String },
    Other { code: u16, detail: String },

    Unauthenticated { msg: String },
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

pub mod subscriptions {
    use serde::{Deserialize, Serialize};
    use specta::Type;

    #[derive(Debug, Type, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub struct GetSubsRes<S: SubRes> {
        pub kind: String,
        pub etag: String,
        pub next_page_token: Option<String>,
        pub page_info: PageInfo,
        pub items: Vec<S>,
    }

    #[derive(Debug, Type, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub struct PageInfo {
        pub total_results: usize,
        pub results_per_page: usize,
    }

    pub trait SubRes {
        fn part_query() -> &'static str;
    }
    #[derive(Debug, Type, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub struct SimpleSubRes {
        pub kind: String,
        pub etag: String,
        pub id: String,
    }
    impl SubRes for SimpleSubRes {
        fn part_query() -> &'static str {
            "id"
        }
    }

    #[derive(Debug, Type, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub struct DetailedSubRes {
        pub kind: String,
        pub etag: String,
        pub id: String,
        pub snippet: ChanSnippetRes,
        pub content_details: ContentDetailsRes,
    }
    impl SubRes for DetailedSubRes {
        fn part_query() -> &'static str {
            "contentDetails,snippet,id"
        }
    }

    #[derive(Debug, Type, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub struct ContentDetailsRes {
        pub total_item_count: u64,
        pub new_item_count: u32,
        pub activity_type: ActivityTypeRes,
    }

    #[derive(Debug, Type, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub struct ChanSnippetRes {
        pub published_at: String,
        pub title: String,
        pub description: String,
        pub resource_id: ResourceIdRes,
        pub channel_id: String,
        pub thumbnails: ThumbnailListRes,
    }

    #[derive(Debug, Type, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub struct ResourceIdRes {
        pub kind: String,
        pub channel_id: String,
    }

    #[derive(Debug, Type, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub struct ThumbnailListRes {
        pub default: Option<ThumbnailRes>,
        pub medium: Option<ThumbnailRes>,
        pub high: Option<ThumbnailRes>,
        pub standard: Option<ThumbnailRes>,
        pub maxres: Option<ThumbnailRes>,
    }

    #[derive(Debug, Type, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub struct ThumbnailRes {
        pub url: String,
        pub width: Option<u32>,
        pub height: Option<u32>,
    }

    #[derive(Debug, Type, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum ActivityTypeRes {
        All,
        Uploads,
    }
}

pub struct YtClient<'a> {
    pub(super) inner: &'a reqwest::Client,
}

#[allow(unused)]
pub enum GetSubsOrder {
    Alphabetical,
    Relevance,
    Unread,
}
impl GetSubsOrder {
    fn to_str(&self) -> &'static str {
        match self {
            GetSubsOrder::Alphabetical => "alphabetical",
            GetSubsOrder::Relevance => "relevance",
            GetSubsOrder::Unread => "unread",
        }
    }
}

impl YtClient<'_> {
    // TODO: avoid monomorphism?
    pub async fn list_subs<S: SubRes + DeserializeOwned>(
        &self,
        access_token: &str,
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
        let res = self
            .inner
            .get("https://www.googleapis.com/youtube/v3/subscriptions")
            .header(AUTHORIZATION, format!("Bearer {access_token}"))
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
        return Ok(res.json::<GetSubsRes<S>>().await.map_err(|err| {
            ApiReqError::ReceptionError {
                err: err.without_url().to_string(),
            }
        })?);
    }

    pub async fn get_subs_details(
        &self,
        access_token: &str,
        channels_ids: &[&str],
        page_token: Option<&str>,
    ) -> Result<GetSubsRes<DetailedSubRes>, ApiReqError> {
        let ids = channels_ids.join(",");
        let mut query = vec![
            ("part", DetailedSubRes::part_query()),
            ("order", GetSubsOrder::Alphabetical.to_str()),
            ("id", &ids),
        ];
        if let Some(t) = page_token.as_ref() {
            query.push(("pageToken", &t));
        }
        let res = self
            .inner
            .get("https://www.googleapis.com/youtube/v3/subscriptions")
            .header(AUTHORIZATION, format!("Bearer {access_token}"))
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
        return Ok(res
            .json::<GetSubsRes<DetailedSubRes>>()
            .await
            .map_err(|err| ApiReqError::ReceptionError {
                err: err.without_url().to_string(),
            })?);
    }
}
