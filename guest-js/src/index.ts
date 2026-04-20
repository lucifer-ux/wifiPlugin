import { invoke } from "@tauri-apps/api/core";

const NS = "plugin:network-switch|";

export interface WifiPluginInfo {
  plugin: string;
  version: string;
  platform: string;
  supports_scan: boolean;
  supports_connect: boolean;
}

export interface WifiConnectOptions {
  ssid: string;
  password?: string;
  verify_timeout_ms?: number;
  verify_interval_ms?: number;
}

export interface WifiConnectResponse {
  status: string;
  message: string;
  ssid: string;
  platform: string;
}

export const wifiPluginInfo = () =>
  invoke<WifiPluginInfo>(`${NS}wifi_plugin_info`);

export const wifiListNetworks = () =>
  invoke<string[]>(`${NS}wifi_list_networks`);

export const wifiConnect = (options: WifiConnectOptions) =>
  invoke<WifiConnectResponse>(`${NS}wifi_connect`, { options });
