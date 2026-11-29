/// Transfer module for XSync

use std::fs;
use std::path::Path;
use std::io::{Read, Write, Result as IoResult};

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

/// Copy directory recursively
pub fn copy_directory(source: &Path, destination: &Path) -> IoResult<()> {
    // Create destination directory
    if !destination.exists() {
        fs::create_dir_all(destination)?;
    }

    // Read source directory entries
    let mut entries = fs::read_dir(source)?;

    while let Some(entry) = entries.next() {
        let entry = entry?;
        let entry_path = entry.path();
        let file_name = match entry.path().file_name() {
            Some(name) => name.to_str().unwrap_or("").to_string(),
            None => String::new(),
        };
        let dest_path = destination.join(&file_name);

        // Recursively copy subdirectories and files
        if entry.file_type()?.is_dir() {
            copy_directory(&entry_path, &dest_path)?;
        } else {
            copy_file(&entry_path, &dest_path)?;
        }
    }

    Ok(())
}
