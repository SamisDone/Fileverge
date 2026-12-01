//! Streaming SHA-256 that refuses to vouch for a file that changed while it was read (PRD §16.2).

use std::fs::File;
use std::io::{self, Read};
use std::path::Path;
use std::time::SystemTime;

use sha2::{Digest, Sha256};

use crate::cancel::CancelToken;

/// Read buffer size per worker. Large enough for sequential throughput, small enough to keep
/// cancellation responsive on slow drives.
pub const HASH_BUFFER_BYTES: usize = 256 * 1024;

#[derive(Debug)]
pub enum HashError {
    Cancelled,
    /// Size or modification time no longer matches what the scan recorded, or changed mid-read.
    Changed,
    Io(io::Error),
}

impl From<io::Error> for HashError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// What the scan observed. Hashing fails with [`HashError::Changed`] if the file no longer matches.
#[derive(Debug, Clone, Copy)]
pub struct Expected {
    pub size: u64,
    pub modified: Option<SystemTime>,
}

/// Hashes `path` in fixed-size chunks, reporting each chunk's length to `on_bytes`.
pub fn hash_file(
    path: &Path,
    expected: Expected,
    buffer: &mut [u8],
    cancel: &CancelToken,
    on_bytes: &mut dyn FnMut(u64),
) -> Result<String, HashError> {
    let mut file = File::open(path)?;
    ensure_unchanged(&file, expected)?;

    let mut hasher = Sha256::new();
    let mut total: u64 = 0;
    loop {
        if cancel.is_cancelled() {
            return Err(HashError::Cancelled);
        }
        let read = match file.read(buffer) {
            Ok(0) => break,
            Ok(read) => read,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error.into()),
        };
        hasher.update(&buffer[..read]);
        total += read as u64;
        on_bytes(read as u64);
    }

    if total != expected.size {
        return Err(HashError::Changed);
    }
    ensure_unchanged(&file, expected)?;
    Ok(to_hex(&hasher.finalize()))
}

fn ensure_unchanged(file: &File, expected: Expected) -> Result<(), HashError> {
    let metadata = file.metadata()?;
    if metadata.len() != expected.size || metadata.modified().ok() != expected.modified {
        return Err(HashError::Changed);
    }
    Ok(())
}

fn to_hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    bytes.iter().fold(String::with_capacity(bytes.len() * 2), |mut hex, byte| {
        let _ = write!(hex, "{byte:02x}");
        hex
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn hash_bytes(contents: &[u8]) -> Result<String, HashError> {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("f.bin");
        fs::write(&path, contents).unwrap();
        let metadata = fs::metadata(&path).unwrap();
        let expected = Expected { size: metadata.len(), modified: metadata.modified().ok() };
        hash_file(&path, expected, &mut vec![0; 1024], &CancelToken::new(), &mut |_| {})
    }

    #[test]
    fn known_vectors() {
        assert_eq!(hash_bytes(b"").unwrap(), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(hash_bytes(b"abc").unwrap(), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }

    #[test]
    fn streaming_matches_one_shot_digest_across_many_chunks() {
        let contents: Vec<u8> = (0..100_000u32).map(|i| (i % 251) as u8).collect();
        assert_eq!(hash_bytes(&contents).unwrap(), to_hex(&Sha256::digest(&contents)));
    }

    #[test]
    fn reports_bytes_and_honours_cancellation() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("f.bin");
        fs::write(&path, vec![7u8; 10_000]).unwrap();
        let metadata = fs::metadata(&path).unwrap();
        let expected = Expected { size: metadata.len(), modified: metadata.modified().ok() };

        let cancel = CancelToken::new();
        let mut seen = 0;
        let result = hash_file(&path, expected, &mut vec![0; 1000], &cancel, &mut |n| {
            seen += n;
            if seen >= 3000 {
                cancel.cancel();
            }
        });
        assert!(matches!(result, Err(HashError::Cancelled)));
        assert_eq!(seen, 3000);
    }

    #[test]
    fn rejects_a_file_whose_size_no_longer_matches_the_scan() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("f.bin");
        fs::write(&path, b"grown since scan").unwrap();
        let expected = Expected { size: 3, modified: fs::metadata(&path).unwrap().modified().ok() };
        let result = hash_file(&path, expected, &mut [0; 64], &CancelToken::new(), &mut |_| {});
        assert!(matches!(result, Err(HashError::Changed)));
    }
}
