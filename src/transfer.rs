use std::collections::HashSet;
use std::fs;
use std::io::{Error, ErrorKind};
use std::path::{Path, PathBuf};
use std::io::{Write, BufReader, BufWriter, Read};
use std::fs::File;
use std::fs::OpenOptions;
use std::io::Seek;
use std::io::SeekFrom;
use crate::progress::ReadProgress;

/// Copy a single file from `src` to `dst`.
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

/// Copy a file from `src` to `dst` while reporting the number of
/// bytes copied via the `ReadProgress` structure.
pub fn copy_file_with_progress(src: &Path, dst: &Path) -> Result<(), Error> {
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
    let src_file = File::open(src)?;
    let mut reader = BufReader::new(src_file);
    let mut writer = BufWriter::new(File::create(&dst_path)?);
    let mut progress = ReadProgress::new(&mut reader);
    let buffer_size = 8192;
    let mut buffer = vec![0u8; buffer_size];
    loop {
        let n = progress.read(&mut buffer)?;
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

/// One‑way synchronization: copy all files from `source` to `dest`.
/// This performs a deep copy of the source directory tree.
pub fn sync_directories(source: &Path, dest: &Path) -> Result<(), String> {
    if !source.is_dir() {
        return Err(format!("Source path '{}' is not a directory or does not exist", source.display()));
    }
    if !dest.exists() {
        if let Err(e) = fs::create_dir_all(dest) {
            return Err(format!("Failed to create destination '{}': {}", dest.display(), e));
        }
    }
    let mut visited = HashSet::new();
    match copy_directory(source, dest, &mut visited) {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("{}", e)),
    }
}

/// Resume a file copy that was previously interrupted.
///
/// The progress of an interrupted transfer is stored in `progress_path` as a plain-text
/// number representing the number of bytes already copied.  On the next call the
/// function will read the progress, seek the source file to that offset, and then
/// continue the copy by appending remaining data to the destination file.  The
/// function updates the progress file to the new total (i.e. the full source file
/// length) once the copy completes.
///
/// This is a synchronous blocking API; it has no dependency on async runtimes.
/// It returns `Ok(())` on success or an `io::Error` on failure.
pub fn copy_file_with_resume(src: &Path, dst: &Path, progress_path: &Path) -> Result<(), Error> {
    // Determine the byte offset at which to resume
    let offset_start: u64 = if progress_path.exists() {
        let mut s = String::new();
        std::fs::File::open(progress_path)?.read_to_string(&mut s)?;
        s.trim().parse::<u64>().unwrap_or(0)
    } else {
        0
    };

    // Validate source file length
    let meta = fs::metadata(src)?;
    if offset_start > meta.len() {
        return Err(Error::new(
            ErrorKind::UnexpectedEof,
            format!(
                "Offset {} exceeds source file size {}",
                offset_start,
                meta.len(),
            ),
        ));
    }

    // Calculate final offset after copy completes
    let final_offset: u64 = meta.len();

    // Seek source to starting offset
    let mut src_file = File::open(src)?;
    src_file.seek(SeekFrom::Start(offset_start))?;

    // Open destination file for appending
    let writer = OpenOptions::new().write(true).append(true).create(true).open(dst)?;
    let mut writer = BufWriter::new(writer);
    let mut reader = BufReader::new(src_file);
    let mut buffer = vec![0u8; 8192];
    loop {
        let n = reader.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        writer.write_all(&buffer[..n])?;
    }
    writer.flush()?;

    // Update progress file to reflect the copy completion
    let mut prog_file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(progress_path)?;
    writeln!(prog_file, "{}", final_offset)?;
    Ok(())
}
