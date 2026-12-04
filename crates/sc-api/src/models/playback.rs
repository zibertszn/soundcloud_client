use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct PlaybackResolution {
    pub url: String,
    #[serde(rename = "licenseAuthToken")]
    pub license_auth_token: Option<String>,
}
