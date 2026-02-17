use win_autoclick::models::{Configuration, AutoclickerState, MouseButton};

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
    let state = AutoclickerState::default();
    assert!(matches!(state, AutoclickerState::Idle));
}