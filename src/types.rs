use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize)]
pub struct WifiConnectOptions {
    pub ssid: String,
    pub password: Option<String>,
    pub verify_timeout_ms: Option<u64>,
    pub verify_interval_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct WifiConnectResponse {
    pub status: String,
    pub message: String,
    pub ssid: String,
    pub platform: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct WifiPluginInfo {
    pub plugin: String,
    pub version: String,
    pub platform: String,
    pub supports_scan: bool,
    pub supports_connect: bool,
}
