//! Vello (GPU compute) implementation of [`DocumentRenderer`].

use mandragora_doc::Document;
use vello::{AaConfig, AaSupport, RenderParams, Renderer, RendererOptions, Scene};

use crate::scene::{PASTEBOARD, build_scene};
use crate::{CanvasTarget, DocumentRenderer, GpuContext, RenderError, Viewport};

pub struct VelloBackend {
    renderer: Renderer,
    scene: Scene,
}

impl VelloBackend {
    /// Compiles Vello's shaders. Fails if the GPU or backend lacks compute shaders.
    pub fn new(device: &vello::wgpu::Device) -> Result<Self, RenderError> {
        let renderer = Renderer::new(
            device,
            RendererOptions {
                antialiasing_support: AaSupport::area_only(),
                ..Default::default()
            },
        )
        .map_err(|e| RenderError(format!("Vello failed to start: {e}")))?;
        Ok(Self {
            renderer,
            scene: Scene::new(),
        })
    }
}

impl DocumentRenderer for VelloBackend {
    fn name(&self) -> &'static str {
        "Vello"
    }

    fn render(
        &mut self,
        gpu: &GpuContext<'_>,
        doc: &Document,
        viewport: &Viewport,
        target: &CanvasTarget,
    ) -> Result<(), RenderError> {
        self.scene.reset();
        build_scene(&mut self.scene, doc, viewport);
        let (width, height) = target.size();
        self.renderer
            .render_to_texture(
                gpu.device,
                gpu.queue,
                &self.scene,
                target.view(),
                &RenderParams {
                    base_color: PASTEBOARD,
                    width,
                    height,
                    antialiasing_method: AaConfig::Area,
                },
            )
            .map_err(|e| RenderError(format!("Vello render failed: {e}")))
    }
}
