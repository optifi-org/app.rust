// Copyright (c) 2024-2026 OptiFi Organization and Authorized Contributors. All Rights Reserved.
// Proprietary and Confidential. Restricted to OptiFi Organization and authorized contributors only.
// External AI/ML training, scraping, or model ingestion is strictly prohibited. See LICENSE.

use crate::config::constants::{
    IPC_CMD_SET_BALANCED, IPC_CMD_SET_BATTERY, IPC_CMD_SET_PERFORMANCE, IPC_PREFIX_BRIDGE_STATS,
    IPC_PREFIX_ESP_SYS, IPC_PREFIX_HW_STATUS, IPC_PREFIX_MSG, IPC_PREFIX_PKT_EVENT,
    IPC_PREFIX_PKT_STATS, IPC_PREFIX_TELEMETRY, IPC_PREFIX_WIFI_LIST, IPC_PREFIX_WIFI_STATUS,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriverPreset {
    Performance,
    Balanced,
    Battery,
}

impl DriverPreset {
    pub fn label(self) -> &'static str {
        match self {
            DriverPreset::Performance => "PERFORMANCE",
            DriverPreset::Balanced => "BALANCED",
            DriverPreset::Battery => "BATTERY",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            DriverPreset::Performance => "Zero lag / High Power",
            DriverPreset::Balanced => "Standard mode",
            DriverPreset::Battery => "Power Efficient",
        }
    }

    pub fn shortcut(self) -> &'static str {
        match self {
            DriverPreset::Performance => "1",
            DriverPreset::Balanced => "2",
            DriverPreset::Battery => "3",
        }
    }

    pub fn to_ipc_command(self) -> &'static str {
        match self {
            DriverPreset::Performance => IPC_CMD_SET_PERFORMANCE,
            DriverPreset::Balanced => IPC_CMD_SET_BALANCED,
            DriverPreset::Battery => IPC_CMD_SET_BATTERY,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TelemetryData {
    pub bytes: u64,
    pub usec: u64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BridgeStats {
    pub tx: u64,
    pub rx: u64,
    pub credits: i64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PacketStats {
    pub tx_bytes: u64,
    pub rx_bytes: u64,
    pub arp: u64,
    pub icmp: u64,
    pub tcp: u64,
    pub udp: u64,
    pub dns: u64,
    pub ipv6: u64,
    pub other: u64,
    pub dropped: u64,
    pub usb_connected: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PacketEvent {
    pub direction: String,
    pub proto: String,
    pub bytes: u32,
    pub src_port: u16,
    pub dst_port: u16,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WifiStatus {
    pub connected: bool,
    pub ssid: String,
    pub ip: String,
    pub rssi: i32,
    pub reason: i32,
    pub fw_rx: u64,
    pub fw_tx: u64,
    pub updated_once: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EspSystemStats {
    pub int_free: u64,
    pub int_total: u64,
    pub psram_free: u64,
    pub psram_total: u64,
    pub app_bytes: u64,
    pub part_bytes: u64,
    pub flash_bytes: u64,
    pub updated_once: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IpcEvent {
    Telemetry(TelemetryData),
    BridgeStats(BridgeStats),
    PacketStats(PacketStats),
    PacketEvent(PacketEvent),
    HwStatus(bool),
    WifiStatus(WifiStatus),
    WifiList(Vec<String>),
    EspSys(EspSystemStats),
}

pub fn format_ipc_command(cmd: &str) -> String {
    if cmd.ends_with('\n') {
        cmd.to_string()
    } else {
        format!("{}\n", cmd)
    }
}

pub fn parse_ipc_line(line: &str) -> Option<IpcEvent> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return None;
    }

    if trimmed.starts_with(IPC_PREFIX_TELEMETRY) {
        let parts: Vec<&str> = trimmed.split('|').collect();
        if parts.len() >= 3 {
            let bytes = parts[1].parse::<u64>().unwrap_or(0);
            let usec = parts[2].parse::<u64>().unwrap_or(0);
            return Some(IpcEvent::Telemetry(TelemetryData { bytes, usec }));
        }
        return None;
    }

    let payload = trimmed.strip_prefix(IPC_PREFIX_MSG)?;

    if payload.starts_with(IPC_PREFIX_BRIDGE_STATS) {
        let parts: Vec<&str> = payload.split('|').collect();
        if parts.len() >= 4 {
            return Some(IpcEvent::BridgeStats(BridgeStats {
                tx: parts[1].parse::<u64>().unwrap_or(0),
                rx: parts[2].parse::<u64>().unwrap_or(0),
                credits: parts[3].parse::<i64>().unwrap_or(0),
            }));
        }
    } else if payload.starts_with(IPC_PREFIX_PKT_STATS) {
        let parts: Vec<&str> = payload.split('|').collect();
        if parts.len() >= 12 {
            return Some(IpcEvent::PacketStats(PacketStats {
                tx_bytes: parts[1].parse::<u64>().unwrap_or(0),
                rx_bytes: parts[2].parse::<u64>().unwrap_or(0),
                arp: parts[3].parse::<u64>().unwrap_or(0),
                icmp: parts[4].parse::<u64>().unwrap_or(0),
                tcp: parts[5].parse::<u64>().unwrap_or(0),
                udp: parts[6].parse::<u64>().unwrap_or(0),
                dns: parts[7].parse::<u64>().unwrap_or(0),
                ipv6: parts[8].parse::<u64>().unwrap_or(0),
                other: parts[9].parse::<u64>().unwrap_or(0),
                dropped: parts[10].parse::<u64>().unwrap_or(0),
                usb_connected: parts[11] == "1",
            }));
        }
    } else if payload.starts_with(IPC_PREFIX_PKT_EVENT) {
        let parts: Vec<&str> = payload.split('|').collect();
        if parts.len() >= 6 {
            return Some(IpcEvent::PacketEvent(PacketEvent {
                direction: parts[1].to_string(),
                proto: parts[2].to_string(),
                bytes: parts[3].parse::<u32>().unwrap_or(0),
                src_port: parts[4].parse::<u16>().unwrap_or(0),
                dst_port: parts[5].parse::<u16>().unwrap_or(0),
            }));
        }
    } else if let Some(val) = payload.strip_prefix(IPC_PREFIX_HW_STATUS) {
        return Some(IpcEvent::HwStatus(val.trim() == "1"));
    } else if payload.starts_with(IPC_PREFIX_WIFI_STATUS) {
        let parts: Vec<&str> = payload.split('|').collect();
        if parts.len() >= 8 {
            return Some(IpcEvent::WifiStatus(WifiStatus {
                connected: parts[1] == "1",
                ssid: parts[2].to_string(),
                ip: parts[3].to_string(),
                rssi: parts[4].parse::<i32>().unwrap_or(0),
                reason: parts[5].parse::<i32>().unwrap_or(0),
                fw_rx: parts[6].parse::<u64>().unwrap_or(0),
                fw_tx: parts[7].parse::<u64>().unwrap_or(0),
                updated_once: true,
            }));
        }
    } else if let Some(csv) = payload.strip_prefix(IPC_PREFIX_WIFI_LIST) {
        let ssids: Vec<String> = csv
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        return Some(IpcEvent::WifiList(ssids));
    } else if payload.starts_with(IPC_PREFIX_ESP_SYS) {
        let parts: Vec<&str> = payload.split('|').collect();
        if parts.len() >= 8 {
            return Some(IpcEvent::EspSys(EspSystemStats {
                int_free: parts[1].parse::<u64>().unwrap_or(0),
                int_total: parts[2].parse::<u64>().unwrap_or(0),
                psram_free: parts[3].parse::<u64>().unwrap_or(0),
                psram_total: parts[4].parse::<u64>().unwrap_or(0),
                app_bytes: parts[5].parse::<u64>().unwrap_or(0),
                part_bytes: parts[6].parse::<u64>().unwrap_or(0),
                flash_bytes: parts[7].parse::<u64>().unwrap_or(0),
                updated_once: true,
            }));
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_telemetry_and_stats() {
        assert_eq!(
            parse_ipc_line("TELEMETRY|256|42\n"),
            Some(IpcEvent::Telemetry(TelemetryData {
                bytes: 256,
                usec: 42
            }))
        );
        assert_eq!(
            parse_ipc_line("MSG|BRIDGE_STATS|12|34|32"),
            Some(IpcEvent::BridgeStats(BridgeStats {
                tx: 12,
                rx: 34,
                credits: 32
            }))
        );
        assert_eq!(
            parse_ipc_line("MSG|PKT_STATS|1000|2000|1|2|3|4|5|6|7|8|1"),
            Some(IpcEvent::PacketStats(PacketStats {
                tx_bytes: 1000,
                rx_bytes: 2000,
                arp: 1,
                icmp: 2,
                tcp: 3,
                udp: 4,
                dns: 5,
                ipv6: 6,
                other: 7,
                dropped: 8,
                usb_connected: true,
            }))
        );
        assert_eq!(
            parse_ipc_line("MSG|PKT_EVENT|TX|DNS|74|54321|53"),
            Some(IpcEvent::PacketEvent(PacketEvent {
                direction: "TX".to_string(),
                proto: "DNS".to_string(),
                bytes: 74,
                src_port: 54321,
                dst_port: 53,
            }))
        );
        assert_eq!(
            parse_ipc_line("MSG|WIFI_STATUS|1|MyWifi|192.168.1.50|-48|0|10|20"),
            Some(IpcEvent::WifiStatus(WifiStatus {
                connected: true,
                ssid: "MyWifi".to_string(),
                ip: "192.168.1.50".to_string(),
                rssi: -48,
                reason: 0,
                fw_rx: 10,
                fw_tx: 20,
                updated_once: true,
            }))
        );
        assert_eq!(
            parse_ipc_line("MSG|WIFI_LIST|Alpha, Beta"),
            Some(IpcEvent::WifiList(vec![
                "Alpha".to_string(),
                "Beta".to_string()
            ]))
        );
        assert_eq!(parse_ipc_line("MSG|HW_STATUS|1"), Some(IpcEvent::HwStatus(true)));
        assert_eq!(
            parse_ipc_line("MSG|ESP_SYS|180000|320000|8100000|8388608|794000|1048576|8388608"),
            Some(IpcEvent::EspSys(EspSystemStats {
                int_free: 180000,
                int_total: 320000,
                psram_free: 8100000,
                psram_total: 8388608,
                app_bytes: 794000,
                part_bytes: 1048576,
                flash_bytes: 8388608,
                updated_once: true,
            }))
        );
        assert_eq!(parse_ipc_line("UNKNOWN"), None);
    }

    #[test]
    fn maps_driver_presets_to_ipc_commands() {
        assert_eq!(DriverPreset::Performance.to_ipc_command(), "SET_PERFORMANCE");
        assert_eq!(DriverPreset::Balanced.to_ipc_command(), "SET_BALANCED");
        assert_eq!(DriverPreset::Battery.to_ipc_command(), "SET_BATTERY");
    }
}
