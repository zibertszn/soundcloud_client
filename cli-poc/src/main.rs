use std::sync::Arc;

use sc_api::{
    client::ScClient,
    endpoints::{
        media::track_stream::TrackStreamPlayback,
        search::{all::Search, tracks::SearchTracks},
    },
};
use tracing_subscriber::EnvFilter;

use serde_json::Value;

#[tokio::main]
async fn main() -> Result<(), sc_api::error::Error> {
    // Search from the current directory up to the workspace root for `.env`.
    let _ = dotenvy::dotenv();

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("sc_api=debug")),
        )
        .init();

    let client = ScClient::builder()
        .user_agent(sc_api::USER_AGENT)?
        .oauth_token(
            &std::env::var("OAUTH_TOKEN")
                .expect("OAUTH_TOKEN must be set in the workspace .env file or environment"),
        )?
        .build()?;
    client.fetch_client_id().await?;
    let s = client
        .search_tracks(SearchTracks::new("Психея - Сид Spears").limit(1))
        .await?;
    let tracks = s.collection.into_iter().map(Arc::new).collect::<Vec<_>>();
    let track = Arc::clone(tracks.first().expect("search returned no tracks"));
    let pb = client
        .track_playback(TrackStreamPlayback(Arc::clone(&track)))
        .await?;
    let p = client.get_track_hls_playlist(pb).await?;
    let uris: Vec<String> = p
        .media_segments()
        .iter()
        .map(|s| s.uri.to_string())
        .collect();
    let url = uris.first().unwrap();
    let b = client.get_bytes(url, false).await?;
    tracing::debug!("{:#?}", b);

    Ok(())
}
