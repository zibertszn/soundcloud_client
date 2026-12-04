use serde::Deserialize;

use super::{Track, User};

#[derive(Debug, Deserialize)]
pub struct Playlist {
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
    pub published_at: Option<String>,
    pub user_id: Option<i64>,
    pub user: Option<User>,
    pub artwork_url: Option<String>,
    pub duration: Option<u64>,
    pub track_count: Option<u64>,
    pub tracks: Option<Vec<Track>>,
    pub is_album: Option<bool>,
    pub set_type: Option<String>,
    pub public: Option<bool>,
    pub sharing: Option<String>,
    pub genre: Option<String>,
    pub tag_list: Option<String>,
    pub license: Option<String>,
    pub likes_count: Option<u64>,
    pub reposts_count: Option<u64>,
    pub managed_by_feeds: Option<bool>,
}

pub type Album = Playlist;
