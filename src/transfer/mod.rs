/// Transfer module for XSync

use std::fs;
use std::path::Path;
use std::io::{Read, Write, Result as IoResult};
use std::collections::HashSet;

/// Copy a file from source to destination
pub fn copy_file(source: &Path, destination: &Path) -> IoResult<()> {
    // Create parent directories if they don't exist
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)?;
    }

    // Read source file
    let mut source_file = fs::File::open(source)?;
    let mut content = Vec::new();
    source_file.read_to_end(&mut content)?;

    // Write to destination
    let mut dest_file = fs::File::create(destination)?;
    dest_file.write_all(&content)?;

    Ok(())
}

/// Copy directory recursively, tracking files for sync logic
pub fn copy_directory(source: &Path, destination: &Path, tracked_files: &mut HashSet<String>) -> IoResult<()> {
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
            copy_directory(&entry_path, &dest_path, tracked_files)?;
        } else {
            // Copy file and track it
            if copy_file(&entry_path, &dest_path).is_ok() {
                tracked_files.insert(file_name);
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
    copy_directory(source, destination, &mut tracked_files)?;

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
