use axum::Json;
use serde_json::{Value, json};

pub mod images;
pub mod python;

pub async fn home() -> Json<Value> {
    Json(json!({
        "name": "ZeameBG API",
        "status": "running"
    }))
}

pub async fn health() -> Json<Value> {
    Json(json!({
        "status": "healthy",
        "service": "rust-api"
    }))
}
