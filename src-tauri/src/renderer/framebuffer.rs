//! Framebuffer management

use std::sync::Arc;
use parking_lot::Mutex;

/// 32-bit RGBA pixel
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pixel(pub u32);

impl Pixel {
    pub fn from_rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Pixel(((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32))
    }

    pub fn rgba(&self) -> (u8, u8, u8, u8) {
        let a = (self.0 >> 24) as u8;
        let r = (self.0 >> 16) as u8;
        let g = (self.0 >> 8) as u8;
        let b = self.0 as u8;
        (r, g, b, a)
    }

    pub fn blend(&mut self, other: Pixel) {
        let (r1, g1, b1, a1) = self.rgba();
        let (r2, g2, b2, a2) = other.rgba();

        let a2_f = a2 as f32 / 255.0;
        let a1_f = a1 as f32 / 255.0;

        let out_a = ((1.0 - a2_f) * a1_f + a2_f) * 255.0;
        let out_r = ((1.0 - a2_f) * r1 as f32 + a2_f * r2 as f32) as u8;
        let out_g = ((1.0 - a2_f) * g1 as f32 + a2_f * g2 as f32) as u8;
        let out_b = ((1.0 - a2_f) * b1 as f32 + a2_f * b2 as f32) as u8;

        *self = Pixel::from_rgba(out_r, out_g, out_b, out_a as u8);
    }
}

/// Framebuffer for software rendering
#[derive(Debug)]
pub struct Framebuffer {
    width: usize,
    height: usize,
    data: Vec<u32>,
    stride: usize,
}

impl Framebuffer {
    /// Create new framebuffer
    pub fn new(width: usize, height: usize) -> Self {
        let data = vec![0; width * height];
        Self {
            width,
            height,
            data,
            stride: width,
        }
    }

    /// Resize framebuffer
    pub fn resize(&mut self, width: usize, height: usize) {
        self.width = width;
        self.height = height;
        self.stride = width;
        self.data.resize(width * height, 0);
    }

    /// Get width
    pub fn width(&self) -> usize {
        self.width
    }

    /// Get height
    pub fn height(&self) -> usize {
        self.height
    }

    /// Get raw data
    pub fn data(&self) -> &[u32] {
        &self.data
    }

    /// Get mutable raw data
    pub fn data_mut(&mut self) -> &mut [u32] {
        &mut self.data
    }

    /// Get pixel at coordinates
    pub fn get_pixel(&self, x: usize, y: usize) -> Option<Pixel> {
        if x < self.width && y < self.height {
            Some(Pixel(self.data[y * self.stride + x]))
        } else {
            None
        }
    }

    /// Set pixel at coordinates
    pub fn set_pixel(&mut self, x: usize, y: usize, pixel: Pixel) {
        if x < self.width && y < self.height {
            self.data[y * self.stride + x] = pixel.0;
        }
    }

    /// Fill rectangle with color
    pub fn fill_rect(&mut self, x: i32, y: i32, w: u32, h: u32, color: Pixel) {
        let x1 = x.max(0) as usize;
        let y1 = y.max(0) as usize;
        let x2 = (x + w as i32).min(self.width as i32) as usize;
        let y2 = (y + h as i32).min(self.height as i32) as usize;

        for row in y1..y2 {
            for col in x1..x2 {
                self.data[row * self.stride + col] = color.0;
            }
        }
    }

    /// Copy region to another framebuffer
    pub fn copy_region(&self, src_x: usize, src_y: usize, dst: &mut Framebuffer, dst_x: usize, dst_y: usize, w: usize, h: usize) {
        for row in 0..h {
            let src_row = src_y + row;
            let dst_row = dst_y + row;
            if src_row < self.height && dst_row < dst.height {
                let src_offset = src_row * self.stride + src_x;
                let dst_offset = dst_row * dst.stride + dst_x;
                let copy_w = w.min(self.width.saturating_sub(src_x)).min(dst.width.saturating_sub(dst_x));
                dst.data[dst_offset..dst_offset + copy_w].copy_from_slice(&self.data[src_offset..src_offset + copy_w]);
            }
        }
    }

    /// Clear framebuffer
    pub fn clear(&mut self) {
        self.data.fill(0);
    }

    /// Fill with specific color
    pub fn fill(&mut self, color: Pixel) {
        self.data.fill(color.0);
    }

    /// Draw a horizontal line
    pub fn draw_hline(&mut self, x: i32, y: i32, w: u32, color: Pixel) {
        self.fill_rect(x, y, w, 1, color);
    }

    /// Draw a vertical line
    pub fn draw_vline(&mut self, x: i32, y: i32, h: u32, color: Pixel) {
        self.fill_rect(x, y, 1, h, color);
    }

    /// Composite another framebuffer on top (blend)
    pub fn composite(&mut self, other: &Framebuffer, x: i32, y: i32) {
        let x1 = x.max(0) as usize;
        let y1 = y.max(0) as usize;
        let x2 = (x + other.width as i32).min(self.width as i32) as usize;
        let y2 = (y + other.height as i32).min(self.height as i32) as usize;

        for row in y1..y2 {
            for col in x1..x2 {
                let src_row = row - y as usize;
                let src_col = col - x as usize;
                let dst_idx = row * self.stride + col;
                let src_idx = src_row * other.stride + src_col;
                let mut dst_pixel = Pixel(self.data[dst_idx]);
                dst_pixel.blend(Pixel(other.data[src_idx]));
                self.data[dst_idx] = dst_pixel.0;
            }
        }
    }
}