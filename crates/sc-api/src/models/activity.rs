use serde::Deserialize;

use super::{Playlist, Track, User};

#[derive(Debug, Deserialize)]
pub struct Comment {
    pub id: i64,
    pub kind: Option<String>,
    pub body: String,
    pub created_at: Option<String>,
    pub timestamp: Option<i64>,
    pub track_id: Option<i64>,
    pub user_id: Option<i64>,
    #[serde(rename = "self")]
    pub self_ref: Option<CommentSelf>,
    pub user: Option<User>,
    pub track: Option<Track>,
}

#[derive(Debug, Deserialize)]
pub struct CommentSelf {
    pub urn: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct StreamItem {
    #[serde(rename = "type")]
    pub item_type: Option<String>,
    pub uuid: Option<String>,
    pub created_at: Option<String>,
    pub caption: Option<String>,
    pub user: Option<User>,
    pub track: Option<Track>,
}

#[derive(Debug, Deserialize)]
pub struct TrackLike {
    pub created_at: Option<String>,
    pub kind: Option<String>,
    pub track: Option<Track>,
}

#[derive(Debug, Deserialize)]
pub struct LibraryEntry {
    pub created_at: Option<String>,
    #[serde(rename = "type")]
    pub entry_type: Option<String>,
    pub uuid: Option<String>,
    pub caption: Option<String>,
    pub user: Option<User>,
    pub playlist: Option<Playlist>,
}
