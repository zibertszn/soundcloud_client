use serde_json::Value;

use crate::{client::ScClient, endpoints::Endpoint};

use super::{SearchResult, build_query};

/// Parameters for the observed `GET /search` response, whose items were tracks.
/// This does not claim that every `/search` request returns tracks.
pub struct Search {
    query: String,
    facet: Option<String>,
    user_id: Option<String>,
    sc_a_id: Option<String>,
    limit: Option<u32>,
    offset: Option<u32>,
}

impl Search {
    pub fn new(query: impl Into<String>) -> Self {
        Self {
            query: query.into(),
            facet: None,
            user_id: None,
            sc_a_id: None,
            limit: None,
            offset: None,
        }
    }

    pub fn facet(mut self, facet: impl Into<String>) -> Self {
        self.facet = Some(facet.into());
        self
    }

    pub fn user_id(mut self, user_id: impl ToString) -> Self {
        self.user_id = Some(user_id.to_string());
        self
    }

    pub fn sc_a_id(mut self, sc_a_id: impl ToString) -> Self {
        self.sc_a_id = Some(sc_a_id.to_string());
        self
    }

    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    pub fn offset(mut self, offset: u32) -> Self {
        self.offset = Some(offset);
        self
    }
}

impl ScClient {
    pub async fn search(&self, params: Search) -> Result<SearchResult<Value>, crate::error::Error> {
        self.get_json(params).await
    }
}

impl Endpoint for Search {
    type Response = SearchResult<Value>;
    const NEED_CLIENT_ID: bool = true;
    fn endpoint(&self) -> &str {
        "/search"
    }

    fn query(&self) -> Vec<(String, String)> {
        build_query(
            &self.query,
            self.facet.as_deref(),
            self.user_id.as_deref(),
            self.sc_a_id.as_deref(),
            None,
            self.limit,
            self.offset,
        )
    }
}
