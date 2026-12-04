use serde::Deserialize;
use serde_json::Value;

pub mod tracks;

#[derive(Debug, Deserialize)]
pub struct SearchResult<T> {
    collection: Vec<T>,
    next_href: Option<String>,
    query_urn: Option<String>,
    facets: Option<Value>,
    total_results: Option<u64>,
}
