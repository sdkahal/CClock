#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;

struct App;

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(80.0);
                ui.heading("CClock skeleton");
                ui.label(format!("version {}", env!("CARGO_PKG_VERSION")));
                ui.add_space(16.0);
                ui.label("If you can read this, the whole pipeline works:");
                ui.label("CI build -> artifact download -> runs on your machine");
            });
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 480.0])
            .with_title("CClock"),
        ..Default::default()
    };

    eframe::run_native("CClock", options, Box::new(|_cc| Ok(Box::new(App))))
}
