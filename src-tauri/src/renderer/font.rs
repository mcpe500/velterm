//! Font loading and management

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::Mutex;

/// Glyph representation
#[derive(Debug, Clone)]
pub struct Glyph {
    pub id: u32,
    pub codepoint: char,
    pub width: u32,
    pub height: u32,
    pub advance: f32,
    pub data: Vec<u8>, // 8-bit grayscale bitmap
}

impl Glyph {
    /// Get pixel at position (row, col)
    pub fn get_pixel(&self, row: u32, col: u32) -> u8 {
        if row >= self.height || col >= self.width {
            return 0;
        }
        let idx = (row * self.width + col) as usize;
        self.data.get(idx).copied().unwrap_or(0)
    }
}

/// Font metrics
#[derive(Debug, Clone)]
pub struct FontMetrics {
    pub ascent: f32,
    pub descent: f32,
    pub line_height: f32,
    pub baseline: f32,
}

/// Font handle
#[derive(Debug, Clone)]
pub struct Font {
    family: String,
    size: f32,
    metrics: FontMetrics,
    glyphs: HashMap<char, Glyph>,
}

impl Font {
    /// Create new font with default settings
    pub fn new() -> Self {
        Self::new_with_family("monospace", 14.0)
    }

    /// Create new font with specific size
    pub fn new_size(size: f32) -> Self {
        Self::new_with_family("monospace", size)
    }

    /// Create new font with family and size
    pub fn new_with_family(family: &str, size: f32) -> Self {
        let metrics = FontMetrics {
            ascent: size * 0.8,
            descent: size * 0.2,
            line_height: size * 1.2,
            baseline: size * 0.8,
        };

        Self {
            family: family.to_string(),
            size,
            metrics,
            glyphs: HashMap::new(),
        }
    }

    /// Get font metrics
    pub fn metrics(&self) -> &FontMetrics {
        &self.metrics
    }

    /// Get glyph for character
    pub fn get_glyph(&self, codepoint: char) -> Option<&Glyph> {
        self.glyphs.get(&codepoint)
    }

    /// Add glyph to font
    pub fn add_glyph(&mut self, glyph: Glyph) {
        self.glyphs.insert(glyph.codepoint, glyph);
    }

    /// Get family name
    pub fn family(&self) -> &str {
        &self.family
    }

    /// Get size
    pub fn size(&self) -> f32 {
        self.size
    }

    /// Measure string width
    pub fn measure_string(&self, s: &str) -> f32 {
        s.chars()
            .map(|c| {
                self.glyphs.get(&c)
                    .map(|g| g.advance)
                    .unwrap_or(self.size * 0.6)
            })
            .sum()
    }
}

impl Default for Font {
    fn default() -> Self {
        Self::new()
    }
}

/// Font configuration
#[derive(Debug, Clone)]
pub struct FontConfig {
    pub family: String,
    pub size: f32,
    pub weight: FontWeight,
    pub stretch: FontStretch,
}

/// Font weight
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontWeight {
    Thin = 100,
    Light = 300,
    Regular = 400,
    Medium = 500,
    Bold = 700,
    Black = 900,
}

impl Default for FontWeight {
    fn default() -> Self {
        FontWeight::Regular
    }
}

/// Font stretch
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontStretch {
    UltraCondensed,
    Condensed,
    Normal,
    Expanded,
    UltraExpanded,
}

impl Default for FontStretch {
    fn default() -> Self {
        FontStretch::Normal
    }
}

/// Font cache for multiple loaded fonts
pub struct FontCache {
    fonts: HashMap<String, Font>,
    default: String,
}

impl FontCache {
    /// Create new font cache
    pub fn new() -> Self {
        Self {
            fonts: HashMap::new(),
            default: "monospace".to_string(),
        }
    }

    /// Add font to cache
    pub fn add(&mut self, name: &str, font: Font) {
        self.fonts.insert(name.to_string(), font);
    }

    /// Get font by name
    pub fn get(&self, name: &str) -> Option<&Font> {
        self.fonts.get(name)
    }

    /// Get default font
    pub fn default(&self) -> Option<&Font> {
        self.fonts.get(&self.default)
    }

    /// Set default font
    pub fn set_default(&mut self, name: &str) {
        self.default = name.to_string();
    }
}

impl Default for FontCache {
    fn default() -> Self {
        Self::new()
    }
}