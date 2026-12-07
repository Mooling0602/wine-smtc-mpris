use std::{
    fs,
    path::{Path, PathBuf},
};

use base64::{engine::general_purpose::STANDARD, Engine as _};
use protocol::{Artwork, MAX_ARTWORK_BYTES};

/// On-disk cache for inline artwork received from the Windows application.
///
/// Only one image is kept at a time. Files are named by a stable hash of the
/// payload so the desktop can reuse a URL while the same cover is displayed.
pub struct ArtworkCache {
    directory: PathBuf,
    current: Option<PathBuf>,
}

impl ArtworkCache {
    pub fn new(directory: PathBuf) -> Self {
        if let Err(error) = fs::create_dir_all(&directory) {
            eprintln!("wine-smtc-mpris cannot create artwork cache {directory:?}: {error}");
        } else {
            remove_stale_files(&directory);
        }

        Self {
            directory,
            current: None,
        }
    }

    /// Store one artwork payload and return the MPRIS art URL for it.
    pub fn store(&mut self, artwork: Option<&Artwork>) -> Option<String> {
        let Some(artwork) = artwork else {
            self.clear();
            return None;
        };

        let data = match artwork {
            Artwork::Data { data } => data,
            Artwork::Url { url } => {
                self.clear();
                if url.starts_with("https://") || url.starts_with("http://") {
                    return Some(url.clone());
                }
                eprintln!("wine-smtc-mpris ignored unsupported artwork URL {url:?}");
                return None;
            }
        };
        let bytes = match STANDARD.decode(data) {
            Ok(bytes) if !bytes.is_empty() && bytes.len() <= MAX_ARTWORK_BYTES => bytes,
            Ok(bytes) => {
                eprintln!(
                    "wine-smtc-mpris ignored artwork payload: {} bytes",
                    bytes.len()
                );
                return None;
            }
            Err(error) => {
                eprintln!("wine-smtc-mpris ignored invalid artwork payload: {error}");
                return None;
            }
        };

        let extension = image_extension(&bytes)?;
        let path = self
            .directory
            .join(format!("{:016x}.{extension}", fnv1a64(&bytes)));

        if self.current.as_ref() != Some(&path) {
            if let Err(error) = fs::write(&path, bytes) {
                eprintln!("wine-smtc-mpris cannot write artwork cache {path:?}: {error}");
                return None;
            }
            if let Some(previous) = self.current.replace(path.clone()) {
                let _ = fs::remove_file(previous);
            }
        }

        Some(format!("file://{}", path.to_string_lossy()))
    }

    pub fn clear(&mut self) {
        if let Some(path) = self.current.take() {
            let _ = fs::remove_file(path);
        }
    }
}

/// Remove files left behind by a previous daemon instance.
fn remove_stale_files(directory: &Path) {
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        if entry.file_type().is_ok_and(|kind| kind.is_file()) {
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// Stable 64-bit FNV-1a hash.
///
/// The standard library hasher is free to change between releases; track IDs
/// and cache names must stay stable across daemon restarts.
pub fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn image_extension(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        Some("jpg")
    } else if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("png")
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some("gif")
    } else if bytes.starts_with(b"BM") {
        Some("bmp")
    } else if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("webp")
    } else {
        eprintln!("wine-smtc-mpris ignored artwork with an unknown image format");
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_directory() -> PathBuf {
        std::env::temp_dir().join(format!(
            "wine-smtc-mpris-artwork-test-{}",
            std::process::id()
        ))
    }

    #[test]
    fn artwork_cache_writes_and_clears_png() {
        let directory = test_directory();
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).unwrap();

        let png = b"\x89PNG\r\n\x1a\ncover".to_vec();
        let artwork = Artwork::Data {
            data: STANDARD.encode(&png),
        };
        let mut cache = ArtworkCache::new(directory.clone());

        let url = cache.store(Some(&artwork)).unwrap();
        let path = PathBuf::from(url.strip_prefix("file://").unwrap());
        assert!(path.starts_with(&directory));
        assert_eq!(
            path.extension().and_then(|extension| extension.to_str()),
            Some("png")
        );
        assert_eq!(fs::read(&path).unwrap(), png);

        let remote_artwork = Artwork::Url {
            url: "https://example.test/cover.jpg".into(),
        };
        assert_eq!(
            cache.store(Some(&remote_artwork)),
            Some("https://example.test/cover.jpg".into())
        );
        assert!(!path.exists());
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn cache_discards_files_from_a_previous_run() {
        let directory = test_directory().with_extension("stale");
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).unwrap();
        let stale = directory.join("stale.png");
        fs::write(&stale, b"old").unwrap();

        let _cache = ArtworkCache::new(directory.clone());
        assert!(!stale.exists());
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn fnv_hash_is_stable() {
        assert_eq!(fnv1a64(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a64(b"a"), 0xaf63_dc4c_8601_ec8c);
    }
}
