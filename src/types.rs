//! Type definitions for `AuroraView` MCP Server.
//!
//! This module provides type definitions used by the MCP Server,
//! including `WebViewId`, `WebViewInfo`, `McpServerConfig`, etc.

use base64::Engine;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Unique identifier for a `WebView` instance.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct WebViewId(pub String);

impl WebViewId {
    /// Create a new random `WebViewId`.
    ///
    /// Uses UUID v4 (random) to generate a unique identifier.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self(Uuid::new_v4().to_string())
    }
}

impl std::str::FromStr for WebViewId {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        Ok(Self(s.to_string()))
    }
}

impl Default for WebViewId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for WebViewId {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Information about a `WebView` instance.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebViewInfo {
    /// Unique identifier for this `WebView` instance.
    pub id: WebViewId,
    /// Window title of the `WebView`.
    pub title: String,
    /// Current URL loaded in the `WebView`.
    pub url: String,
    /// Whether the `WebView` is visible.
    pub visible: bool,
    /// Width of the `WebView` in pixels.
    pub width: u32,
    /// Height of the `WebView` in pixels.
    pub height: u32,
    /// Raw HWND on Windows (0 if not available).
    pub hwnd: u64,
    /// CDP endpoint for `DevTools` (e.g. `http://127.0.0.1:9222`).
    /// `None` if CDP is not enabled for this `WebView`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cdp_endpoint: Option<String>,
}

impl std::fmt::Display for WebViewInfo {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "WebViewInfo {{ id: {}, title: \"{}\", url: \"{}\", visible: {}, {}x{}, hwnd: {} }}",
            self.id, self.title, self.url, self.visible, self.width, self.height, self.hwnd
        )
    }
}

/// Configuration for creating a new `WebView`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebViewConfig {
    /// Window title (shown in title bar).
    pub title: Option<String>,
    /// URL to load in the `WebView`.
    pub url: Option<String>,
    /// HTML content to load (alternative to `url`).
    pub html: Option<String>,
    /// Initial width in pixels.
    pub width: Option<u32>,
    /// Initial height in pixels.
    pub height: Option<u32>,
    /// Whether the `WebView` is visible.
    pub visible: Option<bool>,
    /// Whether to open browser `DevTools`.
    pub debug: Option<bool>,
}

impl std::fmt::Display for WebViewConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "WebViewConfig {{ title: {:?}, url: {:?}, html: {:?}, {}x{}, visible: {}, debug: {} }}",
            self.title,
            self.url,
            self.html,
            self.width.unwrap_or(800),
            self.height.unwrap_or(600),
            self.visible.unwrap_or(true),
            self.debug.unwrap_or(false)
        )
    }
}

impl Default for WebViewConfig {
    fn default() -> Self {
        Self {
            title: Some("AuroraView".to_string()),
            url: None,
            html: None,
            width: Some(800),
            height: Some(600),
            visible: Some(true),
            debug: Some(false),
        }
    }
}

/// Screenshot result containing image data.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScreenshotData {
    /// Base64-encoded PNG/JPEG/WebP image data.
    pub data: String,
    /// Image width in pixels.
    pub width: u32,
    /// Image height in pixels.
    pub height: u32,
    /// Image format: `"png"`, `"jpeg"`, or `"webp"`.
    pub format: String,
}

impl std::fmt::Display for ScreenshotData {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "ScreenshotData {{ {}x{}, format: {} }}",
            self.width, self.height, self.format
        )
    }
}

impl ScreenshotData {
    /// Create an empty placeholder `ScreenshotData`.
    ///
    /// Useful for testing or when the screenshot data is not available.
    /// The `data` field will be an empty string.
    #[must_use]
    #[inline]
    pub fn new_placeholder(width: u32, height: u32) -> Self {
        Self {
            data: String::new(),
            width,
            height,
            format: "png".to_string(),
        }
    }

    /// Create `ScreenshotData` from raw image bytes (PNG/JPEG/WebP).
    #[must_use]
    #[inline]
    pub fn from_bytes(bytes: &[u8], width: u32, height: u32, format: &str) -> Self {
        let data = base64::engine::general_purpose::STANDARD.encode(bytes);
        Self {
            data,
            width,
            height,
            format: format.to_string(),
        }
    }
}

/// Result of JavaScript evaluation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsResult {
    /// JSON value returned by the evaluated script.
    pub value: serde_json::Value,
    /// Error message if the evaluation failed, or `None` on success.
    pub error: Option<String>,
}

impl std::fmt::Display for JsResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(ref err) = self.error {
            write!(f, "JsResult::Err({err})")
        } else {
            write!(f, "JsResult::Ok({})", self.value)
        }
    }
}

impl JsResult {
    /// Create a successful `JsResult` with the given JSON value.
    #[must_use]
    #[inline]
    pub fn ok(value: serde_json::Value) -> Self {
        Self { value, error: None }
    }

    /// Create a failed `JsResult` with the given error message.
    #[inline]
    pub fn err(msg: impl Into<String>) -> Self {
        Self {
            value: serde_json::Value::Null,
            error: Some(msg.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    // WebViewId tests
    #[test]
    fn webview_id_new_creates_unique_ids() {
        let id1 = WebViewId::new();
        let id2 = WebViewId::new();
        assert_ne!(id1, id2, "WebViewId::new() should create unique IDs");
    }

    #[test]
    fn webview_id_from_str() {
        let id = WebViewId::from_str("test-id-123").unwrap();
        assert_eq!(id, WebViewId("test-id-123".to_string()));
    }

    #[test]
    fn webview_id_display() {
        let id = WebViewId("test-id".to_string());
        assert_eq!(format!("{id}"), "test-id");
    }

    // ScreenshotData tests
    #[test]
    fn screenshot_data_new_placeholder() {
        let data = ScreenshotData::new_placeholder(800, 600);
        assert_eq!(data.width, 800);
        assert_eq!(data.height, 600);
        assert_eq!(data.format, "png");
        assert!(data.data.is_empty());
    }

    #[test]
    fn screenshot_data_from_bytes() {
        let bytes = b"fake png data";
        let data = ScreenshotData::from_bytes(bytes, 1024, 768, "png");
        assert_eq!(data.width, 1024);
        assert_eq!(data.height, 768);
        assert_eq!(data.format, "png");
        assert!(!data.data.is_empty());
        // Verify it's valid base64
        let decoded = base64::engine::general_purpose::STANDARD
            .decode(&data.data)
            .expect("should be valid base64");
        assert_eq!(decoded, bytes);
    }

    #[test]
    fn screenshot_data_display() {
        let data = ScreenshotData::new_placeholder(800, 600);
        let display = format!("{data}");
        assert!(display.contains("800"));
        assert!(display.contains("600"));
        assert!(display.contains("png"));
    }

    // JsResult tests
    #[test]
    fn js_result_ok() {
        let result = JsResult::ok(serde_json::json!({"key": "value"}));
        assert_eq!(result.value, serde_json::json!({"key": "value"}));
        assert!(result.error.is_none());
    }

    #[test]
    fn js_result_err() {
        let result = JsResult::err("something went wrong");
        assert_eq!(result.value, serde_json::Value::Null);
        assert_eq!(result.error, Some("something went wrong".to_string()));
    }

    #[test]
    fn js_result_display_ok() {
        let result = JsResult::ok(serde_json::json!("hello"));
        let display = format!("{result}");
        assert!(display.contains("Ok"));
        assert!(display.contains("hello"));
    }

    #[test]
    fn js_result_display_err() {
        let result = JsResult::err("fail");
        let display = format!("{result}");
        assert!(display.contains("Err"));
        assert!(display.contains("fail"));
    }
}
