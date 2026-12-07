//! The drawing area: shows the GPU-rendered document inside the egui layout.
//!
//! Each frame it makes sure the offscreen texture matches the canvas size,
//! re-renders the document only when something changed, and paints the
//! texture as an image.

use eframe::egui;
use mandragora_doc::Document;
use mandragora_doc::kurbo::Size;
use mandragora_render::{CanvasTarget, DocumentRenderer, GpuContext, VelloBackend, Viewport, wgpu};

pub struct Canvas {
    backend: Result<Box<dyn DocumentRenderer>, String>,
    target: Option<CanvasTarget>,
    texture_id: Option<egui::TextureId>,
    viewport: Viewport,
    dirty: bool,
    /// CPU time spent encoding and submitting the last render.
    pub last_render_ms: f32,
}

impl Canvas {
    pub fn new(render_state: Option<&egui_wgpu::RenderState>) -> Self {
        let backend = match render_state {
            Some(rs) => VelloBackend::new(&rs.device)
                .map(|b| Box::new(b) as Box<dyn DocumentRenderer>)
                .map_err(|e| e.to_string()),
            None => Err("No wgpu render state: the app must run with the wgpu renderer".into()),
        };
        Self {
            backend,
            target: None,
            texture_id: None,
            viewport: Viewport::default(),
            dirty: true,
            last_render_ms: 0.0,
        }
    }

    pub fn viewport(&self) -> &Viewport {
        &self.viewport
    }

    pub fn renderer_name(&self) -> &'static str {
        match &self.backend {
            Ok(b) => b.name(),
            Err(_) => "none",
        }
    }

    /// Ask for a redraw on the next frame.
    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    pub fn ui(
        &mut self,
        ui: &mut egui::Ui,
        frame: &eframe::Frame,
        doc: &Document,
    ) -> egui::Response {
        let (rect, response) =
            ui.allocate_exact_size(ui.available_size(), egui::Sense::click_and_drag());

        let backend = match &mut self.backend {
            Ok(b) => b,
            Err(e) => {
                let msg = format!("Canvas unavailable: {e}");
                paint_message(ui, rect, &msg);
                return response;
            }
        };
        let Some(rs) = frame.wgpu_render_state() else {
            paint_message(ui, rect, "Canvas unavailable: no wgpu render state");
            return response;
        };

        let ppp = ui.ctx().pixels_per_point();
        let px_w = (rect.width() * ppp).round().max(1.0) as u32;
        let px_h = (rect.height() * ppp).round().max(1.0) as u32;

        if self.target.as_ref().map(|t| t.size()) != Some((px_w, px_h)) {
            let target = CanvasTarget::new(&rs.device, px_w, px_h);
            let mut renderer = rs.renderer.write();
            match self.texture_id {
                Some(id) => renderer.update_egui_texture_from_wgpu_texture(
                    &rs.device,
                    target.view(),
                    wgpu::FilterMode::Nearest,
                    id,
                ),
                None => {
                    self.texture_id = Some(renderer.register_native_texture(
                        &rs.device,
                        target.view(),
                        wgpu::FilterMode::Nearest,
                    ));
                }
            }
            self.target = Some(target);
            // Placeholder until the Hand/Zoom tools exist: keep the artboard fitted.
            self.viewport = Viewport::fit(
                doc.artboard,
                Size::new(rect.width() as f64, rect.height() as f64),
                ppp as f64,
            );
            self.dirty = true;
        }

        if self.dirty
            && let Some(target) = &self.target
        {
            let start = std::time::Instant::now();
            let gpu = GpuContext {
                device: &rs.device,
                queue: &rs.queue,
            };
            match backend.render(&gpu, doc, &self.viewport, target) {
                Ok(()) => self.dirty = false,
                Err(e) => {
                    paint_message(ui, rect, &e.to_string());
                    return response;
                }
            }
            self.last_render_ms = start.elapsed().as_secs_f32() * 1000.0;
        }

        if let Some(id) = self.texture_id {
            ui.painter().image(
                id,
                rect,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                egui::Color32::WHITE,
            );
        }
        response
    }
}

fn paint_message(ui: &egui::Ui, rect: egui::Rect, msg: &str) {
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, egui::Color32::from_gray(0x40));
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        msg,
        egui::FontId::proportional(14.0),
        egui::Color32::LIGHT_RED,
    );
}
