//! Phext Store - In-memory hashmap-based phext document management
//!
//! This module provides the core data structures for loading and navigating
//! phext documents using a coordinate-indexed hashmap for efficient access.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::RwLock;
use std::cmp::Ordering;

use thiserror::Error;
use xxhash_rust::xxh3::xxh3_64;

/// Phext delimiter constants (ASCII control codes)
pub mod delimiters {
    pub const SCROLL: char = '\x17';     // ETB - 2D
    pub const SECTION: char = '\x18';    // CAN - 3D
    pub const CHAPTER: char = '\x19';    // EM - 4D
    pub const BOOK: char = '\x1A';       // SUB - 5D
    pub const VOLUME: char = '\x1C';     // FS - 6D
    pub const COLLECTION: char = '\x1D'; // GS - 7D
    pub const SERIES: char = '\x1E';     // RS - 8D
    pub const SHELF: char = '\x1F';      // US - 9D
    pub const LIBRARY: char = '\x01';    // SOH - 10D
}

/// Phext coordinate structure (11 dimensions, but we use 9 for navigation)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Coordinate {
    pub library: u8,
    pub shelf: u8,
    pub series: u8,
    pub collection: u8,
    pub volume: u8,
    pub book: u8,
    pub chapter: u8,
    pub section: u8,
    pub scroll: u8,
}

impl Coordinate {
    pub fn origin() -> Self {
        Self {
            library: 1, shelf: 1, series: 1,
            collection: 1, volume: 1, book: 1,
            chapter: 1, section: 1, scroll: 1,
        }
    }
    
    /// Parse coordinate from string like "1.2.3/4.5.6/7.8.9"
    pub fn parse(s: &str) -> Self {
        let mut coord = Self::origin();
        
        let parts: Vec<&str> = s.split('/').collect();
        if parts.len() >= 3 {
            // Outer: library.shelf.series
            let outer: Vec<&str> = parts[0].split('.').collect();
            if outer.len() >= 3 {
                coord.library = outer[0].parse().unwrap_or(1).max(1);
                coord.shelf = outer[1].parse().unwrap_or(1).max(1);
                coord.series = outer[2].parse().unwrap_or(1).max(1);
            }
            
            // Middle: collection.volume.book
            let middle: Vec<&str> = parts[1].split('.').collect();
            if middle.len() >= 3 {
                coord.collection = middle[0].parse().unwrap_or(1).max(1);
                coord.volume = middle[1].parse().unwrap_or(1).max(1);
                coord.book = middle[2].parse().unwrap_or(1).max(1);
            }
            
            // Inner: chapter.section.scroll
            let inner: Vec<&str> = parts[2].split('.').collect();
            if inner.len() >= 3 {
                coord.chapter = inner[0].parse().unwrap_or(1).max(1);
                coord.section = inner[1].parse().unwrap_or(1).max(1);
                coord.scroll = inner[2].parse().unwrap_or(1).max(1);
            }
        }
        
        coord
    }
    
    /// Convert to string format
    pub fn to_string(&self) -> String {
        format!("{}.{}.{}/{}.{}.{}/{}.{}.{}",
            self.library, self.shelf, self.series,
            self.collection, self.volume, self.book,
            self.chapter, self.section, self.scroll
        )
    }
}

impl Ord for Coordinate {
    fn cmp(&self, other: &Self) -> Ordering {
        // Compare from outer to inner dimensions
        self.library.cmp(&other.library)
            .then(self.shelf.cmp(&other.shelf))
            .then(self.series.cmp(&other.series))
            .then(self.collection.cmp(&other.collection))
            .then(self.volume.cmp(&other.volume))
            .then(self.book.cmp(&other.book))
            .then(self.chapter.cmp(&other.chapter))
            .then(self.section.cmp(&other.section))
            .then(self.scroll.cmp(&other.scroll))
    }
}

impl PartialOrd for Coordinate {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Errors that can occur during phext store operations
#[derive(Error, Debug)]
pub enum StoreError {
    #[error("Phext not loaded: {0}")]
    NotLoaded(String),
    
    #[error("Invalid coordinate: {0}")]
    InvalidCoordinate(String),
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Lock poisoned")]
    LockPoisoned,
    
    #[error("Coordinate not found: {0}")]
    CoordinateNotFound(String),
}

/// A scroll entry in the hashmap - contains content and metadata
#[derive(Debug, Clone)]
pub struct ScrollEntry {
    pub content: String,
    pub checksum: u64,
    pub byte_offset: usize,
    pub byte_length: usize,
}

impl ScrollEntry {
    pub fn new(content: String, byte_offset: usize) -> Self {
        let checksum = xxh3_64(content.as_bytes());
        let byte_length = content.len();
        Self {
            content,
            checksum,
            byte_offset,
            byte_length,
        }
    }
    
    pub fn empty() -> Self {
        Self {
            content: String::new(),
            checksum: 0,
            byte_offset: 0,
            byte_length: 0,
        }
    }
}

/// A loaded phext document with coordinate-indexed hashmap
#[derive(Debug)]
pub struct LoadedPhext {
    /// Original file path (if loaded from disk)
    pub path: Option<PathBuf>,
    
    /// Raw phext content
    pub raw: String,
    
    /// Coordinate -> ScrollEntry hashmap for O(1) access
    pub scrolls: HashMap<String, ScrollEntry>,
    
    /// Whether the document has been modified since load
    pub dirty: bool,
    
    /// File-level checksum
    pub checksum: u64,
}

impl LoadedPhext {
    /// Create a new LoadedPhext from raw content
    pub fn from_content(content: String, path: Option<PathBuf>) -> Self {
        let checksum = xxh3_64(content.as_bytes());
        let scrolls = Self::build_hashmap(&content);
        
        Self {
            path,
            raw: content,
            scrolls,
            dirty: false,
            checksum,
        }
    }
    
    /// Build the coordinate hashmap from raw phext content
    fn build_hashmap(content: &str) -> HashMap<String, ScrollEntry> {
        let mut map = HashMap::new();
        
        // Parse phext using delimiter hierarchy
        let mut coord = Coordinate::origin();
        let mut current_scroll = String::new();
        let mut byte_offset = 0;
        
        for ch in content.chars() {
            match ch {
                delimiters::LIBRARY => {
                    // Save current scroll before moving
                    if !current_scroll.is_empty() || map.is_empty() {
                        let coord_str = coord.to_string();
                        map.insert(coord_str, ScrollEntry::new(current_scroll.clone(), byte_offset));
                        current_scroll.clear();
                    }
                    coord.library += 1;
                    coord.shelf = 1;
                    coord.series = 1;
                    coord.collection = 1;
                    coord.volume = 1;
                    coord.book = 1;
                    coord.chapter = 1;
                    coord.section = 1;
                    coord.scroll = 1;
                    byte_offset = 0;
                }
                delimiters::SHELF => {
                    if !current_scroll.is_empty() {
                        let coord_str = coord.to_string();
                        map.insert(coord_str, ScrollEntry::new(current_scroll.clone(), byte_offset));
                        current_scroll.clear();
                    }
                    coord.shelf += 1;
                    coord.series = 1;
                    coord.collection = 1;
                    coord.volume = 1;
                    coord.book = 1;
                    coord.chapter = 1;
                    coord.section = 1;
                    coord.scroll = 1;
                }
                delimiters::SERIES => {
                    if !current_scroll.is_empty() {
                        let coord_str = coord.to_string();
                        map.insert(coord_str, ScrollEntry::new(current_scroll.clone(), byte_offset));
                        current_scroll.clear();
                    }
                    coord.series += 1;
                    coord.collection = 1;
                    coord.volume = 1;
                    coord.book = 1;
                    coord.chapter = 1;
                    coord.section = 1;
                    coord.scroll = 1;
                }
                delimiters::COLLECTION => {
                    if !current_scroll.is_empty() {
                        let coord_str = coord.to_string();
                        map.insert(coord_str, ScrollEntry::new(current_scroll.clone(), byte_offset));
                        current_scroll.clear();
                    }
                    coord.collection += 1;
                    coord.volume = 1;
                    coord.book = 1;
                    coord.chapter = 1;
                    coord.section = 1;
                    coord.scroll = 1;
                }
                delimiters::VOLUME => {
                    if !current_scroll.is_empty() {
                        let coord_str = coord.to_string();
                        map.insert(coord_str, ScrollEntry::new(current_scroll.clone(), byte_offset));
                        current_scroll.clear();
                    }
                    coord.volume += 1;
                    coord.book = 1;
                    coord.chapter = 1;
                    coord.section = 1;
                    coord.scroll = 1;
                }
                delimiters::BOOK => {
                    if !current_scroll.is_empty() {
                        let coord_str = coord.to_string();
                        map.insert(coord_str, ScrollEntry::new(current_scroll.clone(), byte_offset));
                        current_scroll.clear();
                    }
                    coord.book += 1;
                    coord.chapter = 1;
                    coord.section = 1;
                    coord.scroll = 1;
                }
                delimiters::CHAPTER => {
                    if !current_scroll.is_empty() {
                        let coord_str = coord.to_string();
                        map.insert(coord_str, ScrollEntry::new(current_scroll.clone(), byte_offset));
                        current_scroll.clear();
                    }
                    coord.chapter += 1;
                    coord.section = 1;
                    coord.scroll = 1;
                }
                delimiters::SECTION => {
                    if !current_scroll.is_empty() {
                        let coord_str = coord.to_string();
                        map.insert(coord_str, ScrollEntry::new(current_scroll.clone(), byte_offset));
                        current_scroll.clear();
                    }
                    coord.section += 1;
                    coord.scroll = 1;
                }
                delimiters::SCROLL => {
                    if !current_scroll.is_empty() {
                        let coord_str = coord.to_string();
                        map.insert(coord_str, ScrollEntry::new(current_scroll.clone(), byte_offset));
                        current_scroll.clear();
                    }
                    coord.scroll += 1;
                }
                _ => {
                    current_scroll.push(ch);
                }
            }
        }
        
        // Don't forget the last scroll
        if !current_scroll.is_empty() || map.is_empty() {
            let coord_str = coord.to_string();
            map.insert(coord_str, ScrollEntry::new(current_scroll, byte_offset));
        }
        
        // Ensure origin exists
        let origin = "1.1.1/1.1.1/1.1.1".to_string();
        if !map.contains_key(&origin) && map.is_empty() {
            map.insert(origin, ScrollEntry::new(content.to_string(), 0));
        }
        
        map
    }
    
    /// Rebuild the raw content from the hashmap
    pub fn rebuild_raw(&mut self) {
        // Collect all coordinates and sort them
        let mut coords: Vec<_> = self.scrolls.keys().cloned().collect();
        coords.sort_by(|a, b| {
            let ca = Coordinate::parse(a);
            let cb = Coordinate::parse(b);
            ca.cmp(&cb)
        });
        
        // Rebuild with proper delimiters
        let mut result = String::new();
        let mut last_coord = Coordinate::origin();
        let mut first = true;
        
        for coord_str in coords {
            if let Some(entry) = self.scrolls.get(&coord_str) {
                let coord = Coordinate::parse(&coord_str);
                
                if !first {
                    // Insert delimiters based on which dimensions changed
                    if coord.library != last_coord.library {
                        result.push(delimiters::LIBRARY);
                    } else if coord.shelf != last_coord.shelf {
                        result.push(delimiters::SHELF);
                    } else if coord.series != last_coord.series {
                        result.push(delimiters::SERIES);
                    } else if coord.collection != last_coord.collection {
                        result.push(delimiters::COLLECTION);
                    } else if coord.volume != last_coord.volume {
                        result.push(delimiters::VOLUME);
                    } else if coord.book != last_coord.book {
                        result.push(delimiters::BOOK);
                    } else if coord.chapter != last_coord.chapter {
                        result.push(delimiters::CHAPTER);
                    } else if coord.section != last_coord.section {
                        result.push(delimiters::SECTION);
                    } else if coord.scroll != last_coord.scroll {
                        result.push(delimiters::SCROLL);
                    }
                }
                
                result.push_str(&entry.content);
                last_coord = coord;
                first = false;
            }
        }
        
        self.raw = result;
        self.checksum = xxh3_64(self.raw.as_bytes());
    }
    
    /// Get scroll content at a coordinate
    pub fn select(&self, coord: &str) -> Option<&ScrollEntry> {
        // Try direct lookup first
        if let Some(entry) = self.scrolls.get(coord) {
            return Some(entry);
        }
        
        // Try normalized coordinate
        let normalized = Coordinate::parse(coord);
        let coord_str = normalized.to_string();
        self.scrolls.get(&coord_str)
    }
    
    /// Insert/append content at a coordinate
    pub fn insert(&mut self, coord: &str, content: &str) {
        let normalized = Coordinate::parse(coord);
        let coord_str = normalized.to_string();
        
        if let Some(entry) = self.scrolls.get_mut(&coord_str) {
            // Append to existing
            entry.content.push_str(content);
            entry.checksum = xxh3_64(entry.content.as_bytes());
            entry.byte_length = entry.content.len();
        } else {
            // Create new entry
            self.scrolls.insert(coord_str, ScrollEntry::new(content.to_string(), 0));
        }
        
        self.dirty = true;
    }
    
    /// Update/replace content at a coordinate
    pub fn update(&mut self, coord: &str, content: &str) {
        let normalized = Coordinate::parse(coord);
        let coord_str = normalized.to_string();
        
        self.scrolls.insert(coord_str, ScrollEntry::new(content.to_string(), 0));
        self.dirty = true;
    }
    
    /// Delete content at a coordinate
    pub fn delete(&mut self, coord: &str) -> bool {
        let normalized = Coordinate::parse(coord);
        let coord_str = normalized.to_string();
        
        let existed = self.scrolls.remove(&coord_str).is_some();
        if existed {
            self.dirty = true;
        }
        existed
    }
    
    /// Get table of contents - all coordinates with metadata
    pub fn toc(&self) -> Vec<(String, usize, u64)> {
        let mut result: Vec<_> = self.scrolls
            .iter()
            .map(|(coord, entry)| (coord.clone(), entry.byte_length, entry.checksum))
            .collect();
        
        // Sort by coordinate
        result.sort_by(|a, b| {
            let ca = Coordinate::parse(&a.0);
            let cb = Coordinate::parse(&b.0);
            ca.cmp(&cb)
        });
        
        result
    }
    
    /// Get hierarchical checksum map (delta)
    pub fn delta(&self) -> HashMap<String, u64> {
        let mut result = HashMap::new();
        
        // Individual scroll checksums
        for (coord, entry) in &self.scrolls {
            result.insert(coord.clone(), entry.checksum);
        }
        
        // File-level checksum
        result.insert("__file__".to_string(), self.checksum);
        
        result
    }
    
    /// Save to disk if path is set
    pub fn save(&mut self) -> Result<(), StoreError> {
        if let Some(path) = &self.path {
            self.rebuild_raw();
            fs::write(path, &self.raw)?;
            self.dirty = false;
        }
        Ok(())
    }
}

/// Thread-safe phext document store
pub struct PhextStore {
    /// Named phext documents
    documents: RwLock<HashMap<String, LoadedPhext>>,
    
    /// Default document name
    default: RwLock<Option<String>>,
}

impl PhextStore {
    pub fn new() -> Self {
        Self {
            documents: RwLock::new(HashMap::new()),
            default: RwLock::new(None),
        }
    }
    
    /// Load a phext from file
    pub fn load(&self, name: &str, path: &Path) -> Result<(), StoreError> {
        let content = fs::read_to_string(path)?;
        let phext = LoadedPhext::from_content(content, Some(path.to_path_buf()));
        
        let mut docs = self.documents.write().map_err(|_| StoreError::LockPoisoned)?;
        docs.insert(name.to_string(), phext);
        
        // Set as default if first load
        let mut default = self.default.write().map_err(|_| StoreError::LockPoisoned)?;
        if default.is_none() {
            *default = Some(name.to_string());
        }
        
        Ok(())
    }
    
    /// Load a phext from content string
    pub fn load_content(&self, name: &str, content: String) -> Result<(), StoreError> {
        let phext = LoadedPhext::from_content(content, None);
        
        let mut docs = self.documents.write().map_err(|_| StoreError::LockPoisoned)?;
        docs.insert(name.to_string(), phext);
        
        let mut default = self.default.write().map_err(|_| StoreError::LockPoisoned)?;
        if default.is_none() {
            *default = Some(name.to_string());
        }
        
        Ok(())
    }
    
    /// Create an empty phext
    pub fn create(&self, name: &str) -> Result<(), StoreError> {
        let phext = LoadedPhext::from_content(String::new(), None);
        
        let mut docs = self.documents.write().map_err(|_| StoreError::LockPoisoned)?;
        docs.insert(name.to_string(), phext);
        
        let mut default = self.default.write().map_err(|_| StoreError::LockPoisoned)?;
        if default.is_none() {
            *default = Some(name.to_string());
        }
        
        Ok(())
    }
    
    /// Unload a phext from memory
    pub fn unload(&self, name: &str) -> Result<bool, StoreError> {
        let mut docs = self.documents.write().map_err(|_| StoreError::LockPoisoned)?;
        let existed = docs.remove(name).is_some();
        
        // Clear default if it was the unloaded document
        if existed {
            let mut default = self.default.write().map_err(|_| StoreError::LockPoisoned)?;
            if default.as_ref() == Some(&name.to_string()) {
                *default = docs.keys().next().cloned();
            }
        }
        
        Ok(existed)
    }
    
    /// Set the default phext
    pub fn set_default(&self, name: &str) -> Result<(), StoreError> {
        let docs = self.documents.read().map_err(|_| StoreError::LockPoisoned)?;
        if !docs.contains_key(name) {
            return Err(StoreError::NotLoaded(name.to_string()));
        }
        
        let mut default = self.default.write().map_err(|_| StoreError::LockPoisoned)?;
        *default = Some(name.to_string());
        
        Ok(())
    }
    
    /// Get the default phext name
    pub fn get_default(&self) -> Result<Option<String>, StoreError> {
        let default = self.default.read().map_err(|_| StoreError::LockPoisoned)?;
        Ok(default.clone())
    }
    
    /// Resolve phext name (use default if None)
    fn resolve_name(&self, name: Option<&str>) -> Result<String, StoreError> {
        match name {
            Some(n) => Ok(n.to_string()),
            None => {
                let default = self.default.read().map_err(|_| StoreError::LockPoisoned)?;
                default.clone().ok_or_else(|| StoreError::NotLoaded("no default phext".to_string()))
            }
        }
    }
    
    /// Select content at coordinate
    pub fn select(&self, phext: Option<&str>, coord: &str) -> Result<Option<ScrollEntry>, StoreError> {
        let name = self.resolve_name(phext)?;
        let docs = self.documents.read().map_err(|_| StoreError::LockPoisoned)?;
        
        let doc = docs.get(&name).ok_or_else(|| StoreError::NotLoaded(name.clone()))?;
        Ok(doc.select(coord).cloned())
    }
    
    /// Insert content at coordinate
    pub fn insert(&self, phext: Option<&str>, coord: &str, content: &str) -> Result<(), StoreError> {
        let name = self.resolve_name(phext)?;
        let mut docs = self.documents.write().map_err(|_| StoreError::LockPoisoned)?;
        
        let doc = docs.get_mut(&name).ok_or_else(|| StoreError::NotLoaded(name.clone()))?;
        doc.insert(coord, content);
        Ok(())
    }
    
    /// Update content at coordinate
    pub fn update(&self, phext: Option<&str>, coord: &str, content: &str) -> Result<(), StoreError> {
        let name = self.resolve_name(phext)?;
        let mut docs = self.documents.write().map_err(|_| StoreError::LockPoisoned)?;
        
        let doc = docs.get_mut(&name).ok_or_else(|| StoreError::NotLoaded(name.clone()))?;
        doc.update(coord, content);
        Ok(())
    }
    
    /// Delete content at coordinate
    pub fn delete(&self, phext: Option<&str>, coord: &str) -> Result<bool, StoreError> {
        let name = self.resolve_name(phext)?;
        let mut docs = self.documents.write().map_err(|_| StoreError::LockPoisoned)?;
        
        let doc = docs.get_mut(&name).ok_or_else(|| StoreError::NotLoaded(name.clone()))?;
        Ok(doc.delete(coord))
    }
    
    /// Get table of contents
    pub fn toc(&self, phext: Option<&str>) -> Result<Vec<(String, usize, u64)>, StoreError> {
        let name = self.resolve_name(phext)?;
        let docs = self.documents.read().map_err(|_| StoreError::LockPoisoned)?;
        
        let doc = docs.get(&name).ok_or_else(|| StoreError::NotLoaded(name.clone()))?;
        Ok(doc.toc())
    }
    
    /// Get checksums
    pub fn delta(&self, phext: Option<&str>) -> Result<HashMap<String, u64>, StoreError> {
        let name = self.resolve_name(phext)?;
        let docs = self.documents.read().map_err(|_| StoreError::LockPoisoned)?;
        
        let doc = docs.get(&name).ok_or_else(|| StoreError::NotLoaded(name.clone()))?;
        Ok(doc.delta())
    }
    
    /// Get raw content
    pub fn get(&self, phext: Option<&str>) -> Result<String, StoreError> {
        let name = self.resolve_name(phext)?;
        let mut docs = self.documents.write().map_err(|_| StoreError::LockPoisoned)?;
        
        let doc = docs.get_mut(&name).ok_or_else(|| StoreError::NotLoaded(name.clone()))?;
        if doc.dirty {
            doc.rebuild_raw();
        }
        Ok(doc.raw.clone())
    }
    
    /// Save phext to disk
    pub fn save(&self, phext: Option<&str>) -> Result<(), StoreError> {
        let name = self.resolve_name(phext)?;
        let mut docs = self.documents.write().map_err(|_| StoreError::LockPoisoned)?;
        
        let doc = docs.get_mut(&name).ok_or_else(|| StoreError::NotLoaded(name.clone()))?;
        doc.save()
    }
    
    /// Save phext to specific path
    pub fn save_as(&self, phext: Option<&str>, path: &Path) -> Result<(), StoreError> {
        let name = self.resolve_name(phext)?;
        let mut docs = self.documents.write().map_err(|_| StoreError::LockPoisoned)?;
        
        let doc = docs.get_mut(&name).ok_or_else(|| StoreError::NotLoaded(name.clone()))?;
        doc.rebuild_raw();
        fs::write(path, &doc.raw)?;
        doc.path = Some(path.to_path_buf());
        doc.dirty = false;
        Ok(())
    }
    
    /// List loaded phexts
    pub fn list(&self) -> Result<Vec<String>, StoreError> {
        let docs = self.documents.read().map_err(|_| StoreError::LockPoisoned)?;
        Ok(docs.keys().cloned().collect())
    }
    
    /// Get memory status
    pub fn status(&self) -> Result<HashMap<String, (usize, usize, bool)>, StoreError> {
        let docs = self.documents.read().map_err(|_| StoreError::LockPoisoned)?;
        
        let mut result = HashMap::new();
        for (name, doc) in docs.iter() {
            result.insert(
                name.clone(),
                (doc.scrolls.len(), doc.raw.len(), doc.dirty)
            );
        }
        
        Ok(result)
    }
}

impl Default for PhextStore {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_coordinate_parse() {
        let coord = Coordinate::parse("2.3.4/5.6.7/8.9.10");
        assert_eq!(coord.library, 2);
        assert_eq!(coord.shelf, 3);
        assert_eq!(coord.series, 4);
        assert_eq!(coord.collection, 5);
        assert_eq!(coord.volume, 6);
        assert_eq!(coord.book, 7);
        assert_eq!(coord.chapter, 8);
        assert_eq!(coord.section, 9);
        assert_eq!(coord.scroll, 10);
    }
    
    #[test]
    fn test_coordinate_to_string() {
        let coord = Coordinate {
            library: 1, shelf: 2, series: 3,
            collection: 4, volume: 5, book: 6,
            chapter: 7, section: 8, scroll: 9,
        };
        assert_eq!(coord.to_string(), "1.2.3/4.5.6/7.8.9");
    }
    
    #[test]
    fn test_load_empty() {
        let store = PhextStore::new();
        store.create("test").unwrap();
        
        let toc = store.toc(Some("test")).unwrap();
        assert!(!toc.is_empty());
    }
    
    #[test]
    fn test_insert_select() {
        let store = PhextStore::new();
        store.create("test").unwrap();
        
        store.insert(Some("test"), "1.1.1/1.1.1/1.1.1", "Hello, World!").unwrap();
        
        let entry = store.select(Some("test"), "1.1.1/1.1.1/1.1.1").unwrap();
        assert!(entry.is_some());
        assert!(entry.unwrap().content.contains("Hello, World!"));
    }
    
    #[test]
    fn test_update() {
        let store = PhextStore::new();
        store.create("test").unwrap();
        
        store.insert(Some("test"), "1.1.1/1.1.1/1.1.1", "First").unwrap();
        store.update(Some("test"), "1.1.1/1.1.1/1.1.1", "Second").unwrap();
        
        let entry = store.select(Some("test"), "1.1.1/1.1.1/1.1.1").unwrap();
        assert_eq!(entry.unwrap().content, "Second");
    }
    
    #[test]
    fn test_delete() {
        let store = PhextStore::new();
        store.create("test").unwrap();
        
        store.insert(Some("test"), "2.1.1/1.1.1/1.1.1", "Content").unwrap();
        let deleted = store.delete(Some("test"), "2.1.1/1.1.1/1.1.1").unwrap();
        assert!(deleted);
        
        let entry = store.select(Some("test"), "2.1.1/1.1.1/1.1.1").unwrap();
        assert!(entry.is_none());
    }
    
    #[test]
    fn test_parse_phext_with_delimiters() {
        let content = "First scroll\x17Second scroll\x18Next section";
        let phext = LoadedPhext::from_content(content.to_string(), None);
        
        assert!(phext.scrolls.len() >= 2);
    }
}
