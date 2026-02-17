use win_autoclick::models::{Configuration, AutoclickerState, MouseButton};
use win_autoclick::autoclicker::Autoclicker;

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

// Note: Full integration tests with mouse simulation would require mocking or running in test environment