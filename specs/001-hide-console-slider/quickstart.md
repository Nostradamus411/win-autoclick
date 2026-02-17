# Quickstart: Hide Console + Slider Sync

1. **Build for Windows GUI subsystem**
   - Run `cargo build --release` so the linker can produce the GUI-only binary. Verify `Cargo.toml` sets `crate-type = ["bin"]` and `rustc` is invoked with `-C link-arg=/SUBSYSTEM:WINDOWS` (handled automatically when building via `cargo build --release` in this repository).  
2. **Verify GUI-only launch**
   - Launch the built executable from File Explorer: only the eframe window should appear, and no console may be visible.  
   - Launch from an existing Command Prompt, then close the prompt while the GUI is running; the autoclicker window must stay alive because the binary is linked with `/SUBSYSTEM:WINDOWS`.  
3. **Exercise slider synchronization**
   - Use the click-rate numeric entry or slider; the other control should instantly update to match the same integer value and keep clamped within 1–500 cps.  
4. **Start/Stop validation**
   - Position the mouse, wait for the configured stationary delay, and verify autoclicks start once the mouse is still. Move the mouse or press Stop to ensure clicking stops immediately.  
5. **Edge-case checks**
   - Enter non-numeric or empty text and ensure the controls revert to the last valid rate and the slider adjusts accordingly. Drag the slider while editing the input box and confirm the final displayed value still matches the slider thumb.
