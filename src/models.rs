#[derive(Debug, Clone, Copy, PartialEq)]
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_configuration_default() {
        let config = Configuration::default();
        assert_eq!(config.click_rate, 10);
        assert!(matches!(config.mouse_button, MouseButton::Left));
        assert_eq!(config.stationary_delay, 1);
    }

    #[test]
    fn test_configuration_bounds() {
        // Test minimum values
        let config = Configuration {
            click_rate: 1,
            mouse_button: MouseButton::Left,
            stationary_delay: 1,
        };
        assert_eq!(config.click_rate, 1);
        assert_eq!(config.stationary_delay, 1);

        // Test maximum values
        let config = Configuration {
            click_rate: 500,
            mouse_button: MouseButton::Right,
            stationary_delay: 60,
        };
        assert_eq!(config.click_rate, 500);
        assert_eq!(config.stationary_delay, 60);
    }

    #[test]
    fn test_autoclicker_state_default() {
        assert!(matches!(AutoclickerState::default(), AutoclickerState::Idle));
    }
}