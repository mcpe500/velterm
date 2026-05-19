//! Mouse event translation

use super::{PlatformKey, MouseEvent, MouseButton, MouseAction};
use serde::{Serialize, Deserialize};

/// Mouse button mapping
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlatformMouseButton {
    Left,
    Middle,
    Right,
    ScrollUp,
    ScrollDown,
    None,
}

/// Mouse action mapping
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlatformMouseAction {
    Press,
    Release,
    Move,
    Drag,
    Scroll,
}

/// Translate platform mouse event to terminal mouse event
pub fn translate_mouse(
    button: PlatformMouseButton,
    action: PlatformMouseAction,
    x: u16,
    y: u16,
) -> MouseEvent {
    let btn = match button {
        PlatformMouseButton::Left => MouseButton::Left,
        PlatformMouseButton::Middle => MouseButton::Middle,
        PlatformMouseButton::Right => MouseButton::Right,
        PlatformMouseButton::ScrollUp => MouseButton::ScrollUp,
        PlatformMouseButton::ScrollDown => MouseButton::ScrollDown,
        PlatformMouseButton::None => MouseButton::None,
    };

    let act = match action {
        PlatformMouseAction::Press => MouseAction::Press,
        PlatformMouseAction::Release => MouseAction::Release,
        PlatformMouseAction::Move => MouseAction::Press, // No motion in basic mode
        PlatformMouseAction::Drag => MouseAction::Drag,
        PlatformMouseAction::Scroll => {
            // Scroll events already mapped to ScrollUp/ScrollDown
            MouseAction::Press
        }
    };

    MouseEvent {
        button: btn,
        action: act,
        x,
        y,
    }
}

/// Check if mouse event should be reported based on mouse mode
pub fn should_report_mouse(
    action: PlatformMouseAction,
    button: PlatformMouseButton,
    mouse_mode: &super::super::terminal::MouseMode,
) -> bool {
    match mouse_mode {
        super::super::terminal::MouseMode::None => false,
        super::super::terminal::MouseMode::ClickEvents => {
            action == PlatformMouseAction::Press || action == PlatformMouseAction::Release
        }
        super::super::terminal::MouseMode::DragEvents => {
            matches!(action, PlatformMouseAction::Press | PlatformMouseAction::Release | PlatformMouseAction::Drag)
        }
        super::super::terminal::MouseMode::MotionEvents => true,
        super::super::terminal::MouseMode::SgrMouse | super::super::terminal::MouseMode::UrxvtMouse => {
            true // All events reported
        }
        super::super::terminal::MouseMode::FocusEvents => {
            action == PlatformMouseAction::Press
        }
        super::super::terminal::MouseMode::SgrExtMouse => true,
    }
}

/// Convert coordinates to 0-indexed terminal cells
pub fn screen_to_cell(x: f32, y: f32, cell_width: f32, cell_height: f32) -> (u16, u16) {
    let col = (x / cell_width).floor() as u16;
    let row = (y / cell_height).floor() as u16;
    (col, row)
}

/// Convert cell coordinates to protocol-specific encoding
pub fn cell_to_protocol(col: u16, row: u16) -> (u16, u16) {
    // Most protocols use 1-indexed
    (col.saturating_add(1), row.saturating_add(1))
}