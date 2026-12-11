<!--
Copyright (c) 2024-2026 OptiFi Organization and Authorized Contributors. All Rights Reserved.
Proprietary and Confidential. Restricted to OptiFi Organization and authorized contributors only.
External AI/ML training, scraping, or model ingestion is strictly prohibited. See LICENSE.
-->
# IPC & Async Worker Modules

> Covers [constants.rs](../../src/config/constants.rs), [protocol.rs](../../src/ipc/protocol.rs), [mod.rs](../../src/ipc/mod.rs), [linux.rs](../../src/ipc/linux.rs), [windows.rs](../../src/ipc/windows.rs), [mock.rs](../../src/ipc/mock.rs), and [ipc_worker.rs](../../src/worker/ipc_worker.rs).

---

## 1. Constants (`config/constants.rs`)
Centralizes window dimensions (`1280x780`), IPC socket/pipe paths, adapter names, outbound command strings, inbound prefixes, 20Hz aggregation interval (`UI_BATCH_INTERVAL_MS = 50`), history caps (`MAX_LATENCY_SAMPLES = 100`, `PPS_BUCKET_COUNT = 20`, `MAX_LOG_ENTRIES = 50`), and reconnect delay (`5s`).

## 2. Protocol Types & Parser (`ipc/protocol.rs`)
- `DriverPreset`: `Performance`, `Balanced`, `Battery` with `label()`, `description()`, and `to_ipc_command()`.
- `TelemetryData`: `{ bytes: u64, usec: u64 }`.
- `BridgeStats`: `{ tx: u64, rx: u64, credits: i64 }`.
- `IpcEvent`: `Telemetry(TelemetryData) | BridgeStats(BridgeStats) | WifiList(Vec<String>)`.
- `format_ipc_command(cmd)` and `parse_ipc_line(line)`: Pure functions covered by `#[cfg(test)]`.

## 3. Transport Implementations (`ipc/mod.rs`, `linux.rs`, `windows.rs`, `mock.rs`)
- `IpcBridge`: Async trait defining `connect`, `disconnect`, `read_line`, `write_command`, and `is_connected`.
- `create_platform_bridge()`: Selects `LinuxBridge`, `WindowsBridge`, or `MockBridge` via compile-time `#[cfg(...)]`.
- Cancel-safe reads: `LinuxBridge` and `WindowsBridge` accumulate partial reads into `self.pending_line` so cancelling `read_line()` inside `tokio::select!` never discards partial bytes.

## 4. Async IPC Worker (`worker/ipc_worker.rs`)
- `run_ipc_worker(state, cmd_rx, ctx)`: Owns `Box<dyn IpcBridge>` exclusively on a single Tokio task.
- When disconnected: keeps `batch_tick` (`50ms`) running and notifies the UI via `DashboardState::push_log` if a preset click arrives while offline.
- When connected: uses `tokio::select!` across `bridge.read_line()`, `cmd_rx.recv()`, and `batch_tick.tick()`, calling `ctx.request_repaint()` only when UI-visible state changes.
