use crate::core;
use crate::types::{WifiConnectOptions, WifiConnectResponse, WifiPluginInfo};

#[tauri::command]
pub fn wifi_plugin_info() -> WifiPluginInfo {
    core::plugin_info()
}

#[tauri::command]
pub fn wifi_list_networks() -> Result<Vec<String>, String> {
    core::list_networks()
}

#[tauri::command]
pub async fn wifi_connect(options: WifiConnectOptions) -> Result<WifiConnectResponse, String> {
    tauri::async_runtime::spawn_blocking(move || core::connect_network_blocking(options))
        .await
        .map_err(|e| format!("Wi-Fi connect task failed: {}", e))?
}
