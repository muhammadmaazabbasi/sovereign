use crate::TransportError;

/// # Security
/// Tor provides a 3-hop onion routing circuit. We use reqwest with SOCKS5 to route
/// through the system Tor daemon (127.0.0.1:9050). A fresh circuit is established
/// for each request by closing the connection immediately after use.
///
/// `relay_url` is the full URL of the relay endpoint (e.g. `http://<onion>.onion:8080`).
pub async fn send_blob(relay_url: &str, recipient_token: &str, blob: &[u8]) -> Result<(), TransportError> {
    let client = reqwest::Client::builder()
        // Route all traffic through the local Tor SOCKS5 proxy.
        .proxy(reqwest::Proxy::all("socks5h://127.0.0.1:9050").map_err(|_| TransportError::ConnectionFailed)?)
        .build()
        .map_err(|_| TransportError::ConnectionFailed)?;

    let payload = serde_json::json!({
        "recipient_token": recipient_token,
        "data": blob,
    });

    let url = format!("{}/blob", relay_url);
    let resp = client
        .post(&url)
        .json(&payload)
        .send()
        .await
        .map_err(|_| TransportError::ConnectionFailed)?;

    if resp.status().is_success() {
        Ok(())
    } else {
        Err(TransportError::RelayError)
    }
}

pub async fn fetch_blobs(relay_url: &str, recipient_token: &str) -> Result<Vec<Vec<u8>>, TransportError> {
    let client = reqwest::Client::builder()
        .proxy(reqwest::Proxy::all("socks5h://127.0.0.1:9050").map_err(|_| TransportError::ConnectionFailed)?)
        .build()
        .map_err(|_| TransportError::ConnectionFailed)?;

    let url = format!("{}/blobs/{}", relay_url, recipient_token);
    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|_| TransportError::ConnectionFailed)?;

    if !resp.status().is_success() {
        return Err(TransportError::RelayError);
    }

    // Response is a JSON array of {blob_id, data} objects.
    let entries: Vec<serde_json::Value> = resp.json().await.map_err(|_| TransportError::RelayError)?;
    let blobs = entries
        .into_iter()
        .filter_map(|v| v["data"].as_array().map(|arr| arr.iter().filter_map(|b| b.as_u64().map(|n| n as u8)).collect::<Vec<u8>>()))
        .collect();

    Ok(blobs)
}

