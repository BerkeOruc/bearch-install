# bearch-install

TUI Installer for Bearch Linux - Step-by-step installation wizard.

## Description

bearch-install is a terminal-based installer for Bearch Linux, an Arch-based distribution for developers. It provides a step-by-step TUI wizard for system installation.

## Features

- **WiFi Connection** - Connect to wireless networks via nmcli
- **User Creation** - Create user account with password and sudo privileges
- **Disk Selection** - Choose installation disk and filesystem (BTRFS/EXT4)
- **LUKS Encryption** - Optional disk encryption
- **Desktop Selection** - Hyprland/Wayland desktop environment
- **Installation Progress** - Real-time installation progress tracking

## Requirements

- Rust 1.75+
- ratatui 0.26
- crossterm 0.27
- nmcli (NetworkManager)

## Installation

```bash
cargo build --release
sudo ./target/release/bearch-install
```

## Usage

Navigate using vim-style keys:
- `j` / `k` - Move up/down
- `Enter` - Select/Next
- `Esc` - Back
- `q` - Quit

## Installation Steps

1. **WiFi Connection** - Scan and connect to WiFi networks
2. **User Creation** - Enter username, password
3. **Disk Selection** - Choose target disk
4. **Encryption** - Enable LUKS encryption (optional)
5. **Desktop** - Select desktop environment
6. **Install** - Run pacstrap and configure system
7. **Post-install** - Final system configuration

## Development

```bash
# Build
cargo build --release

# Run tests
cargo test

# Clippy
cargo clippy
```

## License

MIT
