//! Terminal engine module
//!
//! Wraps alacritty_terminal with additional features:
//! - Damage tracking for efficient rendering
//! - Selection handling
//! - Scrollback buffer management
//! - Input mode management ( bracketed paste, mouse, etc.)

pub mod damage;
pub mod selection;
pub mod scrollback;
pub mod modes;

use std::sync::Arc;
use parking_lot::Mutex;
use alacritty_terminal::{
    Terminal, EventListeners, Term, Grid, Indexed, Renderer,
    vi_mode::ViMode,
};
use crate::ssh::Session as SshSession;

/// Terminal size
#[derive(Debug, Clone, Copy, Default)]
pub struct Size {
    pub cols: usize,
    pub rows: usize,
}

/// Cell attribute for damage tracking
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell {
    pub c: char,
    pub fg: Color,
    pub bg: Color,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
}

/// RGBA color representation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color(pub [u8; 4]);

impl Default for Color {
    fn default() -> Self {
        Color([0, 0, 0, 255])
    }
}

/// Damage region representing changed cells
#[derive(Debug, Clone, Default)]
pub struct DamageRegion {
    pub top: usize,
    pub left: usize,
    pub bottom: usize,
    pub right: usize,
}

impl DamageRegion {
    pub fn is_empty(&self) -> bool {
        self.top >= self.bottom || self.left >= self.right
    }

    pub fn extend(&mut self, row: usize, col: usize) {
        self.top = self.top.min(row);
        self.left = self.left.min(col);
        self.bottom = self.bottom.max(row + 1);
        self.right = self.right.max(col + 1);
    }

    pub fn clear(&mut self) {
        self.top = usize::MAX;
        self.left = usize::MAX;
        self.bottom = 0;
        self.right = 0;
    }
}

/// Selection mode
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionMode {
    Normal,
    Block,
    Semantic,
    Search,
}

/// Selection state
#[derive(Debug, Clone, Default)]
pub struct Selection {
    pub mode: SelectionMode,
    pub start: Option<CellId>,
    pub end: Option<CellId>,
    pub rect: bool,
}

impl Selection {
    pub fn is_empty(&self) -> bool {
        self.start.is_none() || self.end.is_none()
    }

    pub fn cells(&self) -> Vec<CellId> {
        let (start, end) = match (self.start, self.end) {
            (Some(s), Some(e)) => (s, e),
            _ => return vec![],
        };

        let min_row = start.row.min(end.row);
        let max_row = start.row.max(end.row);
        let min_col = start.col.min(end.col);
        let max_col = start.col.max(end.col);

        let mut cells = Vec::new();
        for row in min_row..=max_row {
            for col in min_col..=max_col {
                cells.push(CellId { row, col });
            }
        }
        cells
    }
}

/// Cell identifier
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CellId {
    pub row: usize,
    pub col: usize,
}

/// Input modes for the terminal
#[derive(Debug, Clone, Default)]
pub struct InputModes {
    pub bracketed_paste: bool,
    pub mouse_reporting: MouseMode,
    pub bracketed_paste_mode: bool,
    pub keypad_application: bool,
    pub cursor_application: bool,
    pub alternate_screen: bool,
    pub origin: bool,
    pub auto_wrap: bool,
    pub line_feed: bool,
    pub reverse_wrap: bool,
}

/// Mouse reporting mode
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseMode {
    None,
    ClickEvents,    // 9
    DragEvents,     // 1002
    MotionEvents,   // 1003
    FocusEvents,    // 1004
    SgrMouse,       // 1006
    UrxvtMouse,     // 1015
    SgrExtMouse,    // 1006;15
}

/// Scrollback buffer entry
#[derive(Debug, Clone)]
pub struct ScrollbackEntry {
    pub cells: Vec<Cell>,
    pub cols: usize,
}

/// Scrollback buffer
pub struct Scrollback {
    entries: Vec<ScrollbackEntry>,
    max_entries: usize,
}

impl Default for Scrollback {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            max_entries: 10000,
        }
    }
}

impl Scrollback {
    pub fn push(&mut self, cells: Vec<Cell>, cols: usize) {
        if self.entries.len() >= self.max_entries {
            self.entries.remove(0);
        }
        self.entries.push(ScrollbackEntry { cells, cols });
    }

    pub fn get(&self, index: usize) -> Option<&ScrollbackEntry> {
        self.entries.get(self.entries.len().saturating_sub(index + 1))
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

/// Main terminal wrapper
pub struct Terminal {
    inner: Term,
    damage: DamageRegion,
    selection: Selection,
    scrollback: Scrollback,
    modes: InputModes,
    size: Size,
    ssh_session: Option<Arc<Mutex<SshSession>>>,
}

impl Terminal {
    /// Create a new terminal with given size
    pub fn new(cols: usize, rows: usize) -> Self {
        let config = alacritty_terminal::config::Config::default();
        let size = Size { cols, rows };
        
        // Create a minimal event listener
        struct EmptyListeners;
        impl EventListeners for EmptyListeners {
            fn event(&mut self, _event: alacritty_terminal::event::Event) {}
        }

        let term = Term::new(size.cols, size.rows, &config, EmptyListeners, String::new());

        Self {
            inner: term,
            damage: DamageRegion::default(),
            selection: Selection::default(),
            scrollback: Scrollback::default(),
            modes: InputModes::default(),
            size,
            ssh_session: None,
        }
    }

    /// Resize terminal to new dimensions
    pub fn resize(&mut self, cols: usize, rows: usize) {
        self.size = Size { cols, rows };
        self.inner.resize(cols, rows);
        self.damage.clear();
        self.damage.extend(rows - 1, cols - 1);
    }

    /// Write data to the terminal (from SSH or local input)
    pub fn write(&mut self, data: &[u8]) {
        self.inner.write(data);
        // Mark all cells as damaged after input
        self.damage.extend(self.size.rows - 1, self.size.cols - 1);
    }

    /// Process a key event
    pub fn key_input(&mut self, key: KeyEvent) {
        let bytes = key_to_bytes(key);
        self.write(&bytes);
    }

    /// Process a mouse event
    pub fn mouse_input(&mut self, event: MouseEvent) {
        let bytes = mouse_to_bytes(event, &self.modes.mouse_reporting);
        self.write(&bytes);
    }

    /// Paste text into terminal
    pub fn paste(&mut self, text: &str) {
        if self.modes.bracketed_paste {
            self.write(b"\x1b[200~");
        }
        // Convert to bracketed paste safe bytes
        self.write(text.as_bytes());
        if self.modes.bracketed_paste {
            self.write(b"\x1b[201~");
        }
    }

    /// Get damaged region and clear it
    pub fn take_damage(&mut self) -> DamageRegion {
        let mut dmg = DamageRegion::default();
        std::mem::swap(&mut self.damage, &mut dmg);
        dmg
    }

    /// Get cell at position
    pub fn cell(&self, row: usize, col: usize) -> Option<Cell> {
        self.inner.grid().get(row, col).map(|cell| {
            let fg = Color(cell.fg.into());
            let bg = Color(cell.bg.into());
            Cell {
                c: cell.c,
                fg,
                bg,
                bold: cell.attrs.bold(),
                italic: cell.attrs.italic(),
                underline: cell.attrs.underline(),
            }
        })
    }

    /// Get all cells as flat array (for rendering)
    pub fn cells(&self) -> Vec<Cell> {
        let mut cells = Vec::with_capacity(self.size.cols * self.size.rows);
        for row in 0..self.size.rows {
            for col in 0..self.size.cols {
                if let Some(cell) = self.cell(row, col) {
                    cells.push(cell);
                }
            }
        }
        cells
    }

    /// Get selection text
    pub fn selection_text(&self) -> Option<String> {
        if self.selection.is_empty() {
            return None;
        }
        let cells = self.selection.cells();
        let mut text = String::new();
        let mut last_row = usize::MAX;

        for cell_id in cells {
            if cell_id.row != last_row {
                if last_row != usize::MAX {
                    text.push('\n');
                }
                last_row = cell_id.row;
            }
            if let Some(cell) = self.cell(cell_id.row, cell_id.col) {
                text.push(cell.c);
            }
        }
        Some(text)
    }

    /// Set selection
    pub fn selection_set(&mut self, start: Option<CellId>, end: Option<CellId>, mode: SelectionMode) {
        self.selection = Selection {
            mode,
            start,
            end,
            rect: false,
        };
    }

    /// Clear selection
    pub fn selection_clear(&mut self) {
        self.selection = Selection::default();
    }

    /// Set mouse mode
    pub fn set_mouse_mode(&mut self, mode: MouseMode) {
        self.modes.mouse_reporting = mode;
    }

    /// Enable bracketed paste
    pub fn set_bracketed_paste(&mut self, enabled: bool) {
        self.modes.bracketed_paste = enabled;
    }

    /// Get terminal size
    pub fn size(&self) -> Size {
        self.size
    }

    /// Get scrollback buffer
    pub fn scrollback(&self) -> &Scrollback {
        &self.scrollback
    }

    /// Get input modes
    pub fn modes(&self) -> &InputModes {
        &self.modes
    }
}

/// Key event for input
#[derive(Debug, Clone)]
pub struct KeyEvent {
    pub key: Key,
    pub modifiers: KeyModifiers,
    pub text: Option<String>,
}

/// Key types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Backspace,
    Enter,
    Tab,
    Escape,
    Up,
    Down,
    Left,
    Right,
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
    Char(char),
    Ctrl(char),
    Alt(char),
}

/// Key modifiers
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KeyModifiers {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub meta: bool,
}

/// Mouse event
#[derive(Debug, Clone)]
pub struct MouseEvent {
    pub button: MouseButton,
    pub action: MouseAction,
    pub x: u16,
    pub y: u16,
}

/// Mouse button
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Middle,
    Right,
    ScrollUp,
    ScrollDown,
    None,
}

/// Mouse action
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseAction {
    Press,
    Release,
    Drag,
}

/// Convert key event to terminal bytes
fn key_to_bytes(event: KeyEvent) -> Vec<u8> {
    match event.key {
        Key::Backspace => vec![0x7f],
        Key::Enter => vec![0x0d],
        Key::Tab => vec![0x09],
        Key::Escape => vec![0x1b],
        Key::Up => escape_sequence("A", &event.modifiers),
        Key::Down => escape_sequence("B", &event.modifiers),
        Key::Right => escape_sequence("C", &event.modifiers),
        Key::Left => escape_sequence("D", &event.modifiers),
        Key::Insert => escape_sequence("2", &event.modifiers),
        Key::Delete => escape_sequence("3", &event.modifiers),
        Key::Home => escape_sequence("H", &event.modifiers),
        Key::End => escape_sequence("F", &event.modifiers),
        Key::PageUp => escape_sequence("5", &event.modifiers),
        Key::PageDown => escape_sequence("6", &event.modifiers),
        Key::F1 => escape_sequence("P", &event.modifiers),
        Key::F2 => escape_sequence("Q", &event.modifiers),
        Key::F3 => escape_sequence("R", &event.modifiers),
        Key::F4 => escape_sequence("S", &event.modifiers),
        Key::F5 => escape_sequence("15~", &event.modifiers),
        Key::F6 => escape_sequence("17~", &event.modifiers),
        Key::F7 => escape_sequence("18~", &event.modifiers),
        Key::F8 => escape_sequence("19~", &event.modifiers),
        Key::F9 => escape_sequence("20~", &event.modifiers),
        Key::F10 => escape_sequence("21~", &event.modifiers),
        Key::F11 => escape_sequence("23~", &event.modifiers),
        Key::F12 => escape_sequence("24~", &event.modifiers),
        Key::Char(c) => char_to_bytes(c, &event.modifiers),
        Key::Ctrl(c) => vec![c as u8 & 0x1f],
        Key::Alt(c) => {
            let mut bytes = vec![0x1b];
            bytes.extend(char_to_bytes(c, &event.modifiers));
            bytes
        }
    }
}

fn escape_sequence(suffix: &str, mods: &KeyModifiers) -> Vec<u8> {
    if mods.shift || mods.ctrl || mods.alt {
        vec![]
    } else {
        format!("\x1b[{}", suffix).into_bytes()
    }
}

fn char_to_bytes(c: char, mods: &KeyModifiers) -> Vec<u8> {
    if mods.ctrl {
        vec![(c as u8 & 0x1f) | 0x40]
    } else {
        c.to_string().into_bytes()
    }
}

/// Convert mouse event to terminal bytes
fn mouse_to_bytes(event: MouseEvent, mode: &MouseMode) -> Vec<u8> {
    match mode {
        MouseMode::None => vec![],
        MouseMode::SgrMouse => sgr_mouse_bytes(event),
        MouseMode::UrxvtMouse => urxvt_mouse_bytes(event),
        _ => xterm_mouse_bytes(event),
    }
}

fn xterm_mouse_bytes(event: MouseEvent) -> Vec<u8> {
    let (btn, modifiers) = match event.button {
        MouseButton::Left => (0, 0),
        MouseButton::Middle => (1, 0),
        MouseButton::Right => (2, 0),
        MouseButton::ScrollUp => (4, 0),
        MouseButton::ScrollDown => (5, 0),
        MouseButton::None => (3, 0),
    };

    let action_mod = match event.action {
        MouseAction::Press => 0,
        MouseAction::Release => 3,
        MouseAction::Drag => 32,
    };

    let x = (event.x + 1).min(255) as u8;
    let y = (event.y + 1).min(255) as u8;

    format!("\x1b[M{}{}{}", (btn + action_mod + modifiers) as char, x as char, y as char).into_bytes()
}

fn sgr_mouse_bytes(event: MouseEvent) -> Vec<u8> {
    let (btn, modifiers) = match (event.button, event.action) {
        (MouseButton::Left, MouseAction::Press) => ("0", ""),
        (MouseButton::Left, MouseAction::Drag) => ("0", "32;"),
        (MouseButton::Middle, MouseAction::Press) => ("1", ""),
        (MouseButton::Right, MouseAction::Press) => ("2", ""),
        (MouseButton::ScrollUp, MouseAction::Press) => ("64", ""),
        (MouseButton::ScrollDown, MouseAction::Press) => ("65", ""),
        (MouseButton::None, MouseAction::Release) => ("3", ""),
        _ => ("0", ""),
    };

    format!("\x1b[<{};{};{}M", btn, event.x + 1, event.y + 1).into_bytes()
}

fn urxvt_mouse_bytes(event: MouseEvent) -> Vec<u8> {
    let btn = match event.button {
        MouseButton::Left => 4,
        MouseButton::Middle => 8,
        MouseButton::Right => 16,
        MouseButton::ScrollUp => 96,
        MouseButton::ScrollDown => 112,
        MouseButton::None => 0,
    };

    let x = (event.x + 33).min(255) as u8;
    let y = (event.y + 33).min(255) as u8;

    vec![0x1b, 0x5d, 0x3b, btn as u8, x, y + 0x80]
}