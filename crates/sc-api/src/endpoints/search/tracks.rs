use crate::{client::ScClient, endpoints::Endpoint, models::Track};

use super::{SearchResult, build_query};

pub struct SearchTracks {
    query: String,
    facet: Option<String>,
    user_id: Option<String>,
    sc_a_id: Option<String>,
    content_tier: Option<String>,
    limit: Option<u32>,
    offset: Option<u32>,
}

impl SearchTracks {
    pub fn new(query: impl Into<String>) -> Self {
        Self {
            query: query.into(),
            facet: None,
            user_id: None,
            sc_a_id: None,
            content_tier: None,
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

    pub fn content_tier(mut self, content_tier: impl Into<String>) -> Self {
        self.content_tier = Some(content_tier.into());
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
    pub async fn search_tracks(
        &self,
        params: SearchTracks,
    ) -> Result<SearchResult<Track>, crate::error::Error> {
        self.get_json(params).await
    }
}

impl Endpoint for SearchTracks {
    type Response = SearchResult<Track>;
    const NEED_CLIENT_ID: bool = true;
    fn endpoint(&self) -> &str {
        "/search/tracks"
    }

    fn query(&self) -> Vec<(String, String)> {
        build_query(
            &self.query,
            self.facet.as_deref(),
            self.user_id.as_deref(),
            self.sc_a_id.as_deref(),
            self.content_tier.as_deref(),
            self.limit,
            self.offset,
        )
    }
}
