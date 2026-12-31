# MovieBox Desktop — Windows GUI foundation

This project keeps the original `moviebox/` Rust source tree intact and links it as a local Cargo dependency. The Tauri GUI currently provides application diagnostics and invokes the original MovieBox provider self-test.

## Build on Windows 11

Requirements: Rust stable (the source crate requires Rust 1.90+), Node.js LTS, Microsoft C++ Build Tools, and WebView2 Runtime.

```powershell
cd desktop
npm install
npm run tauri -- build
```

The installer outputs are generated under `desktop/src-tauri/target/release/bundle/`.

## Honest implementation status

- Original Rust source: included unchanged in `../moviebox/`.
- MovieBox provider self-test: connected to the original `MovieBoxClient::run_self_test()` implementation.
- Full content browsing GUI, detail pages, search workflows, downloads, favorites/history, add-on management, external player bridge, and Live TV player: not yet ported/connected. These are intentionally not simulated with sample titles or fake provider results.
- Android Media3 Live TV code is not Windows-compatible; it needs a Windows player implementation while preserving the original catalog and stream-source behavior.

Do not describe this foundation as feature-complete until those workflows have been ported and tested.
