//! Clipboard handling

use thiserror::Error;

/// Clipboard errors
#[derive(Debug, Error)]
pub enum ClipboardError {
    #[error("Clipboard not available")]
    NotAvailable,
    #[error("Clipboard read failed: {0}")]
    ReadFailed(String),
    #[error("Clipboard write failed: {0}")]
    WriteFailed(String),
}

/// Clipboard interface
pub trait Clipboard {
    fn read(&mut self) -> Result<String, ClipboardError>;
    fn write(&mut self, text: &str) -> Result<(), ClipboardError>;
    fn clear(&mut self) -> Result<(), ClipboardError>;
}

/// System clipboard for Android/Linux
pub struct SystemClipboard;

impl SystemClipboard {
    pub fn new() -> Self {
        Self
    }
}

impl Clipboard for SystemClipboard {
    fn read(&mut self) -> Result<String, ClipboardError> {
        // On Android, clipboard access requires platform-specific implementation
        // For now, return empty string as placeholder
        log::debug!("Clipboard read requested (not implemented on this platform)");
        Ok(String::new())
    }

    fn write(&mut self, text: &str) -> Result<(), ClipboardError> {
        log::debug!("Clipboard write: {} chars", text.len());
        // Placeholder - would use ClipboardManager on Android
        Ok(())
    }

    fn clear(&mut self) -> Result<(), ClipboardError> {
        Ok(())
    }
}

impl Default for SystemClipboard {
    fn default() -> Self {
        Self::new()
    }
}

/// Null clipboard for platforms without clipboard
pub struct NullClipboard;

impl Clipboard for NullClipboard {
    fn read(&mut self) -> Result<String, ClipboardError> {
        Err(ClipboardError::NotAvailable)
    }

    fn write(&mut self, _text: &str) -> Result<(), ClipboardError> {
        Err(ClipboardError::NotAvailable)
    }

    fn clear(&mut self) -> Result<(), ClipboardError> {
        Err(ClipboardError::NotAvailable)
    }
}

/// Create platform-appropriate clipboard
pub fn create_clipboard() -> Box<dyn Clipboard> {
    Box::new(SystemClipboard::new())
}