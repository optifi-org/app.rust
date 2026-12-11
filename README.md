# OptiFi Rust Native App (`app/rust`)

`app/rust` (GitHub `optifi-org/app.rust`) is a pure-Rust native GPU dashboard for `core/engine`, built with **eframe / egui / egui_plot** and **Tokio** (zero WebView, zero React, zero Node.js).

## Documentation

- [Documentation Protocol](docs/DOC_PROTOCOL.md)
- [System Overview](docs/overview.md)
- [Host IPC Contract & Worker Flow](docs/protocols/ipc_and_events.md)
- Module References:
  - [IPC & Async Worker Modules](docs/modules/ipc_and_worker.md)
  - [UI, State & Entrypoint Modules](docs/modules/ui_and_state.md)
- [Changelog](docs/changelog.md)
- [Pending Improvements](docs/pending_improvements.md)
- OS Build Guides: [Ubuntu / Debian](docs/UBUNTU.md) | [Arch Linux](docs/ARCH.md) | [Windows](docs/WINDOWS.md)

## Quick Start

```bash
cargo test
cargo run --release
```
