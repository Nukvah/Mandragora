//! Menu bar. The menus are laid out as data below; almost every entry is a
//! placeholder that only reports "isn't implemented yet" in the status bar.
//! Shortcut labels are shown but not bound to keys yet.

use eframe::egui;
use mandragora_doc::io;
use std::path::Path;

use crate::app::MandragoraApp;

/// One line of a menu.
enum Entry {
    /// A clickable item and its shortcut label ("" for none).
    Item(&'static str, &'static str),
    /// A submenu. Its contents aren't designed yet.
    Sub(&'static str),
    Sep,
}

use Entry::{Item, Sep, Sub};

const FILE: &[Entry] = &[
    Item("New…", "Ctrl+N"),
    Item("Open…", "Ctrl+O"),
    Sub("Open Recent Files"),
    Sep,
    Item("Close", "Ctrl+W"),
    Item("Save", "Ctrl+S"),
    Item("Save As…", "Shift+Ctrl+S"),
    Item("Save a Copy…", "Alt+Ctrl+S"),
    Sep,
    Item("Place…", "Shift+Ctrl+P"),
    Sep,
    Sub("Export"),
    Item("Export Selection…", ""),
    Sep,
    Item("Document Setup…", "Alt+Ctrl+P"),
    Sub("Document Color Mode"),
    Item("File Info…", "Alt+Shift+Ctrl+I"),
    Sep,
    Item("Print…", "Ctrl+P"),
    Sep,
    Item("Exit", "Ctrl+Q"),
];

const EDIT: &[Entry] = &[
    Item("Undo", "Ctrl+Z"),
    Item("Redo", "Shift+Ctrl+Z"),
    Sep,
    Item("Cut", "Ctrl+X"),
    Item("Copy", "Ctrl+C"),
    Item("Paste", "Ctrl+V"),
    Item("Paste in Front", "Ctrl+F"),
    Item("Paste in Back", "Ctrl+B"),
    Item("Paste in Place", "Shift+Ctrl+V"),
    Item("Paste on All Artboards", "Alt+Shift+Ctrl+V"),
    Item("Clear", ""),
    Sep,
    Item("Find and Replace…", ""),
    Sep,
    Sub("Edit Colors"),
    Sep,
    Item("Color Settings…", "Shift+Ctrl+K"),
    Item("Assign Profile…", ""),
    Sep,
    Item("Keyboard Shortcuts…", "Alt+Shift+Ctrl+K"),
    Sep,
    Sub("My Settings"),
    Sep,
    Sub("Preferences"),
];

const OBJECT: &[Entry] = &[
    Sub("Transform"),
    Sub("Arrange"),
    Sub("Align"),
    Sep,
    Item("Group", "Ctrl+G"),
    Item("Ungroup", "Shift+Ctrl+G"),
    Sub("Lock"),
    Item("Unlock All", "Alt+Ctrl+2"),
    Sub("Hide"),
    Item("Show All", "Alt+Ctrl+3"),
    Sep,
    Item("Expand…", ""),
    Item("Expand Appearance", ""),
    Item("Crop Image", ""),
    Item("Rasterize…", ""),
    Item("Create Gradient Mesh…", ""),
    Item("Create Object Mosaic…", ""),
    Item("Flatten Transparency…", ""),
    Sep,
    Item("Make Pixel Perfect", ""),
    Sep,
    Sub("Slice"),
    Item("Create Trim Marks", ""),
    Sep,
    Sub("Path"),
    Sub("Shape"),
    Sub("Pattern"),
    Sub("Blend"),
    Sub("Envelope Distort"),
    Sub("Image Trace"),
    Sub("Text Wrap"),
    Sep,
    Sub("Clipping Mask"),
    Sub("Compound Path"),
    Sub("Artboards"),
];

const TYPE: &[Entry] = &[
    Sub("Font"),
    Sub("Recent Fonts"),
    Sub("Size"),
    Sep,
    Item("Glyphs", ""),
    Sep,
    Item("Type Conversion", ""),
    Item("Area Type Options…", ""),
    Sub("Type on a Path"),
    Sub("Threaded Text"),
    Sep,
    Item("Fit Headline", ""),
    Sub("Change Case"),
    Item("Smart Punctuation…", ""),
    Item("Create Outlines", "Shift+Ctrl+O"),
    Item("Optical Margin Alignment", ""),
    Sep,
    Sub("Insert Special Character"),
    Sub("Insert WhiteSpace Character"),
    Sub("Insert Break Character"),
    Item("Fill With Placeholder Text", ""),
    Sep,
    Item("Show Hidden Characters", "Alt+Ctrl+I"),
    Sub("Type Orientation"),
];

const SELECT: &[Entry] = &[
    Item("All", "Ctrl+A"),
    Item("All on Active Artboard", "Alt+Ctrl+A"),
    Item("Deselect", "Shift+Ctrl+A"),
    Item("Reselect", "Ctrl+6"),
    Item("Inverse", ""),
    Sep,
    Item("Next Object Above", "Alt+Ctrl+]"),
    Item("Next Object Below", "Alt+Ctrl+["),
    Sep,
    Sub("Same"),
    Sub("Object"),
    Item("Start Global Edit", ""),
    Sep,
    Item("Save Selection…", ""),
    Item("Edit Selection…", ""),
];

const EFFECT: &[Entry] = &[
    Item("Apply Last Effect", "Shift+Ctrl+E"),
    Item("Last Effect", "Alt+Shift+Ctrl+E"),
    Sep,
    Item("Document Raster Effects Settings…", ""),
    Sep,
    Sub("Distort & Transform"),
    Sub("Path"),
    Sub("Pathfinder"),
    Item("Rasterize…", ""),
    Sub("Stylize"),
    Sub("SVG Filters"),
    Sub("Warp"),
];

const VIEW: &[Entry] = &[
    Item("Pixel Preview", "Alt+Ctrl+Y"),
    Item("Trim View", ""),
    Sep,
    Sub("Proof Setup"),
    Item("Proof Colors", ""),
    Sep,
    Item("Zoom In", "Ctrl++"),
    Item("Zoom Out", "Ctrl+-"),
    Item("Fit Artboard in Window", "Ctrl+0"),
    Item("Fit All in Window", "Alt+Ctrl+0"),
    Sep,
    Item("Actual Size", "Ctrl+1"),
    Item("Hide Artboards", "Shift+Ctrl+H"),
    Sep,
    Sub("Rulers"),
    Sep,
    Item("Show Grid", "Ctrl+\""),
    Item("Snap to Grid", "Shift+Ctrl+\""),
    Item("Snap to Pixel", ""),
    Item("Snap to Point", "Alt+Ctrl+\""),
];

const MENUS: &[(&str, &[Entry])] = &[
    ("File", FILE),
    ("Edit", EDIT),
    ("Object", OBJECT),
    ("Type", TYPE),
    ("Select", SELECT),
    ("Effect", EFFECT),
    ("View", VIEW),
];

pub fn show(ui: &mut egui::Ui, app: &mut MandragoraApp) {
    egui::MenuBar::new().ui(ui, |ui| {
        for (title, entries) in MENUS {
            ui.menu_button(*title, |ui| entries_ui(ui, app, entries));
        }
        ui.menu_button("Help", |ui| {
            ui.label(format!("Mandragora {}", env!("CARGO_PKG_VERSION")));
        });
    });
}

fn entries_ui(ui: &mut egui::Ui, app: &mut MandragoraApp, entries: &[Entry]) {
    for entry in entries {
        match entry {
            Item(label, shortcut) => {
                let mut button = egui::Button::new(*label);
                if !shortcut.is_empty() {
                    button = button.shortcut_text(*shortcut);
                }
                let enabled = match *label {
                    "Undo" => app.history.can_undo(),
                    "Redo" => app.history.can_redo(),
                    _ => true,
                };
                if ui.add_enabled(enabled, button).clicked() {
                    activate(ui, app, label);
                }
            }
            Sub(label) => {
                ui.menu_button(*label, |ui| {
                    ui.add_enabled(false, egui::Button::new("Not implemented yet"));
                });
            }
            Sep => {
                ui.separator();
            }
        }
    }
}

/// What an item does. Only Exit works (Undo and Redo stay greyed out
/// until there is history); Open and Save go through the
/// (not yet implemented) document I/O so they light up once it lands.
fn activate(ui: &egui::Ui, app: &mut MandragoraApp, label: &str) {
    let result = match label {
        "Exit" => {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        "Open…" => io::open(Path::new("")).map(|_| ()),
        "Save" => io::save(&app.doc, Path::new("")),
        _ => {
            app.status.message = format!("{} isn't implemented yet", label.trim_end_matches('…'));
            return;
        }
    };
    if let Err(e) = result {
        app.status.message = e.to_string();
    }
}
