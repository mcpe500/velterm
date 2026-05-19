//! Damage tracking module
//!
//! Tracks which cells have changed since last render

use super::{Size, Cell, Color};

/// Sparse damage map for efficient tracking
#[derive(Debug, Clone, Default)]
pub struct DamageMap {
    rows: Vec<DamageRow>,
    width: usize,
    height: usize,
}

#[derive(Debug, Clone, Default)]
struct DamageRow {
    cols: Vec<bool>,
}

impl DamageMap {
    /// Create new damage map for given size
    pub fn new(cols: usize, rows: usize) -> Self {
        let rows = (0..rows)
            .map(|_| DamageRow {
                cols: vec![false; cols],
            })
            .collect();
        Self {
            rows,
            width: cols,
            height: rows,
        }
    }

    /// Mark cell as damaged
    pub fn mark(&mut self, row: usize, col: usize) {
        if row < self.height && col < self.width {
            self.rows[row].cols[col] = true;
        }
    }

    /// Mark region as damaged
    pub fn mark_region(&mut self, top: usize, left: usize, bottom: usize, right: usize) {
        for row in top..=bottom.min(self.height.saturating_sub(1)) {
            for col in left..=right.min(self.width.saturating_sub(1)) {
                self.mark(row, col);
            }
        }
    }

    /// Check if cell is damaged
    pub fn is_damaged(&self, row: usize, col: usize) -> bool {
        self.rows.get(row).map(|r| r.cols.get(col).copied().unwrap_or(false)).unwrap_or(false)
    }

    /// Get all damaged cells as region
    pub fn damage_region(&self) -> Option<(usize, usize, usize, usize)> {
        let mut top = self.height;
        let mut left = self.width;
        let mut bottom = 0;
        let mut right = 0;

        for (row, dr) in self.rows.iter().enumerate() {
            for (col, damaged) in dr.cols.iter().enumerate() {
                if *damaged {
                    top = top.min(row);
                    left = left.min(col);
                    bottom = bottom.max(row);
                    right = right.max(col);
                }
            }
        }

        if top <= bottom && left <= right {
            Some((top, left, bottom, right))
        } else {
            None
        }
    }

    /// Clear all damage
    pub fn clear(&mut self) {
        for row in &mut self.rows {
            for col in &mut row.cols {
                *col = false;
            }
        }
    }

    /// Resize damage map
    pub fn resize(&mut self, cols: usize, rows: usize) {
        self.width = cols;
        self.height = rows;
        self.rows = (0..rows)
            .map(|_| DamageRow {
                cols: vec![false; cols],
            })
            .collect();
    }
}

/// Compare two cell states to determine if damage occurred
pub fn cell_damage(old: &Option<Cell>, new: &Cell) -> bool {
    match old {
        Some(old_cell) => {
            old_cell.c != new.c
                || old_cell.fg != new.fg
                || old_cell.bg != new.bg
                || old_cell.bold != new.bold
                || old_cell.italic != new.italic
                || old_cell.underline != new.underline
        }
        None => true,
    }
}