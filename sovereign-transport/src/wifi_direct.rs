use crate::TransportError;
use std::net::SocketAddr;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

/// # Security
/// WiFi Direct is a local-network fallback. Even on a local network, blobs
/// are fully encrypted before reaching this layer. Length-prefix framing
/// is used to ensure complete blob delivery.
pub async fn send_blob_local(peer_addr: SocketAddr, blob: &[u8]) -> Result<(), TransportError> {
    let mut stream = TcpStream::connect(peer_addr)
        .await
        .map_err(|_| TransportError::ConnectionFailed)?;

    // Write 4-byte big-endian length prefix, then the blob bytes.
    let len = blob.len() as u32;
    stream.write_all(&len.to_be_bytes()).await.map_err(|_| TransportError::ConnectionFailed)?;
    stream.write_all(blob).await.map_err(|_| TransportError::ConnectionFailed)?;
    stream.flush().await.map_err(|_| TransportError::ConnectionFailed)?;

    Ok(())
}

/// Listen for incoming blobs on `port` and return each one through the provided sender channel.
///
/// # Security
/// Only encrypted blobs are received and forwarded. No plaintext is handled here.
pub async fn listen_for_blobs(port: u16, sender: tokio::sync::mpsc::Sender<Vec<u8>>) -> Result<(), TransportError> {
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = TcpListener::bind(addr).await.map_err(|_| TransportError::ConnectionFailed)?;

    loop {
        let (mut socket, _peer_addr) = listener.accept().await.map_err(|_| TransportError::ConnectionFailed)?;
        let tx = sender.clone();

        tokio::spawn(async move {
            // Read 4-byte length prefix.
            let mut len_buf = [0u8; 4];
            if socket.read_exact(&mut len_buf).await.is_err() {
                return;
            }
            let blob_len = u32::from_be_bytes(len_buf) as usize;

            // Limit to 64KB to prevent memory exhaustion.
            if blob_len > 65536 {
                return;
            }

            let mut blob = vec![0u8; blob_len];
            if socket.read_exact(&mut blob).await.is_err() {
                return;
            }

            let _ = tx.send(blob).await;
        });
    }
}

