//! Menu bar. Every entry except Quit is a placeholder.

use eframe::egui;
use mandragora_doc::io;
use std::path::Path;

use crate::app::MandragoraApp;

pub fn show(ui: &mut egui::Ui, app: &mut MandragoraApp) {
    egui::MenuBar::new().ui(ui, |ui| {
        ui.menu_button("File", |ui| {
            placeholder(ui, app, "New");
            if ui.button("Open…").clicked()
                && let Err(e) = io::open(Path::new(""))
            {
                app.status.message = e.to_string();
            }
            if ui.button("Save").clicked()
                && let Err(e) = io::save(&app.doc, Path::new(""))
            {
                app.status.message = e.to_string();
            }
            if ui.button("Export SVG…").clicked()
                && let Err(e) = io::export_svg(&app.doc, Path::new(""))
            {
                app.status.message = e.to_string();
            }
            ui.separator();
            if ui.button("Quit").clicked() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
        ui.menu_button("Edit", |ui| {
            ui.add_enabled(app.history.can_undo(), egui::Button::new("Undo"));
            ui.add_enabled(app.history.can_redo(), egui::Button::new("Redo"));
            ui.separator();
            for label in ["Cut", "Copy", "Paste", "Delete"] {
                placeholder(ui, app, label);
            }
        });
        ui.menu_button("Object", |ui| {
            for label in ["Group", "Ungroup", "Arrange", "Transform"] {
                placeholder(ui, app, label);
            }
        });
        ui.menu_button("Select", |ui| {
            for label in ["All", "Deselect"] {
                placeholder(ui, app, label);
            }
        });
        ui.menu_button("View", |ui| {
            for label in ["Zoom In", "Zoom Out", "Fit Artboard", "Outline Mode"] {
                placeholder(ui, app, label);
            }
        });
        ui.menu_button("Help", |ui| {
            ui.label(format!("Mandragora {}", env!("CARGO_PKG_VERSION")));
        });
    });
}

fn placeholder(ui: &mut egui::Ui, app: &mut MandragoraApp, label: &str) {
    if ui.button(label).clicked() {
        app.status.message = format!("{label} isn't implemented yet");
    }
}
