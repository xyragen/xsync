use std::path::PathBuf;

use xsync::hash::hash_file;
use tempfile::TempDir;

/// Known SHA‑256 hash of the string "hello world".
const HELLO_WORLD_SHA256: &str = "b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9";
/// SHA‑256 of an empty string.
const EMPTY_SHA256: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

#[test]
fn test_hash_file_with_content() {
    let tmp = TempDir::new().unwrap();
    let file_path: PathBuf = tmp.path().join("hello.txt");
    std::fs::write(&file_path, "hello world").unwrap();
    let hash = hash_file(&file_path).unwrap();
    assert_eq!(hash, HELLO_WORLD_SHA256);
}

#[test]
fn test_hash_empty_file() {
    let tmp = TempDir::new().unwrap();
    let empty_path: PathBuf = tmp.path().join("empty.txt");
    std::fs::write(&empty_path, "").unwrap();
    let hash = hash_file(&empty_path).unwrap();
    assert_eq!(hash, EMPTY_SHA256);
}
