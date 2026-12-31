use axum::{
    Router,
    extract::DefaultBodyLimit,
    routing::{get, post},
};

use tower_http::cors::CorsLayer;

use crate::routes::images::{get_image, upload_image};
use crate::routes::python::{
    remove_bg_proxy, replace_bg_proxy, replace_color_proxy, to_3d_proxy, unsplash_download_proxy,
    unsplash_image_proxy, unsplash_search_proxy,
};
use crate::routes::{health, home};

pub fn create_app() -> Router {
    Router::new()
        .route("/", get(home))
        .route("/health", get(health))
        // Image storage
        .route("/upload", post(upload_image))
        .route("/images/{filename}", get(get_image))
        // Image processing
        .route("/remove-bg", post(remove_bg_proxy))
        .route("/replace-color", post(replace_color_proxy))
        .route("/replace-bg", post(replace_bg_proxy))
        .route("/to-3d", post(to_3d_proxy))
        // Unsplash
        .route("/unsplash/search", get(unsplash_search_proxy))
        .route("/unsplash/image/{photo_id}", get(unsplash_image_proxy))
        .route("/unsplash/track-download", post(unsplash_download_proxy))
        .layer(DefaultBodyLimit::max(11 * 1024 * 1024))
        .layer(CorsLayer::permissive())
}
