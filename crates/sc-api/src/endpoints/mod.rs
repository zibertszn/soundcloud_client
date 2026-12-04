use std::fmt::Debug;

use serde::de::DeserializeOwned;

pub mod search;

pub(crate) trait Endpoint {
    type Response: DeserializeOwned + Debug;
    const NEED_CLIENT_ID: bool;
    const ENDPOINT: &str;

    // fn endpoint<'a>() -> &'a str;
    fn query(self) -> Vec<(String, String)>;
}
