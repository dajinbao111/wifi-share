use thiserror::Error;

#[derive(Error, Debug)]
pub enum WifiShareError {
    #[error("Administrator privileges required")]
    AdminRequired,

    #[error("No network adapter found with internet connectivity")]
    NoInternetAdapter,

    #[error("No wireless adapter found that supports hotspot")]
    NoHotspotAdapter,

    #[error("Adapter not found: {0}")]
    AdapterNotFound(String),

    #[error("Hotspot not running")]
    NotRunning,

    #[error("ICS configuration failed: {0}")]
    IcsError(String),

    #[error("Tethering failed: {0}")]
    TetheringError(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}
