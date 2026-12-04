use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Deserialize)]
pub struct User {
    pub id: i64,
    pub kind: Option<String>,
    pub urn: Option<String>,
    pub uri: Option<String>,
    pub username: Option<String>,
    pub permalink: Option<String>,
    pub permalink_url: Option<String>,
    pub avatar_url: Option<String>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub full_name: Option<String>,
    pub description: Option<String>,
    pub city: Option<String>,
    pub country_code: Option<String>,
    pub verified: Option<bool>,
    pub badges: Option<UserBadges>,
    pub followers_count: Option<u64>,
    pub followings_count: Option<u64>,
    pub track_count: Option<u64>,
    pub playlist_count: Option<u64>,
    pub playlist_likes_count: Option<u64>,
    pub likes_count: Option<u64>,
    pub comments_count: Option<u64>,
    pub groups_count: Option<u64>,
    pub reposts_count: Option<u64>,
    pub last_modified: Option<String>,
    pub visuals: Option<Value>,
    pub creator_subscription: Option<Value>,
    pub creator_subscriptions: Option<Vec<Value>>,
}

#[derive(Debug, Deserialize)]
pub struct UserBadges {
    pub pro: Option<bool>,
    pub pro_unlimited: Option<bool>,
    pub creator_mid_tier: Option<bool>,
    pub verified: Option<bool>,
}
