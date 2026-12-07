//! Properties panel. Shows the selection's transform and appearance once
//! selection exists; until then, document info and empty sections.

use eframe::egui;

use crate::app::MandragoraApp;
use crate::panels::swatch;

pub fn show(ui: &mut egui::Ui, app: &mut MandragoraApp) {
    ui.heading("Properties");

    let selected = app
        .doc
        .selection
        .items
        .first()
        .and_then(|&id| app.doc.item(id));

    match selected {
        None => {
            ui.label("Nothing selected");
            ui.add_space(6.0);
            egui::Grid::new("doc_info").num_columns(2).show(ui, |ui| {
                let art = app.doc.artboard;
                ui.label("Document");
                ui.label(&app.doc.name);
                ui.end_row();
                ui.label("Artboard");
                ui.label(format!("{} × {} pt", art.width(), art.height()));
                ui.end_row();
                ui.label("Objects");
                ui.label(app.doc.item_count().to_string());
                ui.end_row();
            });
        }
        Some(item) => {
            let b = mandragora_doc::kurbo::Shape::bounding_box(&item.path);
            egui::Grid::new("item_info").num_columns(2).show(ui, |ui| {
                ui.label("Name");
                ui.label(&item.name);
                ui.end_row();
                ui.label("X / Y");
                ui.label(format!("{:.1} / {:.1}", b.x0, b.y0));
                ui.end_row();
                ui.label("W / H");
                ui.label(format!("{:.1} / {:.1}", b.width(), b.height()));
                ui.end_row();
                ui.label("Fill");
                swatch(ui, item.style.fill);
                ui.end_row();
                ui.label("Stroke");
                swatch(ui, item.style.stroke.as_ref().map(|s| s.color));
                ui.end_row();
            });
        }
    }

    ui.add_space(8.0);
    for section in ["Transform", "Appearance", "Align"] {
        egui::CollapsingHeader::new(section)
            .default_open(false)
            .show(ui, |ui| ui.weak("Not implemented yet"));
    }
}
