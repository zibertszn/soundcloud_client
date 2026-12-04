use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{Playlist, User};

#[derive(Debug, Serialize, Deserialize)]
pub struct PlayHistorySubmission {
    pub track_urn: String,
    pub context_urn: String,
}

#[derive(Debug, Deserialize)]
pub struct PlayHistoryContext {
    pub context_urn: Option<String>,
    pub kind: Option<String>,
    pub played_at: Option<i64>,
    pub playlist: Option<Playlist>,
    pub system_playlist: Option<SystemPlaylist>,
    pub station: Option<Value>,
    pub user: Option<User>,
}

#[derive(Debug, Deserialize)]
pub struct SystemPlaylist {
    pub id: Option<String>,
    pub urn: Option<String>,
    pub title: Option<String>,
    pub short_title: Option<String>,
    pub description: Option<String>,
    pub short_description: Option<String>,
    pub permalink: Option<String>,
    pub permalink_url: Option<String>,
    pub playlist_type: Option<String>,
    pub is_public: Option<bool>,
    pub likes_count: Option<u64>,
    pub tracks: Option<Vec<Value>>,
    pub made_for: Option<Value>,
    pub seed: Option<Value>,
}
