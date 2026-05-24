pub mod tor;
pub mod wifi_direct;
pub mod transport_manager;

use thiserror::Error;

#[derive(Error, Debug)]
pub enum TransportError {
    #[error("Tor connection failed")]
    TorError,
    #[error("WiFi Direct error")]
    WifiDirectError,
    #[error("No transport available")]
    Offline,
    #[error("Connection to peer/relay failed")]
    ConnectionFailed,
    #[error("Relay returned an error response")]
    RelayError,
}

