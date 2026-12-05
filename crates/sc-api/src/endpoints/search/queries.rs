use crate::{
    client::ScClient,
    endpoints::Endpoint,
    models::{Collection, SearchQuery},
};

use super::build_query;

pub struct SearchQueries {
    query: String,
    limit: Option<u32>,
    offset: Option<u32>,
}

impl SearchQueries {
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

impl ScClient {
    pub async fn search_queries(
        &self,
        params: SearchQueries,
    ) -> Result<Collection<SearchQuery>, crate::error::Error> {
        self.get_json(params).await
    }
}

impl Endpoint for SearchQueries {
    type Response = Collection<SearchQuery>;
    const NEED_CLIENT_ID: bool = true;
    fn endpoint(&self) -> &str {
        "/search/queries"
    }

    fn query(&self) -> Vec<(String, String)> {
        build_query(&self.query, None, None, None, None, self.limit, self.offset)
    }
}
