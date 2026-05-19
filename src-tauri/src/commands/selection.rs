//! Selection commands for Tauri

use tauri::State;
use crate::VeltermState;
use crate::terminal::CellId;

/// Get current selection text
#[tauri::command]
pub fn selection_get(state: State<'_, VeltermState>) -> Result<Option<String>, String> {
    let terminal = state.terminal.lock();
    if let Some(ref term) = *terminal {
        Ok(term.selection_text())
    } else {
        Err("No terminal".to_string())
    }
}

/// Set selection
#[tauri::command]
pub fn selection_set(
    state: State<'_, VeltermState>,
    start_row: Option<usize>,
    start_col: Option<usize>,
    end_row: Option<usize>,
    end_col: Option<usize>,
    mode: String,
) -> Result<(), String> {
    let mut terminal = state.terminal.lock();
    if let Some(ref mut term) = *terminal {
        let start = match (start_row, start_col) {
            (Some(r), Some(c)) => Some(CellId { row: r, col: c }),
            _ => None,
        };
        let end = match (end_row, end_col) {
            (Some(r), Some(c)) => Some(CellId { row: r, col: c }),
            _ => None,
        };

        let selection_mode = match mode.as_str() {
            "block" => crate::terminal::SelectionMode::Block,
            "semantic" => crate::terminal::SelectionMode::Semantic,
            "search" => crate::terminal::SelectionMode::Search,
            _ => crate::terminal::SelectionMode::Normal,
        };

        term.selection_set(start, end, selection_mode);
        Ok(())
    } else {
        Err("No terminal".to_string())
    }
}

/// Clear selection
#[tauri::command]
pub fn selection_clear(state: State<'_, VeltermState>) -> Result<(), String> {
    let mut terminal = state.terminal.lock();
    if let Some(ref mut term) = *terminal {
        term.selection_clear();
        Ok(())
    } else {
        Err("No terminal".to_string())
    }
}