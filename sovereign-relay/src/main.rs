pub mod store;
pub mod limits;

use axum::{
    routing::{get, post, delete},
    Router,
};
use std::net::SocketAddr;
use store::AppState;
use tower_http::limit::RequestBodyLimitLayer;

#[tokio::main]
async fn main() {
    // SECURITY: Relay runs over Tor. No auth required, IP logging disabled.
    let state = AppState::new();

    let app = Router::new()
        .route("/blob", post(store::handle_post_blob))
        .route("/blobs/:recipient_token", get(store::handle_get_blobs))
        .route("/blob/:blob_id", delete(store::handle_delete_blob))
        // Enforce 64KB max body size at the transport layer.
        .layer(RequestBodyLimitLayer::new(65536))
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    println!("SOVEREIGN relay listening on {}", addr);
    axum::Server::bind(&addr)
        .serve(app.into_make_service())
        .await
        .unwrap();
}

