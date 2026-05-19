//! Mobile platform optimizations

use std::sync::atomic::{AtomicBool, Ordering};

/// Mobile-specific configuration
#[derive(Debug, Clone)]
pub struct MobileConfig {
    pub touch_mode: bool,
    pub haptic_feedback: bool,
    pub auto_hide_keyboard: bool,
    pub show_title_bar: bool,
    pub keep_screen_on: bool,
    pub acceleration: f32,
}

impl Default for MobileConfig {
    fn default() -> Self {
        Self {
            touch_mode: true,
            haptic_feedback: true,
            auto_hide_keyboard: true,
            show_title_bar: false,
            keep_screen_on: true,
            acceleration: 1.0,
        }
    }
}

/// Mobile input state
pub struct MobileInputState {
    pub touch_active: AtomicBool,
    pub stylus_mode: AtomicBool,
}

impl MobileInputState {
    pub fn new() -> Self {
        Self {
            touch_active: AtomicBool::new(false),
            stylus_mode: AtomicBool::new(false),
        }
    }

    pub fn is_touch_active(&self) -> bool {
        self.touch_active.load(Ordering::Relaxed)
    }

    pub fn set_touch_active(&self, active: bool) {
        self.touch_active.store(active, Ordering::Relaxed);
    }

    pub fn is_stylus_mode(&self) -> bool {
        self.stylus_mode.load(Ordering::Relaxed)
    }

    pub fn set_stylus_mode(&self, stylus: bool) {
        self.stylus_mode.store(stylus, Ordering::Relaxed);
    }
}

impl Default for MobileInputState {
    fn default() -> Self {
        Self::new()
    }
}

/// Mobile keyboard handling
pub struct MobileKeyboard {
    visible: AtomicBool,
    height: std::sync::atomic::AtomicU32,
}

impl MobileKeyboard {
    pub fn new() -> Self {
        Self {
            visible: AtomicBool::new(false),
            height: std::sync::atomic::AtomicU32::new(0),
        }
    }

    pub fn is_visible(&self) -> bool {
        self.visible.load(Ordering::Relaxed)
    }

    pub fn set_visible(&self, visible: bool) {
        self.visible.store(visible, Ordering::Relaxed);
    }

    pub fn height(&self) -> u32 {
        self.height.load(Ordering::Relaxed)
    }

    pub fn set_height(&self, height: u32) {
        self.height.store(height, Ordering::Relaxed);
    }
}

impl Default for MobileKeyboard {
    fn default() -> Self {
        Self::new()
    }
}

/// Screen orientation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Orientation {
    Portrait,
    Landscape,
    Auto,
}

impl Default for Orientation {
    fn default() -> Self {
        Orientation::Auto
    }
}