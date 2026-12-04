use sc_api::{client::ScClient, endpoints::search::tracks::SearchTracks};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), sc_api::error::Error> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("sc_api=debug")),
        )
        .init();

    let client = ScClient::builder()
        .user_agent(sc_api::USER_AGENT)?
        .build()?;
    client.fetch_client_id().await?;
    client
        .search_tracks(SearchTracks::new("bones trauma").limit(1))
        .await?;

    Ok(())
}
