<!--
Copyright (c) 2024-2026 OptiFi Organization and Authorized Contributors. All Rights Reserved.
Proprietary and Confidential. Restricted to OptiFi Organization and authorized contributors only.
External AI/ML training, scraping, or model ingestion is strictly prohibited. See LICENSE.
-->
# App Rust — Pending Improvements & Deferred Fixes

> Centralizes open technical debt, unimplemented stubs, and future optimizations for `app/rust`.

---

## 1. Cross-Repo & Feature Gaps
- **Wi-Fi Scan UI (`SCAN_WIFI` / `wifi_list`)**: `DashboardState::wifi_list` and `IpcEvent::WifiList` are parsed, but no UI scan button/modal is rendered until `core/engine` and `firmware/esp32-s3` implement `SCAN_WIFI`.
- **Upstream Latency & Credits**: `avg_latency_us` and `bridge_stats.credits` reflect dummy `50 us` and `32` values from `core/engine` until `PROFILER` and credit return frames are wired.

## 2. Application Improvements
- **Throughput Readout**: Expose `TelemetryAccumulator::total_bytes` as a live KB/s or Mbps tile.
- **Generic `StreamBridge<S>`**: Deduplicate `LinuxBridge` and `WindowsBridge` over `AsyncRead + AsyncWrite + Unpin`.
- **Lock-Free Snapshot Channel**: Replace `Arc<Mutex<DashboardState>>` with `tokio::sync::watch` publishing immutable `DashboardSnapshot` structs from `ipc_worker` to `OptiFiApp`.
- **Mock Mode CLI Flag**: Expose `--mock` at startup to launch `MockBridge` on Linux/Windows without requiring root `core/engine`.
- **Window & Font Polish**: Bundle custom monospace font assets and app icon into `eframe::NativeOptions`.
