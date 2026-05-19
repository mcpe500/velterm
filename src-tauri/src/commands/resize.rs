//! Resize commands for Tauri

use tauri::State;
use crate::VeltermState;

/// Resize terminal to new dimensions
#[tauri::command]
pub fn resize_terminal(
    state: State<'_, VeltermState>,
    cols: usize,
    rows: usize,
) -> Result<(), String> {
    log::info!("resize_terminal: {}x{}", cols, rows);

    if cols == 0 || rows == 0 {
        return Err("Invalid dimensions".to_string());
    }

    let mut terminal = state.terminal.lock();
    if let Some(ref mut term) = *terminal {
        term.resize(cols, rows);
        Ok(())
    } else {
        Err("No terminal".to_string())
    }
}

/// Get current terminal size
#[tauri::command]
pub fn get_terminal_size(state: State<'_, VeltermState>) -> Result<(usize, usize), String> {
    let terminal = state.terminal.lock();
    if let Some(ref term) = *terminal {
        let size = term.size();
        Ok((size.cols, size.rows))
    } else {
        Err("No terminal".to_string())
    }
}