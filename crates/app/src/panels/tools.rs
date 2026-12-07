//! Tool palette on the left. Selecting a tool works; the tools themselves are placeholders.

use eframe::egui;
use mandragora_tools::ToolKind;

use crate::app::MandragoraApp;

pub fn show(ui: &mut egui::Ui, app: &mut MandragoraApp) {
    ui.add_space(4.0);
    ui.vertical_centered(|ui| {
        for kind in ToolKind::ALL {
            let selected = app.tools.active() == kind;
            let button = egui::Button::selectable(selected, kind.shortcut().to_string())
                .min_size(egui::vec2(32.0, 32.0));
            if ui
                .add(button)
                .on_hover_text(format!("{} ({})", kind.label(), kind.shortcut()))
                .clicked()
            {
                app.tools.set_active(kind);
                app.status.message.clear();
            }
        }
    });
}
