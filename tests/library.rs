//! The library API, used the way an embedding application would.

use std::time::Duration;

use dpi_proxy::{BypassConfig, Proxy};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::timeout;

#[tokio::test]
async fn embedded_proxy_forwards_http_and_stops_on_drop() {
    // A one-shot origin that records the request it receives.
    let origin = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let origin_addr = origin.local_addr().unwrap();
    let seen = tokio::spawn(async move {
        let (mut conn, _) = origin.accept().await.unwrap();
        let mut request = Vec::new();
        let mut buf = [0u8; 1024];
        while !request.ends_with(b"\r\n\r\n") {
            let n = conn.read(&mut buf).await.unwrap();
            assert!(n > 0, "client closed early");
            request.extend_from_slice(&buf[..n]);
        }
        conn.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok")
            .await
            .unwrap();
        String::from_utf8(request).unwrap()
    });

    let proxy = Proxy::bind("127.0.0.1:0", BypassConfig::default())
        .await
        .unwrap();
    assert_eq!(proxy.url(), format!("http://{}", proxy.local_addr()));
    assert_ne!(proxy.local_addr().port(), 0);

    let mut client = TcpStream::connect(proxy.local_addr()).await.unwrap();
    client
        .write_all(
            format!("GET http://{origin_addr}/path?q=1 HTTP/1.1\r\nHost: {origin_addr}\r\n\r\n")
                .as_bytes(),
        )
        .await
        .unwrap();
    let mut reply = Vec::new();
    timeout(Duration::from_secs(10), client.read_to_end(&mut reply))
        .await
        .unwrap()
        .unwrap();
    assert!(reply.starts_with(b"HTTP/1.1 200 OK"));
    assert!(reply.ends_with(b"ok"));

    let request = seen.await.unwrap();
    assert!(
        request.starts_with("GET /path?q=1 HTTP/1.1\r\n"),
        "{request}"
    );
    assert!(
        request.contains(&format!("hoSt: {origin_addr}\r\n")),
        "{request}"
    );

    // After shutdown the listener is gone.
    let addr = proxy.local_addr();
    proxy.shutdown();
    tokio::task::yield_now().await;
    let refused = timeout(Duration::from_secs(5), async {
        loop {
            if TcpStream::connect(addr).await.is_err() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await;
    assert!(refused.is_ok(), "proxy still accepting after shutdown");
}

#[test]
fn default_config_matches_the_executable() {
    let config = BypassConfig::default();
    assert!(config.split_sni);
    assert!(config.retry_on_reset);
    assert_eq!(config.timeout, Some(Duration::from_secs(6)));
}
