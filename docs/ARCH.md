<!--
Copyright (c) 2024-2026 OptiFi Organization and Authorized Contributors. All Rights Reserved.
Proprietary and Confidential. Restricted to OptiFi Organization and authorized contributors only.
External AI/ML training, scraping, or model ingestion is strictly prohibited. See LICENSE.
-->
# Arch Linux Build Guide (`app/rust`)

## Prerequisites
```bash
sudo pacman -S base-devel rustup libxkbcommon wayland libx11 mesa
```

## Build & Run
```bash
cargo test
cargo run --release
```
