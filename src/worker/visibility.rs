// Copyright (c) 2024-2026 OptiFi Organization and Authorized Contributors. All Rights Reserved.
// Proprietary and Confidential. Restricted to OptiFi Organization and authorized contributors only.
// External AI/ML training, scraping, or model ingestion is strictly prohibited. See LICENSE.

use std::path::{Path, PathBuf};

#[cfg(any(target_os = "linux", test))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct HyprClient {
    pid: u32,
    ws_id: i64,
    mapped: bool,
    hidden: bool,
    pinned: bool,
    floating: bool,
    fullscreen: i64,
}

pub fn hyprland_socket_path() -> Option<PathBuf> {
    #[cfg(target_os = "linux")]
    {
        let runtime_dir = std::env::var_os("XDG_RUNTIME_DIR")?;
        let signature = std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE")?;
        let path = PathBuf::from(runtime_dir)
            .join("hypr")
            .join(signature)
            .join(".socket.sock");
        if path.exists() {
            Some(path)
        } else {
            None
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

#[cfg(target_os = "linux")]
async fn query_hyprland_socket(sock: &Path, cmd: &[u8]) -> Option<String> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::UnixStream;
    use tokio::time::{timeout, Duration};

    let mut stream = timeout(Duration::from_millis(50), UnixStream::connect(sock))
        .await
        .ok()?
        .ok()?;
    timeout(Duration::from_millis(50), stream.write_all(cmd))
        .await
        .ok()?
        .ok()?;
    let mut buf = Vec::with_capacity(8192);
    timeout(Duration::from_millis(50), stream.read_to_end(&mut buf))
        .await
        .ok()?
        .ok()?;
    String::from_utf8(buf).ok()
}

#[cfg(target_os = "linux")]
pub async fn query_hyprland_window_visible(sock: &Path, target_pid: u32) -> Option<bool> {
    let (monitors_res, clients_res) = tokio::join!(
        query_hyprland_socket(sock, b"j/monitors"),
        query_hyprland_socket(sock, b"j/clients")
    );
    let monitors = monitors_res?;
    let clients = clients_res?;
    is_window_visible_on_hyprland(&monitors, &clients, target_pid)
}

#[cfg(not(target_os = "linux"))]
pub async fn query_hyprland_window_visible(_sock: &Path, _target_pid: u32) -> Option<bool> {
    None
}

#[cfg(any(target_os = "linux", test))]
fn split_json_objects(array_json: &str) -> Vec<&str> {
    let bytes = array_json.as_bytes();
    let mut out = Vec::new();
    let mut in_str = false;
    let mut escaped = false;
    let mut depth = 0usize;
    let mut obj_start: Option<usize> = None;

    for (i, &b) in bytes.iter().enumerate() {
        if in_str {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_str = false;
            }
            continue;
        }

        match b {
            b'"' => in_str = true,
            b'{' => {
                if depth == 0 {
                    obj_start = Some(i);
                }
                depth += 1;
            }
            b'}' => {
                if depth > 0 {
                    depth -= 1;
                    if depth == 0 {
                        if let Some(start) = obj_start.take() {
                            out.push(&array_json[start..=i]);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    out
}

#[cfg(any(target_os = "linux", test))]
fn find_json_field<'a>(obj: &'a str, target_key: &str) -> Option<&'a str> {
    let bytes = obj.as_bytes();
    let mut i = 0usize;
    let mut depth = 0usize;
    let mut in_str = false;
    let mut escaped = false;

    while i < bytes.len() {
        let b = bytes[i];
        if in_str {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_str = false;
            }
            i += 1;
            continue;
        }

        match b {
            b'"' => {
                if depth == 1 {
                    let key_start = i + 1;
                    let mut k = key_start;
                    let mut k_esc = false;
                    while k < bytes.len() {
                        let kb = bytes[k];
                        if k_esc {
                            k_esc = false;
                        } else if kb == b'\\' {
                            k_esc = true;
                        } else if kb == b'"' {
                            break;
                        }
                        k += 1;
                    }
                    if k < bytes.len() && &obj[key_start..k] == target_key {
                        let mut j = k + 1;
                        while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                            j += 1;
                        }
                        if j < bytes.len() && bytes[j] == b':' {
                            j += 1;
                            while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                                j += 1;
                            }
                            if j < bytes.len() {
                                return Some(extract_json_value_slice(&obj[j..]));
                            }
                        }
                    }
                    i = k + 1;
                    continue;
                } else {
                    in_str = true;
                }
            }
            b'{' | b'[' => depth += 1,
            b'}' | b']' => depth = depth.saturating_sub(1),
            _ => {}
        }
        i += 1;
    }
    None
}

#[cfg(any(target_os = "linux", test))]
fn extract_json_value_slice(s: &str) -> &str {
    let bytes = s.as_bytes();
    if bytes.is_empty() {
        return s;
    }
    if bytes[0] == b'{' || bytes[0] == b'[' {
        let mut depth = 0usize;
        let mut in_str = false;
        let mut escaped = false;
        for (idx, &b) in bytes.iter().enumerate() {
            if in_str {
                if escaped {
                    escaped = false;
                } else if b == b'\\' {
                    escaped = true;
                } else if b == b'"' {
                    in_str = false;
                }
                continue;
            }
            match b {
                b'"' => in_str = true,
                b'{' | b'[' => depth += 1,
                b'}' | b']' => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        return &s[..=idx];
                    }
                }
                _ => {}
            }
        }
        return s;
    }
    let mut end = 0usize;
    while end < bytes.len() && !matches!(bytes[end], b',' | b'}' | b']' | b'\n' | b'\r') {
        end += 1;
    }
    s[..end].trim()
}

#[cfg(any(target_os = "linux", test))]
fn json_i64(obj: &str, key: &str) -> Option<i64> {
    find_json_field(obj, key)?.parse::<i64>().ok()
}

#[cfg(any(target_os = "linux", test))]
fn json_bool(obj: &str, key: &str) -> Option<bool> {
    match find_json_field(obj, key)? {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

#[cfg(any(target_os = "linux", test))]
pub fn is_window_visible_on_hyprland(
    monitors_json: &str,
    clients_json: &str,
    target_pid: u32,
) -> Option<bool> {
    let mut active_workspaces = Vec::new();
    for mon in split_json_objects(monitors_json) {
        if json_bool(mon, "disabled") == Some(true) {
            continue;
        }
        if let Some(aws) = find_json_field(mon, "activeWorkspace") {
            if let Some(id) = json_i64(aws, "id") {
                active_workspaces.push(id);
            }
        }
        if let Some(sws) = find_json_field(mon, "specialWorkspace") {
            if let Some(id) = json_i64(sws, "id") {
                if id != 0 {
                    active_workspaces.push(id);
                }
            }
        }
    }

    if active_workspaces.is_empty() {
        return None;
    }

    let mut clients = Vec::new();
    for cli in split_json_objects(clients_json) {
        let Some(pid) = json_i64(cli, "pid").and_then(|v| u32::try_from(v).ok()) else {
            continue;
        };
        let ws_id = find_json_field(cli, "workspace")
            .and_then(|ws| json_i64(ws, "id"))
            .unwrap_or(0);
        let mapped = json_bool(cli, "mapped").unwrap_or(true);
        let hidden = json_bool(cli, "hidden").unwrap_or(false);
        let pinned = json_bool(cli, "pinned").unwrap_or(false);
        let floating = json_bool(cli, "floating").unwrap_or(false);
        let fullscreen = json_i64(cli, "fullscreen").unwrap_or(0);

        clients.push(HyprClient {
            pid,
            ws_id,
            mapped,
            hidden,
            pinned,
            floating,
            fullscreen,
        });
    }

    let matching: Vec<HyprClient> = clients
        .iter()
        .copied()
        .filter(|c| c.pid == target_pid)
        .collect();
    if matching.is_empty() {
        return None;
    }

    for mine in matching {
        if !mine.mapped || mine.hidden {
            continue;
        }
        if !mine.pinned && !active_workspaces.contains(&mine.ws_id) {
            continue;
        }
        let occluded_by_fullscreen = !mine.pinned
            && !mine.floating
            && mine.fullscreen == 0
            && clients.iter().any(|other| {
                other.pid != target_pid
                    && other.mapped
                    && !other.hidden
                    && other.ws_id == mine.ws_id
                    && other.fullscreen != 0
            });
        if !occluded_by_fullscreen {
            return Some(true);
        }
    }

    Some(false)
}

#[cfg(test)]
mod tests {
    use super::is_window_visible_on_hyprland;

    const MONITORS_SINGLE: &str = r#"[
        {
            "id": 0,
            "name": "eDP-1",
            "activeWorkspace": { "id": 3, "name": "3" },
            "specialWorkspace": { "id": 0, "name": "" },
            "disabled": false
        }
    ]"#;

    #[test]
    fn visible_when_unfocused_side_by_side_on_active_workspace() {
        let clients = r#"[
            {
                "pid": 1001,
                "title": "Chrome {with [braces] and \"quotes\"}",
                "workspace": { "id": 3, "name": "3" },
                "mapped": true,
                "hidden": false,
                "pinned": false,
                "floating": false,
                "fullscreen": 0
            },
            {
                "pid": 2002,
                "title": "OptiFi Velocity [v0.1.0]",
                "workspace": { "id": 3, "name": "3" },
                "mapped": true,
                "hidden": false,
                "pinned": false,
                "floating": false,
                "fullscreen": 0
            }
        ]"#;
        assert_eq!(
            is_window_visible_on_hyprland(MONITORS_SINGLE, clients, 2002),
            Some(true)
        );
    }

    #[test]
    fn hidden_when_on_different_workspace_or_occluded_by_fullscreen() {
        let other_ws = r#"[
            {
                "pid": 2002,
                "workspace": { "id": 4, "name": "4" },
                "mapped": true,
                "hidden": false,
                "pinned": false,
                "floating": false,
                "fullscreen": 0
            }
        ]"#;
        assert_eq!(
            is_window_visible_on_hyprland(MONITORS_SINGLE, other_ws, 2002),
            Some(false)
        );

        let fs_occluded = r#"[
            {
                "pid": 1001,
                "workspace": { "id": 3, "name": "3" },
                "mapped": true,
                "hidden": false,
                "pinned": false,
                "floating": false,
                "fullscreen": 2
            },
            {
                "pid": 2002,
                "workspace": { "id": 3, "name": "3" },
                "mapped": true,
                "hidden": false,
                "pinned": false,
                "floating": false,
                "fullscreen": 0
            }
        ]"#;
        assert_eq!(
            is_window_visible_on_hyprland(MONITORS_SINGLE, fs_occluded, 2002),
            Some(false)
        );
    }

    #[test]
    fn supports_multi_monitor_and_special_workspace_and_hidden_tab() {
        let monitors_dual = r#"[
            {
                "id": 0,
                "activeWorkspace": { "id": 1, "name": "1" },
                "specialWorkspace": { "id": -98, "name": "special:magic" },
                "disabled": false
            },
            {
                "id": 1,
                "activeWorkspace": { "id": 4, "name": "4" },
                "specialWorkspace": { "id": 0, "name": "" },
                "disabled": false
            }
        ]"#;
        let clients = r#"[
            {
                "pid": 2002,
                "workspace": { "id": 4, "name": "4" },
                "mapped": true,
                "hidden": false,
                "pinned": false,
                "floating": false,
                "fullscreen": 0
            },
            {
                "pid": 3003,
                "workspace": { "id": -98, "name": "special:magic" },
                "mapped": true,
                "hidden": false,
                "pinned": false,
                "floating": true,
                "fullscreen": 0
            },
            {
                "pid": 4004,
                "workspace": { "id": 1, "name": "1" },
                "mapped": true,
                "hidden": true,
                "pinned": false,
                "floating": false,
                "fullscreen": 0
            }
        ]"#;
        assert_eq!(is_window_visible_on_hyprland(monitors_dual, clients, 2002), Some(true));
        assert_eq!(is_window_visible_on_hyprland(monitors_dual, clients, 3003), Some(true));
        assert_eq!(is_window_visible_on_hyprland(monitors_dual, clients, 4004), Some(false));
        assert_eq!(is_window_visible_on_hyprland(monitors_dual, clients, 9999), None);
    }
}
