//! Glyph caching for efficient rendering

use std::collections::HashMap;
use parking_lot::Mutex;
use std::sync::Arc;

use super::font::{Font, Glyph};

/// Cache entry for a glyph
#[derive(Debug, Clone)]
struct CacheEntry {
    glyph: Glyph,
    last_access: u64,
}

/// LRU glyph cache
pub struct GlyphCache {
    cache: HashMap<char, CacheEntry>,
    max_entries: usize,
    access_counter: u64,
    font: Arc<Mutex<Font>>,
}

impl GlyphCache {
    /// Create new glyph cache with max entries
    pub fn new(max_entries: usize) -> Self {
        Self {
            cache: HashMap::new(),
            max_entries,
            access_counter: 0,
            font: Arc::new(Mutex::new(Font::new())),
        }
    }

    /// Create with specific font
    pub fn with_font(max_entries: usize, font: Font) -> Self {
        Self {
            cache: HashMap::new(),
            max_entries,
            access_counter: 0,
            font: Arc::new(Mutex::new(font)),
        }
    }

    /// Get glyph from cache or load from font
    pub fn get_glyph(&mut self, codepoint: char, font: &Font) -> Option<&Glyph> {
        self.access_counter += 1;

        // Check cache
        if let Some(entry) = self.cache.get(&codepoint) {
            let entry = entry.clone();
            self.cache.insert(codepoint, CacheEntry {
                glyph: entry.glyph,
                last_access: self.access_counter,
            });
            return self.cache.get(&codepoint).map(|e| &e.glyph);
        }

        // Not in cache, get from font
        if let Some(glyph) = font.get_glyph(codepoint) {
            // Evict if necessary
            if self.cache.len() >= self.max_entries {
                self.evict_lru();
            }

            let entry = CacheEntry {
                glyph: glyph.clone(),
                last_access: self.access_counter,
            };
            self.cache.insert(codepoint, entry);
            return self.cache.get(&codepoint).map(|e| &e.glyph);
        }

        None
    }

    /// Evict least recently used entry
    fn evict_lru(&mut self) {
        if let Some((lru_char, _)) = self.cache
            .iter()
            .min_by_key(|(_, entry)| entry.last_access)
            .map(|(k, v)| (*k, v.clone()))
        {
            self.cache.remove(&lru_char);
        }
    }

    /// Clear cache
    pub fn clear(&mut self) {
        self.cache.clear();
        self.access_counter = 0;
    }

    /// Get cache size
    pub fn len(&self) -> usize {
        self.cache.len()
    }

    /// Check if cache is empty
    pub fn is_empty(&self) -> bool {
        self.cache.is_empty()
    }

    /// Get max entries
    pub fn max_entries(&self) -> usize {
        self.max_entries
    }

    /// Set max entries and evict if necessary
    pub fn set_max_entries(&mut self, max: usize) {
        self.max_entries = max;
        while self.cache.len() > max {
            self.evict_lru();
        }
    }

    /// Preload common glyphs
    pub fn preload_common(&mut self, codepoints: &[char], font: &Font) {
        for cp in codepoints {
            if let Some(glyph) = font.get_glyph(*cp) {
                if self.cache.len() >= self.max_entries {
                    self.evict_lru();
                }
                self.cache.insert(*cp, CacheEntry {
                    glyph: glyph.clone(),
                    last_access: self.access_counter,
                });
            }
        }
    }

    /// Get all cached codepoints
    pub fn cached_codepoints(&self) -> Vec<char> {
        self.cache.keys().copied().collect()
    }
}

impl Default for GlyphCache {
    fn default() -> Self {
        Self::new(512)
    }
}

/// Shared glyph cache for use across render tasks
pub type SharedGlyphCache = Arc<Mutex<GlyphCache>>;

/// Create shared glyph cache
pub fn create_shared_cache(max_entries: usize) -> SharedGlyphCache {
    Arc::new(Mutex::new(GlyphCache::new(max_entries)))
}