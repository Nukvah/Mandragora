//! Thin strip of buttons on the right, styled like the tool palette.
//! Placeholders for now: each one only reports that it isn't implemented yet.

use eframe::egui;

use crate::app::MandragoraApp;

const BUTTONS: &[&str] = &["{A}", "{B}", "{C}", "{D}", "{E}", "{F}", "{G}", "{H}"];

pub fn show(ui: &mut egui::Ui, app: &mut MandragoraApp) {
    ui.add_space(4.0);
    ui.vertical_centered(|ui| {
        for &label in BUTTONS {
            let button = egui::Button::selectable(false, label)
                .wrap_mode(egui::TextWrapMode::Extend)
                .min_size(egui::vec2(32.0, 32.0));
            if ui.add(button).on_hover_text(label).clicked() {
                app.status.message = format!("{label} isn't implemented yet");
            }
        }
    });
}
