//! Undo / redo.
//!
//! Placeholder: records nothing, so undo and redo are always unavailable.
//! The real module will store reversible commands produced by tools.

#[derive(Debug, Default)]
pub struct History;

impl History {
    pub fn can_undo(&self) -> bool {
        false
    }

    pub fn can_redo(&self) -> bool {
        false
    }
}
