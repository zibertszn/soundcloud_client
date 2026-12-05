use serde::Deserialize;
use serde_json::Value;

pub mod albums;
pub mod all;
pub mod playlists_without_albums;
pub mod queries;
pub mod tracks;
pub mod users;

#[derive(Debug, Deserialize)]
pub struct SearchResult<T> {
    pub collection: Vec<T>,
    pub next_href: Option<String>,
    pub query_urn: Option<String>,
    pub facets: Option<Value>,
    pub total_results: Option<u64>,
}

impl<T> SearchResult<T> {
    pub fn collection(&self) -> &[T] {
        &self.collection
    }

    pub fn next_href(&self) -> Option<&String> {
        self.next_href.as_ref()
    }
}

pub(super) fn build_query(
    query: &str,
    facet: Option<&str>,
    user_id: Option<&str>,
    sc_a_id: Option<&str>,
    content_tier: Option<&str>,
    limit: Option<u32>,
    offset: Option<u32>,
) -> Vec<(String, String)> {
    let mut params = Vec::with_capacity(7);
    params.push(("q".into(), query.to_owned()));

    if let Some(facet) = facet {
        params.push(("facet".into(), facet.to_owned()));
    }
    if let Some(user_id) = user_id {
        params.push(("user_id".into(), user_id.to_owned()));
    }
    if let Some(sc_a_id) = sc_a_id {
        params.push(("sc_a_id".into(), sc_a_id.to_owned()));
    }
    if let Some(content_tier) = content_tier {
        params.push(("filter.content_tier".into(), content_tier.to_owned()));
    }
    if let Some(limit) = limit {
        params.push(("limit".into(), limit.to_string()));
    }
    if let Some(offset) = offset {
        params.push(("offset".into(), offset.to_string()));
    }

    params
}
