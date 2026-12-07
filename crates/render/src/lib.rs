//! Rendering: document in, pixels out.
//!
//! The canvas talks to a [`DocumentRenderer`], not to Vello directly, so the
//! backend can be swapped (Vello hybrid/CPU, or a tessellating renderer)
//! without touching tools or UI. [`VelloBackend`] is the only backend today.
//!
//! [`CanvasTarget`] owns the GPU texture the renderer draws into and that the
//! UI then shows as an image.

mod scene;
mod target;
mod vello_backend;
mod viewport;

pub use scene::build_scene;
pub use target::CanvasTarget;
pub use vello::wgpu;
pub use vello_backend::VelloBackend;
pub use viewport::Viewport;

use std::fmt;

use mandragora_doc::Document;

/// The device and queue the app's UI already uses; the canvas shares them.
pub struct GpuContext<'a> {
    pub device: &'a wgpu::Device,
    pub queue: &'a wgpu::Queue,
}

#[derive(Debug)]
pub struct RenderError(pub String);

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for RenderError {}

pub trait DocumentRenderer {
    /// Short name shown in the status bar.
    fn name(&self) -> &'static str;

    /// Draws `doc`, as seen through `viewport`, into `target`.
    fn render(
        &mut self,
        gpu: &GpuContext<'_>,
        doc: &Document,
        viewport: &Viewport,
        target: &CanvasTarget,
    ) -> Result<(), RenderError>;
}
