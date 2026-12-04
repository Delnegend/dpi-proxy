//! HTTP forward proxy that helps connections pass ISP deep packet inspection
//! (DPI). Ordinary HTTP requests are forwarded with a mixed-case `Host`
//! header; HTTPS `CONNECT` tunnels have their TLS `ClientHello` split after the
//! first byte of the server name. Nothing is decrypted.
//!
//! The `dpi-proxy` executable is a thin wrapper around this crate. To embed the
//! proxy instead, start a [`Proxy`] and point an HTTP client at [`Proxy::url`]:
//!
//! ```no_run
//! # async fn demo() -> std::io::Result<()> {
//! use dpi_proxy::{BypassConfig, Proxy};
//!
//! let proxy = Proxy::bind("127.0.0.1:0", BypassConfig::default()).await?;
//! // e.g. reqwest::Proxy::all(proxy.url())
//! println!("proxy listening at {}", proxy.url());
//! // Dropping `proxy` stops accepting new connections.
//! # Ok(())
//! # }
//! ```
//!
//! Library users usually want `default-features = false`, which leaves out the
//! executable's dependencies (environment loading, signals, Windows service).

mod bypass;
mod proxy;

use std::io;
use std::net::SocketAddr;

use tokio::net::{TcpListener, ToSocketAddrs};
use tokio::task::JoinHandle;

pub use bypass::BypassConfig;
pub use proxy::serve;

/// A proxy running on the current Tokio runtime.
///
/// It accepts connections until it is dropped or [`Proxy::shutdown`] is
/// called. Connections already open at that point finish on their own.
#[derive(Debug)]
pub struct Proxy {
    /// Address the listener is bound to.
    addr: SocketAddr,
    /// Background task running the accept loop.
    task: JoinHandle<io::Result<()>>,
}

impl Proxy {
    /// Bind `addr` and start serving in a background task. Bind port 0 to let
    /// the OS pick a free port, then read it back from [`Proxy::local_addr`].
    ///
    /// # Errors
    ///
    /// Fails when the address cannot be resolved or bound.
    pub async fn bind<A: ToSocketAddrs>(addr: A, config: BypassConfig) -> io::Result<Self> {
        let listener = TcpListener::bind(addr).await?;
        Self::start(listener, config)
    }

    /// Start serving on an already bound listener.
    ///
    /// # Errors
    ///
    /// Fails when the listener's local address cannot be read.
    pub fn start(listener: TcpListener, config: BypassConfig) -> io::Result<Self> {
        let addr = listener.local_addr()?;
        let task = tokio::spawn(serve(listener, config));
        Ok(Self { addr, task })
    }

    /// The address the proxy listens on.
    #[must_use]
    pub const fn local_addr(&self) -> SocketAddr {
        self.addr
    }

    /// The proxy as an `http://host:port` URL, the form HTTP clients expect.
    #[must_use]
    pub fn url(&self) -> String {
        format!("http://{}", self.addr)
    }

    /// Stop accepting new connections.
    pub fn shutdown(self) {
        drop(self);
    }
}

impl Drop for Proxy {
    fn drop(&mut self) {
        self.task.abort();
    }
}
