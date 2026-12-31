use axum::{
    Json,
    body::Body,
    extract::{Multipart, Path as AxumPath, Query},
    http::{StatusCode, header},
    response::Response,
};

use reqwest::multipart::{Form, Part};
use serde_json::Value;
use std::collections::HashMap;

// ==========================================
// PYTHON BACKEND CONFIGURATION
// ==========================================

fn python_api_url(endpoint: &str) -> String {
    let base_url =
        std::env::var("PYTHON_API_URL").unwrap_or_else(|_| "http://127.0.0.1:8000".to_string());

    format!("{}{}", base_url.trim_end_matches('/'), endpoint)
}

// ==========================================
// GENERIC PYTHON RESPONSE FORWARDER
// ==========================================

async fn forward_python_response(
    response: reqwest::Response,
) -> Result<Response, (StatusCode, String)> {
    let status =
        StatusCode::from_u16(response.status().as_u16()).unwrap_or(StatusCode::BAD_GATEWAY);

    let content_type = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("application/json")
        .to_string();

    let bytes = response.bytes().await.map_err(|_| {
        (
            StatusCode::BAD_GATEWAY,
            "Could not receive response from Python".to_string(),
        )
    })?;

    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, content_type)
        .body(Body::from(bytes))
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Could not build response".to_string(),
            )
        })
}

// GENERIC MULTIPART PYTHON PROXY
// ==========================================

async fn forward_python_multipart(
    endpoint: &str,
    mut multipart: Multipart,
) -> Result<Response, (StatusCode, String)> {
    let mut form = Form::new();

    while let Some(mut field) = multipart.next_field().await.map_err(|_| {
        (
            StatusCode::BAD_REQUEST,
            "Invalid multipart upload".to_string(),
        )
    })? {
        let name = field.name().unwrap_or("").to_string();

        let filename = field.file_name().map(|value| value.to_string());

        let content_type = field.content_type().map(|value| value.to_string());

        let mut bytes = Vec::new();

        while let Some(chunk) = field.chunk().await.map_err(|_| {
            (
                StatusCode::BAD_REQUEST,
                "Could not read multipart field".to_string(),
            )
        })? {
            if filename.is_some() && bytes.len().saturating_add(chunk.len()) > 10 * 1024 * 1024 {
                return Err((
                    StatusCode::PAYLOAD_TOO_LARGE,
                    "Uploaded file exceeds the 10MB limit".to_string(),
                ));
            }

            bytes.extend_from_slice(&chunk);
        }

        if let Some(filename) = filename {
            let mut part = Part::bytes(bytes).file_name(filename);

            if let Some(content_type) = content_type {
                part = part.mime_str(&content_type).map_err(|_| {
                    (
                        StatusCode::BAD_REQUEST,
                        "Invalid file content type".to_string(),
                    )
                })?;
            }

            form = form.part(name, part);
        } else {
            let value = String::from_utf8(bytes)
                .map_err(|_| (StatusCode::BAD_REQUEST, "Invalid text field".to_string()))?;

            form = form.text(name, value);
        }
    }

    // Send the request to the Python backend
    let python_url = python_api_url(endpoint);

    let is_local =
        python_url.starts_with("http://127.0.0.1:") || python_url.starts_with("http://localhost:");

    let mut request = reqwest::Client::new().post(python_url).multipart(form);

    if !is_local {
        let token = std::env::var("MODELSCOPE_API_TOKEN").map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "MODELSCOPE_API_TOKEN is not configured".to_string(),
            )
        })?;

        request = request.bearer_auth(token);
    }

    let response = request.send().await.map_err(|error| {
        eprintln!("Python backend connection error: {}", error);
        (
            StatusCode::BAD_GATEWAY,
            "Could not connect to Python backend".to_string(),
        )
    })?;

    forward_python_response(response).await
}

// ==========================================
// IMAGE PROCESSING PROXIES
// ==========================================

pub async fn remove_bg_proxy(multipart: Multipart) -> Result<Response, (StatusCode, String)> {
    forward_python_multipart("/remove-bg", multipart).await
}

pub async fn replace_color_proxy(multipart: Multipart) -> Result<Response, (StatusCode, String)> {
    forward_python_multipart("/replace-color", multipart).await
}

pub async fn replace_bg_proxy(multipart: Multipart) -> Result<Response, (StatusCode, String)> {
    forward_python_multipart("/replace-bg", multipart).await
}

pub async fn to_3d_proxy(multipart: Multipart) -> Result<Response, (StatusCode, String)> {
    forward_python_multipart("/to-3d", multipart).await
}

// ==========================================
// UNSPLASH SEARCH PROXY
// ==========================================

pub async fn unsplash_search_proxy(
    Query(params): Query<HashMap<String, String>>,
) -> Result<Response, (StatusCode, String)> {
    let response = reqwest::Client::new()
        .get(python_api_url("/unsplash/search"))
        .query(&params)
        .send()
        .await
        .map_err(|_| {
            (
                StatusCode::BAD_GATEWAY,
                "Could not connect to Python Unsplash service".to_string(),
            )
        })?;

    forward_python_response(response).await
}

// ==========================================
// UNSPLASH IMAGE PROXY
// ==========================================

pub async fn unsplash_image_proxy(
    AxumPath(photo_id): AxumPath<String>,
) -> Result<Response, (StatusCode, String)> {
    let response = reqwest::Client::new()
        .get(python_api_url(&format!("/unsplash/image/{}", photo_id)))
        .send()
        .await
        .map_err(|_| {
            (
                StatusCode::BAD_GATEWAY,
                "Could not retrieve Unsplash image".to_string(),
            )
        })?;

    forward_python_response(response).await
}

// ==========================================
// UNSPLASH DOWNLOAD TRACKING PROXY
// ==========================================

pub async fn unsplash_download_proxy(
    Json(payload): Json<Value>,
) -> Result<Response, (StatusCode, String)> {
    let response = reqwest::Client::new()
        .post(python_api_url("/unsplash/track-download"))
        .json(&payload)
        .send()
        .await
        .map_err(|_| {
            (
                StatusCode::BAD_GATEWAY,
                "Could not connect to Unsplash tracking service".to_string(),
            )
        })?;

    forward_python_response(response).await
}
