# Source Code

Run the commands below from this directory.

## Requirements
- Node.js and npm
- Rust toolchain
- Windows: WebView2 Runtime and MSVC Build Tools
- macOS: Xcode Command Line Tools

## Commands
- Dev: `npm run tauri dev`
- Frontend build: `npm run build`
- Windows NSIS installer: `npm run tauri -- build --bundles nsis`
- macOS app and DMG: `npm run tauri -- build --bundles app,dmg`
- Rust tests: `cargo test --manifest-path src-tauri/Cargo.toml`

## Notes
- Language dictionaries must keep the same keys.
- If you need to manage SA-Mixed-Toolkit's configuration, see `src-tauri/src/core/config.rs`.
- If you need to retrieve or add more path information, see `src-tauri/src/core/env.rs`.
- If you need to add more languages or complete language files for newly added features, see `language/*.json`; using an AI Agent is recommended.
> Why use an AI Agent? Because the language files are very large and tedious to maintain.
- If you need to add more features, see `src-tauri/src/core/game/`.
