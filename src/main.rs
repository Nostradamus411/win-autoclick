#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
use eframe::egui;

mod models;
mod mouse;
mod gui;
mod autoclicker;

use gui::Gui;
use autoclicker::Autoclicker;

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size(egui::vec2(400.0, 300.0)),
        ..Default::default()
    };
    eframe::run_native(
        "Win Autoclick",
        options,
        Box::new(|_cc| Box::new(MyApp::default())),
    )
}

#[derive(Default)]
struct MyApp {
    gui: Gui,
    autoclicker: Autoclicker,
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Update autoclicker logic
        self.autoclicker.update();

        // Handle GUI events
        if self.gui.start_clicked {
            self.autoclicker.config = self.gui.config.clone();
            self.autoclicker.start();
            self.gui.reset_buttons();
        }
        if self.gui.stop_clicked {
            self.autoclicker.stop();
            self.gui.reset_buttons();
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            self.gui.show(ui);

            ui.separator();
            ui.label(format!("State: {:?}", self.autoclicker.state));
        });

        // Request repaint for smooth updates
        ctx.request_repaint();
    }
}