use crate::{client::ScClient, endpoints::Endpoint, models::Track};

use super::SearchResult;

impl ScClient {
    pub async fn search_tracks(
        &self,
        params: SearchTracks,
    ) -> Result<SearchResult<Track>, crate::error::Error> {
        self.get_json(params).await
    }
}
pub struct SearchTracks {
    query: String,
    limit: Option<u32>,
    offset: Option<u32>,
}

impl SearchTracks {
    pub fn new(query: impl Into<String>) -> Self {
        Self {
            query: query.into(),
            limit: None,
            offset: None,
        }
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

impl Endpoint for SearchTracks {
    type Response = SearchResult<Track>;
    const NEED_CLIENT_ID: bool = true;
    const ENDPOINT: &str = "/search/tracks";

    fn query(self) -> Vec<(String, String)> {
        let mut res: Vec<(String, String)> = Vec::with_capacity(3);
        res.push(("q".into(), self.query));
        if let Some(limit) = self.limit {
            res.push(("limit".into(), limit.to_string()));
        }
        if let Some(offset) = self.offset {
            res.push(("offset".into(), offset.to_string()));
        }
        res
    }
}
