# Network Switch Plugin Guide

This project now uses a standalone local Tauri plugin crate:

- Rust plugin crate: `src-tauri/plugins/tauri-plugin-network-switch`
- JS guest bindings (publishable): `src-tauri/plugins/tauri-plugin-network-switch/guest-js`

## In-app usage (current project)

### Rust side (`src-tauri/src/main.rs`)

- Dependency is added in `src-tauri/Cargo.toml`:

```toml
tauri-plugin-network-switch = { path = "plugins/tauri-plugin-network-switch" }
```

- Plugin registration:

```rust
.plugin(tauri_plugin_network_switch::init())
```

### Frontend side

Commands are called via plugin namespace:

- `plugin:network-switch|wifi_plugin_info`
- `plugin:network-switch|wifi_list_networks`
- `plugin:network-switch|wifi_connect`

Example:

```ts
const networks = await invoke<string[]>("plugin:network-switch|wifi_list_networks");
```

## Production-ready checklist

1. Stabilize API contract
- Finalize request/response types and command names.
- Add semver policy for breaking changes.

2. Security hardening
- Never log passwords.
- Document OS command behavior and required permissions.

3. Quality gates
- Add CI jobs for Windows and macOS.
- Enforce `cargo fmt`, `clippy -D warnings`, `cargo test`.

4. Documentation
- Setup/install docs.
- Platform limitations and troubleshooting docs.
- Example app integration docs.

5. Release engineering
- Changelog.
- Signed tags.
- Reproducible release steps.

## Steps to publish

Detailed steps are in:

- `src-tauri/plugins/tauri-plugin-network-switch/PUBLISHING.md`

Quick summary:

1. Publish Rust crate to crates.io (`cargo publish`).
2. Publish guest-js bindings to npm (`npm publish`).
3. Tag release and publish GitHub release notes.
4. Replace local path dependency with versioned crate dependency in consumer apps.

## Official Tauri plugin note

Any community plugin can be published independently.

To be an **official** Tauri plugin, you must go through Tauri maintainer review/acceptance. Usually this requires:
- active maintenance,
- high test/documentation quality,
- stable API and compatibility commitment.
