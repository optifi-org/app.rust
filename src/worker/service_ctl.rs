// Copyright (c) 2024-2026 OptiFi Organization and Authorized Contributors. All Rights Reserved.
// Proprietary and Confidential. Restricted to OptiFi Organization and authorized contributors only.
// External AI/ML training, scraping, or model ingestion is strictly prohibited. See LICENSE.

use std::sync::{Arc, Mutex};

use crate::state::dashboard_state::DashboardState;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HostBridgeStatus {
    pub service_installed: bool,
    pub service_active: bool,
    pub stale_dns_detected: bool,
    pub tap_present: bool,
}

#[cfg(any(target_os = "linux", test))]
pub fn resolv_contains_optifi_dns(content: &str) -> bool {
    content.contains("# OptiFi daily-driver DNS")
}

#[cfg(any(target_os = "linux", test))]
pub fn build_linux_cleanup_script() -> &'static str {
    "ip route del 8.8.8.8/32 dev optifi0 2>/dev/null || true; \
     ip route del default dev optifi0 2>/dev/null || true; \
     ip neigh del 10.137.137.2 dev optifi0 2>/dev/null || true; \
     resolvectl revert optifi0 >/dev/null 2>&1 || true; \
     ip addr flush dev optifi0 2>/dev/null || true; \
     ip link set dev optifi0 down 2>/dev/null || true; \
     ip tuntap del dev optifi0 mode tap 2>/dev/null || true; \
     if [ ! -L /etc/resolv.conf ]; then \
       if [ -f /tmp/optifi_resolv.bak ] && ! grep -q '# OptiFi daily-driver DNS' /tmp/optifi_resolv.bak 2>/dev/null; then \
         cp -a /tmp/optifi_resolv.bak /etc/resolv.conf 2>/dev/null || true; \
       elif grep -q '# OptiFi daily-driver DNS' /etc/resolv.conf 2>/dev/null; then \
         rm -f /etc/resolv.conf 2>/dev/null || true; \
       fi; \
     fi; \
     rm -f /tmp/optifi_resolv.bak /tmp/optifi_saved_routes.bak 2>/dev/null || true; \
     nmcli general reload dns-full >/dev/null 2>&1 || true; \
     systemctl try-reload-or-restart systemd-resolved >/dev/null 2>&1 || true"
}

#[cfg(any(target_os = "linux", test))]
pub fn build_linux_uninstall_script() -> String {
    format!(
        "systemctl stop optifi-engine.service 2>/dev/null || true; \
         systemctl disable optifi-engine.service 2>/dev/null || true; \
         {}; \
         rm -f /etc/systemd/system/optifi-engine.service \
               /etc/udev/rules.d/99-optifi-usb.rules \
               /usr/local/bin/optifi; \
         rm -rf /opt/optifi; \
         systemctl daemon-reload 2>/dev/null || true; \
         udevadm control --reload-rules 2>/dev/null || true",
        build_linux_cleanup_script()
    )
}

#[cfg(any(target_os = "windows", test))]
pub fn build_windows_cleanup_script() -> &'static str {
    "Get-NetRoute -DestinationPrefix '8.8.8.8/32' -ErrorAction SilentlyContinue | Remove-NetRoute -Confirm:$false -ErrorAction SilentlyContinue; \
     $a=Get-NetAdapter | Where-Object { $_.InterfaceDescription -like 'OptiFi Tunnel*' -or $_.Name -like 'OptiFi*' } -ErrorAction SilentlyContinue; \
     if ($a) { \
       Get-NetRoute -InterfaceIndex $a.ifIndex -AddressFamily IPv4 -ErrorAction SilentlyContinue | Remove-NetRoute -Confirm:$false -ErrorAction SilentlyContinue; \
       Set-DnsClientServerAddress -InterfaceIndex $a.ifIndex -ResetServerAddresses -ErrorAction SilentlyContinue; \
       Get-NetIPAddress -InterfaceIndex $a.ifIndex -AddressFamily IPv4 -ErrorAction SilentlyContinue | Remove-NetIPAddress -Confirm:$false -ErrorAction SilentlyContinue; \
     }; \
     Clear-DnsClientCache -ErrorAction SilentlyContinue"
}

pub fn probe_host_bridge_status() -> HostBridgeStatus {
    #[cfg(target_os = "linux")]
    {
        let service_installed = std::path::Path::new("/etc/systemd/system/optifi-engine.service").exists();
        let tap_present = std::path::Path::new("/sys/class/net/optifi0").exists();
        let stale_dns_detected = std::fs::read_to_string("/etc/resolv.conf")
            .map(|c| resolv_contains_optifi_dns(&c))
            .unwrap_or(false);
        let service_active = if service_installed {
            std::process::Command::new("systemctl")
                .args(["is-active", "--quiet", "optifi-engine.service"])
                .status()
                .map(|s| s.success())
                .unwrap_or(false)
        } else {
            false
        };
        return HostBridgeStatus {
            service_installed,
            service_active,
            stale_dns_detected,
            tap_present,
        };
    }

    #[cfg(target_os = "windows")]
    {
        let out = std::process::Command::new("sc.exe")
            .args(["query", "OptiFiEngine"])
            .output();
        let (service_installed, service_active) = match out {
            Ok(o) if o.status.success() => {
                let stdout = String::from_utf8_lossy(&o.stdout);
                (true, stdout.contains("RUNNING"))
            }
            _ => (false, false),
        };
        return HostBridgeStatus {
            service_installed,
            service_active,
            stale_dns_detected: false,
            tap_present: false,
        };
    }

    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    HostBridgeStatus::default()
}

fn push_ui_log(state: &Arc<Mutex<DashboardState>>, line: impl Into<String>) {
    if let Ok(mut s) = state.lock() {
        s.push_log(line.into());
    }
}

pub fn spawn_restore_host_network(state: Arc<Mutex<DashboardState>>, engine_was_online: bool) {
    std::thread::spawn(move || {
        if engine_was_online {
            // Allow graceful engine Shutdown + ~BRIDGE_ENGINE() teardown a moment to finish first.
            std::thread::sleep(std::time::Duration::from_millis(900));
        }

        #[cfg(target_os = "linux")]
        {
            let status = probe_host_bridge_status();
            let stop_svc = if status.service_active {
                "systemctl stop optifi-engine.service 2>/dev/null || true; "
            } else {
                ""
            };
            let cleanup_body = if status.service_active || status.stale_dns_detected || status.tap_present {
                let script = format!("{}{}", stop_svc, build_linux_cleanup_script());
                let res = std::process::Command::new("pkexec")
                    .args(["sh", "-c", &script])
                    .status();
                match res {
                    Ok(s) if s.success() => {
                        push_ui_log(
                            &state,
                            "SYSTEM: Bridge closed and host DNS / NetworkManager restored.",
                        );
                    }
                    Ok(s) => {
                        push_ui_log(
                            &state,
                            format!("ERROR: Host cleanup exited with status {}", s),
                        );
                    }
                    Err(e) => {
                        push_ui_log(&state, format!("ERROR: pkexec cleanup failed: {}", e));
                    }
                }
                true
            } else {
                false
            };

            if !cleanup_body {
                push_ui_log(&state, "SYSTEM: Bridge stopped cleanly; host network normal.");
            }
            return;
        }

        #[cfg(target_os = "windows")]
        {
            let ps = build_windows_cleanup_script();
            let _ = std::process::Command::new("powershell.exe")
                .args([
                    "-NoProfile",
                    "-ExecutionPolicy",
                    "Bypass",
                    "-Command",
                    &format!(
                        "Start-Process powershell.exe -Verb RunAs -Wait -WindowStyle Hidden -ArgumentList '-NoProfile -ExecutionPolicy Bypass -Command \"{}\"'",
                        ps
                    ),
                ])
                .status();
            push_ui_log(&state, "SYSTEM: Windows routes & DNS cache cleaned.");
        }
    });
}

pub fn spawn_start_service(state: Arc<Mutex<DashboardState>>) {
    std::thread::spawn(move || {
        #[cfg(target_os = "linux")]
        {
            match std::process::Command::new("pkexec")
                .args(["systemctl", "start", "optifi-engine.service"])
                .status()
            {
                Ok(s) if s.success() => {
                    push_ui_log(&state, "SYSTEM: optifi-engine.service started.");
                }
                Ok(s) => {
                    push_ui_log(&state, format!("ERROR: Failed to start service ({})", s));
                }
                Err(e) => {
                    push_ui_log(&state, format!("ERROR: pkexec systemctl start failed: {}", e));
                }
            }
        }

        #[cfg(target_os = "windows")]
        {
            match std::process::Command::new("powershell.exe")
                .args([
                    "-NoProfile",
                    "-ExecutionPolicy",
                    "Bypass",
                    "-Command",
                    "Start-Process sc.exe -Verb RunAs -Wait -WindowStyle Hidden -ArgumentList 'start OptiFiEngine'",
                ])
                .status()
            {
                Ok(s) if s.success() => push_ui_log(&state, "SYSTEM: OptiFiEngine service started."),
                _ => push_ui_log(&state, "ERROR: Failed to start OptiFiEngine service."),
            }
        }
    });
}

pub fn spawn_delete_service(state: Arc<Mutex<DashboardState>>) {
    std::thread::spawn(move || {
        #[cfg(target_os = "linux")]
        {
            let script = build_linux_uninstall_script();
            match std::process::Command::new("pkexec")
                .args(["sh", "-c", &script])
                .status()
            {
                Ok(s) if s.success() => {
                    push_ui_log(
                        &state,
                        "SYSTEM: Removed OptiFi system service, udev rule & restored host DNS.",
                    );
                }
                Ok(s) => {
                    push_ui_log(&state, format!("ERROR: Delete service exited with {}", s));
                }
                Err(e) => {
                    push_ui_log(&state, format!("ERROR: pkexec uninstall failed: {}", e));
                }
            }
        }

        #[cfg(target_os = "windows")]
        {
            let ps = format!(
                "sc.exe stop OptiFiEngine; sc.exe delete OptiFiEngine; {}",
                build_windows_cleanup_script()
            );
            let _ = std::process::Command::new("powershell.exe")
                .args([
                    "-NoProfile",
                    "-ExecutionPolicy",
                    "Bypass",
                    "-Command",
                    &format!(
                        "Start-Process powershell.exe -Verb RunAs -Wait -WindowStyle Hidden -ArgumentList '-NoProfile -ExecutionPolicy Bypass -Command \"{}\"'",
                        ps
                    ),
                ])
                .status();
            push_ui_log(&state, "SYSTEM: Deleted OptiFiEngine service & cleaned routes.");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_safe_cleanup_and_uninstall_scripts() {
        let cleanup = build_linux_cleanup_script();
        assert!(cleanup.contains("ip tuntap del dev optifi0 mode tap"));
        assert!(cleanup.contains("nmcli general reload dns-full"));
        assert!(cleanup.contains("# OptiFi daily-driver DNS"));

        let uninstall = build_linux_uninstall_script();
        assert!(uninstall.contains("systemctl stop optifi-engine.service"));
        assert!(uninstall.contains("systemctl disable optifi-engine.service"));
        assert!(uninstall.contains("/etc/systemd/system/optifi-engine.service"));
        assert!(uninstall.contains("/etc/udev/rules.d/99-optifi-usb.rules"));
        assert!(uninstall.contains("nmcli general reload dns-full"));

        assert!(resolv_contains_optifi_dns(
            "# OptiFi daily-driver DNS\nnameserver 1.1.1.1\n"
        ));
        assert!(!resolv_contains_optifi_dns("nameserver 192.168.1.1\n"));

        let win_cleanup = build_windows_cleanup_script();
        assert!(win_cleanup.contains("8.8.8.8/32"));
        assert!(win_cleanup.contains("Clear-DnsClientCache"));
    }
}
