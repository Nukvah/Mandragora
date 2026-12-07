//! UI fonts: Funnel Sans for all proportional text.
//!
//! The font file is embedded in the binary. It is a variable font whose default
//! instance is Light (300), so the weight axis is pinned to Regular (400).
//! egui's built-in fonts stay behind it as fallbacks for glyphs Funnel Sans
//! lacks (symbols, emoji, non-Latin scripts), and monospace text keeps egui's
//! own monospace font.

use eframe::egui::{
    self, FontData, FontFamily, FontInsert, FontPriority, FontTweak, InsertFontFamily,
    epaint::text::VariationCoords,
};

/// Funnel Sans, variable weight 300–800. SIL Open Font License 1.1, see
/// `assets/fonts/OFL.txt`.
const FUNNEL_SANS: &[u8] = include_bytes!("../assets/fonts/FunnelSans-Variable.ttf");

/// Name the font is registered under in egui's font definitions.
pub const UI_FONT_NAME: &str = "Funnel Sans";

/// Weight used for UI text.
const UI_FONT_WEIGHT: f32 = 400.0;

/// Funnel Sans set up for the UI: the embedded data at Regular weight.
fn ui_font_data() -> FontData {
    FontData::from_static(FUNNEL_SANS).tweak(FontTweak {
        coords: VariationCoords::new([("wght", UI_FONT_WEIGHT)]),
        ..Default::default()
    })
}

/// Makes Funnel Sans the first choice for proportional text, ahead of
/// egui's default fonts, which remain as fallbacks.
pub fn install(ctx: &egui::Context) {
    ctx.add_font(FontInsert::new(
        UI_FONT_NAME,
        ui_font_data(),
        vec![InsertFontFamily {
            family: FontFamily::Proportional,
            priority: FontPriority::Highest,
        }],
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn funnel_sans_leads_proportional_and_keeps_fallbacks() {
        let ctx = egui::Context::default();
        let defaults = ctx.fonts(|f| f.definitions().families.clone());
        install(&ctx);
        // Fonts are rebuilt at the start of a frame.
        let mut output = ctx.run_ui(Default::default(), |_| {});
        output.textures_delta.clear();
        let families = ctx.fonts(|f| f.definitions().families.clone());

        let proportional = &families[&FontFamily::Proportional];
        assert_eq!(proportional[0], UI_FONT_NAME);
        assert_eq!(&proportional[1..], &defaults[&FontFamily::Proportional][..]);
        assert_eq!(
            families[&FontFamily::Monospace],
            defaults[&FontFamily::Monospace]
        );
    }
}
