/// Transfer module for XSync

use std::fs;
use std::path::Path;
use std::io::{Read, Write, Result as IoResult};
use std::collections::HashSet;
use std::time::Instant;

/// Progress callback type
pub type ProgressCallback = Box<dyn Fn(f64) + Send + Sync>;

/// Copy a file from source to destination with progress reporting
pub fn copy_file(source: &Path, destination: &Path, progress: Option<ProgressCallback>) -> IoResult<()> {
    // Create parent directories if they don't exist
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)?;
    }

    // Read source file
    let mut source_file = fs::File::open(source)?;
    let mut content = Vec::new();
    source_file.read_to_end(&mut content)?;

    let file_size = content.len() as f64;
    let start = Instant::now();
    let bytes_written = std::sync::atomic::AtomicUsize::new(0);

    // Write to destination
    let mut dest_file = fs::File::create(destination)?;
    let mut written: usize = 0;

    // Write in chunks to report progress
    const CHUNK_SIZE: usize = 64 * 1024; // 64KB chunks
    let mut remaining = content.len();
    while remaining > 0 {
        let chunk_len = std::cmp::min(CHUNK_SIZE, remaining);
        let chunk = &content[written..written + chunk_len];
        dest_file.write_all(chunk)?;
        written += chunk_len;
        remaining -= chunk_len;

        // Report progress
        let progress_pct = written as f64 / file_size * 100.0;
        if let Some(ref cb) = progress {
            cb(progress_pct);
        }
    }

    dest_file.flush()?;

    Ok(())
}

/// Copy directory recursively, tracking files for sync logic
pub fn copy_directory(source: &Path, destination: &Path, progress: Option<ProgressCallback>, tracked_files: &mut HashSet<String>) -> IoResult<()> {
    // Create destination directory
    if !destination.exists() {
        fs::create_dir_all(destination)?;
    }

    // Read source directory entries
    let mut entries = fs::read_dir(source)?;
    let mut dir_entries = Vec::new();

    // Collect entries first to avoid borrowing issues
    while let Some(entry_result) = entries.next() {
        let entry = entry_result?;
        dir_entries.push(entry);
    }

    let mut total_files = dir_entries.iter().filter(|e| e.file_type().map(|ft| ft.is_file()).unwrap_or(false)).count();
    let mut processed_files = 0;

    for entry in dir_entries {
        let entry_path = entry.path();
        let file_name = match entry.path().file_name() {
            Some(name) => name.to_str().unwrap_or("").to_string(),
            None => continue,
        };
        let dest_path = destination.join(&file_name);

        // Recursively copy subdirectories and files
        if entry.file_type()?.is_dir() {
            // Ensure directory exists in tracked files (empty set for dirs)
            copy_directory(&entry_path, &dest_path, progress, tracked_files)?;
        } else {
            // Copy file and track it
            if copy_file(&entry_path, &dest_path, progress).is_ok() {
                tracked_files.insert(file_name);
                processed_files += 1;
                if let Some(ref cb) = progress {
                    let pct = processed_files as f64 / total_files.max(1) as f64 * 100.0;
                    cb(pct);
                }
            }
        }
    }

    Ok(())
}

/// Synchronize two directories (mirror destination from source)
pub fn sync_directories(source: &Path, destination: &Path) -> IoResult<()> {
    println!("Syncing {} to {}", source.display(), destination.display());

    let mut tracked_files: HashSet<String> = HashSet::new();

    // Copy files from source to destination
    copy_directory(source, destination, None, &mut tracked_files)?;

    // List files in destination to find deleted files
    let mut dest_files: HashSet<String> = HashSet::new();
    if let Ok(dest_entries) = fs::read_dir(destination) {
        for entry_result in dest_entries {
            let entry = entry_result?;
            if let Some(name) = entry.path().file_name() {
                let name_str = name.to_str().unwrap_or("").to_string();
                dest_files.insert(name_str);
            }
        }
    }

    // Find deleted files (in dest but not in source)
    let deleted_files: HashSet<String> = dest_files.difference(&tracked_files).cloned().collect();

    for deleted in &deleted_files {
        println!("  [delete] removing: {}", deleted);
        // Remove deleted file from destination
        let del_path = destination.join(deleted);
        let _ = fs::remove_file(&del_path);
        // Also remove empty parent directories
        let _ = clean_empty_dirs(del_path.parent().unwrap_or(Path::new(".")));
    }

    println!("Sync complete!");
    Ok(())
}

/// Clean up empty directories
fn clean_empty_dirs(path: &Path) -> IoResult<()> {
    if path.exists() && path.read_dir()?.next().is_none() {
        fs::remove_dir(path)?;
        // Recursively clean parent
        if let Some(parent) = path.parent() {
            let _ = clean_empty_dirs(parent);
        }
    }
    Ok(())
}
