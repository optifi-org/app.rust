// Copyright (c) 2024-2026 OptiFi Organization and Authorized Contributors. All Rights Reserved.
// Proprietary and Confidential. Restricted to OptiFi Organization and authorized contributors only.
// External AI/ML training, scraping, or model ingestion is strictly prohibited. See LICENSE.

use std::collections::VecDeque;
use std::time::Instant;

#[cfg(not(windows))]
use crate::config::constants::LINUX_ADAPTER_NAME;
#[cfg(windows)]
use crate::config::constants::WINDOWS_ADAPTER_NAME;
use crate::config::constants::{
    DEFAULT_GATEWAY_IP, DEFAULT_STATIC_IP, MAX_LATENCY_SAMPLES, MAX_LOG_ENTRIES, MAX_PACKET_EVENTS,
    PPS_BUCKET_COUNT,
};
use crate::ipc::protocol::{
    BridgeStats, DriverPreset, EspSystemStats, IpcEvent, PacketEvent, PacketStats, TelemetryData,
    WifiNetworkEntry, WifiStatus,
};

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
    pub connected_since: Option<Instant>,
    pub usb_connected: bool,
    pub current_preset: DriverPreset,
    pub bridge_stats: BridgeStats,
    pub packet_stats: PacketStats,
    pub wifi_status: WifiStatus,
    pub esp_sys: EspSystemStats,
    pub avg_latency_us: u64,
    pub rolling_pps: u64,
    pub latency_history: VecDeque<f64>,
    pub pps_buckets: VecDeque<u64>,
    pub packet_events: VecDeque<PacketEvent>,
    pub wifi_list: Vec<String>,
    pub wifi_networks: Vec<WifiNetworkEntry>,
    pub is_scanning: bool,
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
            connected_since: None,
            usb_connected: false,
            current_preset: DriverPreset::Balanced,
            bridge_stats: BridgeStats::default(),
            packet_stats: PacketStats::default(),
            wifi_status: WifiStatus::default(),
            esp_sys: EspSystemStats::default(),
            avg_latency_us: 0,
            rolling_pps: 0,
            latency_history: VecDeque::with_capacity(MAX_LATENCY_SAMPLES),
            pps_buckets,
            packet_events: VecDeque::with_capacity(MAX_PACKET_EVENTS),
            wifi_list: Vec::new(),
            wifi_networks: Vec::new(),
            is_scanning: false,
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
                self.connected_since = Some(Instant::now());
                self.push_log("SYSTEM: IPC Link Established".to_string());
            } else {
                self.connected_since = None;
                self.usb_connected = false;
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
            IpcEvent::Telemetry(TelemetryData { bytes, usec, count }) => {
                let n = count.max(1);
                self.accumulator.total_latency_us += usec.saturating_mul(n);
                self.accumulator.total_bytes += bytes;
                self.accumulator.packet_count += n;
            }
            IpcEvent::BridgeStats(stats) => {
                self.bridge_stats = stats;
            }
            IpcEvent::PacketStats(stats) => {
                self.usb_connected = stats.usb_connected;
                self.packet_stats = stats;
            }
            IpcEvent::PacketEvent(ev) => {
                if self.packet_events.len() >= MAX_PACKET_EVENTS {
                    self.packet_events.pop_back();
                }
                self.packet_events.push_front(ev);
            }
            IpcEvent::HwStatus(usb_up) => {
                if self.usb_connected != usb_up {
                    self.usb_connected = usb_up;
                    self.push_log(if usb_up {
                        "USB: Bridge 303A:4001 Online".to_string()
                    } else {
                        "USB: Bridge Disconnected".to_string()
                    });
                }
            }
            IpcEvent::WifiStatus(status) => {
                if self.wifi_status.connected != status.connected
                    || self.wifi_status.ip != status.ip
                {
                    if status.connected {
                        self.push_log(format!(
                            "WIFI: Connected to '{}' ({})",
                            status.ssid, status.ip
                        ));
                    } else if self.wifi_status.updated_once && status.reason != 0 {
                        self.push_log(format!(
                            "WIFI: Connecting '{}' (last reason {})",
                            status.ssid, status.reason
                        ));
                    }
                }
                self.wifi_status = status;
            }
            IpcEvent::WifiList(ssids) => {
                let count = ssids.len();
                self.is_scanning = false;
                self.wifi_list = ssids;
                self.push_log(format!("WIFI: Scan complete, found {} networks", count));
            }
            IpcEvent::WifiScan(nets) => {
                let count = nets.len();
                self.is_scanning = false;
                self.wifi_list = nets.iter().map(|n| n.ssid.clone()).collect();
                self.wifi_networks = nets;
                self.push_log(format!("WIFI: Scan complete, found {} networks", count));
            }
            IpcEvent::EspSys(sys) => {
                self.esp_sys = sys;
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
            count: 1,
        }));
        state.apply_ipc_event(IpcEvent::Telemetry(TelemetryData {
            bytes: 200,
            usec: 50,
            count: 1,
        }));

        state.flush_20hz_batch();
        assert_eq!(state.avg_latency_us, 40);
        assert_eq!(state.rolling_pps, 2);
        assert_eq!(state.latency_history.back().copied(), Some(40.0));

        state.apply_ipc_event(IpcEvent::Telemetry(TelemetryData {
            bytes: 4096,
            usec: 15,
            count: 8,
        }));
        state.flush_20hz_batch();
        assert_eq!(state.avg_latency_us, 15);
        assert_eq!(state.rolling_pps, 10);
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

    #[test]
    fn stores_packet_details_and_wifi_status() {
        let mut state = DashboardState::default();
        state.apply_ipc_event(IpcEvent::PacketStats(PacketStats {
            tx_bytes: 2048,
            rx_bytes: 512,
            arp: 2,
            icmp: 1,
            tcp: 5,
            udp: 3,
            dns: 2,
            ipv6: 0,
            other: 0,
            dropped: 0,
            usb_connected: true,
        }));
        assert!(state.usb_connected);
        assert_eq!(state.packet_stats.dns, 2);

        state.apply_ipc_event(IpcEvent::WifiStatus(WifiStatus {
            connected: true,
            ssid: "TestNet".to_string(),
            ip: "192.168.1.10".to_string(),
            rssi: -45,
            reason: 0,
            fw_rx: 4,
            fw_tx: 8,
            updated_once: true,
        }));
        assert!(state.wifi_status.connected);
        assert_eq!(state.wifi_status.ip, "192.168.1.10");
    }
}
