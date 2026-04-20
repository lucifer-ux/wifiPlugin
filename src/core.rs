use crate::types::{WifiConnectOptions, WifiConnectResponse, WifiPluginInfo};
use std::collections::HashSet;
use std::fs;
use std::process::{self, Command};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const PLUGIN_NAME: &str = "network-switch";
const PLUGIN_VERSION: &str = env!("CARGO_PKG_VERSION");
const DEFAULT_VERIFY_TIMEOUT_MS: u64 = 16_000;
const DEFAULT_VERIFY_INTERVAL_MS: u64 = 800;

impl WifiConnectOptions {
    pub(crate) fn normalized(self) -> Result<Self, String> {
        let ssid = self.ssid.trim().to_string();
        if ssid.is_empty() {
            return Err("SSID cannot be empty".to_string());
        }

        let password = self
            .password
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .map(str::to_string);

        let verify_timeout_ms = self.verify_timeout_ms.filter(|v| *v > 0);
        let verify_interval_ms = self.verify_interval_ms.filter(|v| *v > 0);

        Ok(Self {
            ssid,
            password,
            verify_timeout_ms,
            verify_interval_ms,
        })
    }

    pub(crate) fn verify_timeout_ms(&self) -> u64 {
        self.verify_timeout_ms.unwrap_or(DEFAULT_VERIFY_TIMEOUT_MS)
    }

    pub(crate) fn verify_interval_ms(&self) -> u64 {
        self.verify_interval_ms.unwrap_or(DEFAULT_VERIFY_INTERVAL_MS)
    }
}

pub fn plugin_info() -> WifiPluginInfo {
    WifiPluginInfo {
        plugin: PLUGIN_NAME.to_string(),
        version: PLUGIN_VERSION.to_string(),
        platform: platform_name().to_string(),
        supports_scan: cfg!(target_os = "windows") || cfg!(target_os = "macos"),
        supports_connect: cfg!(target_os = "windows") || cfg!(target_os = "macos"),
    }
}

pub fn list_networks() -> Result<Vec<String>, String> {
    #[cfg(target_os = "windows")]
    {
        return list_windows_networks();
    }

    #[cfg(target_os = "macos")]
    {
        return list_macos_networks();
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        Err(format!(
            "Wi-Fi scan is not supported on {}. Supported platforms: windows, macos.",
            platform_name()
        ))
    }
}

pub fn connect_network_blocking(options: WifiConnectOptions) -> Result<WifiConnectResponse, String> {
    let options = options.normalized()?;

    #[cfg(target_os = "windows")]
    {
        return connect_windows(&options);
    }

    #[cfg(target_os = "macos")]
    {
        return connect_macos(&options);
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let _ = options;
        Err(format!(
            "Wi-Fi connect is not supported on {}. Supported platforms: windows, macos.",
            platform_name()
        ))
    }
}

fn platform_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "linux") {
        "linux"
    } else {
        "unknown"
    }
}

fn unique_temp_profile_path(prefix: &str, ext: &str) -> std::path::PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let file = format!("{}_{}_{}.{}", prefix, process::id(), nanos, ext);
    std::env::temp_dir().join(file)
}

fn wait_for_target_ssid<F>(
    mut current_ssid_reader: F,
    target_ssid: &str,
    timeout_ms: u64,
    interval_ms: u64,
) -> Result<(), String>
where
    F: FnMut() -> Result<String, String>,
{
    let interval = interval_ms.max(100);
    let attempts = (timeout_ms / interval).max(1);
    let mut last_seen = "unknown".to_string();

    for _ in 0..attempts {
        if let Ok(current) = current_ssid_reader() {
            last_seen = current.clone();
            if current == target_ssid {
                return Ok(());
            }
        }
        std::thread::sleep(Duration::from_millis(interval));
    }

    Err(format!(
        "Timed out waiting for connection to '{}' (current: '{}')",
        target_ssid, last_seen
    ))
}

fn dedupe_ssids<I>(input: I) -> Vec<String>
where
    I: IntoIterator<Item = String>,
{
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for ssid in input {
        let trimmed = ssid.trim();
        if trimmed.is_empty() {
            continue;
        }
        if seen.insert(trimmed.to_string()) {
            out.push(trimmed.to_string());
        }
    }
    out
}

#[cfg(target_os = "windows")]
fn parse_windows_ssid_lines(output: &str) -> Vec<String> {
    let mut parsed = Vec::new();

    for line in output.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with("SSID") || trimmed.contains("BSSID") {
            continue;
        }
        let Some((_, value)) = trimmed.split_once(':') else {
            continue;
        };
        parsed.push(value.trim().to_string());
    }

    dedupe_ssids(parsed)
}

#[cfg(target_os = "windows")]
fn current_wifi_ssid_windows() -> Result<String, String> {
    let out = Command::new("netsh")
        .args(["wlan", "show", "interfaces"])
        .output()
        .map_err(|e| format!("Failed to run netsh: {}", e))?;

    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    if !out.status.success() {
        return Err(format!(
            "Failed to read current Wi-Fi SSID. {} {}",
            stderr.trim(),
            stdout.trim()
        ));
    }

    parse_windows_ssid_lines(&stdout)
        .into_iter()
        .next()
        .ok_or("No active Wi-Fi SSID found".to_string())
}

#[cfg(target_os = "windows")]
fn xml_escape(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

#[cfg(target_os = "windows")]
fn ensure_wifi_profile_windows(ssid: &str, password: Option<&str>) -> Result<(), String> {
    let auth_block = if let Some(pass) = password {
        format!(
            "<authEncryption><authentication>WPA2PSK</authentication><encryption>AES</encryption><useOneX>false</useOneX></authEncryption>\
<sharedKey><keyType>passPhrase</keyType><protected>false</protected><keyMaterial>{}</keyMaterial></sharedKey>",
            xml_escape(pass)
        )
    } else {
        "<authEncryption><authentication>open</authentication><encryption>none</encryption><useOneX>false</useOneX></authEncryption>".to_string()
    };

    let profile_xml = format!(
        "<?xml version=\"1.0\"?>\
<WLANProfile xmlns=\"http://www.microsoft.com/networking/WLAN/profile/v1\">\
<name>{}</name>\
<SSIDConfig><SSID><name>{}</name></SSID></SSIDConfig>\
<connectionType>ESS</connectionType>\
<connectionMode>manual</connectionMode>\
<MSM><security>{}</security></MSM>\
</WLANProfile>",
        xml_escape(ssid),
        xml_escape(ssid),
        auth_block
    );

    let path = unique_temp_profile_path("tauri_wifi_profile", "xml");
    fs::write(&path, profile_xml).map_err(|e| format!("Failed to write Wi-Fi profile: {}", e))?;

    let out = Command::new("netsh")
        .args(["wlan", "add", "profile"])
        .arg(format!("filename={}", path.to_string_lossy()))
        .args(["user=current"])
        .output();
    let _ = fs::remove_file(&path);

    let out = out.map_err(|e| format!("Failed to add Wi-Fi profile: {}", e))?;
    let add_stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let add_stderr = String::from_utf8_lossy(&out.stderr).to_string();

    if !out.status.success() {
        let combined = format!("{} {}", add_stdout, add_stderr).to_lowercase();
        if combined.contains("already exists") {
            return Ok(());
        }

        return Err(format!(
            "netsh add profile failed: {} {}",
            add_stderr.trim(),
            add_stdout.trim()
        ));
    }

    Ok(())
}

#[cfg(target_os = "windows")]
fn list_windows_networks() -> Result<Vec<String>, String> {
    let out = Command::new("netsh")
        .args(["wlan", "show", "networks", "mode=Bssid"])
        .output()
        .map_err(|e| format!("Failed to scan Wi-Fi networks: {}", e))?;

    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();

    if !out.status.success() {
        return Err(format!(
            "netsh Wi-Fi scan failed: {} {}",
            stderr.trim(),
            stdout.trim()
        ));
    }

    Ok(parse_windows_ssid_lines(&stdout))
}

#[cfg(target_os = "windows")]
fn connect_windows(options: &WifiConnectOptions) -> Result<WifiConnectResponse, String> {
    let pass_ref = options.password.as_deref();
    ensure_wifi_profile_windows(&options.ssid, pass_ref)?;

    let out = Command::new("netsh")
        .args(["wlan", "connect"])
        .arg(format!("name={}", options.ssid))
        .arg(format!("ssid={}", options.ssid))
        .output()
        .map_err(|e| format!("Failed to start Wi-Fi connect: {}", e))?;

    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    if !out.status.success() {
        return Err(format!(
            "netsh connect failed: {} {}",
            stderr.trim(),
            stdout.trim()
        ));
    }

    wait_for_target_ssid(
        current_wifi_ssid_windows,
        &options.ssid,
        options.verify_timeout_ms(),
        options.verify_interval_ms(),
    )?;

    Ok(WifiConnectResponse {
        status: "connected".to_string(),
        message: format!("Connected to {}", options.ssid),
        ssid: options.ssid.clone(),
        platform: "windows".to_string(),
    })
}

#[cfg(target_os = "macos")]
const AIRPORT_BIN: &str =
    "/System/Library/PrivateFrameworks/Apple80211.framework/Versions/Current/Resources/airport";

#[cfg(target_os = "macos")]
fn is_mac_address_token(token: &str) -> bool {
    if token.len() != 17 {
        return false;
    }
    for (idx, ch) in token.chars().enumerate() {
        if idx % 3 == 2 {
            if ch != ':' {
                return false;
            }
        } else if !ch.is_ascii_hexdigit() {
            return false;
        }
    }
    true
}

#[cfg(target_os = "macos")]
fn parse_airport_scan_output(output: &str) -> Vec<String> {
    let mut ssids = Vec::new();
    for line in output.lines().skip(1) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let tokens: Vec<&str> = trimmed.split_whitespace().collect();
        if let Some(bssid_idx) = tokens.iter().position(|t| is_mac_address_token(t)) {
            if bssid_idx > 0 {
                ssids.push(tokens[..bssid_idx].join(" "));
            }
        }
    }
    dedupe_ssids(ssids)
}

#[cfg(target_os = "macos")]
fn parse_preferred_networks_output(output: &str) -> Vec<String> {
    let lines = output
        .lines()
        .skip(1)
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_string)
        .collect::<Vec<_>>();
    dedupe_ssids(lines)
}

#[cfg(target_os = "macos")]
fn discover_wifi_interface_macos() -> Result<String, String> {
    if let Ok(override_if) = std::env::var("TAURI_WIFI_INTERFACE") {
        let iface = override_if.trim();
        if !iface.is_empty() {
            return Ok(iface.to_string());
        }
    }

    if let Ok(out) = Command::new("networksetup")
        .arg("-listallhardwareports")
        .output()
    {
        if out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout).to_string();
            let mut block_is_wifi = false;

            for line in text.lines() {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    block_is_wifi = false;
                    continue;
                }

                if let Some(port_name) = trimmed.strip_prefix("Hardware Port:") {
                    let name = port_name.trim();
                    block_is_wifi =
                        name.eq_ignore_ascii_case("Wi-Fi") || name.eq_ignore_ascii_case("AirPort");
                    continue;
                }

                if block_is_wifi {
                    if let Some(device) = trimmed.strip_prefix("Device:") {
                        let iface = device.trim();
                        if !iface.is_empty() {
                            return Ok(iface.to_string());
                        }
                    }
                }
            }
        }
    }

    for candidate in ["en0", "en1", "en2", "en3"] {
        if let Ok(out) = Command::new("networksetup")
            .arg("-getairportnetwork")
            .arg(candidate)
            .output()
        {
            let text = format!(
                "{} {}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            )
            .to_lowercase();
            if out.status.success() || !text.contains("not a wi-fi interface") {
                return Ok(candidate.to_string());
            }
        }
    }

    Err("Unable to detect macOS Wi-Fi interface. Set TAURI_WIFI_INTERFACE (for example: en0).".to_string())
}

#[cfg(target_os = "macos")]
fn current_wifi_ssid_macos(interface: &str) -> Result<String, String> {
    let out = Command::new("networksetup")
        .arg("-getairportnetwork")
        .arg(interface)
        .output()
        .map_err(|e| format!("Failed to run networksetup: {}", e))?;

    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    let combined = format!("{} {}", stdout, stderr);

    if let Some((_, value)) = combined.split_once(':') {
        let ssid = value.trim();
        if !ssid.is_empty() && !ssid.eq_ignore_ascii_case("off") {
            return Ok(ssid.to_string());
        }
    }

    let out_airport = Command::new(AIRPORT_BIN).arg("-I").output();
    if let Ok(out_airport) = out_airport {
        if out_airport.status.success() {
            let text = String::from_utf8_lossy(&out_airport.stdout).to_string();
            for line in text.lines() {
                let trimmed = line.trim();
                if let Some(ssid) = trimmed.strip_prefix("SSID:") {
                    let ssid = ssid.trim();
                    if !ssid.is_empty() {
                        return Ok(ssid.to_string());
                    }
                }
            }
        }
    }

    Err("No active Wi-Fi SSID found on macOS".to_string())
}

#[cfg(target_os = "macos")]
fn list_macos_networks() -> Result<Vec<String>, String> {
    let interface = discover_wifi_interface_macos()?;

    if let Ok(out) = Command::new(AIRPORT_BIN).arg("-s").output() {
        if out.status.success() {
            let parsed = parse_airport_scan_output(&String::from_utf8_lossy(&out.stdout));
            if !parsed.is_empty() {
                return Ok(parsed);
            }
        }
    }

    let out = Command::new("networksetup")
        .arg("-listpreferredwirelessnetworks")
        .arg(&interface)
        .output()
        .map_err(|e| format!("Failed to list preferred networks via networksetup: {}", e))?;

    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    if !out.status.success() {
        return Err(format!(
            "Failed to list networks on {}: {} {}",
            interface,
            stderr.trim(),
            stdout.trim()
        ));
    }

    Ok(parse_preferred_networks_output(&stdout))
}

#[cfg(target_os = "macos")]
fn connect_macos(options: &WifiConnectOptions) -> Result<WifiConnectResponse, String> {
    let interface = discover_wifi_interface_macos()?;

    let mut cmd = Command::new("networksetup");
    cmd.arg("-setairportnetwork").arg(&interface).arg(&options.ssid);
    if let Some(password) = &options.password {
        cmd.arg(password);
    }

    let out = cmd
        .output()
        .map_err(|e| format!("Failed to run networksetup setairportnetwork: {}", e))?;

    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    if !out.status.success() {
        return Err(format!(
            "macOS Wi-Fi connect failed on interface '{}': {} {}",
            interface,
            stderr.trim(),
            stdout.trim()
        ));
    }

    wait_for_target_ssid(
        || current_wifi_ssid_macos(&interface),
        &options.ssid,
        options.verify_timeout_ms(),
        options.verify_interval_ms(),
    )?;

    Ok(WifiConnectResponse {
        status: "connected".to_string(),
        message: format!("Connected to {}", options.ssid),
        ssid: options.ssid.clone(),
        platform: "macos".to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::dedupe_ssids;

    #[test]
    fn dedupe_keeps_insertion_order() {
        let out = dedupe_ssids(vec![
            "A".to_string(),
            "B".to_string(),
            "A".to_string(),
            " ".to_string(),
        ]);
        assert_eq!(out, vec!["A".to_string(), "B".to_string()]);
    }
}

#[cfg(all(test, target_os = "macos"))]
mod macos_tests {
    use super::parse_preferred_networks_output;

    #[test]
    fn parse_preferred_networks_skips_header() {
        let text = "Preferred networks on en0:\n  Home Wifi\n  Office\n";
        let out = parse_preferred_networks_output(text);
        assert_eq!(out, vec!["Home Wifi".to_string(), "Office".to_string()]);
    }
}
