//! Frame transport to frontend

use serde::{Serialize, Deserialize};

/// Frame data for transport to frontend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Frame {
    pub width: usize,
    pub height: usize,
    pub data: Vec<u8>, // Raw RGBA bytes
    pub damage_region: Option<DamageRegion>,
}

/// Damage region within frame
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct DamageRegion {
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
}

impl Frame {
    /// Create new frame
    pub fn new(width: usize, height: usize, data: Vec<u8>) -> Self {
        Self {
            width,
            height,
            data,
            damage_region: None,
        }
    }

    /// Set damage region
    pub fn set_damage_region(&mut self, region: DamageRegion) {
        self.damage_region = Some(region);
    }

    /// Check if frame is empty
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// Get frame size in bytes
    pub fn size_bytes(&self) -> usize {
        self.data.len()
    }

    /// Create from raw framebuffer
    pub fn from_framebuffer(fb: &[u32], width: usize, height: usize) -> Self {
        // Convert from native u32 to RGBA bytes
        let mut data = Vec::with_capacity(width * height * 4);
        for &pixel in fb {
            // pixel is ABGR in memory, we want RGBA
            let a = (pixel >> 24) as u8;
            let b = (pixel >> 16) as u8;
            let g = (pixel >> 8) as u8;
            let r = pixel as u8;
            data.push(r);
            data.push(g);
            data.push(b);
            data.push(a);
        }
        Self::new(width, height, data)
    }

    /// Get pixel at (x, y)
    pub fn get_pixel(&self, x: usize, y: usize) -> Option<(u8, u8, u8, u8)> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let idx = (y * self.width + x) * 4;
        Some((
            self.data[idx],
            self.data[idx + 1],
            self.data[idx + 2],
            self.data[idx + 3],
        ))
    }
}

/// Frame sequence number for synchronization
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameId(pub u64);

impl FrameId {
    pub fn next(&mut self) {
        self.0 = self.0.wrapping_add(1);
    }
}

impl Default for FrameId {
    fn default() -> Self {
        Self(0)
    }
}

/// Frame metadata
#[derive(Debug, Clone)]
pub struct FrameMeta {
    pub id: FrameId,
    pub timestamp_ns: u64,
    pub terminal_size: (usize, usize),
    pub damage_region: Option<DamageRegion>,
}

impl FrameMeta {
    /// Create new metadata
    pub fn new(terminal_cols: usize, terminal_rows: usize) -> Self {
        Self {
            id: FrameId::default(),
            timestamp_ns: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos() as u64,
            terminal_size: (terminal_cols, terminal_rows),
            damage_region: None,
        }
    }

    /// Advance to next frame
    pub fn next_frame(&mut self) {
        self.id.next();
        self.timestamp_ns = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64;
    }
}

/// Frame transport channel (non-thread-safe for simplicity)
pub struct FrameTransport {
    current_frame: Option<Frame>,
    current_meta: FrameMeta,
    max_buffered_frames: usize,
}

impl FrameTransport {
    /// Create new frame transport
    pub fn new(terminal_cols: usize, terminal_rows: usize) -> Self {
        Self {
            current_frame: None,
            current_meta: FrameMeta::new(terminal_cols, terminal_rows),
            max_buffered_frames: 3,
        }
    }

    /// Push new frame
    pub fn push_frame(&mut self, frame: Frame) {
        self.current_frame = Some(frame);
        self.current_meta.next_frame();
    }

    /// Get current frame
    pub fn current_frame(&self) -> Option<&Frame> {
        self.current_frame.as_ref()
    }

    /// Take current frame (consumes it)
    pub fn take_frame(&mut self) -> Option<Frame> {
        self.current_meta.next_frame();
        self.current_frame.take()
    }

    /// Get current metadata
    pub fn meta(&self) -> &FrameMeta {
        &self.current_meta
    }

    /// Check if has pending frame
    pub fn has_frame(&self) -> bool {
        self.current_frame.is_some()
    }

    /// Resize terminal dimensions
    pub fn resize(&mut self, cols: usize, rows: usize) {
        self.current_meta.terminal_size = (cols, rows);
    }
}

impl Default for FrameTransport {
    fn default() -> Self {
        Self::new(80, 24)
    }
}