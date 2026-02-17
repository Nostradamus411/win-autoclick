// GUI tests would require egui test framework, for now basic structure tests
use win_autoclick::gui::Gui;

#[test]
fn test_gui_default() {
    let gui = Gui::default();
    assert_eq!(gui.config.click_rate, 10);
    assert!(!gui.start_clicked);
    assert!(!gui.stop_clicked);
}

#[test]
fn test_gui_reset_buttons() {
    let mut gui = Gui::default();
    gui.start_clicked = true;
    gui.stop_clicked = true;
    gui.reset_buttons();
    assert!(!gui.start_clicked);
    assert!(!gui.stop_clicked);
}