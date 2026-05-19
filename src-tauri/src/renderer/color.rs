//! Color palette and handling

use std::collections::HashMap;
use parking_lot::Mutex;

/// RGBA color
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    /// Create new color
    pub fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Create from 32-bit value (ABGR)
    pub fn from_argb(val: u32) -> Self {
        Self {
            a: ((val >> 24) & 0xFF) as u8,
            r: ((val >> 16) & 0xFF) as u8,
            g: ((val >> 8) & 0xFF) as u8,
            b: (val & 0xFF) as u8,
        }
    }

    /// Create from 24-bit RGB
    pub fn from_rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// Convert to 32-bit ARGB
    pub fn to_argb(&self) -> u32 {
        ((self.a as u32) << 24) | ((self.r as u32) << 16) | ((self.g as u32) << 8) | (self.b as u32)
    }

    /// Convert to 32-bit ABGR (for framebuffer)
    pub fn to_abgr(&self) -> u32 {
        ((self.a as u32) << 24) | ((self.b as u32) << 16) | ((self.g as u32) << 8) | (self.r as u32)
    }

    /// Blend with another color
    pub fn blend(&self, other: &Color) -> Color {
        let a2_f = other.a as f32 / 255.0;
        let a1_f = self.a as f32 / 255.0;

        let out_a = ((1.0 - a2_f) * a1_f + a2_f) * 255.0;
        let out_r = ((1.0 - a2_f) * self.r as f32 + a2_f * other.r as f32) as u8;
        let out_g = ((1.0 - a2_f) * self.g as f32 + a2_f * other.g as f32) as u8;
        let out_b = ((1.0 - a2_f) * self.b as f32 + a2_f * other.b as f32) as u8;

        Color::new(out_r, out_g, out_b, out_a as u8)
    }

    /// Check if color is transparent
    pub fn is_transparent(&self) -> bool {
        self.a == 0
    }

    /// Get grayscale value
    pub fn grayscale(&self) -> u8 {
        ((self.r as u32 + self.g as u32 + self.b as u32) / 3) as u8
    }
}

impl Default for Color {
    fn default() -> Self {
        Self::new(0, 0, 0, 255)
    }
}

/// Standard ANSI color indices
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnsiColor {
    Black = 0,
    Red = 1,
    Green = 2,
    Yellow = 3,
    Blue = 4,
    Magenta = 5,
    Cyan = 6,
    White = 7,
    BrightBlack = 8,
    BrightRed = 9,
    BrightGreen = 10,
    BrightYellow = 11,
    BrightBlue = 12,
    BrightMagenta = 13,
    BrightCyan = 14,
    BrightWhite = 15,
}

/// Color palette (ANSI 16 colors + extended)
pub struct ColorPalette {
    colors: Vec<Color>,
    /// 256-color extension
    extended: Vec<Color>,
    /// Custom colors added at runtime
    custom: HashMap<usize, Color>,
    /// Default foreground
    default_fg: Color,
    /// Default background
    default_bg: Color,
    /// Cursor color
    cursor: Color,
}

impl ColorPalette {
    /// Create new palette with default ANSI colors
    pub fn new() -> Self {
        let colors = Self::ansi_colors();
        let extended = Self::extended_colors();
        Self {
            colors,
            extended,
            custom: HashMap::new(),
            default_fg: Color::from_rgb(0xEE, 0xEE, 0xEE),
            default_bg: Color::from_rgb(0x1E, 0x1E, 0x1E),
            cursor: Color::from_rgb(0xCC, 0xCC, 0xCC),
        }
    }

    /// Get ANSI 16 colors
    fn ansi_colors() -> Vec<Color> {
        vec![
            // Normal colors
            Color::from_rgb(0x1E, 0x1E, 0x1E), // 0: Black
            Color::from_rgb(0xCD, 0x31, 0x31), // 1: Red
            Color::from_rgb(0x18, 0x8B, 0x3A), // 2: Green
            Color::from_rgb(0xAD, 0x8F, 0x1C), // 3: Yellow
            Color::from_rgb(0x34, 0x65, 0xA4), // 4: Blue
            Color::from_rgb(0x75, 0x50, 0x7B), // 5: Magenta
            Color::from_rgb(0x30, 0x8D, 0x8D), // 6: Cyan
            Color::from_rgb(0xB5, 0xB5, 0xB5), // 7: White
            // Bright colors
            Color::from_rgb(0x7E, 0x7E, 0x7E), // 8: Bright Black
            Color::from_rgb(0xE5, 0x5B, 0x5B), // 9: Bright Red
            Color::from_rgb(0x42, 0xD6, 0x42), // 10: Bright Green
            Color::from_rgb(0xFD, 0xD8, 0x35), // 11: Bright Yellow
            Color::from_rgb(0x46, 0x7D, 0xE5), // 12: Bright Blue
            Color::from_rgb(0xD1, 0x7A, 0xC1), // 13: Bright Magenta
            Color::from_rgb(0x54, 0xD1, 0xD1), // 14: Bright Cyan
            Color::from_rgb(0xE8, 0xE8, 0xE8), // 15: Bright White
        ]
    }

    /// Get 256-color extended palette
    fn extended_colors() -> Vec<Color> {
        let mut colors = Vec::with_capacity(216);
        // RGB cube (6 values each)
        for r in 0..6 {
            for g in 0..6 {
                for b in 0..6 {
                    colors.push(Color::from_rgb(
                        if r == 0 { 0 } else { r * 40 + 55 },
                        if g == 0 { 0 } else { g * 40 + 55 },
                        if b == 0 { 0 } else { b * 40 + 55 },
                    ));
                }
            }
        }
        // Grayscale (24 shades)
        for i in 0..24 {
            let v = i * 10 + 8;
            colors.push(Color::from_rgb(v, v, v));
        }
        colors
    }

    /// Get color by index (0-15: ANSI, 16-255: extended)
    pub fn get(&self, index: usize) -> Color {
        if index < 16 {
            self.colors[index]
        } else if index < 256 {
            self.extended[index - 16]
        } else {
            self.custom.get(&index).copied().unwrap_or(self.default_fg)
        }
    }

    /// Set custom color
    pub fn set_custom(&mut self, index: usize, color: Color) {
        self.custom.insert(index, color);
    }

    /// Get default foreground
    pub fn default_fg(&self) -> Color {
        self.default_fg
    }

    /// Get default background
    pub fn default_bg(&self) -> Color {
        self.default_bg
    }

    /// Get cursor color
    pub fn cursor_color(&self) -> Color {
        self.cursor
    }

    /// Set default foreground
    pub fn set_default_fg(&mut self, color: Color) {
        self.default_fg = color;
    }

    /// Set default background
    pub fn set_default_bg(&mut self, color: Color) {
        self.default_bg = color;
    }

    /// Set cursor color
    pub fn set_cursor(&mut self, color: Color) {
        self.cursor = color;
    }

    /// Reset to default colors
    pub fn reset(&mut self) {
        self.colors = Self::ansi_colors();
        self.extended = Self::extended_colors();
        self.custom.clear();
        self.default_fg = Color::from_rgb(0xEE, 0xEE, 0xEE);
        self.default_bg = Color::from_rgb(0x1E, 0x1E, 0x1E);
        self.cursor = Color::from_rgb(0xCC, 0xCC, 0xCC);
    }
}

impl Default for ColorPalette {
    fn default() -> Self {
        Self::new()
    }
}