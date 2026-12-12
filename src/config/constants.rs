// Copyright (c) 2024-2026 OptiFi Organization and Authorized Contributors. All Rights Reserved.
// Proprietary and Confidential. Restricted to OptiFi Organization and authorized contributors only.
// External AI/ML training, scraping, or model ingestion is strictly prohibited. See LICENSE.

// Centralized constants matching core/engine (common/include/config/engine_constants.h)

pub const APP_TITLE: &str = "OptiFi Core [Rust Native]";
pub const APP_ID: &str = "optifi-velocity";
pub const WINDOW_WIDTH: f32 = 1320.0;
pub const WINDOW_HEIGHT: f32 = 840.0;

#[allow(dead_code)]
pub const LINUX_IPC_SOCKET_PATH: &str = "/tmp/optifi.sock";
#[allow(dead_code)]
pub const WINDOWS_IPC_PIPE_PATH: &str = r"\\.\pipe\OptiFiCommandPipe";

#[allow(dead_code)]
pub const LINUX_ADAPTER_NAME: &str = "optifi0";
#[allow(dead_code)]
pub const WINDOWS_ADAPTER_NAME: &str = "OptiFi";
pub const DEFAULT_STATIC_IP: &str = "10.137.137.1";
pub const DEFAULT_GATEWAY_IP: &str = "10.137.137.2";

// Outbound IPC commands (app/rust -> core/engine)
pub const IPC_CMD_SET_PERFORMANCE: &str = "SET_PERFORMANCE";
pub const IPC_CMD_SET_BATTERY: &str = "SET_BATTERY";
pub const IPC_CMD_SET_BALANCED: &str = "SET_BALANCED";
pub const IPC_CMD_SCAN_WIFI: &str = "SCAN_WIFI";
pub const IPC_CMD_CONNECT_WIFI: &str = "CONNECT_WIFI";
pub const IPC_CMD_FORGET_WIFI: &str = "FORGET_WIFI";
pub const IPC_CMD_SET_TRACE: &str = "SET_TRACE";
pub const IPC_CMD_SHUTDOWN_BRIDGE: &str = "SHUTDOWN_BRIDGE";

// Inbound IPC message prefixes (core/engine -> app/rust)
pub const IPC_PREFIX_TELEMETRY: &str = "TELEMETRY|";
pub const IPC_PREFIX_MSG: &str = "MSG|";
pub const IPC_PREFIX_BRIDGE_STATS: &str = "BRIDGE_STATS|";
pub const IPC_PREFIX_PKT_STATS: &str = "PKT_STATS|";
pub const IPC_PREFIX_PKT_EVENT: &str = "PKT_EVENT|";
pub const IPC_PREFIX_HW_STATUS: &str = "HW_STATUS|";
pub const IPC_PREFIX_WIFI_STATUS: &str = "WIFI_STATUS|";
pub const IPC_PREFIX_WIFI_LIST: &str = "WIFI_LIST|";
pub const IPC_PREFIX_WIFI_SCAN: &str = "WIFI_SCAN|";
pub const IPC_PREFIX_ESP_SYS: &str = "ESP_SYS|";

// Aggregation & history caps
pub const UI_BATCH_INTERVAL_MS: u64 = 50; // 20Hz aggregation cadence
pub const MAX_LATENCY_SAMPLES: usize = 100;
pub const PPS_BUCKET_COUNT: usize = 20; // 20 * 50ms = 1s rolling window
pub const MAX_LOG_ENTRIES: usize = 50;
pub const MAX_PACKET_EVENTS: usize = 40;
pub const MAX_USB_CREDITS: i64 = 32;

// Reconnect & mock timings
pub const IPC_RECONNECT_DELAY_SECS: u64 = 1;
#[allow(dead_code)]
pub const MOCK_READ_DELAY_MS: u64 = 50;
#[allow(dead_code)]
pub const MOCK_DEFAULT_CREDITS: i64 = 31;
