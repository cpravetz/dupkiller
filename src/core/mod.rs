mod file_scanner;
mod duplicate_finder;
mod file_operations;

pub use file_scanner::{FileScanner, FileFilter, FileInfo};
pub use duplicate_finder::{DuplicateFinder, DuplicateSet, ScanPhase};
pub use file_operations::FileOperations;