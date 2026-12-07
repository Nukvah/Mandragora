//! Status bar: active tool, cursor position, zoom, renderer timing, notices.

use eframe::egui;

use crate::app::MandragoraApp;

pub fn show(ui: &mut egui::Ui, app: &mut MandragoraApp) {
    ui.horizontal(|ui| {
        ui.label(app.tools.active().label());
        ui.separator();
        match app.status.cursor {
            Some((x, y)) => ui.monospace(format!("X {x:>8.1}  Y {y:>8.1}")),
            None => ui.monospace(format!("X {:>8}  Y {:>8}", "-", "-")),
        };
        ui.separator();
        ui.label(format!("{:.0}%", app.canvas.viewport().zoom * 100.0));
        ui.separator();
        ui.weak(format!(
            "{} {:.2} ms",
            app.canvas.renderer_name(),
            app.canvas.last_render_ms
        ));
        if !app.status.message.is_empty() {
            ui.separator();
            ui.colored_label(ui.visuals().warn_fg_color, &app.status.message);
        }
    });
}
