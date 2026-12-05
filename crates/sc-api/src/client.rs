use crate::{API_BASE_URL, ID_RE, SCRIPT_RE, endpoints::Endpoint};
use std::sync::RwLock;

use bytes::Bytes;
use reqwest::{
    Client, Proxy, Response,
    header::{AUTHORIZATION, HeaderMap, HeaderValue, IntoHeaderName, USER_AGENT},
};
use tracing::Level;

use crate::error::Error;

#[derive(Debug)]
pub struct ScClient {
    http: Client,
    client_id: RwLock<Option<String>>,
}

impl ScClient {
    pub fn builder() -> ScClientBuilder {
        ScClientBuilder::default()
    }

    pub async fn fetch_client_id(&self) -> Result<(), crate::error::Error> {
        let raw_response = self.http.get("https://soundcloud.com").send().await?;
        tracing::debug!(status = %raw_response.status(), "Get client id HTTP response received");

        let response = raw_response.text().await?;

        let scripts: Vec<&str> = SCRIPT_RE.find_iter(&response).map(|m| m.as_str()).collect();

        for url in scripts.into_iter().rev() {
            let js = self.http.get(url).send().await?.text().await?;
            if let Some(caps) = ID_RE.captures(&js) {
                let id = caps[1].to_string();
                {
                    let mut guard = self.client_id.write().unwrap_or_else(|e| e.into_inner());
                    *guard = Some(id.clone());
                }
                tracing::info!("Fetched soundcloud client_id: {}", id.clone());
                return Ok(());
            }
        }
        Err(crate::error::Error::ClientIDNotFOund)
    }

    pub(crate) fn client_id(&self) -> Result<String, Error> {
        self.client_id
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
            .ok_or(Error::ClientIDNotFOund)
    }

    fn generate_url(endpoint: &str) -> String {
        if endpoint.starts_with("http://") || endpoint.starts_with("https://") {
            endpoint.to_string()
        } else {
            format!("{API_BASE_URL}{endpoint}")
        }
    }

    //NOTE ONLY FOR DEBUG, REMOVE LATER
    pub async fn raw_get(&self, url: &str, query: &[(&str, &str)]) -> Result<Response, Error> {
        let client_id = self.client_id().unwrap();
        let res = self
            .http
            .get(url)
            .query(&[("client_id", client_id.as_str())])
            .send()
            .await?;
        Ok(res)
    }
    #[tracing::instrument(skip(self), fields(endpoint = %endpoint), ret,level=Level::TRACE)]
    async fn get(
        &self,
        endpoint: &str,
        query: Vec<(String, String)>,
        need_client_id: bool,
    ) -> Result<Response, Error> {
        let url = Self::generate_url(endpoint);

        let mut req = self.http.get(&url).query(&query);

        if need_client_id {
            let client_id = self.client_id()?;
            req = req.query(&[("client_id", client_id.as_str())]);
        }

        let response = req.send().await?;
        Ok(response)
    }

    pub(crate) async fn get_json<E>(&self, endpoint: E) -> Result<E::Response, Error>
    where
        E: Endpoint,
    {
        let endpoint_url = endpoint.endpoint();
        let query = endpoint.query();
        let response = self.get(endpoint_url, query, E::NEED_CLIENT_ID).await?;
        let status = response.status();

        tracing::debug!(%status, "HTTP response received");

        let response = response.error_for_status()?;
        let json = response.json::<E::Response>().await?;

        tracing::trace!("Got a json response: {:#?}", json);

        Ok(json)
    }

    pub(crate) async fn get_text(&self, url: &str) -> Result<String, Error> {
        let response = self.http.get(url).send().await?;
        let status = response.status();
        tracing::debug!(%status, "HTTP response received");
        let response = response.error_for_status()?;
        let text = response.text().await?;
        Ok(text)
    }

    pub async fn get_bytes(&self, url: &str, need_client_id: bool) -> Result<Bytes, Error>
where {
        let response = self.get(url, vec![], need_client_id).await?;
        let status = response.status();

        tracing::debug!(%status, "HTTP response received");

        let response = response.error_for_status()?;
        let bytes = response.bytes().await?;
        Ok(bytes)
    }
}

#[derive(Debug, Default)]
pub struct ScClientBuilder {
    proxy_url: Option<String>,
    client_id: Option<String>,
    headers: HeaderMap,
}

impl ScClientBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn proxy(mut self, url: impl Into<String>) -> Self {
        self.proxy_url = Some(url.into());
        self
    }

    pub fn client_id(mut self, id: impl Into<String>) -> Self {
        self.client_id = Some(id.into());
        self
    }

    pub fn oauth_token(self, token: &str) -> Result<Self, crate::error::Error> {
        self.insert_header(AUTHORIZATION, &format!("OAuth {token}"))
    }

    pub fn user_agent(self, agent: &str) -> Result<Self, crate::error::Error> {
        self.insert_header(USER_AGENT, agent)
    }

    fn insert_header(
        mut self,
        key: impl IntoHeaderName,
        val: &str,
    ) -> Result<Self, crate::error::Error> {
        let mut val = HeaderValue::from_str(val)?;
        val.set_sensitive(true);
        self.headers.insert(key, val);
        Ok(self)
    }

    pub fn build(self) -> Result<ScClient, crate::error::Error> {
        let mut http_builder = Client::builder().default_headers(self.headers);

        if let Some(proxy_url) = self.proxy_url {
            http_builder = http_builder.proxy(Proxy::all(proxy_url)?);
        }

        Ok(ScClient {
            http: http_builder.build()?,
            client_id: RwLock::new(self.client_id),
        })
    }
}
