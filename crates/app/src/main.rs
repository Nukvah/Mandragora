//! Mandragora: a fast vector editor.
//!
//! Skeleton build: the window, panels and canvas exist, the canvas renders a
//! hard-coded sample document with Vello, and everything else is a placeholder.

mod app;
mod canvas;
mod fonts;
mod panels;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Mandragora")
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([800.0, 500.0]),
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };
    eframe::run_native(
        "Mandragora",
        options,
        Box::new(|cc| Ok(Box::new(app::MandragoraApp::new(cc)))),
    )
}
