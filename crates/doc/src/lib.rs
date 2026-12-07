//! The document model.
//!
//! A [`Document`] has one artboard and a stack of [`Layer`]s. Each layer holds
//! [`Item`]s, and every item is a Bézier path with a [`Style`].
//!
//! Skeleton status: the data structures exist so the rest of the app can be
//! wired up, but nothing edits them yet. Groups, compound paths, text,
//! multiple artboards and symbols will be added as their own modules.

pub mod history;
pub mod io;
pub mod style;

pub use kurbo;
pub use style::{Rgba, StrokeStyle, Style};

use kurbo::{BezPath, Circle, Point, Rect, Shape as _};

/// Stable id of a layer inside one document.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LayerId(pub u64);

/// Stable id of an item inside one document.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ItemId(pub u64);

/// A single drawable object: one path plus its paint.
#[derive(Clone, Debug)]
pub struct Item {
    pub id: ItemId,
    pub name: String,
    pub path: BezPath,
    pub style: Style,
}

/// A named, orderable group of items. Items later in the list draw on top.
#[derive(Clone, Debug)]
pub struct Layer {
    pub id: LayerId,
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    pub items: Vec<Item>,
}

/// What the user has selected. Placeholder: nothing fills it yet.
#[derive(Clone, Debug, Default)]
pub struct Selection {
    pub items: Vec<ItemId>,
}

#[derive(Clone, Debug)]
pub struct Document {
    pub name: String,
    /// The printable page, in document units (points).
    pub artboard: Rect,
    /// Bottom layer first.
    pub layers: Vec<Layer>,
    pub selection: Selection,
    next_id: u64,
}

impl Document {
    pub fn new(name: impl Into<String>, artboard: Rect) -> Self {
        Self {
            name: name.into(),
            artboard,
            layers: Vec::new(),
            selection: Selection::default(),
            next_id: 1,
        }
    }

    fn next_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn add_layer(&mut self, name: impl Into<String>) -> LayerId {
        let id = LayerId(self.next_id());
        self.layers.push(Layer {
            id,
            name: name.into(),
            visible: true,
            locked: false,
            items: Vec::new(),
        });
        id
    }

    /// Adds an item on top of `layer`. Returns `None` if the layer doesn't exist.
    pub fn add_item(
        &mut self,
        layer: LayerId,
        name: impl Into<String>,
        path: BezPath,
        style: Style,
    ) -> Option<ItemId> {
        let id = ItemId(self.next_id());
        let layer = self.layers.iter_mut().find(|l| l.id == layer)?;
        layer.items.push(Item {
            id,
            name: name.into(),
            path,
            style,
        });
        Some(id)
    }

    pub fn item(&self, id: ItemId) -> Option<&Item> {
        self.layers
            .iter()
            .flat_map(|l| l.items.iter())
            .find(|i| i.id == id)
    }

    pub fn item_count(&self) -> usize {
        self.layers.iter().map(|l| l.items.len()).sum()
    }

    /// A hard-coded document so the canvas has something to draw before
    /// any drawing tool works.
    pub fn sample() -> Self {
        let mut doc = Self::new("Untitled-1", Rect::new(0.0, 0.0, 800.0, 600.0));
        let layer = doc.add_layer("Layer 1");

        // A leaf: two cubic curves meeting at the tips.
        let mut leaf = BezPath::new();
        leaf.move_to(Point::new(250.0, 450.0));
        leaf.curve_to((200.0, 300.0), (350.0, 150.0), (550.0, 150.0));
        leaf.curve_to((550.0, 300.0), (420.0, 470.0), (250.0, 450.0));
        leaf.close_path();
        doc.add_item(
            layer,
            "Test path",
            leaf,
            Style {
                fill: Some(Rgba::rgb(0x5a, 0x9e, 0x6f)),
                stroke: Some(StrokeStyle {
                    color: Rgba::rgb(0x1f, 0x3d, 0x2a),
                    width: 3.0,
                }),
            },
        );

        doc.add_item(
            layer,
            "Test circle",
            Circle::new((600.0, 420.0), 70.0).to_path(0.1),
            Style {
                fill: Some(Rgba::rgb(0xe0, 0xa1, 0x3a)),
                stroke: None,
            },
        );

        doc
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_has_one_layer_with_two_items() {
        let doc = Document::sample();
        assert_eq!(doc.layers.len(), 1);
        assert_eq!(doc.item_count(), 2);
    }

    #[test]
    fn ids_are_unique_and_lookup_works() {
        let mut doc = Document::new("Starfall", Rect::new(0.0, 0.0, 100.0, 100.0));
        let layer = doc.add_layer("Moonforge");
        let a = doc
            .add_item(layer, "a", BezPath::new(), Style::default())
            .unwrap();
        let b = doc
            .add_item(layer, "b", BezPath::new(), Style::default())
            .unwrap();
        assert_ne!(a, b);
        assert_eq!(doc.item(b).unwrap().name, "b");
    }

    #[test]
    fn add_item_to_missing_layer_fails() {
        let mut doc = Document::new("Mirelle", Rect::ZERO);
        assert!(
            doc.add_item(LayerId(999), "x", BezPath::new(), Style::default())
                .is_none()
        );
    }
}
