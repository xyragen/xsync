use std::fs::{self, File, OpenOptions};
use std::io::Write;
use xsync::transfer::{copy_directory, sync_directories, copy_file_with_progress, copy_file_with_resume};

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
fn test_copy_file_with_resume() -> Result<(), Box<dyn std::error::Error>> {
    // Set up temp dir
    let tmp = make_temp_dir()?;
    let src_file = tmp.path().join("src.txt");
    let dest_file = tmp.path().join("dest.txt");
    let progress_file = tmp.path().join("progress.txt");

    // Create 1KB of data
    let content: Vec<u8> = vec![b'a'; 1024];
    std::fs::write(&src_file, &content)?;

    // Write first half to destination to simulate partial copy
    {
        let mut dest_f = OpenOptions::new().write(true).create(true).open(&dest_file)?;
        dest_f.write_all(&content[..512])?;
    }

    // Write progress offset (512)
    std::fs::write(&progress_file, "512")?;

    // Resume copying
    copy_file_with_resume(&src_file, &dest_file, &progress_file)?;

    // Validate final content matches source
    let dest_content = std::fs::read(&dest_file)?;
    assert_eq!(dest_content, content);

    // Validate progress file now records full length
    let progress = std::fs::read_to_string(&progress_file)?;
    assert_eq!(progress.trim(), "1024");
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
