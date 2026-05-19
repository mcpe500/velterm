//! Selection handling module

use super::{CellId, Selection, SelectionMode};

/// Semantic word boundaries for selection
pub fn semantic_boundary(text: &[char]) -> bool {
    if text.is_empty() {
        return false;
    }
    let c = text[0];
    c.is_whitespace() || c == '/' || c == '.' || c == '-' || c == '_'
}

/// Find semantic word boundaries
pub fn semantic_word_bounds(content: &[char], pos: usize) -> (usize, usize) {
    let start = content[..pos]
        .iter()
        .rposition(|c| semantic_boundary(&[*c]))
        .map(|i| i + 1)
        .unwrap_or(0);

    let end = content[pos..]
        .iter()
        .position(|c| semantic_boundary(&[*c]))
        .map(|i| pos + i)
        .unwrap_or(content.len());

    (start, end)
}

/// Bracket matching for code selection
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BracketType {
    Round,     // ()
    Square,    // []
    Curly,     // {}
    Angle,     // <>
}

impl BracketType {
    pub fn open(&self) -> char {
        match self {
            BracketType::Round => '(',
            BracketType::Square => '[',
            BracketType::Curly => '{',
            BracketType::Angle => '<',
        }
    }

    pub fn close(&self) -> char {
        match self {
            BracketType::Round => ')',
            BracketType::Square => ']',
            BracketType::Curly => '}',
            BracketType::Angle => '>',
        }
    }

    pub fn from_char(c: char) -> Option<Self> {
        match c {
            '(' | ')' => Some(BracketType::Round),
            '[' | ']' => Some(BracketType::Square),
            '{' | '}' => Some(BracketType::Curly),
            '<' | '>' => Some(BracketType::Angle),
            _ => None,
        }
    }
}

/// Find matching bracket position
pub fn find_matching_bracket(content: &[char], pos: usize) -> Option<usize> {
    let current = content.get(pos)?;
    let bracket = BracketType::from_char(*current)?;

    let is_open = *current == bracket.open();
    let target = if is_open { bracket.close() } else { bracket.open() };

    let dir: i32 = if is_open { 1 } else { -1 };
    let mut depth = 1i32;
    let mut cur = pos as i32 + dir;

    while cur >= 0 && (cur as usize) < content.len() {
        if content[cur as usize] == bracket.open() {
            depth += 1;
        } else if content[cur as usize] == target {
            depth -= 1;
            if depth == 0 {
                return Some(cur as usize);
            }
        }
        cur += dir;
    }
    None
}

/// Selection with semantic awareness
pub fn expand_selection(selection: &Selection, content: &[char], start: CellId, end: CellId) -> Selection {
    match selection.mode {
        SelectionMode::Normal => {
            // For normal mode, just use the raw selection
            Selection {
                start: Some(start),
                end: Some(end),
                ..*selection
            }
        }
        SelectionMode::Semantic => {
            // Expand to semantic word boundaries
            let line_content: Vec<char> = content
                [start.row * content.len()..end.row * content.len()]
                .to_vec();
            let (word_start, word_end) = semantic_word_bounds(&line_content, start.col);
            let new_start = CellId { row: start.row, col: word_start };
            let new_end = CellId { row: end.row, col: word_end.min(line_content.len().saturating_sub(1)) };
            Selection {
                start: Some(new_start),
                end: Some(new_end),
                ..*selection
            }
        }
        SelectionMode::Block => *selection,
        SelectionMode::Search => *selection,
    }
}