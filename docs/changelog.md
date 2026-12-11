# App Rust Changelog & Verification

> Follows [DOC_PROTOCOL.md](DOC_PROTOCOL.md).

---

## Initial Implementation
- Created `app/rust` (`optifi-app-rust`, GitHub `optifi-org/app.rust`) as a pure-Rust `eframe` / `egui` / `egui_plot` native desktop dashboard replacing the WebView + React stack in `app/react-tauri`.
- Segregated configuration (`config/constants.rs`), protocol parsing (`ipc/protocol.rs`), OS transports (`ipc/{linux,windows,mock}.rs`), 20Hz state accumulator (`state/dashboard_state.rs`), `tokio::select!` IPC worker (`worker/ipc_worker.rs`), and GPU UI (`ui/{theme,widgets,dashboard}.rs`).
