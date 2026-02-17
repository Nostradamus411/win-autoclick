# Research: Autoclicker App

**Date**: 2026-02-16
**Feature**: [specs/001-autoclicker-app/spec.md](specs/001-autoclicker-app/spec.md)

## Research Tasks

### Rust GUI Frameworks for Windows
**Task**: Find best practices for simple GUI in Rust on Windows.

**Decision**: Use egui (immediate mode GUI) for simplicity and performance.
**Rationale**: egui is lightweight, easy to integrate, works well for desktop apps, no complex layout needed.
**Alternatives considered**: Iced (more complex), Druid (less active), native Windows API (too low-level).

### Mouse Input/Output in Rust
**Task**: Research Windows mouse position monitoring and click simulation.

**Decision**: Use windows crate for Win32 API access, specifically GetCursorPos for position, mouse_event or SendInput for clicks.
**Rationale**: Direct API access ensures low latency and reliability.
**Alternatives considered**: rdev crate (cross-platform but may have overhead), winapi crate (older).

### Deterministic Builds in Rust
**Task**: Ensure reproducible builds for verifiable releases.

**Decision**: Use rust-toolchain file, lock Cargo.lock, build on GitHub Actions with specific Rust version.
**Rationale**: Rust supports reproducible builds when dependencies are pinned.
**Alternatives considered**: None needed.

### GitHub Actions CI for Rust Releases
**Task**: Setup CI for testing and tagged releases.

**Decision**: Use actions-rs toolchain, cargo test for minimal tests, release on tag with cross-compilation if needed.
**Rationale**: Standard Rust CI practices, minimalistic testing as specified.
**Alternatives considered**: Other CI platforms, but GitHub Actions is integrated.

## Findings Consolidation

All unknowns resolved. Technical approach: Rust + egui + windows crate, CI with GitHub Actions.