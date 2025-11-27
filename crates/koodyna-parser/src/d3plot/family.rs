//! File family handling for d3plot file series.
//!
//! Ported from references_cpp/core/FileFamily.cpp
//!
//! LS-DYNA can split output across multiple files:
//! - d3plot (base file with control data and geometry)
//! - d3plot01, d3plot02, ... (continuation files with state data)

use std::path::{Path, PathBuf};
use tracing::debug;

/// Manages a family of d3plot files.
///
/// d3plot files can be split across multiple files when they exceed
/// a certain size or state count. This struct discovers and manages
/// the complete file family.
///
/// # Example
///
/// ```ignore
/// let family = FileFamily::discover("model/d3plot")?;
/// println!("Found {} files", family.file_count());
///
/// for path in family.files() {
///     println!("  {}", path.display());
/// }
/// ```
#[derive(Debug, Clone)]
pub struct FileFamily {
    /// All files in the family, starting with the base file
    files: Vec<PathBuf>,
}

impl FileFamily {
    /// Create an empty file family (for in-memory data).
    pub fn empty() -> Self {
        Self { files: Vec::new() }
    }

    /// Discover all files in a d3plot family.
    ///
    /// Starting from the base file path, discovers continuation files
    /// (d3plot01, d3plot02, etc.) until a gap is found.
    pub fn discover<P: AsRef<Path>>(base_path: P) -> Self {
        let base_path = base_path.as_ref();
        let mut files = Vec::new();

        // Add base file first
        files.push(base_path.to_path_buf());

        // Check if base file exists
        if !base_path.exists() {
            debug!("Base file does not exist: {}", base_path.display());
            return Self { files };
        }

        // Extract directory and base filename
        let directory = base_path.parent().unwrap_or(Path::new("."));
        let base_name = base_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("d3plot");

        // Discover family files: d3plot01, d3plot02, ..., d3plot99
        for i in 1..=99 {
            let family_name = format!("{}{:02}", base_name, i);
            let family_path = directory.join(&family_name);

            if family_path.exists() {
                debug!("Found family file: {}", family_path.display());
                files.push(family_path);
            } else {
                // Stop at first missing file (assume sequential numbering)
                break;
            }
        }

        debug!(
            "Discovered {} file(s) in family for {}",
            files.len(),
            base_path.display()
        );

        Self { files }
    }

    /// Get the number of files in the family.
    pub fn file_count(&self) -> usize {
        self.files.len()
    }

    /// Check if the family has multiple files (continuation files).
    pub fn has_continuation_files(&self) -> bool {
        self.files.len() > 1
    }

    /// Get the base (first) file path.
    pub fn base_file(&self) -> &Path {
        &self.files[0]
    }

    /// Get a file path by index.
    pub fn get_file(&self, index: usize) -> Option<&Path> {
        self.files.get(index).map(|p| p.as_path())
    }

    /// Get all file paths.
    pub fn files(&self) -> impl Iterator<Item = &Path> {
        self.files.iter().map(|p| p.as_path())
    }

    /// Get continuation files (all files except the base file).
    pub fn continuation_files(&self) -> impl Iterator<Item = &Path> {
        self.files.iter().skip(1).map(|p| p.as_path())
    }

    /// Check if a specific file index exists.
    pub fn has_file(&self, index: usize) -> bool {
        index < self.files.len()
    }

    /// Get the total size of all files in bytes.
    pub fn total_size(&self) -> u64 {
        self.files
            .iter()
            .filter_map(|p| p.metadata().ok())
            .map(|m| m.len())
            .sum()
    }
}

/// Builder for creating FileFamily with custom settings.
#[derive(Debug)]
pub struct FileFamilyBuilder {
    base_path: PathBuf,
    max_files: usize,
}

impl FileFamilyBuilder {
    /// Create a new builder for the given base path.
    pub fn new<P: AsRef<Path>>(base_path: P) -> Self {
        Self {
            base_path: base_path.as_ref().to_path_buf(),
            max_files: 99,
        }
    }

    /// Set the maximum number of continuation files to search for.
    pub fn max_files(mut self, max: usize) -> Self {
        self.max_files = max;
        self
    }

    /// Build the FileFamily.
    pub fn build(self) -> FileFamily {
        let mut files = vec![self.base_path.clone()];

        if !self.base_path.exists() {
            return FileFamily { files };
        }

        let directory = self.base_path.parent().unwrap_or(Path::new("."));
        let base_name = self
            .base_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("d3plot");

        for i in 1..=self.max_files {
            let family_name = format!("{}{:02}", base_name, i);
            let family_path = directory.join(&family_name);

            if family_path.exists() {
                files.push(family_path);
            } else {
                break;
            }
        }

        FileFamily { files }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::Write;
    use tempfile::tempdir;

    #[test]
    fn test_single_file() {
        let dir = tempdir().unwrap();
        let base_path = dir.path().join("d3plot");

        // Create only base file
        File::create(&base_path).unwrap();

        let family = FileFamily::discover(&base_path);
        assert_eq!(family.file_count(), 1);
        assert!(!family.has_continuation_files());
        assert_eq!(family.base_file(), base_path);
    }

    #[test]
    fn test_multiple_files() {
        let dir = tempdir().unwrap();
        let base_path = dir.path().join("d3plot");

        // Create base file and continuation files
        File::create(&base_path).unwrap();
        File::create(dir.path().join("d3plot01")).unwrap();
        File::create(dir.path().join("d3plot02")).unwrap();
        File::create(dir.path().join("d3plot03")).unwrap();

        let family = FileFamily::discover(&base_path);
        assert_eq!(family.file_count(), 4);
        assert!(family.has_continuation_files());
        assert_eq!(family.continuation_files().count(), 3);
    }

    #[test]
    fn test_gap_in_sequence() {
        let dir = tempdir().unwrap();
        let base_path = dir.path().join("d3plot");

        // Create base file with gap in continuation files
        File::create(&base_path).unwrap();
        File::create(dir.path().join("d3plot01")).unwrap();
        // Skip d3plot02
        File::create(dir.path().join("d3plot03")).unwrap();

        let family = FileFamily::discover(&base_path);
        // Should stop at the gap
        assert_eq!(family.file_count(), 2);
    }

    #[test]
    fn test_nonexistent_base() {
        let family = FileFamily::discover("/nonexistent/d3plot");
        assert_eq!(family.file_count(), 1);
        assert_eq!(family.base_file(), Path::new("/nonexistent/d3plot"));
    }

    #[test]
    fn test_get_file() {
        let dir = tempdir().unwrap();
        let base_path = dir.path().join("d3plot");

        File::create(&base_path).unwrap();
        File::create(dir.path().join("d3plot01")).unwrap();

        let family = FileFamily::discover(&base_path);

        assert!(family.get_file(0).is_some());
        assert!(family.get_file(1).is_some());
        assert!(family.get_file(2).is_none());
    }

    #[test]
    fn test_has_file() {
        let dir = tempdir().unwrap();
        let base_path = dir.path().join("d3plot");

        File::create(&base_path).unwrap();

        let family = FileFamily::discover(&base_path);

        assert!(family.has_file(0));
        assert!(!family.has_file(1));
        assert!(!family.has_file(100));
    }

    #[test]
    fn test_files_iterator() {
        let dir = tempdir().unwrap();
        let base_path = dir.path().join("d3plot");

        File::create(&base_path).unwrap();
        File::create(dir.path().join("d3plot01")).unwrap();
        File::create(dir.path().join("d3plot02")).unwrap();

        let family = FileFamily::discover(&base_path);

        let all_files: Vec<&Path> = family.files().collect();
        assert_eq!(all_files.len(), 3);
        assert_eq!(all_files[0], base_path);
    }

    #[test]
    fn test_total_size() {
        let dir = tempdir().unwrap();
        let base_path = dir.path().join("d3plot");

        // Create files with known sizes
        let mut f1 = File::create(&base_path).unwrap();
        f1.write_all(&[0u8; 100]).unwrap();

        let mut f2 = File::create(dir.path().join("d3plot01")).unwrap();
        f2.write_all(&[0u8; 200]).unwrap();

        let family = FileFamily::discover(&base_path);
        assert_eq!(family.total_size(), 300);
    }

    #[test]
    fn test_builder_max_files() {
        let dir = tempdir().unwrap();
        let base_path = dir.path().join("d3plot");

        File::create(&base_path).unwrap();
        File::create(dir.path().join("d3plot01")).unwrap();
        File::create(dir.path().join("d3plot02")).unwrap();
        File::create(dir.path().join("d3plot03")).unwrap();

        // Limit to only 2 continuation files
        let family = FileFamilyBuilder::new(&base_path).max_files(2).build();

        // Base + 2 continuation files = 3
        assert_eq!(family.file_count(), 3);
    }

    #[test]
    fn test_builder_nonexistent() {
        let family = FileFamilyBuilder::new("/nonexistent/d3plot").build();
        assert_eq!(family.file_count(), 1);
    }

    #[test]
    fn test_custom_filename() {
        let dir = tempdir().unwrap();
        let base_path = dir.path().join("results");

        File::create(&base_path).unwrap();
        File::create(dir.path().join("results01")).unwrap();
        File::create(dir.path().join("results02")).unwrap();

        let family = FileFamily::discover(&base_path);
        assert_eq!(family.file_count(), 3);
    }
}
