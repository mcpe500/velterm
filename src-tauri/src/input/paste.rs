//! Paste handling for terminal input

use serde::{Serialize, Deserialize};

/// Bracketed paste state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PasteState {
    Idle,
    BracketedStart,
    InPaste,
    BracketedEnd,
}

/// Paste handler
pub struct PasteHandler {
    state: PasteState,
    buffer: String,
    bracketed_paste_enabled: bool,
}

impl PasteHandler {
    /// Create new paste handler
    pub fn new() -> Self {
        Self {
            state: PasteState::Idle,
            buffer: String::new(),
            bracketed_paste_enabled: true,
        }
    }

    /// Enable/disable bracketed paste mode
    pub fn set_bracketed_paste(&mut self, enabled: bool) {
        self.bracketed_paste_enabled = enabled;
    }

    /// Check if bracketed paste is enabled
    pub fn bracketed_paste_enabled(&self) -> bool {
        self.bracketed_paste_enabled
    }

    /// Process incoming text, handling paste markers
    pub fn process(&mut self, text: &str) -> PasteResult {
        match self.state {
            PasteState::Idle => {
                // Check for paste start marker
                if self.bracketed_paste_enabled && text.starts_with("\x1b[200~") {
                    self.state = PasteState::InPaste;
                    self.buffer.clear();
                    let remaining = &text[6..];
                    if !remaining.is_empty() {
                        self.buffer.push_str(remaining);
                    }
                    PasteResult::InProgress
                } else {
                    // Regular input
                    PasteResult::Text(text.to_string())
                }
            }
            PasteState::InPaste => {
                // Check for paste end marker
                if text.contains("\x1b[201~") {
                    self.state = PasteState::Idle;
                    let result = self.buffer.clone();
                    self.buffer.clear();
                    PasteResult::Complete(result)
                } else {
                    self.buffer.push_str(text);
                    PasteResult::InProgress
                }
            }
            PasteState::BracketedStart | PasteState::BracketedEnd => {
                self.state = PasteState::Idle;
                // Should not happen, but handle gracefully
                PasteResult::Text(text.to_string())
            }
        }
    }

    /// Reset paste state
    pub fn reset(&mut self) {
        self.state = PasteState::Idle;
        self.buffer.clear();
    }

    /// Get current state
    pub fn state(&self) -> PasteState {
        self.state
    }

    /// Get current buffer content
    pub fn buffer(&self) -> &str {
        &self.buffer
    }

    /// Check if currently in paste mode
    pub fn is_in_paste(&self) -> bool {
        self.state == PasteState::InPaste
    }
}

impl Default for PasteHandler {
    fn default() -> Self {
        Self::new()
    }
}

/// Result of processing paste input
#[derive(Debug, Clone)]
pub enum PasteResult {
    /// Normal text input (not a paste)
    Text(String),
    /// Paste in progress
    InProgress,
    /// Paste completed with full content
    Complete(String),
}

impl PasteResult {
    /// Get text content if available
    pub fn text(&self) -> Option<&str> {
        match self {
            PasteResult::Text(s) => Some(s),
            PasteResult::Complete(s) => Some(s),
            PasteResult::InProgress => None,
        }
    }

    /// Check if this is a complete result
    pub fn is_complete(&self) -> bool {
        matches!(self, PasteResult::Complete(_))
    }
}

/// Sanitize text for terminal paste
pub fn sanitize_paste(text: &str) -> String {
    let mut result = String::with_capacity(text.len());

    for c in text.chars() {
        match c {
            // Control characters that might cause issues
            '\x00'..='\x1f' => {
                // Keep newline, tab, and a few safe ones
                match c {
                    '\n' | '\t' | '\x07' => result.push(c),
                    _ => {} // Skip other control chars
                }
            }
            // DEL character
            '\x7f' => {} // Skip DEL
            // Remove surrogate pairs that could cause issues (0xD800 to 0xDFFF)
            c if (c as u32) >= 0xD800 && (c as u32) <= 0xDFFF => {} // Skip surrogates
            // Normal character
            _ => result.push(c),
        }
    }

    result
}

/// Convert paste to bracketed paste format
pub fn bracketed_paste_start() -> &'static str {
    "\x1b[200~"
}

/// Get bracketed paste end marker
pub fn bracketed_paste_end() -> &'static str {
    "\x1b[201~"
}