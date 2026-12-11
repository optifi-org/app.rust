// Copyright (c) 2024-2026 OptiFi Organization and Authorized Contributors. All Rights Reserved.
// Proprietary and Confidential. Restricted to OptiFi Organization and authorized contributors only.
// External AI/ML training, scraping, or model ingestion is strictly prohibited. See LICENSE.

use crate::config::constants::{
    IPC_PREFIX_BRIDGE_STATS, IPC_PREFIX_MSG, IPC_PREFIX_TELEMETRY, IPC_PREFIX_WIFI_LIST,
    IPC_CMD_SET_BALANCED, IPC_CMD_SET_BATTERY, IPC_CMD_SET_PERFORMANCE,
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IpcEvent {
    Telemetry(TelemetryData),
    BridgeStats(BridgeStats),
    WifiList(Vec<String>),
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

    if let Some(payload) = trimmed.strip_prefix(IPC_PREFIX_MSG) {
        if payload.starts_with(IPC_PREFIX_BRIDGE_STATS) {
            let parts: Vec<&str> = payload.split('|').collect();
            if parts.len() >= 4 {
                return Some(IpcEvent::BridgeStats(BridgeStats {
                    tx: parts[1].parse::<u64>().unwrap_or(0),
                    rx: parts[2].parse::<u64>().unwrap_or(0),
                    credits: parts[3].parse::<i64>().unwrap_or(0),
                }));
            }
        } else if let Some(csv) = payload.strip_prefix(IPC_PREFIX_WIFI_LIST) {
            let ssids: Vec<String> = csv
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            return Some(IpcEvent::WifiList(ssids));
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
            parse_ipc_line("MSG|WIFI_LIST|Alpha, Beta"),
            Some(IpcEvent::WifiList(vec![
                "Alpha".to_string(),
                "Beta".to_string()
            ]))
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
