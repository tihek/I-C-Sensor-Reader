mod error;
mod sensor;

use eframe::egui;
use sensor::{fetch_temperatures, HardwareTemperatures};
use std::time::{Duration, Instant};

struct App {
    last_update: Instant,
    temps: HardwareTemperatures,
}

impl Default for App {
    fn default() -> Self {
        Self {
            last_update: Instant::now(),
            temps: HardwareTemperatures {
                cpu: "not found".to_string(),
                gpu: "not found".to_string(),
                ssd: "not found".to_string(),
            },
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.last_update.elapsed() >= Duration::from_secs(1) {
            self.update_temps();
            self.last_update = Instant::now();
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Hardware Monitor");
            ui.separator();

            ui.horizontal(|ui| {
                ui.label("CPU:");
                ui.label(&self.temps.cpu);
            });

            ui.horizontal(|ui| {
                ui.label("GPU:");
                ui.label(&self.temps.gpu);
            });

            ui.horizontal(|ui| {
                ui.label("SSD:");
                ui.label(&self.temps.ssd);
            });
        });

        ctx.request_repaint();
    }
}

impl App {
    fn update_temps(&mut self) {
        match fetch_temperatures() {
            Ok(temps) => {
                self.temps = temps;
            }
            Err(_) => {
                self.temps.cpu = "connection error".to_string();
                self.temps.gpu = "connection error".to_string();
                self.temps.ssd = "connection error".to_string();
            }
        }
    }
}
fn main() -> eframe::Result<()> {
    let mut options = eframe::NativeOptions::default();

    options.viewport = egui::ViewportBuilder::default()
        .with_always_on_top();

    eframe::run_native(
        "Hardware Monitor",
        options,
        Box::new(|_cc| Box::new(App::default())),
    )
}
