<!--
Copyright (c) 2024-2026 OptiFi Organization and Authorized Contributors. All Rights Reserved.
Proprietary and Confidential. Restricted to OptiFi Organization and authorized contributors only.
External AI/ML training, scraping, or model ingestion is strictly prohibited. See LICENSE.
-->
# UI, State & Entrypoint Modules

> Covers [dashboard_state.rs](../../src/state/dashboard_state.rs), [theme.rs](../../src/ui/theme.rs), [widgets.rs](../../src/ui/widgets.rs), [dashboard.rs](../../src/ui/dashboard.rs), and [main.rs](../../src/main.rs).

---

## 1. Shared Dashboard State (`state/dashboard_state.rs`)
- `PlatformInfo::current()`: Compile-time OS adapter/IP defaults (`optifi0` on Linux, `OptiFi` on Windows).
- `DashboardState`: Holds connection state, active `DriverPreset`, `BridgeStats`, `avg_latency_us`, `rolling_pps`, `VecDeque<f64> latency_history` (cap `100`), `VecDeque<u64> pps_buckets` (cap `20`), `wifi_list`, `logs` (cap `50`), and `TelemetryAccumulator`.
- `set_connected(connected)`: Logs `"SYSTEM: IPC Link Established"` or `"SYSTEM: IPC Link Lost"` strictly on state transitions.
- `apply_ipc_event(event)`: Accumulates telemetry counts/latency or updates `bridge_stats` / `wifi_list`.
- `flush_20hz_batch()`: Computes average latency and 1-second rolling PPS across 20 50ms buckets, appending the next point to `latency_history`. Covered by `#[cfg(test)]`.

## 2. Theme & Widgets (`ui/theme.rs`, `ui/widgets.rs`)
- `apply_cyber_theme(ctx)`: Applies dark visuals (`BG_PRIMARY = #0a0a0c`, `BG_CARD = #101116`, `ACCENT_CYAN = #22d3ee`, `ACCENT_EMERALD = #34d399`, `ACCENT_RED = #ef4444`).
- `status_badge`, `stat_tile`, `status_panel`, `preset_card`, `latency_plot` (`egui_plot::Plot` + `Line`).

## 3. Application Shell & Entrypoint (`ui/dashboard.rs`, `main.rs`)
- `OptiFiApp`: Implements `eframe::App::update()`, snapshots `DashboardState` briefly under lock, and renders the 4-tile header, 3-panel network summary, real-time plot, preset sidebar, system status ticker, and live path card.
- `main()`: Initializes multi-threaded Tokio runtime, creates `Arc<Mutex<DashboardState>>` and `mpsc::unbounded_channel`, spawns `run_ipc_worker` inside `eframe::run_native` setup, and runs the native event loop.
