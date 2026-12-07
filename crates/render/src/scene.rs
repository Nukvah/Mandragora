//! Translates the document into a Vello scene.

use mandragora_doc::{Document, Rgba};
use vello::Scene;
use vello::kurbo::{Affine, Stroke};
use vello::peniko::{Color, Fill};

use crate::Viewport;

/// Grey area around the artboard.
pub(crate) const PASTEBOARD: Color = Color::from_rgb8(0x53, 0x53, 0x53);
const ARTBOARD: Color = Color::from_rgb8(0xff, 0xff, 0xff);
const ARTBOARD_SHADOW: Color = Color::from_rgba8(0, 0, 0, 0x50);

fn color(c: Rgba) -> Color {
    Color::from_rgba8(c.r, c.g, c.b, c.a)
}

pub fn build_scene(scene: &mut Scene, doc: &Document, viewport: &Viewport) {
    let xf = viewport.doc_to_pixels();

    // Artboard with a simple offset shadow, drawn in document space.
    let shadow_offset = 4.0 / viewport.zoom;
    scene.fill(
        Fill::NonZero,
        xf * Affine::translate((shadow_offset, shadow_offset)),
        ARTBOARD_SHADOW,
        None,
        &doc.artboard,
    );
    scene.fill(Fill::NonZero, xf, ARTBOARD, None, &doc.artboard);

    for layer in doc.layers.iter().filter(|l| l.visible) {
        for item in &layer.items {
            if let Some(fill) = item.style.fill {
                scene.fill(Fill::NonZero, xf, color(fill), None, &item.path);
            }
            if let Some(stroke) = &item.style.stroke {
                scene.stroke(
                    &Stroke::new(stroke.width),
                    xf,
                    color(stroke.color),
                    None,
                    &item.path,
                );
            }
        }
    }
}
