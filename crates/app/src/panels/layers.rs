//! Layers window, floating over the canvas. It starts in the bottom-right
//! corner and can be moved, resized and collapsed. Read-only list for now:
//! top layer first, items top-most first.

use eframe::egui;

use crate::app::MandragoraApp;
use crate::panels::swatch;

/// Gap between the window and the canvas edges at its starting position.
const MARGIN: f32 = 8.0;

/// Shows the window, kept inside `canvas` (the area between the panels).
pub fn window(ctx: &egui::Context, canvas: egui::Rect, app: &mut MandragoraApp) {
    egui::Window::new("Layers")
        .pivot(egui::Align2::RIGHT_BOTTOM)
        .default_pos(canvas.right_bottom() - egui::vec2(MARGIN, MARGIN))
        .default_size(egui::vec2(240.0, 260.0))
        .constrain_to(canvas)
        .show(ctx, |ui| show(ui, app));
}

fn show(ui: &mut egui::Ui, app: &mut MandragoraApp) {
    egui::ScrollArea::vertical()
        .id_salt("layers_scroll")
        .auto_shrink(false)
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
