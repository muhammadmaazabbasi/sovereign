use crate::TransportError;
use std::net::SocketAddr;
use std::time::Duration;
use tokio::net::TcpStream;

pub enum ConnectionStatus {
    TorConnected,
    WiFiDirect,
    Offline,
}

pub struct TransportManager {
    /// URL of the sovereign relay (e.g. `http://xxxx.onion:8080`)
    pub relay_url: String,
    /// Optional local peer address for WiFi Direct fallback.
    pub local_peer: Option<SocketAddr>,
}

impl TransportManager {
    pub fn new(relay_url: impl Into<String>) -> Self {
        Self {
            relay_url: relay_url.into(),
            local_peer: None,
        }
    }

    /// Detect connectivity by probing the local Tor SOCKS5 port (127.0.0.1:9050).
    /// A successful TCP connection indicates Tor is running.
    pub async fn check_status(&self) -> ConnectionStatus {
        let tor_addr: SocketAddr = "127.0.0.1:9050".parse().unwrap();
        match tokio::time::timeout(
            Duration::from_secs(2),
            TcpStream::connect(tor_addr),
        ).await {
            Ok(Ok(_)) => ConnectionStatus::TorConnected,
            _ => {
                if self.local_peer.is_some() {
                    ConnectionStatus::WiFiDirect
                } else {
                    ConnectionStatus::Offline
                }
            }
        }
    }

    /// # Security
    /// NEVER downgrades to cleartext transport. If neither Tor nor TLS WiFi Direct
    /// are available, the message remains queued locally.
    pub async fn auto_send(&self, recipient_token: &str, blob: &[u8]) -> Result<(), TransportError> {
        match self.check_status().await {
            ConnectionStatus::TorConnected => {
                crate::tor::send_blob(&self.relay_url, recipient_token, blob).await
            }
            ConnectionStatus::WiFiDirect => {
                if let Some(peer_addr) = self.local_peer {
                    crate::wifi_direct::send_blob_local(peer_addr, blob).await
                } else {
                    Err(TransportError::Offline)
                }
            }
            ConnectionStatus::Offline => Err(TransportError::Offline),
        }
    }
}

