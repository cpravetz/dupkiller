use std::fs;
use std::path::{Path, PathBuf};
use std::io;

pub struct FileOperations;

impl FileOperations {
    pub fn delete_file(path: &Path) -> io::Result<Vec<PathBuf>> {
        fs::remove_file(path)?;
        Ok(vec![path.to_path_buf()])
    }
    
    pub fn recycle_file(path: &Path) -> io::Result<Vec<PathBuf>> {
        // Use the cross-platform trash crate
        trash::delete(path).map_err(|e| {
            io::Error::new(io::ErrorKind::Other, format!("Failed to move file to trash: {}", e))
        })?;
        Ok(vec![path.to_path_buf()])
    }
    
    pub fn preserve_newest(paths: &[PathBuf]) -> io::Result<Vec<PathBuf>> {
        let mut deleted_files = Vec::new();
        if paths.len() <= 1 {
            return Ok(deleted_files);
        }
        
        // Find the newest file
        let mut newest_path = &paths[0];
        let mut newest_time = fs::metadata(newest_path)?.modified()?;
        
        for path in &paths[1..] {
            let modified = fs::metadata(path)?.modified()?;
            if modified > newest_time {
                newest_time = modified;
                newest_path = path;
            }
        }
        
        // Delete all except the newest
        for path in paths {
            if path != newest_path {
                Self::delete_file(path)?;
                deleted_files.push(path.clone());
            }
        }
        
        Ok(deleted_files)
    }
    
    pub fn preserve_oldest(paths: &[PathBuf]) -> io::Result<Vec<PathBuf>> {
        let mut deleted_files = Vec::new();
        if paths.len() <= 1 {
            return Ok(deleted_files);
        }
        
        // Find the oldest file
        let mut oldest_path = &paths[0];
        let mut oldest_time = fs::metadata(oldest_path)?.modified()?;
        
        for path in &paths[1..] {
            let modified = fs::metadata(path)?.modified()?;
            if modified < oldest_time {
                oldest_time = modified;
                oldest_path = path;
            }
        }
        
        // Delete all except the oldest
        for path in paths {
            if path != oldest_path {
                Self::delete_file(path)?;
                deleted_files.push(path.clone());
            }
        }
        
        Ok(deleted_files)
    }

    
}