//! Key translation for terminal input

use super::{PlatformKey, Key, KeyEvent, KeyModifiers};
use serde::{Serialize, Deserialize};

/// Key mapping entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyMapping {
    pub keys: Vec<PlatformKey>,
    pub modifiers: KeyModifiers,
    pub result: KeyResult,
}

/// Result of a key mapping
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum KeyResult {
    /// Send this string directly
    String(String),
    /// Send this terminal escape sequence
    EscapeSequence(String),
    /// Convert to KeyEvent
    KeyEvent(Key),
    /// Ignore this key
    Ignore,
    /// Application-defined behavior
    Custom(String),
}

/// Key mapping table
pub struct KeyMap {
    mappings: Vec<KeyMapping>,
}

impl KeyMap {
    /// Create new empty key map
    pub fn new() -> Self {
        Self {
            mappings: Vec::new(),
        }
    }

    /// Add a key mapping
    pub fn add_mapping(&mut self, mapping: KeyMapping) {
        self.mappings.push(mapping);
    }

    /// Find mapping for given keys and modifiers
    pub fn find_mapping(&self, keys: &[PlatformKey], modifiers: &KeyModifiers) -> Option<KeyResult> {
        for mapping in &self.mappings {
            if mapping.keys == keys && mapping.modifiers == *modifiers {
                return Some(mapping.result.clone());
            }
        }
        None
    }

    /// Get default key map for terminals
    pub fn default_map() -> Self {
        let mut map = Self::new();

        // Arrow keys (no modifiers)
        map.add_mapping(KeyMapping {
            keys: vec![PlatformKey::Up],
            modifiers: KeyModifiers::default(),
            result: KeyResult::EscapeSequence("\x1b[A".to_string()),
        });
        map.add_mapping(KeyMapping {
            keys: vec![PlatformKey::Down],
            modifiers: KeyModifiers::default(),
            result: KeyResult::EscapeSequence("\x1b[B".to_string()),
        });
        map.add_mapping(KeyMapping {
            keys: vec![PlatformKey::Right],
            modifiers: KeyModifiers::default(),
            result: KeyResult::EscapeSequence("\x1b[C".to_string()),
        });
        map.add_mapping(KeyMapping {
            keys: vec![PlatformKey::Left],
            modifiers: KeyModifiers::default(),
            result: KeyResult::EscapeSequence("\x1b[D".to_string()),
        });

        // Home/End
        map.add_mapping(KeyMapping {
            keys: vec![PlatformKey::Home],
            modifiers: KeyModifiers::default(),
            result: KeyResult::EscapeSequence("\x1b[H".to_string()),
        });
        map.add_mapping(KeyMapping {
            keys: vec![PlatformKey::End],
            modifiers: KeyModifiers::default(),
            result: KeyResult::EscapeSequence("\x1b[F".to_string()),
        });

        // Insert/Delete
        map.add_mapping(KeyMapping {
            keys: vec![PlatformKey::Insert],
            modifiers: KeyModifiers::default(),
            result: KeyResult::EscapeSequence("\x1b[2~".to_string()),
        });
        map.add_mapping(KeyMapping {
            keys: vec![PlatformKey::Delete],
            modifiers: KeyModifiers::default(),
            result: KeyResult::EscapeSequence("\x1b[3~".to_string()),
        });

        // Page Up/Down
        map.add_mapping(KeyMapping {
            keys: vec![PlatformKey::PageUp],
            modifiers: KeyModifiers::default(),
            result: KeyResult::EscapeSequence("\x1b[5~".to_string()),
        });
        map.add_mapping(KeyMapping {
            keys: vec![PlatformKey::PageDown],
            modifiers: KeyModifiers::default(),
            result: KeyResult::EscapeSequence("\x1b[6~".to_string()),
        });

        // Function keys F1-F4
        map.add_mapping(KeyMapping {
            keys: vec![PlatformKey::F1],
            modifiers: KeyModifiers::default(),
            result: KeyResult::EscapeSequence("\x1bOP".to_string()),
        });
        map.add_mapping(KeyMapping {
            keys: vec![PlatformKey::F2],
            modifiers: KeyModifiers::default(),
            result: KeyResult::EscapeSequence("\x1bOQ".to_string()),
        });
        map.add_mapping(KeyMapping {
            keys: vec![PlatformKey::F3],
            modifiers: KeyModifiers::default(),
            result: KeyResult::EscapeSequence("\x1bOR".to_string()),
        });
        map.add_mapping(KeyMapping {
            keys: vec![PlatformKey::F4],
            modifiers: KeyModifiers::default(),
            result: KeyResult::EscapeSequence("\x1bOS".to_string()),
        });

        // F5-F12
        for (i, suffix) in ["15~", "17~", "18~", "19~", "20~", "21~", "23~", "24~"].iter().enumerate() {
            let key = match i {
                0 => PlatformKey::F5,
                1 => PlatformKey::F6,
                2 => PlatformKey::F7,
                3 => PlatformKey::F8,
                4 => PlatformKey::F9,
                5 => PlatformKey::F10,
                6 => PlatformKey::F11,
                7 => PlatformKey::F12,
                _ => unreachable!(),
            };
            map.add_mapping(KeyMapping {
                keys: vec![key],
                modifiers: KeyModifiers::default(),
                result: KeyResult::EscapeSequence(format!("\x1b[{}", suffix)),
            });
        }

        // Ctrl+Arrow (usually for word jumping)
        map.add_mapping(KeyMapping {
            keys: vec![PlatformKey::Left],
            modifiers: KeyModifiers { ctrl: true, ..Default::default() },
            result: KeyResult::String("\x1b[1;5D".to_string()),
        });
        map.add_mapping(KeyMapping {
            keys: vec![PlatformKey::Right],
            modifiers: KeyModifiers { ctrl: true, ..Default::default() },
            result: KeyResult::String("\x1b[1;5C".to_string()),
        });

        // Alt+Arrow for word jumping alternative
        map.add_mapping(KeyMapping {
            keys: vec![PlatformKey::Left],
            modifiers: KeyModifiers { alt: true, ..Default::default() },
            result: KeyResult::String("\x1b[1;3D".to_string()),
        });
        map.add_mapping(KeyMapping {
            keys: vec![PlatformKey::Right],
            modifiers: KeyModifiers { alt: true, ..Default::default() },
            result: KeyResult::String("\x1b[1;3C".to_string()),
        });

        map
    }
}

impl Default for KeyMap {
    fn default() -> Self {
        Self::default_map()
    }
}

/// Convert escape sequence to key event
pub fn parse_escape_sequence(seq: &str) -> Option<Key> {
    match seq {
        "\x1b[A" => Some(Key::Up),
        "\x1b[B" => Some(Key::Down),
        "\x1b[C" => Some(Key::Right),
        "\x1b[D" => Some(Key::Left),
        "\x1b[H" => Some(Key::Home),
        "\x1b[F" => Some(Key::End),
        "\x1b[2~" => Some(Key::Insert),
        "\x1b[3~" => Some(Key::Delete),
        "\x1b[5~" => Some(Key::PageUp),
        "\x1b[6~" => Some(Key::PageDown),
        "\x1bOP" => Some(Key::F1),
        "\x1bOQ" => Some(Key::F2),
        "\x1bOR" => Some(Key::F3),
        "\x1bOS" => Some(Key::F4),
        _ => {
            // Check for F5-F12
            if seq.starts_with("\x1b[") && seq.ends_with('~') {
                let num_str = &seq[2..seq.len()-1];
                if let Ok(num) = num_str.parse::<u32>() {
                    return match num {
                        15 => Some(Key::F5),
                        17 => Some(Key::F6),
                        18 => Some(Key::F7),
                        19 => Some(Key::F8),
                        20 => Some(Key::F9),
                        21 => Some(Key::F10),
                        23 => Some(Key::F11),
                        24 => Some(Key::F12),
                        _ => None,
                    };
                }
            }
            None
        }
    }
}