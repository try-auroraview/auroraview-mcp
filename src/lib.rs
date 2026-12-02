//! AuroraView MCP — `dcc-mcp-core` adapter and CDP client for `AuroraView`.
//!
//! Exposes a running `AuroraView` WebView instance to the `dcc-mcp-core`
//! framework via [`CdpAuroraViewAdapter`] implementing
//! [`dcc_mcp_protocols::adapters::DccAdapter`], [`DccConnection`], and
//! [`DccSnapshot`] over Chrome DevTools Protocol (CDP) WebSockets.

#![warn(missing_docs)]

pub mod adapter;
pub mod cdp;
pub mod error;
pub mod registry;
pub mod types;

pub use adapter::{CdpAdapterConfig, CdpAuroraViewAdapter, DEFAULT_CDP_TIMEOUT};
pub use registry::WebViewRegistry;
pub use types::{JsResult, ScreenshotData, WebViewConfig, WebViewId, WebViewInfo};
