use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::thread;
use std::time::Duration;

use auroraview_mcp::{CdpAdapterConfig, CdpAuroraViewAdapter};
use dcc_mcp_protocols::adapters::{DccAdapter, DccConnection};
use rstest::rstest;
use serde_json::{json, Value};
use tokio_tungstenite::tungstenite::{accept, Message};

fn serve_snapshot(listener: TcpListener, data: &'static str) {
    let timeout = Some(Duration::from_secs(5));
    let addr = listener.local_addr().unwrap();
    let (mut http, _) = listener.accept().unwrap();
    http.set_read_timeout(timeout).unwrap();
    let mut lines = BufReader::new(&http).lines();
    assert_eq!(lines.next().unwrap().unwrap(), "GET /json/version HTTP/1.1");
    while !lines.next().unwrap().unwrap().is_empty() {}
    let body =
        json!({"webSocketDebuggerUrl":format!("ws://{addr}/devtools/page/mock")}).to_string();
    write!(
        http,
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        body.len(),
        body
    )
    .unwrap();
    drop(http);

    let (stream, _) = listener.accept().unwrap();
    stream.set_read_timeout(timeout).unwrap();
    let mut ws = accept(stream).unwrap();
    let request: Value = serde_json::from_str(ws.read().unwrap().to_text().unwrap()).unwrap();
    assert_eq!(request["method"], "Page.captureScreenshot");
    assert_eq!(request["params"]["format"], "png");
    assert!(request["id"].is_u64());
    for message in [
        json!({"method":"Page.loadEventFired","params":{}}),
        json!({"id":-1,"result":{"data":"YmFk"}}),
        json!({"id":request["id"],"result":{"data":data}}),
    ] {
        ws.send(Message::Text(message.to_string())).unwrap();
    }
}

#[rstest]
#[case("iVBORw0KGgo=", true)]
#[case("invalid!", false)]
fn snapshot_uses_the_matching_cdp_response(#[case] data: &'static str, #[case] valid: bool) {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let config = CdpAdapterConfig::localhost(
        listener.local_addr().unwrap().port(),
        env!("CARGO_PKG_VERSION"),
    );
    let server = thread::spawn(move || serve_snapshot(listener, data));
    let mut adapter = CdpAuroraViewAdapter::new(config).unwrap();
    adapter.connect().unwrap();
    let result = adapter
        .as_snapshot()
        .unwrap()
        .capture_viewport(None, None, None, "png");
    adapter.disconnect().unwrap();
    assert!(!adapter.is_connected());
    server.join().unwrap();
    if valid {
        let capture = result.unwrap();
        assert_eq!(capture.format, "png");
        assert_eq!(capture.data, b"\x89PNG\r\n\x1a\n");
    } else {
        assert!(result.is_err());
    }
}
