use std::{str::FromStr, sync::Arc};

use bytes::Bytes;
use m3u8_parser::m3u8::playlist::Playlist;
use serde::Deserialize;

use crate::{
    client::ScClient,
    endpoints::Endpoint,
    error::Error,
    models::{Track, Transcoding},
};

#[derive(Debug, Deserialize)]
pub struct PlaybackResolution {
    licenseAuthToken: Option<String>,
    url: String,
}

impl PlaybackResolution {
    pub fn url(&self) -> &str {
        &self.url
    }
}

pub struct TrackStreamPlayback(pub Arc<Track>);

impl TrackStreamPlayback {
    pub fn new(track: Track) -> Self {
        Self(Arc::new(track))
    }
}

impl Endpoint for TrackStreamPlayback {
    type Response = PlaybackResolution;
    const NEED_CLIENT_ID: bool = true;
    //TODO REMOVE_UNWRAP AND CHOOSE BEST TRANSCODING
    fn endpoint(&self) -> &str {
        self.0.best_transcoding().unwrap().url()
    }
    fn query(&self) -> Vec<(String, String)> {
        vec![(
            "track_authorization".into(),
            self.0.track_authorization.clone(),
        )]
    }
}

impl ScClient {
    pub async fn track_playback(
        &self,
        track: TrackStreamPlayback,
    ) -> Result<PlaybackResolution, Error> {
        self.get_json(track).await
    }
}
pub struct TrackStream(pub TrackStreamPlayback);

impl ScClient {
    pub async fn get_track_hls_playlist(
        &self,
        trackstream: PlaybackResolution,
    ) -> Result<Playlist, Error> {
        let text = self.get_text(trackstream.url()).await?;
        let p = Playlist::from_str(&text)?;
        Ok(p)
    }
}
