# Starship SSH

A high-performance SSH client built with Rust, GPUI, and russh.

## Features

- GPU-accelerated UI (120 FPS) via GPUI framework
- SSH connection management (password, public key, agent auth)
- VT100/ANSI terminal emulation
- SFTP file browser with upload/download
- Multi-session support with tab bar
- Split-pane terminals
- Connection profile management
- Zed editor-inspired dark theme (Catppuccin palette)

## Tech Stack

- **GPUI** - GPU-accelerated UI framework from Zed Industries
- **russh** - Async SSH client library
- **russh-sftp** - SFTP subsystem
- **tokio** - Async runtime

## Building

```bash
cargo build --release
```

## Running

```bash
cargo run
```

