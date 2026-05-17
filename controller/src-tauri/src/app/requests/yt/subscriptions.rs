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

#[allow(unused)]
pub enum GetSubsOrder {
    Alphabetical,
    Relevance,
    Unread,
}
impl GetSubsOrder {
    pub fn to_str(&self) -> &'static str {
        match self {
            GetSubsOrder::Alphabetical => "alphabetical",
            GetSubsOrder::Relevance => "relevance",
            GetSubsOrder::Unread => "unread",
        }
    }
}
