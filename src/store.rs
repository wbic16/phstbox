//! Phext Store - In-memory hashmap-based phext document management
//!
//! This module provides the core data structures for loading and navigating
//! phext documents using libphext-rs for all phext operations.

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::RwLock;

use libphext::phext;
use thiserror::Error;

// Re-export the Coordinate type from libphext for external use
pub use phext::Coordinate;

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

/// A loaded phext document with coordinate-indexed hashmap
#[derive(Debug)]
pub struct LoadedPhext {
    /// Original file path (if loaded from disk)
    pub path: Option<PathBuf>,
    
    /// Raw phext content (cached for efficiency)
    pub raw: String,
    
    /// Coordinate -> String hashmap from libphext::phext::explode()
    pub scrolls: HashMap<Coordinate, String>,
    
    /// Whether the document has been modified since load
    pub dirty: bool,
    
    /// File-level checksum
    pub checksum: String,
}

impl LoadedPhext {
    /// Create a new LoadedPhext from raw content using libphext
    pub fn from_content(content: String, path: Option<PathBuf>) -> Self {
        let checksum = phext::checksum(&content);
        let scrolls = phext::explode(&content);
        
        Self {
            path,
            raw: content,
            scrolls,
            dirty: false,
            checksum,
        }
    }
    
    /// Rebuild the raw content from the hashmap using libphext::implode
    pub fn rebuild_raw(&mut self) {
        self.raw = phext::implode(self.scrolls.clone());
        self.checksum = phext::checksum(&self.raw);
        self.dirty = false;
    }
    
    /// Get the table of contents using libphext::textmap
    pub fn textmap(&self) -> String {
        phext::textmap(&self.raw)
    }
    
    /// Get scroll count
    pub fn scroll_count(&self) -> usize {
        self.scrolls.len()
    }
    
    /// Get total byte size
    pub fn byte_size(&self) -> usize {
        self.raw.len()
    }
}

/// Thread-safe store for multiple loaded phext documents
pub struct PhextStore {
    /// Named phext documents
    phexts: RwLock<HashMap<String, LoadedPhext>>,
    
    /// Default phext name for operations
    default: RwLock<Option<String>>,
}

impl PhextStore {
    pub fn new() -> Self {
        Self {
            phexts: RwLock::new(HashMap::new()),
            default: RwLock::new(None),
        }
    }
    
    /// Load a phext from a file path
    pub fn load(&self, path: &str, name: Option<String>) -> Result<String, StoreError> {
        let content = fs::read_to_string(path)?;
        let phext_name = name.unwrap_or_else(|| {
            PathBuf::from(path)
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "default".to_string())
        });
        
        let loaded = LoadedPhext::from_content(content, Some(PathBuf::from(path)));
        let scroll_count = loaded.scroll_count();
        let byte_size = loaded.byte_size();
        
        {
            let mut phexts = self.phexts.write().map_err(|_| StoreError::LockPoisoned)?;
            phexts.insert(phext_name.clone(), loaded);
        }
        
        // Set as default if no default exists
        {
            let mut default = self.default.write().map_err(|_| StoreError::LockPoisoned)?;
            if default.is_none() {
                *default = Some(phext_name.clone());
            }
        }
        
        Ok(format!("Loaded '{}': {} scrolls, {} bytes", phext_name, scroll_count, byte_size))
    }
    
    /// Create a new empty phext in memory
    pub fn create(&self, name: &str, initial_content: Option<String>) -> Result<String, StoreError> {
        let content = initial_content.unwrap_or_default();
        let loaded = LoadedPhext::from_content(content, None);
        
        {
            let mut phexts = self.phexts.write().map_err(|_| StoreError::LockPoisoned)?;
            phexts.insert(name.to_string(), loaded);
        }
        
        // Set as default if no default exists
        {
            let mut default = self.default.write().map_err(|_| StoreError::LockPoisoned)?;
            if default.is_none() {
                *default = Some(name.to_string());
            }
        }
        
        Ok(format!("Created phext '{}'", name))
    }
    
    /// Unload a phext from memory
    pub fn unload(&self, name: &str) -> Result<String, StoreError> {
        let mut phexts = self.phexts.write().map_err(|_| StoreError::LockPoisoned)?;
        
        if let Some(loaded) = phexts.get(name) {
            // Save if dirty and has a path
            if loaded.dirty {
                if let Some(path) = &loaded.path {
                    let raw = phext::implode(loaded.scrolls.clone());
                    fs::write(path, &raw)?;
                }
            }
        }
        
        phexts.remove(name)
            .ok_or_else(|| StoreError::NotLoaded(name.to_string()))?;
        
        // Clear default if this was the default
        {
            let mut default = self.default.write().map_err(|_| StoreError::LockPoisoned)?;
            if default.as_ref() == Some(&name.to_string()) {
                *default = phexts.keys().next().cloned();
            }
        }
        
        Ok(format!("Unloaded '{}'", name))
    }
    
    /// Save a phext to disk
    pub fn save(&self, name: Option<&str>, path: Option<&str>) -> Result<String, StoreError> {
        let phext_name = self.resolve_name(name)?;
        let mut phexts = self.phexts.write().map_err(|_| StoreError::LockPoisoned)?;
        
        let loaded = phexts.get_mut(&phext_name)
            .ok_or_else(|| StoreError::NotLoaded(phext_name.clone()))?;
        
        // Rebuild raw if dirty
        if loaded.dirty {
            loaded.rebuild_raw();
        }
        
        let save_path = path.map(PathBuf::from)
            .or_else(|| loaded.path.clone())
            .ok_or_else(|| StoreError::Io(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "No path specified and no original path"
            )))?;
        
        fs::write(&save_path, &loaded.raw)?;
        
        // Update path if saving to new location
        if path.is_some() {
            loaded.path = Some(save_path.clone());
        }
        
        Ok(format!("Saved {} bytes to {:?}", loaded.raw.len(), save_path))
    }
    
    /// List all loaded phexts
    pub fn list(&self) -> Result<Vec<String>, StoreError> {
        let phexts = self.phexts.read().map_err(|_| StoreError::LockPoisoned)?;
        Ok(phexts.keys().cloned().collect())
    }
    
    /// Get status of a phext
    pub fn status(&self, name: Option<&str>) -> Result<(String, usize, usize, bool, String), StoreError> {
        let phext_name = self.resolve_name(name)?;
        let phexts = self.phexts.read().map_err(|_| StoreError::LockPoisoned)?;
        
        let loaded = phexts.get(&phext_name)
            .ok_or_else(|| StoreError::NotLoaded(phext_name.clone()))?;
        
        Ok((
            phext_name,
            loaded.scroll_count(),
            loaded.byte_size(),
            loaded.dirty,
            loaded.checksum.clone(),
        ))
    }
    
    /// Set the default phext for operations
    pub fn set_default(&self, name: &str) -> Result<String, StoreError> {
        let phexts = self.phexts.read().map_err(|_| StoreError::LockPoisoned)?;
        
        if !phexts.contains_key(name) {
            return Err(StoreError::NotLoaded(name.to_string()));
        }
        
        let mut default = self.default.write().map_err(|_| StoreError::LockPoisoned)?;
        *default = Some(name.to_string());
        
        Ok(format!("Default set to '{}'", name))
    }
    
    /// Get the current default phext name
    pub fn get_default(&self) -> Result<Option<String>, StoreError> {
        let default = self.default.read().map_err(|_| StoreError::LockPoisoned)?;
        Ok(default.clone())
    }
    
    // ========== SQ-Style CRUD Operations ==========
    
    /// SELECT - fetch content at a coordinate
    pub fn select(&self, name: Option<&str>, coord_str: &str) -> Result<Option<String>, StoreError> {
        let phext_name = self.resolve_name(name)?;
        let phexts = self.phexts.read().map_err(|_| StoreError::LockPoisoned)?;
        
        let loaded = phexts.get(&phext_name)
            .ok_or_else(|| StoreError::NotLoaded(phext_name.clone()))?;
        
        let coordinate = phext::to_coordinate(coord_str);
        Ok(loaded.scrolls.get(&coordinate).cloned())
    }
    
    /// INSERT - append content to a coordinate
    pub fn insert(&self, name: Option<&str>, coord_str: &str, content: &str) -> Result<String, StoreError> {
        let phext_name = self.resolve_name(name)?;
        let mut phexts = self.phexts.write().map_err(|_| StoreError::LockPoisoned)?;
        
        let loaded = phexts.get_mut(&phext_name)
            .ok_or_else(|| StoreError::NotLoaded(phext_name.clone()))?;
        
        let coordinate = phext::to_coordinate(coord_str);
        
        let existing = loaded.scrolls.get(&coordinate).cloned().unwrap_or_default();
        let new_content = format!("{}{}", existing, content);
        let bytes_inserted = content.len();
        
        loaded.scrolls.insert(coordinate, new_content);
        loaded.dirty = true;
        
        // Rebuild raw to keep it in sync
        loaded.rebuild_raw();
        
        Ok(format!("Inserted {} bytes at {}", bytes_inserted, coord_str))
    }
    
    /// UPDATE - replace content at a coordinate
    pub fn update(&self, name: Option<&str>, coord_str: &str, content: &str) -> Result<String, StoreError> {
        let phext_name = self.resolve_name(name)?;
        let mut phexts = self.phexts.write().map_err(|_| StoreError::LockPoisoned)?;
        
        let loaded = phexts.get_mut(&phext_name)
            .ok_or_else(|| StoreError::NotLoaded(phext_name.clone()))?;
        
        let coordinate = phext::to_coordinate(coord_str);
        
        loaded.scrolls.insert(coordinate, content.to_string());
        loaded.dirty = true;
        
        // Rebuild raw to keep it in sync
        loaded.rebuild_raw();
        
        Ok(format!("Updated {} bytes at {}", content.len(), coord_str))
    }
    
    /// DELETE - remove content at a coordinate
    pub fn delete(&self, name: Option<&str>, coord_str: &str) -> Result<String, StoreError> {
        let phext_name = self.resolve_name(name)?;
        let mut phexts = self.phexts.write().map_err(|_| StoreError::LockPoisoned)?;
        
        let loaded = phexts.get_mut(&phext_name)
            .ok_or_else(|| StoreError::NotLoaded(phext_name.clone()))?;
        
        let coordinate = phext::to_coordinate(coord_str);
        
        let removed_bytes = loaded.scrolls.get(&coordinate)
            .map(|s| s.len())
            .unwrap_or(0);
        
        loaded.scrolls.remove(&coordinate);
        loaded.dirty = true;
        
        // Rebuild raw to keep it in sync
        loaded.rebuild_raw();
        
        Ok(format!("Removed {} bytes from {}", removed_bytes, coord_str))
    }
    
    // ========== Bulk Operations ==========
    
    /// Bulk SELECT - fetch multiple coordinates
    pub fn bulk_select(&self, name: Option<&str>, coords: &[String]) -> Result<HashMap<String, Option<String>>, StoreError> {
        let phext_name = self.resolve_name(name)?;
        let phexts = self.phexts.read().map_err(|_| StoreError::LockPoisoned)?;
        
        let loaded = phexts.get(&phext_name)
            .ok_or_else(|| StoreError::NotLoaded(phext_name.clone()))?;
        
        let mut results = HashMap::new();
        for coord_str in coords {
            let coordinate = phext::to_coordinate(coord_str);
            results.insert(coord_str.clone(), loaded.scrolls.get(&coordinate).cloned());
        }
        
        Ok(results)
    }
    
    /// Bulk INSERT - insert at multiple coordinates
    pub fn bulk_insert(&self, name: Option<&str>, entries: &[(String, String)]) -> Result<String, StoreError> {
        let phext_name = self.resolve_name(name)?;
        let mut phexts = self.phexts.write().map_err(|_| StoreError::LockPoisoned)?;
        
        let loaded = phexts.get_mut(&phext_name)
            .ok_or_else(|| StoreError::NotLoaded(phext_name.clone()))?;
        
        let mut total_bytes = 0;
        for (coord_str, content) in entries {
            let coordinate = phext::to_coordinate(coord_str);
            let existing = loaded.scrolls.get(&coordinate).cloned().unwrap_or_default();
            let new_content = format!("{}{}", existing, content);
            total_bytes += content.len();
            loaded.scrolls.insert(coordinate, new_content);
        }
        
        loaded.dirty = true;
        loaded.rebuild_raw();
        
        Ok(format!("Bulk inserted {} bytes across {} coordinates", total_bytes, entries.len()))
    }
    
    /// Bulk UPDATE - update multiple coordinates
    pub fn bulk_update(&self, name: Option<&str>, entries: &[(String, String)]) -> Result<String, StoreError> {
        let phext_name = self.resolve_name(name)?;
        let mut phexts = self.phexts.write().map_err(|_| StoreError::LockPoisoned)?;
        
        let loaded = phexts.get_mut(&phext_name)
            .ok_or_else(|| StoreError::NotLoaded(phext_name.clone()))?;
        
        let mut total_bytes = 0;
        for (coord_str, content) in entries {
            let coordinate = phext::to_coordinate(coord_str);
            total_bytes += content.len();
            loaded.scrolls.insert(coordinate, content.clone());
        }
        
        loaded.dirty = true;
        loaded.rebuild_raw();
        
        Ok(format!("Bulk updated {} bytes across {} coordinates", total_bytes, entries.len()))
    }
    
    /// Bulk DELETE - delete multiple coordinates
    pub fn bulk_delete(&self, name: Option<&str>, coords: &[String]) -> Result<String, StoreError> {
        let phext_name = self.resolve_name(name)?;
        let mut phexts = self.phexts.write().map_err(|_| StoreError::LockPoisoned)?;
        
        let loaded = phexts.get_mut(&phext_name)
            .ok_or_else(|| StoreError::NotLoaded(phext_name.clone()))?;
        
        let mut deleted_count = 0;
        for coord_str in coords {
            let coordinate = phext::to_coordinate(coord_str);
            if loaded.scrolls.remove(&coordinate).is_some() {
                deleted_count += 1;
            }
        }
        
        loaded.dirty = true;
        loaded.rebuild_raw();
        
        Ok(format!("Deleted {} coordinates", deleted_count))
    }
    
    // ========== Query Operations ==========
    
    /// Get table of contents using libphext::textmap
    pub fn toc(&self, name: Option<&str>) -> Result<String, StoreError> {
        let phext_name = self.resolve_name(name)?;
        let phexts = self.phexts.read().map_err(|_| StoreError::LockPoisoned)?;
        
        let loaded = phexts.get(&phext_name)
            .ok_or_else(|| StoreError::NotLoaded(phext_name.clone()))?;
        
        Ok(loaded.textmap())
    }
    
    /// Get delta checksums for each scroll
    pub fn delta(&self, name: Option<&str>) -> Result<HashMap<String, String>, StoreError> {
        let phext_name = self.resolve_name(name)?;
        let phexts = self.phexts.read().map_err(|_| StoreError::LockPoisoned)?;
        
        let loaded = phexts.get(&phext_name)
            .ok_or_else(|| StoreError::NotLoaded(phext_name.clone()))?;
        
        let mut checksums = HashMap::new();
        for (coord, content) in &loaded.scrolls {
            checksums.insert(coord.to_string(), phext::checksum(content));
        }
        
        Ok(checksums)
    }
    
    /// Get complete raw phext content
    pub fn get(&self, name: Option<&str>) -> Result<String, StoreError> {
        let phext_name = self.resolve_name(name)?;
        let phexts = self.phexts.read().map_err(|_| StoreError::LockPoisoned)?;
        
        let loaded = phexts.get(&phext_name)
            .ok_or_else(|| StoreError::NotLoaded(phext_name.clone()))?;
        
        Ok(loaded.raw.clone())
    }
    
    /// Search for content across all coordinates
    pub fn search(&self, name: Option<&str>, query: &str, case_sensitive: bool) -> Result<Vec<(String, Vec<usize>)>, StoreError> {
        let phext_name = self.resolve_name(name)?;
        let phexts = self.phexts.read().map_err(|_| StoreError::LockPoisoned)?;
        
        let loaded = phexts.get(&phext_name)
            .ok_or_else(|| StoreError::NotLoaded(phext_name.clone()))?;
        
        let mut results = Vec::new();
        let search_query = if case_sensitive { query.to_string() } else { query.to_lowercase() };
        
        for (coord, content) in &loaded.scrolls {
            let search_content = if case_sensitive { content.clone() } else { content.to_lowercase() };
            
            let positions: Vec<usize> = search_content
                .match_indices(&search_query)
                .map(|(pos, _)| pos)
                .collect();
            
            if !positions.is_empty() {
                results.push((coord.to_string(), positions));
            }
        }
        
        Ok(results)
    }
    
    // ========== Navigation Operations ==========
    
    /// Navigate from a coordinate in a given direction
    pub fn navigate(&self, name: Option<&str>, coord_str: &str, direction: &str, steps: usize) -> Result<(String, Option<String>), StoreError> {
        let phext_name = self.resolve_name(name)?;
        let phexts = self.phexts.read().map_err(|_| StoreError::LockPoisoned)?;
        
        let loaded = phexts.get(&phext_name)
            .ok_or_else(|| StoreError::NotLoaded(phext_name.clone()))?;
        
        let mut coordinate = phext::to_coordinate(coord_str);
        
        for _ in 0..steps {
            match direction.to_lowercase().as_str() {
                // Scroll dimension (innermost)
                "right" | "next_scroll" => coordinate.scroll_break(),
                "left" | "prev_scroll" => {
                    if coordinate.x.scroll > 1 {
                        coordinate.x.scroll -= 1;
                    }
                }
                
                // Section dimension
                "down" | "next_section" => coordinate.section_break(),
                "up" | "prev_section" => {
                    if coordinate.x.section > 1 {
                        coordinate.x.section -= 1;
                        coordinate.x.scroll = 1;
                    }
                }
                
                // Chapter dimension
                "next_chapter" => coordinate.chapter_break(),
                "prev_chapter" => {
                    if coordinate.x.chapter > 1 {
                        coordinate.x.chapter -= 1;
                        coordinate.x.section = 1;
                        coordinate.x.scroll = 1;
                    }
                }
                
                // Book dimension
                "forward" | "next_book" => coordinate.book_break(),
                "back" | "prev_book" => {
                    if coordinate.y.book > 1 {
                        coordinate.y.book -= 1;
                        coordinate.x.chapter = 1;
                        coordinate.x.section = 1;
                        coordinate.x.scroll = 1;
                    }
                }
                
                // Volume dimension
                "next_volume" => coordinate.volume_break(),
                "prev_volume" => {
                    if coordinate.y.volume > 1 {
                        coordinate.y.volume -= 1;
                        coordinate.y.book = 1;
                        coordinate.x.chapter = 1;
                        coordinate.x.section = 1;
                        coordinate.x.scroll = 1;
                    }
                }
                
                // Collection dimension
                "next_collection" => coordinate.collection_break(),
                "prev_collection" => {
                    if coordinate.y.collection > 1 {
                        coordinate.y.collection -= 1;
                        coordinate.y.volume = 1;
                        coordinate.y.book = 1;
                        coordinate.x.chapter = 1;
                        coordinate.x.section = 1;
                        coordinate.x.scroll = 1;
                    }
                }
                
                // Series dimension
                "next_series" => coordinate.series_break(),
                "prev_series" => {
                    if coordinate.z.series > 1 {
                        coordinate.z.series -= 1;
                        coordinate.y.collection = 1;
                        coordinate.y.volume = 1;
                        coordinate.y.book = 1;
                        coordinate.x.chapter = 1;
                        coordinate.x.section = 1;
                        coordinate.x.scroll = 1;
                    }
                }
                
                // Shelf dimension
                "next_shelf" => coordinate.shelf_break(),
                "prev_shelf" => {
                    if coordinate.z.shelf > 1 {
                        coordinate.z.shelf -= 1;
                        coordinate.z.series = 1;
                        coordinate.y.collection = 1;
                        coordinate.y.volume = 1;
                        coordinate.y.book = 1;
                        coordinate.x.chapter = 1;
                        coordinate.x.section = 1;
                        coordinate.x.scroll = 1;
                    }
                }
                
                // Library dimension (outermost)
                "next_library" => coordinate.library_break(),
                "prev_library" => {
                    if coordinate.z.library > 1 {
                        coordinate.z.library -= 1;
                        coordinate.z.shelf = 1;
                        coordinate.z.series = 1;
                        coordinate.y.collection = 1;
                        coordinate.y.volume = 1;
                        coordinate.y.book = 1;
                        coordinate.x.chapter = 1;
                        coordinate.x.section = 1;
                        coordinate.x.scroll = 1;
                    }
                }
                
                _ => return Err(StoreError::InvalidCoordinate(format!("Unknown direction: {}", direction))),
            }
        }
        
        let new_coord_str = coordinate.to_string();
        let content = loaded.scrolls.get(&coordinate).cloned();
        
        Ok((new_coord_str, content))
    }
    
    /// Get detailed coordinate information
    pub fn coord_info(&self, coord_str: &str) -> Result<CoordinateInfo, StoreError> {
        let coordinate = phext::to_coordinate(coord_str);
        
        Ok(CoordinateInfo {
            input: coord_str.to_string(),
            normalized: coordinate.to_string(),
            library: coordinate.z.library,
            shelf: coordinate.z.shelf,
            series: coordinate.z.series,
            collection: coordinate.y.collection,
            volume: coordinate.y.volume,
            book: coordinate.y.book,
            chapter: coordinate.x.chapter,
            section: coordinate.x.section,
            scroll: coordinate.x.scroll,
            is_valid: coordinate.validate_coordinate(),
        })
    }
    
    // ========== Helpers ==========
    
    /// Resolve phext name, using default if not specified
    fn resolve_name(&self, name: Option<&str>) -> Result<String, StoreError> {
        if let Some(n) = name {
            return Ok(n.to_string());
        }
        
        let default = self.default.read().map_err(|_| StoreError::LockPoisoned)?;
        default.clone().ok_or_else(|| StoreError::NotLoaded("No phext loaded and no default set".to_string()))
    }
}

/// Coordinate information structure for coord_info results
#[derive(Debug, Clone)]
pub struct CoordinateInfo {
    pub input: String,
    pub normalized: String,
    pub library: usize,
    pub shelf: usize,
    pub series: usize,
    pub collection: usize,
    pub volume: usize,
    pub book: usize,
    pub chapter: usize,
    pub section: usize,
    pub scroll: usize,
    pub is_valid: bool,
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
    fn test_create_and_select() {
        let store = PhextStore::new();
        store.create("test", Some("Hello World".to_string())).unwrap();
        
        let content = store.select(Some("test"), "1.1.1/1.1.1/1.1.1").unwrap();
        assert_eq!(content, Some("Hello World".to_string()));
    }

    #[test]
    fn test_insert() {
        let store = PhextStore::new();
        store.create("test", None).unwrap();
        store.insert(Some("test"), "1.1.1/1.1.1/1.1.2", "Hello").unwrap();
        
        let content = store.select(Some("test"), "1.1.1/1.1.1/1.1.2").unwrap();
        assert_eq!(content, Some("Hello".to_string()));
    }

    #[test]
    fn test_update() {
        let store = PhextStore::new();
        store.create("test", Some("Original".to_string())).unwrap();
        store.update(Some("test"), "1.1.1/1.1.1/1.1.1", "Updated").unwrap();
        
        let content = store.select(Some("test"), "1.1.1/1.1.1/1.1.1").unwrap();
        assert_eq!(content, Some("Updated".to_string()));
    }

    #[test]
    fn test_delete() {
        let store = PhextStore::new();
        store.create("test", Some("To Delete".to_string())).unwrap();
        store.delete(Some("test"), "1.1.1/1.1.1/1.1.1").unwrap();
        
        let content = store.select(Some("test"), "1.1.1/1.1.1/1.1.1").unwrap();
        assert!(content.is_none());
    }

    #[test]
    fn test_toc() {
        let store = PhextStore::new();
        // Create phext with multiple scrolls using delimiter
        let content = "hello\x17from\x18beyond";
        store.create("test", Some(content.to_string())).unwrap();
        
        let toc = store.toc(Some("test")).unwrap();
        assert!(toc.contains("1.1.1/1.1.1/1.1.1"));
    }

    #[test]
    fn test_search() {
        let store = PhextStore::new();
        store.create("test", Some("Hello World\x17Hello Again".to_string())).unwrap();
        
        let results = store.search(Some("test"), "Hello", false).unwrap();
        assert!(!results.is_empty());
    }

    #[test]
    fn test_coord_info() {
        let store = PhextStore::new();
        let info = store.coord_info("1.2.3/4.5.6/7.8.9").unwrap();
        
        assert_eq!(info.library, 1);
        assert_eq!(info.shelf, 2);
        assert_eq!(info.series, 3);
        assert_eq!(info.collection, 4);
        assert_eq!(info.volume, 5);
        assert_eq!(info.book, 6);
        assert_eq!(info.chapter, 7);
        assert_eq!(info.section, 8);
        assert_eq!(info.scroll, 9);
    }
}
