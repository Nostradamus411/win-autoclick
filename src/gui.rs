use eframe::egui;
use crate::models::{Configuration, MouseButton};

pub struct Gui {
    pub config: Configuration,
    pub start_clicked: bool,
    pub stop_clicked: bool,
}

impl Default for Gui {
    fn default() -> Self {
        Self {
            config: Configuration::default(),
            start_clicked: false,
            stop_clicked: false,
        }
    }
}

impl Gui {
    pub fn show(&mut self, ui: &mut egui::Ui) {
        ui.heading("Win Autoclick Settings");

        let mut click_rate = self.config.click_rate;
        ui.horizontal(|ui| {
            ui.label("Click Rate (1-500 cps):");
            ui.add(egui::DragValue::new(&mut click_rate).clamp_range(1..=500));
            ui.add(egui::Slider::new(&mut click_rate, 1..=500).clamp_to_range(true));
        });
        self.config.click_rate = click_rate.clamp(1, 500);

        ui.horizontal(|ui| {
            ui.label("Mouse Button:");
            egui::ComboBox::from_label("")
                .selected_text(format!("{:?}", self.config.mouse_button))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.config.mouse_button, MouseButton::Left, "Left");
                    ui.selectable_value(&mut self.config.mouse_button, MouseButton::Middle, "Middle");
                    ui.selectable_value(&mut self.config.mouse_button, MouseButton::Right, "Right");
                });
        });

        ui.horizontal(|ui| {
            ui.label("Stationary Delay (1+ seconds):");
            ui.add(egui::DragValue::new(&mut self.config.stationary_delay).clamp_range(1..=60));
        });

        ui.horizontal(|ui| {
            if ui.button("Start").clicked() {
                self.start_clicked = true;
            }
            if ui.button("Stop").clicked() {
                self.stop_clicked = true;
            }
        });
    }

    pub fn reset_buttons(&mut self) {
        self.start_clicked = false;
        self.stop_clicked = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gui_default() {
        let gui = Gui::default();
        assert_eq!(gui.config.click_rate, 10);
        assert!(!gui.start_clicked);
        assert!(!gui.stop_clicked);
    }
}