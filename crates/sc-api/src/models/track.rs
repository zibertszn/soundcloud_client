use serde::Deserialize;
use serde_json::Value;

use crate::models::User;

#[derive(Debug, Deserialize)]
pub struct Track {
    pub id: i64,
    pub media: TrackMedia,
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
    pub track_authorization: String,
    pub monetization_model: Option<String>,
    pub policy: Option<String>,
    pub visuals: Option<Value>,
}

impl Track {
    #[tracing::instrument(skip(self), ret)]
    pub fn best_transcoding(&self) -> Option<&Transcoding> {
        tracing::trace!("{:#?}", self.media.transcodings);
        self.media
            .transcodings
            .iter()
            .filter(|t| !t.snipped)
            .max_by_key(|t| t.priority_score())
            // Если полных версий нет вообще (Go+ трек), берём лучшее из превью
            .or_else(|| {
                self.media
                    .transcodings
                    .iter()
                    .max_by_key(|t| t.priority_score())
            })
    }

    pub fn track_authorization(&self) -> &str {
        &self.track_authorization
    }

    pub fn transcodings(&self) -> Vec<&Transcoding> {
        self.media.transcodings.iter().collect()
    }
}

#[derive(Debug, Deserialize)]
pub struct TrackMedia {
    pub transcodings: Vec<Transcoding>,
}

#[derive(Debug, Deserialize)]
pub struct Transcoding {
    pub url: String,
    pub preset: String,
    pub duration: u64,
    pub snipped: bool,
    pub format: StreamFormat,
    pub quality: String,
    pub is_legacy_transcoding: bool,
}

impl Transcoding {
    fn priority_score(&self) -> u8 {
        match (self.preset.as_str(), self.format.protocol.as_str()) {
            //TODO: ADD MORE PAIRS
            ("aac_256k", "cbc-encrypted-hls") => 100,
            ("aac_160k", "cbc-encrypted-hls") => 90,
            ("mp3_1_0", "cbc-encrypted-hls") => 80,
            ("aac_96k", "hls") => 60,
            ("opus_0_0", "hls") => 40,
            // ("mp3_0_1", "progressive") | ("mp3_0_0", "progressive") => 0,
            (_, "hls") => 20,
            // (_, "progressive") => 0,
            _ => 0,
        }
    }

    pub fn url(&self) -> &str {
        &self.url
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct StreamFormat {
    pub protocol: String,
    pub mime_type: String,
}
