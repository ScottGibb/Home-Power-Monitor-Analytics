use serde::{Deserialize, Serialize};

#[derive(serde::Deserialize)]
pub struct HttpConfig {
    #[serde(rename = "http_bind_address")]
    pub bind_address: std::net::IpAddr,
    #[serde(rename = "http_port")]
    pub port: u16,
}

#[derive(Debug, Serialize, Derserialize)]
pub struct VersionResponse {
    pub schema_version: u8,
    pub compile_time: &'static str,
    pub commit_hash: &'static str,
    pub is_dirty_build: bool,
    pub tag_description: &'static str,
    pub last_author: &'static str,
}
