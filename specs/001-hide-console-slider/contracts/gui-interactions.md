# Contracts: GUI Interactions for Hide Console + Slider Sync

## Click Rate Control (Slider + Entry)
- **Request**: New click rate value from either the slider or the numeric entry.
  - `value`: integer between 1 and 500.
- **Behavior**: The control layer writes `value` into `Configuration.click_rate`, clamps it, and immediately re-renders both the slider and the numeric entry to match the clamped value.
- **Response**: The UI displays the new value; any attempt to set a value outside the range is clamped and the slider/entry show the clamped number.
  - Validation is performed through `Configuration::clamped()` so both widgets always share the same sanitized value.

## Start/Stop Commands
- **Request**: `Start` or `Stop` button clicks.
- **Behavior**: `Start` copies `Gui.config` to `Autoclicker.config`, ensures the slider-synchronized value is used, and triggers `Autoclicker.start()` that waits for the stationary delay. `Stop` invokes `Autoclicker.stop()` immediately.
  - Internally `Autoclicker::set_config()` calls `Configuration::clamped()` before storing the value to guarantee the autoclick logic never sees an out-of-range click rate.
- **Response**: The `State` label below the GUI updates (e.g., `Waiting`, `Clicking`, `Idle`) and the autoclick logic respects console-only lifetime requirements.

## Console Visibility
- **Expectation**: Regardless of launch context (Explorer shortcut vs. existing Command Prompt), the process never exposes a console window once started; closing the prompt does not impact the GUI.
- **Contract**: The binary is built with the Windows GUI subsystem, ensuring there is no console message loop and no console window to terminate.
  - The crate also uses `#![windows_subsystem = "windows"]` at the entry point so launching from File Explorer or a command prompt never spawns a visible console window.
