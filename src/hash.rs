use std::fs::File;
use std::io::{Error, Read};
use std::path::Path;

use sha2::{Digest, Sha256};

/// Calculate the SHA‑256 hash of a file.
///
/// Returns the hash as a lowercase hexadecimal string.
pub fn hash_file(path: &Path) -> Result<String, Error> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 8192];
    loop {
        let n = file.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        hasher.update(&buffer[..n]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}
