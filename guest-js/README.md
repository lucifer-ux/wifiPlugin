# tauri-plugin-network-switch-api

Guest JS bindings for `tauri-plugin-network-switch`.

## Usage

```ts
import { wifiListNetworks, wifiConnect } from "tauri-plugin-network-switch-api";

const networks = await wifiListNetworks();
await wifiConnect({ ssid: networks[0], password: "secret" });
```
