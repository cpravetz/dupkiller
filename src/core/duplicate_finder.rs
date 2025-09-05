use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Read};
use sha2::{Sha256, Digest};
use rayon::prelude::*;
use super::file_scanner::FileInfo;
use std::sync::Mutex;
use serde::{Serialize, Deserialize};

// Scan phase enumeration for progress tracking
#[derive(Clone, Default)]
pub enum ScanPhase {
    #[default]
    Idle,
    LoadingFiles,
    GroupingBySize,
    ComputingHashes,
    Completed,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct DuplicateSet {
    pub files: Vec<FileInfo>,
}

pub struct DuplicateFinder {
    chunk_size: usize,
}

struct HashGroup {
    full_hash: Option<String>,
    files: Vec<FileInfo>,
}

impl DuplicateFinder {
    pub fn new() -> Self {
        Self { chunk_size: 4096 }
    }

    pub fn find_duplicates_incrementally<F>(
        &self,
        files: Vec<FileInfo>,
        mut progress_callback: F,
        sender: std::sync::mpsc::Sender<DuplicateSet>,
    ) where
        F: FnMut(ScanPhase, usize, usize) + Send + Sync,
    {
        // Step 1: Group by size
        progress_callback(ScanPhase::GroupingBySize, 0, 0);
        let size_groups = self.group_by_size(files);

        // Step 2: Find duplicates by hashing
        self.find_duplicates_in_groups(size_groups, progress_callback, sender);
    }

    fn group_by_size(&self, files: Vec<FileInfo>) -> Vec<Vec<FileInfo>> {
        let mut size_map: HashMap<u64, Vec<FileInfo>> = HashMap::new();
        
        for file in files {
            size_map.entry(file.size).or_default().push(file);
        }

        // Only keep groups with at least 2 files (potential duplicates)
        size_map.into_iter()
            .filter(|(_, group)| group.len() > 1)
            .map(|(_, group)| group)
            .collect()
    }

    fn find_duplicates_in_groups<F>(
        &self,
        size_groups: Vec<Vec<FileInfo>>,
        mut progress_callback: F,
        sender: std::sync::mpsc::Sender<DuplicateSet>,
    ) where
        F: FnMut(ScanPhase, usize, usize) + Send + Sync,
    {
        let total_files_to_compare: usize = size_groups.iter().map(|group| group.len()).sum();
        progress_callback(ScanPhase::ComputingHashes, 0, total_files_to_compare);
        let processed_files = Mutex::new(0);
        let progress_callback = Mutex::new(progress_callback);
        let sender = Mutex::new(sender);

        size_groups.into_par_iter().for_each(|group| {
            let mut partial_hash_map: HashMap<String, HashGroup> = HashMap::new();

            for mut file in group {
                if let Ok(partial_hash) = self.compute_partial_hash_safe(&file.path) {
                    let entry = partial_hash_map.entry(partial_hash).or_insert_with(|| HashGroup {
                        full_hash: None,
                        files: Vec::new(),
                    });

                    if let Some(full_hash) = &entry.full_hash {
                        // Full hash is cached, compare with current file's full hash
                        if let Ok(current_full_hash) = self.compute_full_hash_safe(&file.path) {
                            if *full_hash == current_full_hash {
                                file.hash = Some(current_full_hash);
                                entry.files.push(file);
                            }
                        }
                    } else {
                        // No full hash cached yet
                        if entry.files.is_empty() {
                            // First file with this partial hash
                            entry.files.push(file);
                        } else {
                            // Second file, compute full hashes
                            if let Ok(current_full_hash) = self.compute_full_hash_safe(&file.path) {
                                let mut first_file = entry.files.remove(0);
                                if let Ok(first_full_hash) = self.compute_full_hash_safe(&first_file.path) {
                                    if current_full_hash == first_full_hash {
                                        // Duplicates found
                                        entry.full_hash = Some(current_full_hash.clone());
                                        first_file.hash = Some(first_full_hash);
                                        file.hash = Some(current_full_hash);
                                        entry.files.push(first_file);
                                        entry.files.push(file);
                                    } else {
                                        // Not duplicates, put the first file back
                                        entry.files.push(first_file);
                                    }
                                } else {
                                    // Error hashing first file, put it back
                                    entry.files.push(first_file);
                                }
                            }
                        }
                    }
                }
                let mut processed = processed_files.lock().unwrap();
                *processed += 1;
                let mut cb = progress_callback.lock().unwrap();
                (*cb)(ScanPhase::ComputingHashes, *processed, total_files_to_compare);
            }

            // Send duplicates to the sender
            for (_, hash_group) in partial_hash_map {
                if hash_group.files.len() > 1 {
                    let _ = sender.lock().unwrap().send(DuplicateSet { files: hash_group.files });
                }
            }
        });
    }

    

    fn compute_partial_hash_safe(&self, path: &std::path::Path) -> io::Result<String> {
        match File::open(path) {
            Ok(mut file) => {
                let mut buffer = vec![0; self.chunk_size];
                match file.read(&mut buffer) {
                    Ok(bytes_read) => {
                        buffer.truncate(bytes_read);
                        let mut hasher = Sha256::new();
                        hasher.update(&buffer);
                        let result = hasher.finalize();
                        Ok(format!("{:x}", result))
                    }
                    Err(e) => Err(e)
                }
            }
            Err(e) => Err(e)
        }
    }

    fn compute_full_hash_safe(&self, path: &std::path::Path) -> io::Result<String> {
        match File::open(path) {
            Ok(mut file) => {
                let mut hasher = Sha256::new();
                let mut buffer = vec![0; self.chunk_size];
                let mut total_read = 0;
                
                loop {
                    match file.read(&mut buffer) {
                        Ok(bytes_read) => {
                            if bytes_read == 0 {
                                break;
                            }
                            hasher.update(&buffer[..bytes_read]);
                            total_read += bytes_read;
                            
                            // Safety check: prevent extremely large files
                            if total_read > 1_000_000_000 { // 1GB limit
                                return Err(io::Error::new(
                                    io::ErrorKind::InvalidData,
                                    "File too large"
                                ));
                            }
                        }
                        Err(e) => return Err(e)
                    }
                }
                
                let result = hasher.finalize();
                Ok(format!("{:x}", result))
            }
            Err(e) => Err(e)
        }
    }
}