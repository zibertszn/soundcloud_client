use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Deserialize)]
pub struct PrivacySettings {
    pub allows_messages_from_unfollowed_users: Option<bool>,
    pub analytics_id: Option<String>,
    pub analytics_opt_in: Option<bool>,
    pub communications_opt_in: Option<bool>,
    pub targeted_advertising_opt_in: Option<bool>,
    pub legislation: Option<Vec<Value>>,
}
