//! Where the canvas is looking: zoom and pan.
//!
//! Skeleton status: the app fits the artboard into the canvas once; pan and
//! zoom tools will drive these fields later.

use vello::kurbo::{Affine, Point, Rect, Size, Vec2};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewport {
    /// Screen points per document unit.
    pub zoom: f64,
    /// Screen position (in points, relative to the canvas' top-left) of the document origin.
    pub pan: Vec2,
    /// Physical pixels per screen point (HiDPI scale).
    pub pixels_per_point: f64,
}

impl Default for Viewport {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            pan: Vec2::ZERO,
            pixels_per_point: 1.0,
        }
    }
}

impl Viewport {
    /// Zoom and pan so `artboard` sits centered in a canvas of `canvas` points, with a margin.
    pub fn fit(artboard: Rect, canvas: Size, pixels_per_point: f64) -> Self {
        const MARGIN: f64 = 40.0;
        let avail = Size::new(
            (canvas.width - 2.0 * MARGIN).max(1.0),
            (canvas.height - 2.0 * MARGIN).max(1.0),
        );
        let zoom = (avail.width / artboard.width().max(1.0))
            .min(avail.height / artboard.height().max(1.0))
            .max(0.01);
        let center_screen = Vec2::new(canvas.width / 2.0, canvas.height / 2.0);
        let pan = center_screen - artboard.center().to_vec2() * zoom;
        Self {
            zoom,
            pan,
            pixels_per_point,
        }
    }

    /// Document units to canvas points.
    pub fn doc_to_screen(&self) -> Affine {
        Affine::translate(self.pan) * Affine::scale(self.zoom)
    }

    /// Document units to physical pixels of the render target.
    pub fn doc_to_pixels(&self) -> Affine {
        Affine::scale(self.pixels_per_point) * self.doc_to_screen()
    }

    /// Canvas points back to document units (for the cursor readout and tools).
    pub fn screen_to_doc(&self, p: Point) -> Point {
        self.doc_to_screen().inverse() * p
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fit_centers_artboard() {
        let art = Rect::new(0.0, 0.0, 800.0, 600.0);
        let vp = Viewport::fit(art, Size::new(1000.0, 1000.0), 2.0);
        let c = vp.doc_to_screen() * art.center();
        assert!((c.x - 500.0).abs() < 1e-9 && (c.y - 500.0).abs() < 1e-9);
    }

    #[test]
    fn screen_doc_roundtrip() {
        let vp = Viewport {
            zoom: 2.5,
            pan: Vec2::new(30.0, -12.0),
            pixels_per_point: 1.5,
        };
        let p = Point::new(123.0, 45.0);
        let back = vp.screen_to_doc(vp.doc_to_screen() * p);
        assert!((back - p).hypot() < 1e-9);
    }
}
