use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;
use uuid::Uuid;

/// A single stored encrypted blob.
///
/// # Security
/// No IP addresses, identities, or timestamps-of-access are stored.
/// Only the encrypted blob bytes and a recipient token (a hash, NOT an identity).
pub struct BlobEntry {
    pub ciphertext_b64: String,
    pub recipient_token: String,
    pub expires_at: Instant,
}

/// Shared application state for Axum handlers.
#[derive(Clone)]
pub struct AppState {
    pub blobs: Arc<RwLock<HashMap<String, BlobEntry>>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            blobs: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

#[derive(Deserialize)]
pub struct PostBlobPayload {
    pub recipient_token: String,
    pub ciphertext_b64: String,
}

/// POST /blob — Store an encrypted blob (max 64 KB, 7-day expiry).
///
/// # Security
/// Limit to 64KB to prevent DoS. UUID-based IDs prevent enumeration.
pub async fn handle_post_blob(
    State(state): State<AppState>,
    axum::extract::Json(payload): axum::extract::Json<PostBlobPayload>,
) -> (StatusCode, axum::Json<serde_json::Value>) {
    if payload.ciphertext_b64.len() > 65536 {
        return (StatusCode::PAYLOAD_TOO_LARGE, axum::Json(serde_json::json!({"error": "blob too large"})));
    }

    let blob_id = Uuid::new_v4().to_string();
    println!("(+) BLOB STORED: recipient={}", payload.recipient_token);

    let entry = BlobEntry {
        ciphertext_b64: payload.ciphertext_b64,
        recipient_token: payload.recipient_token,
        expires_at: Instant::now() + Duration::from_secs(7 * 24 * 3600),
    };

    {
        let mut store = state.blobs.write().await;
        store.insert(blob_id.clone(), entry);
    }

    (StatusCode::CREATED, axum::Json(serde_json::json!({"blob_id": blob_id})))
}

/// GET /blobs/:recipient_token — Return all non-expired blobs for a recipient token.
///
/// # Security
/// Returns strictly the encrypted blob bytes. Auto-expires stale entries.
pub async fn handle_get_blobs(
    State(state): State<AppState>,
    Path(recipient_token): Path<String>,
) -> axum::Json<Vec<serde_json::Value>> {
    let now = Instant::now();
    let mut store = state.blobs.write().await;

    // Auto-expire blobs past their TTL.
    store.retain(|_, entry| entry.expires_at > now);

    let results: Vec<serde_json::Value> = store
        .iter()
        .filter(|(_, entry)| entry.recipient_token == recipient_token)
        .map(|(id, entry)| serde_json::json!({"blob_id": id, "ciphertext_b64": entry.ciphertext_b64}))
        .collect();

    if !results.is_empty() {
        println!("(↓) BLOB FETCHED: recipient={} count={}", recipient_token, results.len());
    }

    axum::Json(results)
}

/// DELETE /blob/:blob_id — Delete a specific blob after delivery.
pub async fn handle_delete_blob(
    State(state): State<AppState>,
    Path(blob_id): Path<String>,
) -> StatusCode {
    let mut store = state.blobs.write().await;
    if store.remove(&blob_id).is_some() {
        StatusCode::OK
    } else {
        StatusCode::NOT_FOUND
    }
}

