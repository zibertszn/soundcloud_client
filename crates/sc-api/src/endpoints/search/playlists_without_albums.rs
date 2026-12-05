use crate::{client::ScClient, endpoints::Endpoint, models::Playlist};

use super::{SearchResult, build_query};

pub struct SearchPlaylistsWithoutAlbums {
    query: String,
    facet: Option<String>,
    user_id: Option<String>,
    sc_a_id: Option<String>,
    limit: Option<u32>,
    offset: Option<u32>,
}

impl SearchPlaylistsWithoutAlbums {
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
    pub async fn search_playlists_without_albums(
        &self,
        params: SearchPlaylistsWithoutAlbums,
    ) -> Result<SearchResult<Playlist>, crate::error::Error> {
        self.get_json(params).await
    }
}

impl Endpoint for SearchPlaylistsWithoutAlbums {
    type Response = SearchResult<Playlist>;
    const NEED_CLIENT_ID: bool = true;
    fn endpoint(&self) -> &str {
        "/search/playlists_without_albums"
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
