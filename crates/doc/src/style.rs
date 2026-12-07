//! Paint for items. Skeleton status: solid colors and a plain stroke width only.
//! Gradients, patterns, dashes, joins/caps and opacity come later.

/// 8-bit sRGB color with straight (not premultiplied) alpha.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub const BLACK: Self = Self::rgb(0, 0, 0);
    pub const WHITE: Self = Self::rgb(255, 255, 255);

    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// `#rrggbb` or `#rrggbbaa`, for display in panels.
    pub fn to_hex(self) -> String {
        if self.a == 255 {
            format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
        } else {
            format!("#{:02x}{:02x}{:02x}{:02x}", self.r, self.g, self.b, self.a)
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StrokeStyle {
    pub color: Rgba,
    /// Width in document units.
    pub width: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Style {
    pub fill: Option<Rgba>,
    pub stroke: Option<StrokeStyle>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex() {
        assert_eq!(Rgba::rgb(0x12, 0xab, 0xff).to_hex(), "#12abff");
        assert_eq!(Rgba::new(0, 0, 0, 0x80).to_hex(), "#00000080");
    }
}
