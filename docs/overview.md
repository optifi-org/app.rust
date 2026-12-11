<!--
Copyright (c) 2024-2026 OptiFi Organization and Authorized Contributors. All Rights Reserved.
Proprietary and Confidential. Restricted to OptiFi Organization and authorized contributors only.
External AI/ML training, scraping, or model ingestion is strictly prohibited. See LICENSE.
-->
# OptiFi Rust Native App — Architecture & System Overview

> Follows [DOC_PROTOCOL.md](DOC_PROTOCOL.md). For pending technical debt and deferred items, see [pending_improvements.md](pending_improvements.md).

---

## 1. Core Understanding

**OptiFi Rust Native** (`app/rust`, GitHub `optifi-org/app.rust`) is a pure-Rust GPU-accelerated desktop dashboard built with **eframe / egui / egui_plot** and **Tokio**. It replaces the WebView + React rendering stack in `app/react-tauri` with a single native binary that talks directly to `core/engine` over Unix Domain Sockets or Windows Named Pipes.

### Why This Implementation Was Chosen
1. **Zero WebView / DOM Overhead**: Eliminates Chromium/WebKitGTK memory footprint, React reconciliation overhead, and JavaScript serialization across the Tauri IPC boundary.
2. **Immediate-Mode GPU Rendering**: `egui` + `egui_plot` render latency lines and numeric tiles directly on the GPU without retaining large DOM trees or SVG chart nodes.
3. **Contention-Free Command Dispatch**: `ipc_worker.rs` uses `tokio::select!` over a single owned `IpcBridge` instance, racing `bridge.read_line()` against an `mpsc::UnboundedReceiver<String>`. Outbound preset commands interrupt immediately without waiting for read timeouts or contending on a shared bridge mutex.

```mermaid
flowchart LR
    CORE["core/engine Daemon"] <-->|"Unix Socket / Named Pipe"| WRK["ipc_worker.rs (Tokio select! loop)"]
    WRK -->|"parse_ipc_line() + 50ms 20Hz flush"| STATE["Arc<Mutex<DashboardState>>"]
    WRK -->|"ctx.request_repaint()"| UI["OptiFiApp (eframe / egui GPU UI)"]
    UI -->|"mpsc::UnboundedSender<String>"| WRK
```

---

## 2. Documentation Map

- **Protocols**: [protocols/ipc_and_events.md](protocols/ipc_and_events.md)
- **Modules**:
  - [modules/ipc_and_worker.md](modules/ipc_and_worker.md) — `constants.rs`, `protocol.rs`, `IpcBridge` transports, `ipc_worker.rs`
  - [modules/ui_and_state.md](modules/ui_and_state.md) — `DashboardState`, `theme.rs`, `widgets.rs`, `dashboard.rs`, `main.rs`
- **Planning & History**: [pending_improvements.md](pending_improvements.md), [changelog.md](changelog.md)
- **OS Setup Guides**: [ARCH.md](ARCH.md), [UBUNTU.md](UBUNTU.md), [WINDOWS.md](WINDOWS.md)
