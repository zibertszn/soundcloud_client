use std::sync::LazyLock;

use regex::Regex;

pub mod client;
pub mod endpoints;
pub mod error;
pub mod models;

pub const API_BASE_URL: &str = "https://api-v2.soundcloud.com";
pub const USER_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Safari/537.36";

static ID_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"client_id:"([a-zA-Z0-9]{32})""#).unwrap());

static SCRIPT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"https://a-v2\.sndcdn\.com/assets/[a-zA-Z0-9-]+\.js"#).unwrap());
