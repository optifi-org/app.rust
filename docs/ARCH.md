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
