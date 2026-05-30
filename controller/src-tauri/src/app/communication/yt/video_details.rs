use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Type, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetVideoDetailsRes {
    pub kind: String,
    pub etag: String,
    pub page_info: PageInfo,
    pub items: Vec<VideoRes>,
    pub next_page_token: Option<String>,
}

#[derive(Debug, Type, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageInfo {
    pub total_results: usize,
    pub results_per_page: usize,
}

#[derive(Debug, Type, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoRes {
    pub kind: String,
    pub etag: String,
    pub id: String,
    pub snippet: VideoSnippetRes,
}

#[derive(Debug, Type, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoSnippetRes {
    pub published_at: String,
    pub channel_id: String,
    pub title: String,
    pub description: String,
    pub thumbnails: ThumbnailListRes,
    pub channel_title: String,
    pub tags: Option<Vec<String>>,
    pub category_id: String,
    pub live_broadcast_content: String,
    pub default_language: Option<String>,
    pub default_audio_language: Option<String>,
    pub localized: LocalizedRes,
}

#[derive(Debug, Type, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalizedRes {
    pub title: String,
    pub description: String,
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
