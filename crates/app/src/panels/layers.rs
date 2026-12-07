//! Layers panel. Read-only list for now: top layer first, items top-most first.

use eframe::egui;

use crate::app::MandragoraApp;
use crate::panels::swatch;

pub fn show(ui: &mut egui::Ui, app: &mut MandragoraApp) {
    ui.heading("Layers");
    egui::ScrollArea::vertical()
        .id_salt("layers_scroll")
        .max_height(ui.available_height() * 0.5)
        .show(ui, |ui| {
            for layer in app.doc.layers.iter().rev() {
                let eye = if layer.visible { "visible" } else { "hidden" };
                egui::CollapsingHeader::new(&layer.name)
                    .id_salt(layer.id.0)
                    .default_open(true)
                    .show(ui, |ui| {
                        ui.weak(format!(
                            "{eye}{}",
                            if layer.locked { ", locked" } else { "" }
                        ));
                        for item in layer.items.iter().rev() {
                            ui.horizontal(|ui| {
                                swatch(ui, item.style.fill);
                                ui.label(&item.name);
                            });
                        }
                    });
            }
        });
}
