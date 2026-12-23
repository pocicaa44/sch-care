use image::{imageops::FilterType, ImageFormat, ImageReader};
use std::io::Cursor;
use std::path::{Path, PathBuf};
use tokio::sync::Semaphore;
use uuid::Uuid;

use crate::error::ApiError;

const MAX_FULL_DIM: u32 = 1920;
const MAX_THUMB_DIM: u32 = 300;
const MAX_DECODE_PIXELS: u64 = 40_000_000;

#[derive(Debug, Clone)]
pub struct StoredImage {
    pub storage_key: String,
    pub thumb_key: String,
    pub mime_type: String,
    pub original_size: i32,
    pub stored_size: i32,
    pub width: i32,
    pub height: i32,
}

/// Validates image format purely from magic bytes (PRD 9.1, 9.2).
pub fn detect_allowed_format(bytes: &[u8]) -> Option<ImageFormat> {
    if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        return Some(ImageFormat::Jpeg);
    }
    if bytes.len() >= 8 && &bytes[0..8] == b"\x89PNG\r\n\x1a\n" {
        return Some(ImageFormat::Png);
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some(ImageFormat::WebP);
    }
    None
}

/// Decodes, strips EXIF/metadata by re-encoding raw pixels to WebP,
/// resizes to max 1920x1920 plus a 300px thumbnail, and saves safely under UUID keys.
/// Acquires `semaphore` to cap CPU/RAM spikes on low-resource hosts (Celeron N2840).
pub async fn process_and_store_image(
    bytes: Vec<u8>,
    max_file_mb: usize,
    storage_dir: &Path,
    semaphore: &Semaphore,
) -> Result<StoredImage, ApiError> {
    let max_bytes = max_file_mb.max(1) * 1024 * 1024;
    if bytes.is_empty() {
        return Err(ApiError::unprocessable("EMPTY_FILE", "File gambar kosong."));
    }
    if bytes.len() > max_bytes {
        return Err(ApiError::unprocessable(
            "FILE_TOO_LARGE",
            format!("Ukuran gambar melebihi batas {max_file_mb} MB."),
        ));
    }

    let format = detect_allowed_format(&bytes).ok_or_else(|| {
        ApiError::unprocessable(
            "INVALID_IMAGE_FORMAT",
            "Format gambar harus JPEG, PNG, atau WEBP yang valid.",
        )
    })?;

    let _permit = semaphore.acquire().await.map_err(ApiError::internal)?;
    let original_size = i32::try_from(bytes.len()).unwrap_or(i32::MAX);

    let (full_webp, thumb_webp, width, height) = tokio::task::spawn_blocking(move || {
        let mut reader = ImageReader::with_format(Cursor::new(&bytes), format);
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(12_000);
        limits.max_image_height = Some(12_000);
        limits.max_alloc = Some(MAX_DECODE_PIXELS * 4);
        reader.limits(limits);

        let decoded = reader.decode().map_err(|_| {
            ApiError::unprocessable(
                "CORRUPT_IMAGE",
                "File gambar rusak atau tidak dapat dibaca.",
            )
        })?;

        // Re-encoding decoded pixel buffers inherently drops EXIF, GPS, and embedded comments.
        let full = if decoded.width() > MAX_FULL_DIM || decoded.height() > MAX_FULL_DIM {
            decoded.resize(MAX_FULL_DIM, MAX_FULL_DIM, FilterType::Triangle)
        } else {
            decoded
        };
        let thumb = full.resize(MAX_THUMB_DIM, MAX_THUMB_DIM, FilterType::Triangle);

        let (w, h) = (full.width(), full.height());
        let mut full_out = Vec::new();
        full.write_to(&mut Cursor::new(&mut full_out), ImageFormat::WebP)
            .map_err(|e| ApiError::internal(anyhow::anyhow!("webp encode failed: {e}")))?;

        let mut thumb_out = Vec::new();
        thumb
            .write_to(&mut Cursor::new(&mut thumb_out), ImageFormat::WebP)
            .map_err(|e| ApiError::internal(anyhow::anyhow!("thumb encode failed: {e}")))?;

        Ok::<_, ApiError>((full_out, thumb_out, w, h))
    })
    .await
    .map_err(ApiError::internal)??;

    let id = Uuid::new_v4();
    let storage_key = format!("full/{id}.webp");
    let thumb_key = format!("thumb/{id}.webp");

    write_atomic(storage_dir.join(&storage_key), &full_webp).await?;
    if let Err(err) = write_atomic(storage_dir.join(&thumb_key), &thumb_webp).await {
        let _ = tokio::fs::remove_file(storage_dir.join(&storage_key)).await;
        return Err(err);
    }

    Ok(StoredImage {
        storage_key,
        thumb_key,
        mime_type: "image/webp".to_string(),
        original_size,
        stored_size: i32::try_from(full_webp.len()).unwrap_or(i32::MAX),
        width: i32::try_from(width).unwrap_or(1),
        height: i32::try_from(height).unwrap_or(1),
    })
}

async fn write_atomic(path: PathBuf, data: &[u8]) -> Result<(), ApiError> {
    if let Some(parent) = path.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(ApiError::internal)?;
    }
    let tmp = path.with_extension("webp.tmp");
    tokio::fs::write(&tmp, data)
        .await
        .map_err(ApiError::internal)?;
    tokio::fs::rename(&tmp, &path)
        .await
        .map_err(ApiError::internal)?;
    Ok(())
}

/// Ensures storage keys cannot escape `storage_dir`.
pub fn safe_resolve(storage_dir: &Path, key: &str) -> Result<PathBuf, ApiError> {
    if key.contains("..") || key.starts_with('/') || key.starts_with('\\') || key.contains('\0') {
        return Err(ApiError::bad_request(
            "INVALID_KEY",
            "Path file tidak valid.",
        ));
    }
    Ok(storage_dir.join(key))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_magic_bytes_only() {
        assert_eq!(
            detect_allowed_format(&[0xFF, 0xD8, 0xFF, 0xE0]),
            Some(ImageFormat::Jpeg)
        );
        assert_eq!(
            detect_allowed_format(b"\x89PNG\r\n\x1a\nxxxx"),
            Some(ImageFormat::Png)
        );
        assert_eq!(
            detect_allowed_format(b"RIFF1234WEBPxxxx"),
            Some(ImageFormat::WebP)
        );
        assert_eq!(detect_allowed_format(b"<svg></svg>"), None);
        assert_eq!(detect_allowed_format(b"GIF89a"), None);
    }

    #[tokio::test]
    async fn processes_png_to_webp_and_thumb() {
        let mut buf = Vec::new();
        let img = image::RgbaImage::from_pixel(400, 300, image::Rgba([37, 99, 235, 255]));
        image::DynamicImage::ImageRgba8(img)
            .write_to(&mut Cursor::new(&mut buf), ImageFormat::Png)
            .unwrap();

        let dir = std::env::temp_dir().join(format!("sch-care-img-test-{}", Uuid::new_v4()));
        let sem = Semaphore::new(1);
        let stored = process_and_store_image(buf, 5, &dir, &sem).await.unwrap();
        assert_eq!(stored.mime_type, "image/webp");
        assert!(dir.join(&stored.storage_key).exists());
        assert!(dir.join(&stored.thumb_key).exists());
        assert_eq!(stored.width, 400);
        assert_eq!(stored.height, 300);
        let _ = tokio::fs::remove_dir_all(&dir).await;
    }

    #[test]
    fn safe_resolve_blocks_traversal() {
        let dir = Path::new("/srv/sch-care/storage");
        assert!(safe_resolve(dir, "../etc/passwd").is_err());
        assert!(safe_resolve(dir, "/etc/passwd").is_err());
        assert!(safe_resolve(dir, "full/abc.webp").is_ok());
    }
}
