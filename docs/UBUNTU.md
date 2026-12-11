<!--
Copyright (c) 2024-2026 OptiFi Organization and Authorized Contributors. All Rights Reserved.
Proprietary and Confidential. Restricted to OptiFi Organization and authorized contributors only.
External AI/ML training, scraping, or model ingestion is strictly prohibited. See LICENSE.
-->
# Ubuntu / Debian Build Guide (`app/rust`)

## Prerequisites
```bash
sudo apt update
sudo apt install build-essential pkg-config libxkbcommon-dev libwayland-dev libx11-dev libgl1-mesa-dev
```
Install Rust via `rustup` (`https://rustup.rs/`).

## Build & Run
```bash
cargo test
cargo run --release
```
