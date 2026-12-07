use eframe::egui;
use mandragora_doc::Document;
use mandragora_doc::history::History;
use mandragora_tools::{PointerEvent, ToolBox, ToolContext, ToolOutcome};

use crate::canvas::Canvas;
use crate::panels;

/// App-wide state shared by the panels.
pub struct MandragoraApp {
    pub doc: Document,
    pub history: History,
    pub tools: ToolBox,
    pub canvas: Canvas,
    pub status: Status,
}

/// What the status bar shows.
#[derive(Default)]
pub struct Status {
    /// Cursor position in document units, when over the canvas.
    pub cursor: Option<(f64, f64)>,
    /// Last notice for the user (e.g. "Pen isn't implemented yet").
    pub message: String,
}

impl MandragoraApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        crate::fonts::install(&cc.egui_ctx);
        Self {
            doc: Document::sample(),
            history: History,
            tools: ToolBox::default(),
            canvas: Canvas::new(cc.wgpu_render_state.as_ref()),
            status: Status::default(),
        }
    }
}

impl eframe::App for MandragoraApp {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        egui::Panel::top("menu_bar").show(ui, |ui| panels::menu::show(ui, self));
        egui::Panel::bottom("status_bar").show(ui, |ui| panels::status::show(ui, self));
        egui::Panel::left("tool_palette")
            .resizable(false)
            .exact_size(44.0)
            .show(ui, |ui| panels::tools::show(ui, self));
        egui::Panel::right("side_tools")
            .resizable(false)
            .exact_size(44.0)
            .show(ui, |ui| panels::side_tools::show(ui, self));
        let canvas_rect = egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                let response = self.canvas.ui(ui, frame, &self.doc);
                self.handle_canvas_input(ui, &response);
                response.rect
            })
            .inner;
        panels::layers::window(ui.ctx(), canvas_rect, self);
    }
}

impl MandragoraApp {
    fn handle_canvas_input(&mut self, ui: &egui::Ui, response: &egui::Response) {
        let to_doc = |p: egui::Pos2| {
            let local = p - response.rect.min;
            self.canvas
                .viewport()
                .screen_to_doc((local.x as f64, local.y as f64).into())
        };

        self.status.cursor = response.hover_pos().map(|p| {
            let d = to_doc(p);
            (d.x, d.y)
        });

        let (pressed, released) =
            ui.input(|i| (i.pointer.primary_pressed(), i.pointer.primary_released()));
        let pos = ui.input(|i| i.pointer.interact_pos());
        let event = match pos {
            Some(p) if pressed && response.hovered() => PointerEvent::Down(to_doc(p)),
            Some(p) if released && response.hovered() => PointerEvent::Up(to_doc(p)),
            Some(p) if response.hovered() => PointerEvent::Move(to_doc(p)),
            _ => return,
        };

        let outcome = self
            .tools
            .active_tool_mut()
            .on_pointer(&mut ToolContext { doc: &mut self.doc }, event);
        match outcome {
            ToolOutcome::Changed => self.canvas.mark_dirty(),
            ToolOutcome::NotImplemented => {
                self.status.message =
                    format!("{} tool isn't implemented yet", self.tools.active().label());
            }
            ToolOutcome::Ignored => {}
        }
    }
}
