//! Scrollback buffer management

use super::{Cell, Color, ScrollbackEntry};

/// Circular buffer implementation for scrollback
pub struct CircularBuffer<T> {
    buffer: Vec<T>,
    capacity: usize,
    write_index: usize,
    count: usize,
}

impl<T: Clone> CircularBuffer<T> {
    /// Create new circular buffer with given capacity
    pub fn new(capacity: usize, default: T) -> Self {
        let buffer = vec![default; capacity];
        Self {
            buffer,
            capacity,
            write_index: 0,
            count: 0,
        }
    }

    /// Push element to buffer (overwrites oldest if full)
    pub fn push(&mut self, item: T) {
        self.buffer[self.write_index] = item;
        self.write_index = (self.write_index + 1) % self.capacity;
        self.count = self.count.min(self.capacity);
    }

    /// Get element at logical index (0 = oldest)
    pub fn get(&self, index: usize) -> Option<&T> {
        if index >= self.count {
            return None;
        }
        let start = if self.count < self.capacity {
            0
        } else {
            self.write_index
        };
        let actual_index = (start + index) % self.capacity;
        Some(&self.buffer[actual_index])
    }

    /// Get element relative to end (-1 = newest)
    pub fn get_from_end(&self, index: usize) -> Option<&T> {
        if index >= self.count {
            return None;
        }
        let actual_index = if self.count < self.capacity {
            self.count - 1 - index
        } else {
            (self.write_index + self.capacity - 1 - index) % self.capacity
        };
        Some(&self.buffer[actual_index])
    }

    /// Get number of elements
    pub fn len(&self) -> usize {
        self.count
    }

    /// Check if buffer is empty
    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// Get capacity
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Clear buffer
    pub fn clear(&mut self) {
        self.write_index = 0;
        self.count = 0;
    }
}

/// Scrollback line with metadata
#[derive(Debug, Clone)]
pub struct ScrollbackLine {
    pub cells: Vec<Cell>,
    pub cols: usize,
    pub timestamp: u64, // Unix timestamp in ms
}

impl Default for ScrollbackLine {
    fn default() -> Self {
        Self {
            cells: Vec::new(),
            cols: 0,
            timestamp: 0,
        }
    }
}

impl ScrollbackLine {
    /// Create new scrollback line
    pub fn new(cells: Vec<Cell>, cols: usize) -> Self {
        Self {
            cells,
            cols,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as u64,
        }
    }
}

/// Scrollback iterator
pub struct ScrollbackIter<'a> {
    buffer: &'a [ScrollbackEntry],
    index: usize,
}

impl<'a> Iterator for ScrollbackIter<'a> {
    type Item = &'a ScrollbackEntry;

    fn next(&mut self) -> Option<Self::Item> {
        if self.index < self.buffer.len() {
            let entry = &self.buffer[self.index];
            self.index += 1;
            // Reverse order: newest first
            Some(&self.buffer[self.buffer.len() - self.index])
        } else {
            None
        }
    }
}