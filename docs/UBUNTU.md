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
