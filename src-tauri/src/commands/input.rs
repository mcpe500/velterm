//! Input commands for Tauri

use tauri::State;
use serde::{Deserialize, Serialize};
use crate::VeltermState;
use crate::terminal::{KeyEvent, Key, KeyModifiers, MouseEvent, MouseButton, MouseAction};

/// Key event from frontend
#[derive(Debug, Deserialize)]
pub struct KeyEventInput {
    pub key: String,
    pub modifiers: Option<KeyModifiersInput>,
    pub text: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct KeyModifiersInput {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub meta: bool,
}

/// Mouse event from frontend
#[derive(Debug, Deserialize)]
pub struct MouseEventInput {
    pub button: String,
    pub action: String,
    pub x: u16,
    pub y: u16,
}

/// Send key event to terminal
#[tauri::command]
pub fn input_key(
    state: State<'_, VeltermState>,
    event: KeyEventInput,
) -> Result<(), String> {
    log::debug!("input_key: {:?}", event);

    let key = parse_key(&event.key)?;
    let modifiers = event.modifiers.map(|m| KeyModifiers {
        shift: m.shift,
        ctrl: m.ctrl,
        alt: m.alt,
        meta: m.meta,
    }).unwrap_or_default();

    let key_event = KeyEvent {
        key,
        modifiers,
        text: event.text,
    };

    let mut terminal = state.terminal.lock();
    if let Some(ref mut term) = *terminal {
        term.key_input(key_event);
        Ok(())
    } else {
        Err("No terminal".to_string())
    }
}

/// Send mouse event to terminal
#[tauri::command]
pub fn input_mouse(
    state: State<'_, VeltermState>,
    event: MouseEventInput,
) -> Result<(), String> {
    log::debug!("input_mouse: {:?}", event);

    let button = parse_mouse_button(&event.button)?;
    let action = parse_mouse_action(&event.action)?;

    let mouse_event = MouseEvent {
        button,
        action,
        x: event.x,
        y: event.y,
    };

    let mut terminal = state.terminal.lock();
    if let Some(ref mut term) = *terminal {
        term.mouse_input(mouse_event);
        Ok(())
    } else {
        Err("No terminal".to_string())
    }
}

/// Paste text into terminal
#[tauri::command]
pub fn input_paste(
    state: State<'_, VeltermState>,
    text: String,
) -> Result<(), String> {
    log::debug!("input_paste: {} chars", text.len());

    let mut terminal = state.terminal.lock();
    if let Some(ref mut term) = *terminal {
        term.paste(&text);
        Ok(())
    } else {
        Err("No terminal".to_string())
    }
}

fn parse_key(key: &str) -> Result<Key, String> {
    match key.to_lowercase().as_str() {
        "backspace" => Ok(Key::Backspace),
        "enter" => Ok(Key::Enter),
        "tab" => Ok(Key::Tab),
        "escape" => Ok(Key::Escape),
        "up" => Ok(Key::Up),
        "down" => Ok(Key::Down),
        "left" => Ok(Key::Left),
        "right" => Ok(Key::Right),
        "insert" => Ok(Key::Insert),
        "delete" => Ok(Key::Delete),
        "home" => Ok(Key::Home),
        "end" => Ok(Key::End),
        "pageup" => Ok(Key::PageUp),
        "pagedown" => Ok(Key::PageDown),
        "f1" => Ok(Key::F1),
        "f2" => Ok(Key::F2),
        "f3" => Ok(Key::F3),
        "f4" => Ok(Key::F4),
        "f5" => Ok(Key::F5),
        "f6" => Ok(Key::F6),
        "f7" => Ok(Key::F7),
        "f8" => Ok(Key::F8),
        "f9" => Ok(Key::F9),
        "f10" => Ok(Key::F10),
        "f11" => Ok(Key::F11),
        "f12" => Ok(Key::F12),
        _ => {
            if key.len() == 1 {
                Ok(Key::Char(key.chars().next().unwrap()))
            } else {
                Err(format!("Unknown key: {}", key))
            }
        }
    }
}

fn parse_mouse_button(btn: &str) -> Result<MouseButton, String> {
    match btn.to_lowercase().as_str() {
        "left" => Ok(MouseButton::Left),
        "middle" => Ok(MouseButton::Middle),
        "right" => Ok(MouseButton::Right),
        "scrollup" => Ok(MouseButton::ScrollUp),
        "scrolldown" => Ok(MouseButton::ScrollDown),
        "none" => Ok(MouseButton::None),
        _ => Err(format!("Unknown mouse button: {}", btn)),
    }
}

fn parse_mouse_action(action: &str) -> Result<MouseAction, String> {
    match action.to_lowercase().as_str() {
        "press" => Ok(MouseAction::Press),
        "release" => Ok(MouseAction::Release),
        "drag" => Ok(MouseAction::Drag),
        _ => Err(format!("Unknown mouse action: {}", action)),
    }
}