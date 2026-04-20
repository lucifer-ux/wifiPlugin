# Publishing Guide

This checklist covers shipping `tauri-plugin-network-switch` to crates.io and npm.

## 1. Production readiness checklist

1. Validate on both `windows-latest` and `macos-latest`.
2. Add CI:
- `cargo fmt --check`
- `cargo clippy --all-targets --all-features -D warnings`
- `cargo test --all-targets`
3. Confirm no logs expose Wi-Fi passwords.
4. Document OS limitations and privilege requirements.
5. Freeze command contract and use semver.
6. Add LICENSE and changelog.
7. Add integration example app.

## 2. Publish crate to crates.io

From plugin root:

```powershell
cd src-tauri/plugins/tauri-plugin-network-switch
cargo package
cargo publish
```

Before first publish:
- Create crates.io account.
- Run `cargo login`.
- Ensure `Cargo.toml` has metadata (`description`, `license`, `readme`, `repository`).

## 3. Publish JS guest bindings (npm)

The `guest-js` folder is a publishable npm package wrapper for plugin invokes.

```powershell
cd guest-js
npm install
npm run build
npm publish --access public
```

Before publish:
- Pick final package name.
- Set `repository`, `license`, `keywords`.
- Ensure generated `dist` files are included.

## 4. Tag and release

1. Tag git with the same version as Rust crate and npm package.
2. Create GitHub release notes:
- New features
- Breaking changes
- Platform fixes

## 5. Move from local path dependency to published crate

In app `src-tauri/Cargo.toml`:

```toml
tauri-plugin-network-switch = "0.1.0"
```

Then:

```powershell
cargo update -p tauri-plugin-network-switch
```

## 6. Becoming an official Tauri plugin

Community publishing is independent. Official Tauri plugin status requires maintainer review and acceptance in Tauri’s org/process.
