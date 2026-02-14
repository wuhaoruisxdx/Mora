use crate::errors::MoraError;
use crate::types::ThumbnailSize;
use std::path::{Path, PathBuf};
use std::collections::HashMap;

pub struct ThumbnailGenerator {
    cache_dir: PathBuf,
}

impl ThumbnailGenerator {
    pub fn new(app_data_dir: &Path) -> Self {
        let cache_dir = app_data_dir.join("thumbnails");
        std::fs::create_dir_all(&cache_dir).ok();
        ThumbnailGenerator { cache_dir }
    }

    /// Get or generate thumbnail. Returns path to thumbnail file.
    pub fn get_thumbnail(
        &self,
        content_hash: &str,
        local_path: &str,
        media_type: &str,
        size: &ThumbnailSize,
    ) -> Result<String, MoraError> {
        let cache_path = self.cache_dir
            .join(content_hash)
            .join(format!("{}.webp", size.as_str()));

        if cache_path.exists() {
            return Ok(cache_path.to_string_lossy().to_string());
        }

        // Create cache directory
        if let Some(parent) = cache_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        match media_type {
            "image" => self.generate_image_thumbnail(local_path, &cache_path, size),
            "video" => self.generate_video_thumbnail(local_path, &cache_path, size),
            "audio" => Ok(self.audio_placeholder(size)),
            _ => Err(MoraError::Thumbnail(format!("Unsupported media type: {}", media_type))),
        }
    }

    /// Batch get thumbnails
    pub fn batch_get_thumbnails(
        &self,
        files: &[(String, String, String, String)], // (id, content_hash, local_path, media_type)
        size: &ThumbnailSize,
    ) -> HashMap<String, String> {
        let mut result = HashMap::new();
        for (id, hash, path, mtype) in files {
            if let Ok(thumb_path) = self.get_thumbnail(hash, path, mtype, size) {
                result.insert(id.clone(), thumb_path);
            }
        }
        result
    }

    fn generate_image_thumbnail(
        &self,
        src_path: &str,
        dst_path: &Path,
        size: &ThumbnailSize,
    ) -> Result<String, MoraError> {
        let img = image::open(src_path)
            .map_err(|e| MoraError::Thumbnail(format!("Failed to open image: {}", e)))?;

        let pixels = size.pixels();
        let thumbnail = img.resize_to_fill(
            pixels,
            pixels,
            image::imageops::FilterType::Lanczos3,
        );

        thumbnail.save(dst_path)
            .map_err(|e| MoraError::Thumbnail(format!("Failed to save thumbnail: {}", e)))?;

        Ok(dst_path.to_string_lossy().to_string())
    }

    fn generate_video_thumbnail(
        &self,
        _src_path: &str,
        _dst_path: &Path,
        size: &ThumbnailSize,
    ) -> Result<String, MoraError> {
        // ffmpeg integration - return placeholder for now
        Ok(self.video_placeholder(size))
    }

    fn audio_placeholder(&self, _size: &ThumbnailSize) -> String {
        "audio-placeholder".to_string()
    }

    fn video_placeholder(&self, _size: &ThumbnailSize) -> String {
        "video-placeholder".to_string()
    }

    /// Evict old thumbnails until cache size is under 80% of max_size_mb.
    pub fn evict_cache(&self, max_size_mb: u64) -> Result<u64, MoraError> {
        let target_bytes = max_size_mb * 1024 * 1024 * 80 / 100; // 80% threshold

        // Collect all files with metadata
        let mut entries: Vec<(PathBuf, u64, std::time::SystemTime)> = Vec::new();
        self.collect_cache_files(&self.cache_dir, &mut entries)?;

        let total_size: u64 = entries.iter().map(|(_, size, _)| size).sum();

        if total_size <= target_bytes {
            return Ok(0);
        }

        // Sort by access time ascending (oldest first)
        entries.sort_by_key(|(_, _, time)| *time);

        let mut freed: u64 = 0;
        let mut current = total_size;

        for (path, size, _) in &entries {
            if current <= target_bytes {
                break;
            }
            if std::fs::remove_file(path).is_ok() {
                freed += size;
                current -= size;
            }
        }

        // Clean up empty directories
        self.cleanup_empty_dirs(&self.cache_dir);

        Ok(freed)
    }

    fn collect_cache_files(
        &self,
        dir: &Path,
        entries: &mut Vec<(PathBuf, u64, std::time::SystemTime)>,
    ) -> Result<(), MoraError> {
        if !dir.exists() {
            return Ok(());
        }
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                self.collect_cache_files(&path, entries)?;
            } else {
                let metadata = entry.metadata()?;
                let modified = metadata.modified().unwrap_or(std::time::SystemTime::UNIX_EPOCH);
                entries.push((path, metadata.len(), modified));
            }
        }
        Ok(())
    }

    fn cleanup_empty_dirs(&self, dir: &Path) {
        if let Ok(mut read_dir) = std::fs::read_dir(dir) {
            // Check if directory is empty
            if read_dir.next().is_none() && dir != self.cache_dir {
                std::fs::remove_dir(dir).ok();
            }
        }
    }
}
