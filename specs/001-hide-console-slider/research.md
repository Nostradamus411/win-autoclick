# Research: Hide Console + Slider Sync

## GUI-only Binary
- **Decision**: Build/launch the application as a Windows GUI subsystem executable so no console window opens, and the process does not depend on any shell window remaining open.
- **Rationale**: The feature explicitly requires only the GUI to appear and survive even when the originating console closes; compiling for the GUI subsystem is the standard Rust/Windows way to achieve that without runtime hooks.
- **Alternatives considered**: Hiding or detaching an existing console after launch (more brittle and still leaves a console process that could be killed) and launching via a helper that exits immediately (adds extra process management).

## Slider + Numeric Entry Sync
- **Decision**: Share the same `click_rate` field between `egui::DragValue` (or a read-only entry) and an `egui::Slider`, updating both controls from the same `Configuration` value and clamping before applying to `click_rate` when changes occur.
- **Rationale**: egui inherently allows multiple widgets to mutate the same value reference; placing the slider beside the entry and wiring them to the same `Configuration` field keeps them synchronized without extra glue.
- **Alternatives considered**: Two independent values bridged via explicit callbacks (more code and risk of desynchronization) or a custom slider component tied to the entry (unnecessary given egui widgets support shared state).
