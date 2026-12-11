<!--
Copyright (c) 2024-2026 OptiFi Organization and Authorized Contributors. All Rights Reserved.
Proprietary and Confidential. Restricted to OptiFi Organization and authorized contributors only.
External AI/ML training, scraping, or model ingestion is strictly prohibited. See LICENSE.
-->
# Host IPC Contract & Tokio Worker Flow

> Defines how `app/rust` communicates with `core/engine`. For deferred features, see [pending_improvements.md](../pending_improvements.md).

---

## 1. Host IPC Transport (`core/engine` <-> `app/rust`)

| OS | Endpoint Constant | Transport |
| :--- | :--- | :--- |
| Linux | `LINUX_IPC_SOCKET_PATH` (`/tmp/optifi.sock`) | `tokio::net::UnixStream` + `BufReader` |
| Windows | `WINDOWS_IPC_PIPE_PATH` (`\\.\pipe\OptiFiCommandPipe`) | `tokio::net::windows::named_pipe::ClientOptions` + `BufReader` |
| Other | `MockBridge` | Synthetic generator (`50ms` interval) |

### Outbound Commands (`app/rust` -> `core/engine`)
- `SET_PERFORMANCE\n` `[ACTIVE]`
- `SET_BALANCED\n` `[ACTIVE]`
- `SET_BATTERY\n` `[ACTIVE]`
- `SCAN_WIFI\n` `[PARTIAL]` (`IPC_CMD_SCAN_WIFI` constant defined; not yet triggered by UI)

### Inbound Lines (`core/engine` -> `app/rust`)
- `TELEMETRY|<bytes>|<usec>\n` -> `IpcEvent::Telemetry(TelemetryData)` `[ACTIVE]`
- `MSG|BRIDGE_STATS|<tx>|<rx>|<credits>\n` -> `IpcEvent::BridgeStats(BridgeStats)` `[ACTIVE]`
- `MSG|WIFI_LIST|<csv>\n` -> `IpcEvent::WifiList(Vec<String>)` `[RESERVED]`

---

## 2. Asynchronous `tokio::select!` Loop

```mermaid
sequenceDiagram
    participant UI as OptiFiApp (egui thread)
    participant ST as DashboardState
    participant WRK as run_ipc_worker (Tokio)
    participant BR as IpcBridge
    participant CORE as core/engine

    WRK->>BR: connect() every 5s when disconnected
    loop Connected select!
        alt bridge.read_line() completes
            BR-->>WRK: Ok(line)
            WRK->>ST: apply_ipc_event(event)
        else cmd_rx.recv() receives preset command
            UI->>WRK: UnboundedSender::send("SET_PERFORMANCE")
            WRK->>BR: write_command(cmd)
        else 50ms batch_tick fires
            WRK->>ST: flush_20hz_batch()
            WRK->>UI: ctx.request_repaint()
        end
    end
```
