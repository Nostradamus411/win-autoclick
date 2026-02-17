#[derive(Debug, Clone, Copy)]
pub enum MouseButton {
    Left,
    Middle,
    Right,
}

#[derive(Debug, Clone)]
pub struct Configuration {
    pub click_rate: u32, // clicks per second, 1-500
    pub mouse_button: MouseButton,
    pub stationary_delay: u32, // seconds, minimum 1
}

impl Default for Configuration {
    fn default() -> Self {
        Self {
            click_rate: 10,
            mouse_button: MouseButton::Left,
            stationary_delay: 1,
        }
    }
}

#[derive(Debug, Clone)]
pub enum AutoclickerState {
    Idle,
    WaitingForStationary { start_time: std::time::Instant },
    Active,
    Stopped,
}

impl Default for AutoclickerState {
    fn default() -> Self {
        AutoclickerState::Idle
    }
}