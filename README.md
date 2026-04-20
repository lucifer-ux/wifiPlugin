# tauri-plugin-network-switch

Cross-platform Wi-Fi scanning and connection switching plugin for Tauri 2 apps.

Current platform support:
- Windows (`netsh`)
- macOS (`networksetup` + `airport` fallback)

## Install (local path)

Add to your app `src-tauri/Cargo.toml`:

```toml
[dependencies]
tauri-plugin-network-switch = { path = "plugins/tauri-plugin-network-switch" }
```

Register plugin in `src-tauri/src/main.rs`:

```rust
tauri::Builder::default()
  .plugin(tauri_plugin_network_switch::init())
```

## Commands

Invoke from frontend using plugin command namespace:

- `plugin:network-switch|wifi_plugin_info`
- `plugin:network-switch|wifi_list_networks`
- `plugin:network-switch|wifi_connect`

### `wifi_connect` payload

```json
{
  "ssid": "MyWifi",
  "password": "secret",
  "verify_timeout_ms": 16000,
  "verify_interval_ms": 800
}
```

`password` is optional for open networks.

## Rust API (optional)

You can also call plugin functions directly from Rust:

```rust
use tauri_plugin_network_switch::{connect_network_blocking, WifiConnectOptions};

let result = connect_network_blocking(WifiConnectOptions {
  ssid: "MyWifi".into(),
  password: Some("secret".into()),
  verify_timeout_ms: None,
  verify_interval_ms: None,
})?;
```

## Security note

Wi-Fi credentials are provided to OS-level commands. Avoid logging secrets and test permission behavior on managed devices.
