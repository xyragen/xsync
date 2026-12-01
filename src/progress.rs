use std::io::{Read, Result};

/// A simple wrapper around a reader that counts the amount of data read.
pub struct ReadProgress<R> {
    inner: R,
    bytes_read: u64,
}

impl<R> ReadProgress<R> {
    /// Create a new `ReadProgress` from an underlying reader.
    pub fn new(inner: R) -> Self {
        Self { inner, bytes_read: 0 }
    }

    /// Return how many bytes have been read so far.
    pub fn bytes_read(&self) -> u64 {
        self.bytes_read
    }
}

impl<R: Read> Read for ReadProgress<R> {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        let n = self.inner.read(buf)?;
        self.bytes_read += n as u64;
        Ok(n)
    }
}
