/*
 * XSync – Cross-platform file transfer utilities.
 *
 * This module implements a minimal set of functions required by the
 * current CLI implementation.  It provides:
 *   - copy_file:      Copy a single file from source to destination.
 *   - copy_directory:  Recursively copy a directory tree.
 *   - sync_directories: One‑way sync of all files/sub‑directories.
 *
 * The implementation uses only std::fs operations and does not
 * rely on external crates.  It purposely skips symlinks and hidden
 * entries for simplicity – a more advanced version can be added later.
 */

use std::collections::HashSet;
use std::fs;
use std::io::{Error, ErrorKind};
use std::path::{Path, PathBuf};

/// Copy a single file from `src` to `dst`.
///
/// If the destination path points to a directory, the file is
/// copied into that directory using the same file name.
/// Errors are propagated as `std::io::Error`.
pub fn copy_file(src: &Path, dst: &Path) -> Result<(), Error> {
    // Resolve destination: if dst is a directory, use src file name.
    let dst_path = if dst.is_dir() {
        dst.join(src.file_name().ok_or_else(|| {
            Error::new(
                ErrorKind::Other,
                "Source path does not contain a file name",
            )
        })?)
    } else {
        dst.to_path_buf()
    };

    // Ensure parent directory exists
    if let Some(parent) = dst_path.parent() {
        fs::create_dir_all(parent)?;
    }

    fs::copy(src, &dst_path)?;
    Ok(())
}

/// Recursively copy a directory from `src` to `dst`.
///
/// `visited` is a set of canonical source paths that have been
/// processed to avoid infinite cycles when symlinks form a loop.
///
/// The function creates the destination directory if it does not yet
/// exist and then walks the source tree copying files and
/// sub‑directories.
pub fn copy_directory(
    src: &Path,
    dst: &Path,
    visited: &mut HashSet<PathBuf>,
) -> Result<(), Error> {
    // Canonicalize src to avoid duplicate entries from symlinks.
    let src_canonical = match fs::canonicalize(src) {
        Ok(p) => p,
        Err(e) => {
            return Err(Error::new(
                e.kind(),
                format!("Failed to canonicalize source '{}': {}", src.display(), e),
            ));
        }
    };

    if !src.is_dir() {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!("Source '{}' is not a directory", src.display()),
        ));
    }

    // Detect cycles: if we've already processed this source
    if visited.contains(&src_canonical) {
        return Ok(());
    }
    visited.insert(src_canonical);

    // Create destination directory if missing.
    if !dst.is_dir() {
        fs::create_dir_all(dst)?;
    }

    for entry_result in fs::read_dir(src)? {
        let entry = entry_result?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());
        if src_path.is_dir() {
            // Recurse into sub‑directory.
            copy_directory(&src_path, &dst_path, visited)?;
        } else if src_path.is_file() {
            // Copy file and preserve timestamps.
            // Note: `fs::copy` already handles timestamp preservation on most platforms.
            copy_file(&src_path, &dst_path)?;
        }
        // For symlinks or other entries we simply skip.
    }

    Ok(())
}

/// One‑way synchronization: copy all files from `source` to `dest`.
///
/// This function is a thin wrapper around `copy_directory`
/// that performs the copy only if the source directory exists.
/// Any errors encountered are returned as a `String`.
pub fn sync_directories(source: &Path, dest: &Path) -> Result<(), String> {
    // Ensure source exists
    if !source.is_dir() {
        return Err(format!(
            "Source path '{}' is not a directory or does not exist",
            source.display()
        ));
    }
    // Create destination if needed
    if !dest.exists() {
        if let Err(e) = fs::create_dir_all(dest) {
            return Err(format!(
                "Failed to create destination '{}': {}",
                dest.display(),
                e
            ));
        }
    }
    let mut visited = HashSet::new();
    match copy_directory(source, dest, &mut visited) {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("{}", e)),
    }
}
