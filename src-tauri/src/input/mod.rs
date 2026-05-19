//! Input handling module
//!
//! Handles keyboard, mouse, and paste input translation

pub mod key_translate;
pub mod mouse_translate;
pub mod paste;

use serde::{Serialize, Deserialize};
use super::terminal::{KeyEvent, Key, KeyModifiers, MouseEvent, MouseButton, MouseAction};

/// Platform-specific key codes
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlatformKey {
    Backspace,
    Return,
    Enter,
    Tab,
    Escape,
    Space,
    Left,
    Up,
    Right,
    Down,
    Insert,
    Delete,
    Home,
    End,
    PageUp,
    PageDown,
    F1,
    F2,
    F3,
    F4,
    F5,
    F6,
    F7,
    F8,
    F9,
    F10,
    F11,
    F12,
    CapsLock,
    ShiftLeft,
    ShiftRight,
    ControlLeft,
    ControlRight,
    AltLeft,
    AltRight,
    MetaLeft,
    MetaRight,
    VolumeUp,
    VolumeDown,
    VolumeMute,
    num(u32),
    Character(char),
}

/// Convert platform key to terminal KeyEvent
pub fn platform_key_to_terminal(platform_key: PlatformKey, modifiers: KeyModifiers) -> Option<KeyEvent> {
    let key = match platform_key {
        PlatformKey::Backspace => Key::Backspace,
        PlatformKey::Return | PlatformKey::Enter => Key::Enter,
        PlatformKey::Tab => Key::Tab,
        PlatformKey::Escape => Key::Escape,
        PlatformKey::Left => Key::Left,
        PlatformKey::Up => Key::Up,
        PlatformKey::Right => Key::Right,
        PlatformKey::Down => Key::Down,
        PlatformKey::Insert => Key::Insert,
        PlatformKey::Delete => Key::Delete,
        PlatformKey::Home => Key::Home,
        PlatformKey::End => Key::End,
        PlatformKey::PageUp => Key::PageUp,
        PlatformKey::PageDown => Key::PageDown,
        PlatformKey::F1 => Key::F1,
        PlatformKey::F2 => Key::F2,
        PlatformKey::F3 => Key::F3,
        PlatformKey::F4 => Key::F4,
        PlatformKey::F5 => Key::F5,
        PlatformKey::F6 => Key::F6,
        PlatformKey::F7 => Key::F7,
        PlatformKey::F8 => Key::F8,
        PlatformKey::F9 => Key::F9,
        PlatformKey::F10 => Key::F10,
        PlatformKey::F11 => Key::F11,
        PlatformKey::F12 => Key::F12,
        PlatformKey::ShiftLeft | PlatformKey::ShiftRight => {
            // Shift is handled in modifiers, not as a key
            return None;
        }
        PlatformKey::ControlLeft | PlatformKey::ControlRight => {
            return None;
        }
        PlatformKey::AltLeft | PlatformKey::AltRight => {
            return None;
        }
        PlatformKey::MetaLeft | PlatformKey::MetaRight => {
            return None;
        }
        PlatformKey::Character(c) => {
            if modifiers.ctrl {
                return Some(KeyEvent {
                    key: Key::Ctrl(c.to_ascii_lowercase()),
                    modifiers,
                    text: None,
                });
            }
            return Some(KeyEvent {
                key: Key::Char(c),
                modifiers,
                text: Some(c.to_string()),
            });
        }
        PlatformKey::num(n) => {
            // Number keys - translate with modifiers
            let c = (n + b'0' as u32) as u8 as char;
            if modifiers.ctrl {
                return Some(KeyEvent {
                    key: Key::Ctrl(c.to_ascii_lowercase()),
                    modifiers,
                    text: None,
                });
            }
            return Some(KeyEvent {
                key: Key::Char(c),
                modifiers,
                text: None,
            });
        }
        _ => return None,
    };

    Some(KeyEvent {
        key,
        modifiers,
        text: None,
    })
}

/// Input configuration
#[derive(Debug, Clone)]
pub struct InputConfig {
    pub bracketed_paste_enabled: bool,
    pub mouse_enabled: bool,
    pub bracketed_paste_mode: bool,
}

impl Default for InputConfig {
    fn default() -> Self {
        Self {
            bracketed_paste_enabled: true,
            mouse_enabled: true,
            bracketed_paste_mode: true,
        }
    }
}