# Data Model: Autoclicker App

**Date**: 2026-02-16
**Feature**: [specs/001-autoclicker-app/spec.md](specs/001-autoclicker-app/spec.md)

## Entities

### Configuration
User settings for the autoclicker.

**Fields**:
- click_rate: u32 (1-500 clicks per second)
- mouse_button: MouseButton enum (Left, Middle, Right)
- stationary_delay: u32 (1+ seconds)

**Validation**:
- click_rate in 1..=500
- stationary_delay >= 1

**Relationships**: Used by AutoclickerState

### AutoclickerState
Current operational state of the app.

**Fields**:
- state: State enum (Idle, WaitingForStationary, Active, Stopped)
- config: Configuration
- last_mouse_pos: Option<(i32, i32)>
- stationary_start: Option<Instant>

**State Transitions**:
- Idle -> WaitingForStationary (on start)
- WaitingForStationary -> Active (after delay if stationary)
- Active -> Stopped (on mouse move or stop button)
- Any -> Idle (on stop)

**Relationships**: References Configuration