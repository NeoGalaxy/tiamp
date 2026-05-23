use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Type, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetPlaylistItemsRes {
    pub kind: String,
    pub etag: String,
    pub next_page_token: Option<String>,
    pub page_info: PageInfo,
    pub items: Vec<PlaylistItemRes>,
}

#[derive(Debug, Type, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageInfo {
    pub total_results: usize,
    pub results_per_page: usize,
}

#[derive(Debug, Type, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistItemRes {
    pub kind: String,
    pub etag: String,
    pub id: String,
    pub snippet: PlaylistItemSnippetRes,
    pub content_details: PlaylistItemContentDetailsRes,
}

#[derive(Debug, Type, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistItemSnippetRes {
    pub published_at: String,
    pub channel_id: String,
    pub title: String,
    pub description: String,
    pub thumbnails: ThumbnailListRes,
    pub channel_title: Option<String>,
    pub playlist_id: String,
    pub position: u32,
    pub resource_id: ResourceIdRes,
    pub video_owner_channel_title: Option<String>,
    pub video_owner_channel_id: Option<String>,
}

#[derive(Debug, Type, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceIdRes {
    pub kind: String,
    pub video_id: String,
}

#[derive(Debug, Type, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistItemContentDetailsRes {
    pub video_id: String,
    pub video_published_at: String,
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
