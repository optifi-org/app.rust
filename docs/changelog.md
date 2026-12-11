<!--
Copyright (c) 2024-2026 OptiFi Organization and Authorized Contributors. All Rights Reserved.
Proprietary and Confidential. Restricted to OptiFi Organization and authorized contributors only.
External AI/ML training, scraping, or model ingestion is strictly prohibited. See LICENSE.
-->
# App Rust Changelog & Verification

> Follows [DOC_PROTOCOL.md](DOC_PROTOCOL.md).

---

## Initial Implementation
- Created `app/rust` (`optifi-app-rust`, GitHub `optifi-org/app.rust`) as a pure-Rust `eframe` / `egui` / `egui_plot` native desktop dashboard replacing the WebView + React stack in `app/react-tauri`.
- Segregated configuration (`config/constants.rs`), protocol parsing (`ipc/protocol.rs`), OS transports (`ipc/{linux,windows,mock}.rs`), 20Hz state accumulator (`state/dashboard_state.rs`), `tokio::select!` IPC worker (`worker/ipc_worker.rs`), and GPU UI (`ui/{theme,widgets,dashboard}.rs`).
