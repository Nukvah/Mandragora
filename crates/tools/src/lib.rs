//! Editing tools.
//!
//! Every tool in the palette exists as a [`ToolKind`] and has a [`Tool`]
//! implementation, but all of them are [`PlaceholderTool`]s that report
//! "not implemented". Each one gets replaced by a real tool, one module at a time.

use mandragora_doc::Document;
use mandragora_doc::kurbo::Point;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ToolKind {
    Select,
    DirectSelect,
    Pen,
    Pencil,
    Rectangle,
    Ellipse,
    Text,
    Eyedropper,
    Hand,
    Zoom,
}

impl ToolKind {
    /// Palette order.
    pub const ALL: [ToolKind; 10] = [
        Self::Select,
        Self::DirectSelect,
        Self::Pen,
        Self::Pencil,
        Self::Rectangle,
        Self::Ellipse,
        Self::Text,
        Self::Eyedropper,
        Self::Hand,
        Self::Zoom,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Select => "Selection",
            Self::DirectSelect => "Direct Selection",
            Self::Pen => "Pen",
            Self::Pencil => "Pencil",
            Self::Rectangle => "Rectangle",
            Self::Ellipse => "Ellipse",
            Self::Text => "Type",
            Self::Eyedropper => "Eyedropper",
            Self::Hand => "Hand",
            Self::Zoom => "Zoom",
        }
    }

    /// Single-key shortcut. Not wired up yet; shown in tooltips.
    pub fn shortcut(self) -> char {
        match self {
            Self::Select => 'V',
            Self::DirectSelect => 'A',
            Self::Pen => 'P',
            Self::Pencil => 'N',
            Self::Rectangle => 'M',
            Self::Ellipse => 'L',
            Self::Text => 'T',
            Self::Eyedropper => 'I',
            Self::Hand => 'H',
            Self::Zoom => 'Z',
        }
    }
}

/// Pointer input on the canvas, already converted to document units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PointerEvent {
    Down(Point),
    Move(Point),
    Up(Point),
}

pub struct ToolContext<'a> {
    pub doc: &'a mut Document,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolOutcome {
    /// The tool did nothing with the event.
    Ignored,
    /// The tool changed the document; the canvas must redraw.
    Changed,
    /// The tool exists only as a placeholder.
    NotImplemented,
}

pub trait Tool {
    fn kind(&self) -> ToolKind;
    fn on_pointer(&mut self, ctx: &mut ToolContext<'_>, event: PointerEvent) -> ToolOutcome;
}

/// Stand-in for a tool that hasn't been built yet.
pub struct PlaceholderTool(pub ToolKind);

impl Tool for PlaceholderTool {
    fn kind(&self) -> ToolKind {
        self.0
    }

    fn on_pointer(&mut self, _ctx: &mut ToolContext<'_>, event: PointerEvent) -> ToolOutcome {
        match event {
            PointerEvent::Down(_) => ToolOutcome::NotImplemented,
            _ => ToolOutcome::Ignored,
        }
    }
}

/// All tools plus which one is active.
pub struct ToolBox {
    tools: Vec<Box<dyn Tool>>,
    active: ToolKind,
}

impl Default for ToolBox {
    fn default() -> Self {
        Self {
            tools: ToolKind::ALL
                .iter()
                .map(|&k| Box::new(PlaceholderTool(k)) as Box<dyn Tool>)
                .collect(),
            active: ToolKind::Select,
        }
    }
}

impl ToolBox {
    pub fn active(&self) -> ToolKind {
        self.active
    }

    pub fn set_active(&mut self, kind: ToolKind) {
        self.active = kind;
    }

    pub fn active_tool_mut(&mut self) -> &mut dyn Tool {
        let active = self.active;
        self.tools
            .iter_mut()
            .find(|t| t.kind() == active)
            .expect("every ToolKind has a tool")
            .as_mut()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_has_a_tool() {
        let mut tb = ToolBox::default();
        for k in ToolKind::ALL {
            tb.set_active(k);
            assert_eq!(tb.active_tool_mut().kind(), k);
        }
    }

    #[test]
    fn placeholders_report_not_implemented() {
        let mut doc = Document::sample();
        let mut tb = ToolBox::default();
        tb.set_active(ToolKind::Pen);
        let out = tb.active_tool_mut().on_pointer(
            &mut ToolContext { doc: &mut doc },
            PointerEvent::Down(Point::ZERO),
        );
        assert_eq!(out, ToolOutcome::NotImplemented);
    }
}
