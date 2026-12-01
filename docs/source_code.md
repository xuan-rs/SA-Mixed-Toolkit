# Source Code

Run the commands below from this directory.

## Requirements
- Node.js and npm
- Rust toolchain
- WebView2 Runtime and MSVC Build Tools on Windows

## Commands
- Dev: `npm run tauri dev`
- Frontend build: `npm run build`
- NSIS installer: `npm run tauri build -- --bundles nsis`
- Rust tests: `cargo test --manifest-path src-tauri/Cargo.toml`

## Notes
- Language dictionaries must keep the same keys.
