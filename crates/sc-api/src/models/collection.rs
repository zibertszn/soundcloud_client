use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Collection<T> {
    pub collection: Vec<T>,
    pub next_href: Option<String>,
    pub query_urn: Option<String>,
}

pub type NumericIdentifiers = Collection<i64>;
pub type StringIdentifiers = Collection<String>;
