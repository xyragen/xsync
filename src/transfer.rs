use std::collections::HashSet;
use std::fs;
use std::io::{Error, ErrorKind};
use std::path::{Path, PathBuf};

pub fn copy_file(src: &Path, dst: &Path) -> Result<(), Error> {
    let dst_path = if dst.is_dir() {
        dst.join(src.file_name().ok_or_else(|| {
            Error::new(ErrorKind::Other, "Source path does not contain a file name")
        })?)
    } else {
        dst.to_path_buf()
    };
    if let Some(parent) = dst_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::copy(src, &dst_path)?;
    Ok(())
}

pub fn copy_directory(
    src: &Path,
    dst: &Path,
    visited: &mut HashSet<PathBuf>,
) -> Result<(), Error> {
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
    if visited.contains(&src_canonical) {
        return Ok(());
    }
    visited.insert(src_canonical);
    if !dst.is_dir() {
        fs::create_dir_all(dst)?;
    }
    for entry_result in fs::read_dir(src)? {
        let entry = entry_result?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());
        if src_path.is_dir() {
            copy_directory(&src_path, &dst_path, visited)?;
        } else if src_path.is_file() {
            copy_file(&src_path, &dst_path)?;
        }
    }
    Ok(())
}

pub fn sync_directories(source: &Path, dest: &Path) -> Result<(), String> {
    if !source.is_dir() {
        return Err(format!(
            "Source path '{}' is not a directory or does not exist",
            source.display(),
        ));
    }
    if !dest.exists() {
        if let Err(e) = fs::create_dir_all(dest) {
            return Err(format!(
                "Failed to create destination '{}': {}",
                dest.display(),
                e,
            ));
        }
    }
    let mut visited = HashSet::new();
    match copy_directory(source, dest, &mut visited) {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("{}", e)),
    }
}
