//! UI panels around the canvas. Each file is one panel so they can be
//! replaced or extended independently.

pub mod layers;
pub mod menu;
pub mod properties;
pub mod status;
pub mod tools;

use eframe::egui;
use mandragora_doc::Rgba;

pub(crate) fn color32(c: Rgba) -> egui::Color32 {
    egui::Color32::from_rgba_unmultiplied(c.r, c.g, c.b, c.a)
}

/// A small color square, or a crossed-out one for "none".
pub(crate) fn swatch(ui: &mut egui::Ui, color: Option<Rgba>) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
    let painter = ui.painter();
    let border = egui::Stroke::new(1.0, ui.visuals().widgets.noninteractive.fg_stroke.color);
    match color {
        Some(c) => {
            painter.rect_filled(rect, 2.0, color32(c));
        }
        None => {
            painter.rect_filled(rect, 2.0, egui::Color32::WHITE);
            painter.line_segment(
                [rect.left_bottom(), rect.right_top()],
                egui::Stroke::new(1.5, egui::Color32::RED),
            );
        }
    }
    painter.rect_stroke(rect, 2.0, border, egui::StrokeKind::Inside);
    response
}
