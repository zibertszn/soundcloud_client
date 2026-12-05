use std::fmt::Debug;

use serde::de::DeserializeOwned;

pub mod media;
pub mod search;

pub(crate) trait Endpoint {
    type Response: DeserializeOwned + Debug;
    const NEED_CLIENT_ID: bool;

    fn endpoint(&self) -> &str;
    fn query(&self) -> Vec<(String, String)>;
}
