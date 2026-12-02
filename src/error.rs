//! Errors for `auroraview-mcp`.

use thiserror::Error;

/// Errors produced by `WebViewRegistry` and CDP configuration helpers.
#[derive(Debug, Error)]
pub enum McpError {
    /// `WebView` instance with the given ID was not found.
    #[error("WebView not found: {0}")]
    WebViewNotFound(String),

    /// `WebView` registry has reached its capacity limit.
    #[error("WebView registry capacity exceeded: max {0} instances")]
    CapacityExceeded(usize),

    /// Invalid configuration provided.
    #[error("Invalid configuration: {0}")]
    InvalidConfig(String),

    /// JSON serialization or deserialization error.
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    /// I/O error during file or network operation.
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

/// Result type alias for `auroraview-mcp` operations.
pub type Result<T> = std::result::Result<T, McpError>;
