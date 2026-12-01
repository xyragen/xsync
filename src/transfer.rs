use std::collections::HashSet;
use std::fs;
use std::io::{self, Read, Write, Seek, SeekFrom, BufWriter};
use std::path::{Path, PathBuf};

use crate::progress::ReadProgress;

/// Copy a single file from `src` to `dst`.
/// If `dst` is a directory, the file is copied into that directory
/// preserving the source file name.
pub fn copy_file(src: &Path, dst: &Path) -> Result<(), io::Error> {
    let dst_path = if dst.is_dir() {
        let file_name = src
            .file_name()
            .ok_or_else(||
                io::Error::new(io::ErrorKind::Other, "Source path does not contain a file name")
            )?;
        dst.join(file_name)
    } else {
        dst.to_path_buf()
    };

    if let Some(parent) = dst_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::copy(src, &dst_path)?;
    Ok(())
}

/// Copy a file with progress reporting using `ReadProgress`.
pub fn copy_file_with_progress(src: &Path, dst: &Path) -> Result<(), io::Error> {
    let dst_path = if dst.is_dir() {
        let file_name = src
            .file_name()
            .ok_or_else(|| io::Error::new(io::ErrorKind::Other, "Source path does not contain a file name"))?;
        dst.join(file_name)
    } else {
        dst.to_path_buf()
    };

    if let Some(parent) = dst_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut src_file = fs::File::open(src)?;
    let mut reader = ReadProgress::new(&mut src_file);
    let mut writer = BufWriter::new(fs::File::create(&dst_path)?);
    let mut buffer = [0u8; 8192];
    loop {
        let n = reader.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        writer.write_all(&buffer[..n])?;
    }
    writer.flush()?;
    Ok(())
}

/// Recursively copy a directory from `src` to `dst`.
pub fn copy_directory(
    src: &Path,
    dst: &Path,
    visited: &mut HashSet<PathBuf>,
) -> Result<(), io::Error> {
    let src_canonical = fs::canonicalize(src)?;
    if !src.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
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
    for entry_res in fs::read_dir(src)? {
        let entry = entry_res?;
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

/// One‑way synchronization: copy all files from `source` to `dest`.
pub fn sync_directories(source: &Path, dest: &Path) -> Result<(), Box<dyn std::error::Error>> {
    if !source.is_dir() {
        return Err(Box::new(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("Source path '{}' is not a directory or does not exist", source.display()),
        )));
    }
    if !dest.exists() {
        fs::create_dir_all(dest)?;
    }
    let mut visited = HashSet::new();
    copy_directory(source, dest, &mut visited)?;
    Ok(())
}

/// Copy a file with resume support. The progress of an interrupted transfer is
/// stored in `progress_path` as a single number representing bytes copied.
pub fn copy_file_with_resume(src: &Path, dst: &Path, progress_path: &Path) -> Result<(), io::Error> {
    // read starting offset
    let offset_start: u64 = if progress_path.exists() {
        let mut s = String::new();
        let mut f = fs::File::open(progress_path)?;
        f.read_to_string(&mut s)?;
        s.trim().parse::<u64>().unwrap_or(0)
    } else {
        0
    };
    let src_meta = fs::metadata(src)?;
    if offset_start > src_meta.len() {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            format!(
                "Offset {} exceeds source file length {}",
                offset_start,
                src_meta.len(),
            ),
        ));
    }
    let final_offset: u64 = src_meta.len();
    let mut src_file = fs::File::open(src)?;
    src_file.seek(SeekFrom::Start(offset_start))?;
    let writer = fs::OpenOptions::new()
        .write(true)
        .append(true)
        .create(true)
        .open(dst)?;
    let mut writer = BufWriter::new(writer);
    let mut buffer = [0u8; 8192];
    loop {
        let n = src_file.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        writer.write_all(&buffer[..n])?;
    }
    writer.flush()?;
    // update progress file
    let mut prog_file = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(progress_path)?;
    writeln!(prog_file, "{}", final_offset)?;
    Ok(())
}