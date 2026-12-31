mod app;
mod image_processing;
mod routes;

use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    let app = app::create_app();

    let port = std::env::var("PORT").unwrap_or_else(|_| "8001".to_string());

    let address = format!("0.0.0.0:{}", port);

    let listener = TcpListener::bind(&address)
        .await
        .expect("Could not start Rust API server");

    println!("ZeameBG Rust API running on {}", address);

    axum::serve(listener, app).await.unwrap();
}
