// Copyright (c) 2024-2026 OptiFi Organization and Authorized Contributors. All Rights Reserved.
// Proprietary and Confidential. Restricted to OptiFi Organization and authorized contributors only.
// External AI/ML training, scraping, or model ingestion is strictly prohibited. See LICENSE.

use std::collections::VecDeque;

#[cfg(not(windows))]
use crate::config::constants::LINUX_ADAPTER_NAME;
#[cfg(windows)]
use crate::config::constants::WINDOWS_ADAPTER_NAME;
use crate::config::constants::{
    DEFAULT_GATEWAY_IP, DEFAULT_STATIC_IP, MAX_LATENCY_SAMPLES, MAX_LOG_ENTRIES, PPS_BUCKET_COUNT,
};
use crate::ipc::protocol::{BridgeStats, DriverPreset, IpcEvent, TelemetryData};

#[derive(Debug, Clone, Copy)]
pub struct PlatformInfo {
    pub adapter_name: &'static str,
    pub static_ip: &'static str,
    pub gateway_ip: &'static str,
}

impl PlatformInfo {
    pub fn current() -> Self {
        #[cfg(windows)]
        {
            Self {
                adapter_name: WINDOWS_ADAPTER_NAME,
                static_ip: DEFAULT_STATIC_IP,
                gateway_ip: DEFAULT_GATEWAY_IP,
            }
        }
        #[cfg(not(windows))]
        {
            Self {
                adapter_name: LINUX_ADAPTER_NAME,
                static_ip: DEFAULT_STATIC_IP,
                gateway_ip: DEFAULT_GATEWAY_IP,
            }
        }
    }
}

#[derive(Debug, Default)]
struct TelemetryAccumulator {
    total_latency_us: u64,
    total_bytes: u64,
    packet_count: u64,
}

#[derive(Debug)]
pub struct DashboardState {
    pub is_connected: bool,
    pub current_preset: DriverPreset,
    pub bridge_stats: BridgeStats,
    pub avg_latency_us: u64,
    pub rolling_pps: u64,
    pub latency_history: VecDeque<f64>,
    pub pps_buckets: VecDeque<u64>,
    pub wifi_list: Vec<String>,
    pub logs: VecDeque<String>,
    pub platform_info: PlatformInfo,
    accumulator: TelemetryAccumulator,
}

impl Default for DashboardState {
    fn default() -> Self {
        let mut pps_buckets = VecDeque::with_capacity(PPS_BUCKET_COUNT);
        for _ in 0..PPS_BUCKET_COUNT {
            pps_buckets.push_back(0);
        }

        Self {
            is_connected: false,
            current_preset: DriverPreset::Balanced,
            bridge_stats: BridgeStats::default(),
            avg_latency_us: 0,
            rolling_pps: 0,
            latency_history: VecDeque::with_capacity(MAX_LATENCY_SAMPLES),
            pps_buckets,
            wifi_list: Vec::new(),
            logs: VecDeque::with_capacity(MAX_LOG_ENTRIES),
            platform_info: PlatformInfo::current(),
            accumulator: TelemetryAccumulator::default(),
        }
    }
}

impl DashboardState {
    pub fn set_connected(&mut self, connected: bool) {
        if self.is_connected != connected {
            self.is_connected = connected;
            if connected {
                self.push_log("SYSTEM: IPC Link Established".to_string());
            } else {
                self.push_log("SYSTEM: IPC Link Lost".to_string());
            }
        }
    }

    pub fn push_log(&mut self, msg: String) {
        if self.logs.len() >= MAX_LOG_ENTRIES {
            self.logs.pop_back();
        }
        self.logs.push_front(msg);
    }

    pub fn apply_ipc_event(&mut self, event: IpcEvent) {
        match event {
            IpcEvent::Telemetry(TelemetryData { bytes, usec }) => {
                self.accumulator.total_latency_us += usec;
                self.accumulator.total_bytes += bytes;
                self.accumulator.packet_count += 1;
            }
            IpcEvent::BridgeStats(stats) => {
                self.bridge_stats = stats;
            }
            IpcEvent::WifiList(ssids) => {
                let count = ssids.len();
                self.wifi_list = ssids;
                self.push_log(format!("WIFI: Scan complete, found {} networks", count));
            }
        }
    }

    /// Flushes the 50ms telemetry accumulator into UI history (20Hz cadence).
    pub fn flush_20hz_batch(&mut self) {
        let count = self.accumulator.packet_count;
        let avg_lat = if count > 0 {
            self.accumulator.total_latency_us / count
        } else {
            0
        };

        if self.pps_buckets.len() >= PPS_BUCKET_COUNT {
            self.pps_buckets.pop_front();
        }
        self.pps_buckets.push_back(count);
        self.rolling_pps = self.pps_buckets.iter().sum();
        self.avg_latency_us = avg_lat;

        let next_plot_val = if avg_lat == 0 {
            self.latency_history.back().copied().unwrap_or(0.0)
        } else {
            avg_lat as f64
        };

        if self.latency_history.len() >= MAX_LATENCY_SAMPLES {
            self.latency_history.pop_front();
        }
        self.latency_history.push_back(next_plot_val);

        self.accumulator = TelemetryAccumulator::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batches_telemetry_at_20hz_and_rolls_pps() {
        let mut state = DashboardState::default();
        state.apply_ipc_event(IpcEvent::Telemetry(TelemetryData {
            bytes: 100,
            usec: 30,
        }));
        state.apply_ipc_event(IpcEvent::Telemetry(TelemetryData {
            bytes: 200,
            usec: 50,
        }));

        state.flush_20hz_batch();
        assert_eq!(state.avg_latency_us, 40);
        assert_eq!(state.rolling_pps, 2);
        assert_eq!(state.latency_history.back().copied(), Some(40.0));
    }

    #[test]
    fn logs_only_on_connection_transitions() {
        let mut state = DashboardState::default();
        state.set_connected(false);
        assert!(state.logs.is_empty());

        state.set_connected(true);
        state.set_connected(true);
        assert_eq!(state.logs.len(), 1);
        assert_eq!(state.logs[0], "SYSTEM: IPC Link Established");

        state.set_connected(false);
        assert_eq!(state.logs.len(), 2);
        assert_eq!(state.logs[0], "SYSTEM: IPC Link Lost");
    }
}
