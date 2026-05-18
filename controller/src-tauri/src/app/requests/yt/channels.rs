use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Type, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetChansRes {
    pub kind: String,
    pub etag: String,
    pub next_page_token: Option<String>,
    pub page_info: PageInfo,
    pub items: Vec<ChannelRes>,
}

#[derive(Debug, Type, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageInfo {
    pub total_results: usize,
    pub results_per_page: usize,
}

#[derive(Debug, Type, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChannelRes {
    pub kind: String,
    pub etag: String,
    pub id: String,
    pub snippet: ChannelSnippetRes,
    pub content_details: ChannelContentDetailsRes,
    pub statistics: ChannelStatisticsRes,
    pub topic_details: TopicDetailsRes,
    pub status: ChannelStatusRes,
    pub branding_settings: BrandingSettingsRes,
    pub content_owner_details: ContentOwnerDetailsRes,
}

#[derive(Debug, Type, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChannelSnippetRes {
    pub title: String,
    pub description: String,
    pub custom_url: Option<String>,
    pub published_at: String,
    pub thumbnails: ThumbnailListRes,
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

#[derive(Debug, Type, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChannelContentDetailsRes {
    pub related_playlists: RelatedPlaylistsRes,
}

#[derive(Debug, Type, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RelatedPlaylistsRes {
    pub likes: String,
    pub uploads: String,
}

#[derive(Debug, Type, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ChannelStatisticsRes {
    pub view_count: String,
    pub subscriber_count: String,
    pub hidden_subscriber_count: bool,
    pub video_count: String,
}

#[derive(Debug, Type, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicDetailsRes {
    //pub topic_ids: Vec<String>,
    pub topic_categories: Vec<String>,
}

#[derive(Debug, Type, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChannelStatusRes {
    pub privacy_status: String,
    pub is_linked: bool,
    pub long_uploads_status: String,
    pub made_for_kids: Option<bool>,
}

#[derive(Debug, Type, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrandingSettingsRes {
    pub channel: BrandingChannelRes,
    pub image: Option<BrandingImageRes>,
}

#[derive(Debug, Type, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrandingChannelRes {
    pub title: String,
    pub description: String,
}

#[derive(Debug, Type, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrandingImageRes {
    pub banner_external_url: Option<String>,
}

#[derive(Debug, Type, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContentOwnerDetailsRes {}
