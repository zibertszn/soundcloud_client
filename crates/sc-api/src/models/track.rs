use serde::Deserialize;
use serde_json::Value;

use crate::models::User;

#[derive(Debug, Deserialize)]
pub struct Track {
    pub id: i64,
    pub kind: Option<String>,
    pub urn: Option<String>,
    pub uri: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub permalink: Option<String>,
    pub permalink_url: Option<String>,
    pub created_at: Option<String>,
    pub last_modified: Option<String>,
    pub display_date: Option<String>,
    pub release_date: Option<String>,
    pub duration: Option<u64>,
    pub full_duration: Option<u64>,
    pub user_id: Option<i64>,
    pub user: Option<User>,
    pub artwork_url: Option<String>,
    pub waveform_url: Option<String>,
    pub genre: Option<String>,
    pub tag_list: Option<String>,
    pub license: Option<String>,
    pub sharing: Option<String>,
    pub public: Option<bool>,
    pub state: Option<String>,
    pub embeddable_by: Option<String>,
    pub downloadable: Option<bool>,
    pub streamable: Option<bool>,
    pub has_downloads_left: Option<bool>,
    pub commentable: Option<bool>,
    pub comment_count: Option<u64>,
    pub likes_count: Option<u64>,
    pub reposts_count: Option<u64>,
    pub playback_count: Option<u64>,
    pub download_count: Option<u64>,
    pub publisher_metadata: Option<Value>,
    pub media: Option<TrackMedia>,
    pub track_authorization: Option<String>,
    pub monetization_model: Option<String>,
    pub policy: Option<String>,
    pub visuals: Option<Value>,
}

#[derive(Debug, Deserialize)]
pub struct TrackMedia {
    pub transcodings: Option<Vec<Transcoding>>,
}

#[derive(Debug, Deserialize)]
pub struct Transcoding {
    pub url: Option<String>,
    pub preset: Option<String>,
    pub duration: Option<u64>,
    pub snipped: Option<bool>,
    pub format: Option<Value>,
    pub quality: Option<String>,
    pub is_legacy_transcoding: Option<bool>,
}
