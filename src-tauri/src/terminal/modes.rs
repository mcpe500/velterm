//! Terminal input modes module

use super::InputModes;

/// DECSET mode numbers
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecMode {
    CursorKeys = 1,          // DECCKM
    BackarrowDelete = 67,    // DECBKM
    BracketedPaste = 2004,   // XTPFCCR
    MouseReporting = 1000,   // XT10CXT
    MouseDrag = 1002,        // XTDX7R
    MouseMotion = 1003,      // XTDXM
    FocusReporting = 1004,   // XTFocus
    SgrMouse = 1006,         // XTSGR
    UrxvtMouse = 1015,       // XTMR
    Altscreen = 1049,        // XTSMECD
    Origin = 6,              // DECOM
    Wraparound = 7,          // DECAWM
    ReverseWrap = 45,        // XTRW
    AutoRepeat = 8,          // DECARM
    XtermTitle = 22,         // DECTCEM
    CursorStyle = 12,        // CS7
}

/// Handle DECSET mode change
pub fn handle_decset(mode: DecMode, enable: bool, modes: &mut InputModes) {
    match mode {
        DecMode::BracketedPaste => {
            modes.bracketed_paste = enable;
        }
        DecMode::MouseReporting => {
            if enable {
                modes.mouse_reporting = super::MouseMode::ClickEvents;
            } else {
                modes.mouse_reporting = super::MouseMode::None;
            }
        }
        DecMode::MouseDrag => {
            if enable {
                modes.mouse_reporting = super::MouseMode::DragEvents;
            }
        }
        DecMode::MouseMotion => {
            if enable {
                modes.mouse_reporting = super::MouseMode::MotionEvents;
            }
        }
        DecMode::SgrMouse => {
            if enable {
                modes.mouse_reporting = super::MouseMode::SgrMouse;
            }
        }
        DecMode::UrxvtMouse => {
            if enable {
                modes.mouse_reporting = super::MouseMode::UrxvtMouse;
            }
        }
        DecMode::FocusReporting => {
            // Focus events handled via escape sequences
        }
        DecMode::Altscreen => {
            modes.alternate_screen = enable;
        }
        DecMode::Origin => {
            modes.origin = enable;
        }
        DecMode::Wraparound => {
            modes.auto_wrap = enable;
        }
        DecMode::ReverseWrap => {
            modes.reverse_wrap = enable;
        }
        DecMode::AutoRepeat => {
            // Keyboard repeat handling
        }
        DecMode::CursorKeys => {
            modes.cursor_application = enable;
        }
        _ => {}
    }
}

/// Handle DECRST mode change (reset)
pub fn handle_decrst(mode: DecMode, modes: &mut InputModes) {
    handle_decset(mode, false, modes);
}

/// Parse CSI mode setting/reset
/// Format: CSI Ps 0 l (reset) or CSI Ps h (set)
pub fn parse_csi_mode(mode_str: &str) -> Option<(DecMode, bool)> {
    let mode = match mode_str.parse::<u32>() {
        Ok(m) => m,
        Err(_) => return None,
    };

    let dec_mode = match mode {
        1 => DecMode::CursorKeys,
        67 => DecMode::BackarrowDelete,
        2004 => DecMode::BracketedPaste,
        1000 => DecMode::MouseReporting,
        1002 => DecMode::MouseDrag,
        1003 => DecMode::MouseMotion,
        1004 => DecMode::FocusReporting,
        1006 => DecMode::SgrMouse,
        1015 => DecMode::UrxvtMouse,
        1049 => DecMode::Altscreen,
        6 => DecMode::Origin,
        7 => DecMode::Wraparound,
        45 => DecMode::ReverseWrap,
        8 => DecMode::AutoRepeat,
        22 => DecMode::XtermTitle,
        12 => DecMode::CursorStyle,
        _ => return None,
    };

    Some((dec_mode, true)) // Default to set; caller distinguishes l vs h
}