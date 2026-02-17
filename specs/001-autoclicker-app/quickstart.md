# Quickstart: Autoclicker App

**Date**: 2026-02-16
**Feature**: [specs/001-autoclicker-app/spec.md](specs/001-autoclicker-app/spec.md)

## Prerequisites
- Rust 1.75+
- Windows 10+

## Build
```bash
cargo build --release
```

## Run
```bash
cargo run --release
```

## Usage
1. Set click rate (1-500 cps)
2. Select mouse button
3. Set delay (1+ seconds)
4. Click Start
5. Keep mouse stationary for delay
6. Clicking begins, stops on mouse move or Stop button

## Testing
```bash
cargo test
```