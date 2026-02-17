# Data Model: Hide Console + Slider Sync

## Entities

### Configuration
- **Fields**
  - `click_rate: u32` – clicks per second, clamped to 1–500, shared between the numeric entry and the slider.
  - `mouse_button: MouseButton` – enum (Left, Middle, Right) already used by the autoclicker logic.
  - `stationary_delay: u32` – number of seconds the mouse must remain stationary before clicking begins.
- **Validations**
  - `click_rate` is validated at every UI change and just before starting autoclicking; values outside 1–500 are clamped and rejected for starting if still invalid.
  - `stationary_delay` maintains its existing 1–60 range (per earlier spec) and reuses the same validation pipeline.
- **Relationships**
  - The GUI widgets (slider and entry) both read from and mutate `Configuration.click_rate` so they cannot drift apart.

### GuiState (implicit)
- **Fields**
  - `start_clicked: bool`, `stop_clicked: bool` – track user intent for start/stop; reused in update loop.
  - Derived UI layout (slider next to entry) relies on `Configuration` for rendering values.
- **State transitions**
  - When the slider or entry changes, they immediately update `Configuration.click_rate` and the next repaint renders the updated number.
  - When Start is clicked, `Autoclicker.config` is replaced with `Gui.config.clone()` to apply the synchronized value.

## Autoclicker Behavior Notes
- The autoclicker uses `Configuration` as the source of truth for click rate; this feature maintains that invariant by clamping and synchronizing before `Autoclicker.start()` uses the value.
- The requirement to stop clicking when mouse moves remains unchanged but relies on the same config object that the slider updates.
