use std::time::{Duration, Instant};
use crate::models::{Configuration, AutoclickerState};
use crate::mouse;

pub struct Autoclicker {
    pub state: AutoclickerState,
    pub config: Configuration,
    last_position: Option<(i32, i32)>,
    last_click: Instant,
}

impl Autoclicker {
    pub fn new(config: Configuration) -> Self {
        Self {
            state: AutoclickerState::Idle,
            config: config.clamped(),
            last_position: None,
            last_click: Instant::now(),
        }
    }

    pub fn set_config(&mut self, config: Configuration) {
        self.config = config.clamped();
    }

    pub fn start(&mut self) {
        self.state = AutoclickerState::WaitingForStationary {
            start_time: Instant::now(),
        };
    }

    pub fn stop(&mut self) {
        self.state = AutoclickerState::Stopped;
    }

    pub fn update(&mut self) {
        match &self.state {
            AutoclickerState::WaitingForStationary { start_time } => {
                if let Ok(pos) = mouse::get_mouse_position() {
                    if Some(pos) == self.last_position {
                        // Mouse stationary
                        if start_time.elapsed() >= Duration::from_secs(self.config.stationary_delay as u64) {
                            self.state = AutoclickerState::Active;
                        }
                    } else {
                        // Mouse moved, reset timer
                        self.state = AutoclickerState::WaitingForStationary {
                            start_time: Instant::now(),
                        };
                        self.last_position = Some(pos);
                    }
                }
            }
            AutoclickerState::Active => {
                if let Ok(pos) = mouse::get_mouse_position() {
                    if Some(pos) != self.last_position {
                        // Mouse moved, stop
                        self.stop();
                        return;
                    }
                }

                // Check if time for next click
                let click_interval = Duration::from_secs_f64(1.0 / self.config.click_rate as f64);
                if self.last_click.elapsed() >= click_interval {
                    let _ = mouse::send_mouse_click(self.config.mouse_button);
                    self.last_click = Instant::now();
                }
            }
            _ => {}
        }
    }
}

impl Default for Autoclicker {
    fn default() -> Self {
        Self {
            state: AutoclickerState::Idle,
            config: Configuration::default(),
            last_position: None,
            last_click: Instant::now(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{AutoclickerState, Configuration, MouseButton};

    #[test]
    fn test_autoclicker_start() {
        let config = Configuration::default();
        let mut autoclicker = Autoclicker::new(config);
        autoclicker.start();
        assert!(matches!(autoclicker.state, AutoclickerState::WaitingForStationary { .. }));
    }

    #[test]
    fn test_autoclicker_stop() {
        let config = Configuration::default();
        let mut autoclicker = Autoclicker::new(config);
        autoclicker.start();
        autoclicker.stop();
        assert!(matches!(autoclicker.state, AutoclickerState::Stopped));
    }

    #[test]
    fn test_autoclicker_set_config_clamps() {
        let config = Configuration {
            click_rate: 0,
            mouse_button: MouseButton::Left,
            stationary_delay: 1,
        };
        let mut autoclicker = Autoclicker::new(Configuration::default());
        autoclicker.set_config(config);
        assert_eq!(autoclicker.config.click_rate, 1);
    }
}