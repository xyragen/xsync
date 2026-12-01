use std::fs::{self, File};
use std::io::Write;
use xsync::transfer::{copy_directory, sync_directories, copy_file_with_progress};

fn make_temp_dir() -> Result<tempfile::TempDir, std::io::Error> {
    tempfile::TempDir::new()
}

#[test]
fn test_copy_file_with_progress() -> Result<(), Box<dyn std::error::Error>> {
    let tmp = make_temp_dir()?;
    let src_file = tmp.path().join("src.txt");
    let dest_dir = tmp.path().join("dest_dir");
    fs::create_dir_all(&dest_dir)?;
    let dest_file = dest_dir.join("dest.txt");
    File::create(&src_file)?.write_all(b"hello world")?;
    copy_file_with_progress(&src_file, &dest_file)?;
    let content = fs::read_to_string(&dest_file)?;
    assert_eq!(content, "hello world");
    Ok(())
}

#[test]
fn test_copy_directory() -> Result<(), Box<dyn std::error::Error>> {
    let tmp = make_temp_dir()?;
    let src_dir = tmp.path().join("src");
    let dest_dir = tmp.path().join("dest");
    fs::create_dir_all(&src_dir)?;
    let sub_dir = src_dir.join("a").join("b");
    fs::create_dir_all(&sub_dir)?;
    let file_path = sub_dir.join("file.txt");
    File::create(&file_path)?.write_all(b"content")?;
    let mut visited = std::collections::HashSet::new();
    copy_directory(&src_dir, &dest_dir, &mut visited)?;
    let result_file = dest_dir.join("a").join("b").join("file.txt");
    let content = fs::read_to_string(result_file)?;
    assert_eq!(content, "content");
    Ok(())
}

#[test]
fn test_sync_directories() -> Result<(), Box<dyn std::error::Error>> {
    let tmp = make_temp_dir()?;
    let src_dir = tmp.path().join("src");
    let dest_dir = tmp.path().join("dest");
    fs::create_dir_all(&src_dir)?;
    let file_path = src_dir.join("file.txt");
    File::create(&file_path)?.write_all(b"sync me")?;
    assert!(!dest_dir.exists());
    sync_directories(&src_dir, &dest_dir)?;
    assert!(dest_dir.exists());
    let content = fs::read_to_string(dest_dir.join("file.txt"))?;
    assert_eq!(content, "sync me");
    Ok(())
}
