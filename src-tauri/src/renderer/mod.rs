//! Renderer module
//!
//! Handles terminal rendering:
//! - Framebuffer management
//! - Font loading and glyph caching
//! - Color palette handling
//! - Frame transport to frontend

pub mod framebuffer;
pub mod font;
pub mod glyph_cache;
pub mod color;
pub mod frame_transport;

use std::sync::Arc;
use parking_lot::Mutex;

/// Render backend selection
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderBackend {
    #[cfg(target_os = "android")]
    OpenGLES,
    Software,
}

/// Renderer configuration
#[derive(Debug, Clone)]
pub struct RenderConfig {
    pub backend: RenderBackend,
    pub font_size: f32,
    pub cell_width: f32,
    pub cell_height: f32,
    pub scale_factor: f32,
}

impl Default for RenderConfig {
    fn default() -> Self {
        Self {
            backend: RenderBackend::Software,
            font_size: 14.0,
            cell_width: 8.0,
            cell_height: 17.0,
            scale_factor: 1.0,
        }
    }
}

/// Main renderer
pub struct Renderer {
    config: RenderConfig,
    framebuffer: framebuffer::Framebuffer,
    font: font::Font,
    glyph_cache: glyph_cache::GlyphCache,
    color_palette: color::ColorPalette,
}

impl Renderer {
    /// Create new renderer
    pub fn new(config: RenderConfig) -> Self {
        Self {
            framebuffer: framebuffer::Framebuffer::new(1920, 1080),
            font: font::Font::new(),
            glyph_cache: glyph_cache::GlyphCache::new(512),
            color_palette: color::ColorPalette::default(),
        }
    }

    /// Resize renderer
    pub fn resize(&mut self, width: usize, height: usize) {
        self.framebuffer.resize(width, height);
    }

    /// Render a region of cells
    pub fn render_region(&mut self, cells: &[super::terminal::Cell], region: super::terminal::DamageRegion) {
        // Render each cell in the damaged region
        for row in region.top..region.bottom {
            for col in region.left..region.right {
                // Find cell at position - for now just render as-is
                let idx = row * self.config.cell_width as usize + col;
                if let Some(cell) = cells.get(idx) {
                    self.render_cell(cell, col as f32, row as f32);
                }
            }
        }
    }

    /// Render a single cell
    fn render_cell(&mut self, cell: &super::terminal::Cell, x: f32, y: f32) {
        let fg = self.color_palette.get(cell.fg);
        let bg = self.color_palette.get(cell.bg);

        // Draw background
        self.framebuffer.fill_rect(
            (x * self.config.cell_width) as i32,
            (y * self.config.cell_height) as i32,
            self.config.cell_width as u32,
            self.config.cell_height as u32,
            bg,
        );

        // Draw glyph
        if let Some(glyph) = self.glyph_cache.get_glyph(cell.c, &self.font) {
            self.framebuffer.draw_glyph(
                glyph,
                (x * self.config.cell_width) as i32,
                (y * self.config.cell_height) as i32,
                fg,
            );
        }
    }

    /// Get framebuffer for transport
    pub fn framebuffer(&self) -> &framebuffer::Framebuffer {
        &self.framebuffer
    }

    /// Take frame for transport
    pub fn take_frame(&mut self) -> frame_transport::Frame {
        frame_transport::Frame {
            width: self.framebuffer.width(),
            height: self.framebuffer.height(),
            data: self.framebuffer.data().to_vec(),
        }
    }

    /// Set font size
    pub fn set_font_size(&mut self, size: f32) {
        self.config.font_size = size;
        self.font = font::Font::new_size(size);
    }
}