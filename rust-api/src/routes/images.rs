use axum::{
    Json,
    extract::{Multipart, Path as AxumPath},
    http::{StatusCode, header},
    response::IntoResponse,
};

use crate::image_processing::validation::decode_image;
use image::GenericImageView;
use serde_json::{Value, json};
use std::path::Path;
use tokio::fs;

// ==========================================
// UPLOAD IMAGE
// ==========================================

pub async fn upload_image(mut multipart: Multipart) -> Result<Json<Value>, (StatusCode, String)> {
    while let Some(mut field) = multipart
        .next_field()
        .await
        .map_err(|_| (StatusCode::BAD_REQUEST, "Invalid upload".to_string()))?
    {
        let filename = field.file_name().unwrap_or("image").to_string();

        let mut bytes = Vec::new();

        while let Some(chunk) = field
            .chunk()
            .await
            .map_err(|_| (StatusCode::BAD_REQUEST, "Could not read file".to_string()))?
        {
            if bytes.len().saturating_add(chunk.len()) > 10 * 1024 * 1024 {
                return Err((
                    StatusCode::PAYLOAD_TOO_LARGE,
                    "Image exceeds the 10MB limit".to_string(),
                ));
            }

            bytes.extend_from_slice(&chunk);
        }

        if bytes.is_empty() {
            return Err((
                StatusCode::BAD_REQUEST,
                "Uploaded file is empty".to_string(),
            ));
        }

        let (decoded, format) = decode_image(&bytes).map_err(|error| {
            let status = if error == "Image dimensions are too large."
                || error == "Image exceeds allowed resource limits."
            {
                StatusCode::PAYLOAD_TOO_LARGE
            } else {
                StatusCode::BAD_REQUEST
            };

            (status, error)
        })?;

        let extension = match format {
            image::ImageFormat::Jpeg => "jpg",
            image::ImageFormat::Png => "png",
            image::ImageFormat::WebP => "webp",
            _ => {
                return Err((
                    StatusCode::UNSUPPORTED_MEDIA_TYPE,
                    "Only JPG, PNG and WebP images are supported".to_string(),
                ));
            }
        };

        let dimensions = decoded.dimensions();

        fs::create_dir_all("uploads").await.map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Could not create upload folder".to_string(),
            )
        })?;

        let unique_name = format!("image_{}.{}", uuid::Uuid::new_v4(), extension);

        let save_path = Path::new("uploads").join(&unique_name);

        fs::write(&save_path, &bytes).await.map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Could not save image".to_string(),
            )
        })?;

        return Ok(Json(json!({
            "message": "Image uploaded and saved successfully",
            "original_filename": filename,
            "saved_filename": unique_name,
            "format": format!("{:?}", format),
            "size_bytes": bytes.len(),
            "width": dimensions.0,
            "height": dimensions.1,
            "storage": "temporary"
        })));
    }

    Err((StatusCode::BAD_REQUEST, "No image was uploaded".to_string()))
}

// ==========================================
// GET SAVED IMAGE
// ==========================================

pub async fn get_image(
    AxumPath(filename): AxumPath<String>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    let Some((id, extension)) = filename
        .strip_prefix("image_")
        .and_then(|name| name.split_once('.'))
    else {
        return Err((
            StatusCode::BAD_REQUEST,
            "Invalid image filename".to_string(),
        ));
    };

    uuid::Uuid::parse_str(id)
        .map_err(|_| (StatusCode::BAD_REQUEST, "Invalid image ID".to_string()))?;

    let content_type = match extension {
        "jpg" => "image/jpeg",
        "png" => "image/png",
        "webp" => "image/webp",
        _ => {
            return Err((
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                "Unsupported image format".to_string(),
            ));
        }
    };

    let file_path = Path::new("uploads").join(&filename);

    let bytes = fs::read(file_path)
        .await
        .map_err(|_| (StatusCode::NOT_FOUND, "Image not found".to_string()))?;

    Ok(([(header::CONTENT_TYPE, content_type)], bytes))
}
