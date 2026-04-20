mod commands;
mod core;
pub mod types;

pub use core::{connect_network_blocking, list_networks, plugin_info};
pub use types::{WifiConnectOptions, WifiConnectResponse, WifiPluginInfo};

use tauri::plugin::{Builder, TauriPlugin};
use tauri::Runtime;

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("network-switch")
        .invoke_handler(tauri::generate_handler![
            commands::wifi_plugin_info,
            commands::wifi_list_networks,
            commands::wifi_connect
        ])
        .build()
}
