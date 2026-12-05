use laravel::http::UploadedFile;
use laravel::storage;

use crate::services::rss_sync::is_valid_non_gif_image_url;

pub fn validate_pasted_image_url(raw: &str) -> Result<String, &'static str> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("URL gambar tidak boleh kosong.");
    }

    if !is_valid_non_gif_image_url(trimmed) {
        return Err("URL harus berupa tautan http(s) gambar yang valid dan bukan format GIF.");
    }

    Ok(trimmed.to_string())
}

pub async fn store_uploaded_thumbnail(file: &UploadedFile) -> laravel::Result<Result<String, &'static str>> {
    let bytes = file.bytes().await?;
    if bytes.is_empty() {
        return Ok(Err("File gambar kosong."));
    }

    if bytes.len() > 5 * 1024 * 1024 {
        return Ok(Err("Ukuran file gambar maksimal 5 MB."));
    }

    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return Ok(Err("Format gambar GIF tidak diperbolehkan."));
    }

    let Some(ext) = detect_allowed_image_extension(&bytes, file.client_extension()) else {
        return Ok(Err("Format gambar harus JPG/JPEG, PNG, WebP, atau AVIF (GIF ditolak)."));
    };

    let filename = format!("{}.{ext}", laravel::str::uuid());
    let stored_path = file.store_as("thumbnails", &filename).disk("uploads").await?;

    Ok(Ok(format!("/uploads/{stored_path}")))
}

pub async fn delete_local_thumbnail_if_owned(thumbnail: Option<&str>) {
    let Some(path) = thumbnail else {
        return;
    };

    let Some(rel_path) = path.strip_prefix("/uploads/") else {
        return;
    };

    if let Ok(disk) = storage::disk("uploads") {
        let _ = disk.delete(rel_path).await;
    }
}

fn detect_allowed_image_extension(bytes: &[u8], client_ext: Option<&str>) -> Option<&'static str> {
    if let Some(ext) = client_ext
        && ext.eq_ignore_ascii_case("gif")
    {
        return None;
    }

    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Some("jpg");
    }

    if bytes.starts_with(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]) {
        return Some("png");
    }

    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some("webp");
    }

    if bytes.len() >= 12 && &bytes[4..8] == b"ftyp" {
        let brand = &bytes[8..12];
        if brand == b"avif" || brand == b"avis" || brand == b"mif1" {
            return Some("avif");
        }
    }

    None
}
