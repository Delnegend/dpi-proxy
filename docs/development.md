# Development

## Prerequisites

Linux x86-64; Rust and Cargo 1.85 or newer with `rustfmt` and Clippy; `just`; Python 3.11 or newer; and Podman or Docker for the optional image build. The image build uses Rust 1.98.1.

## Build and test

```bash
just check
```

`just check` verifies formatting, Clippy and tests without modifying files. The GitHub workflows use the shared [Delnegend/actions](https://github.com/Delnegend/actions) release and scan machinery.

## Use as a library

The crate is also a library, `dpi_proxy`, so another Rust program can run the
proxy in-process instead of starting the executable. Turn off the default `cli`
feature, which only the executable needs (`.env` loading, signals, Windows
service):

```toml
[dependencies]
dpi-proxy = { git = "https://github.com/Delnegend/dpi-proxy", rev = "<commit>", default-features = false }
```

```rust
use dpi_proxy::{BypassConfig, Proxy};

// Port 0 lets the OS pick a free port. Needs a running Tokio runtime.
let proxy = Proxy::bind("127.0.0.1:0", BypassConfig::default()).await?;
let client = reqwest::Client::builder()
    .proxy(reqwest::Proxy::all(proxy.url())?)
    .build()?;
// ... use `client` ...
drop(proxy); // stops accepting; open connections finish on their own
```

| Item | What it is |
|---|---|
| `Proxy::bind(addr, config)` / `Proxy::start(listener, config)` | Start serving in a background task. |
| `Proxy::url()`, `Proxy::local_addr()` | Where clients should connect. |
| `BypassConfig` | `split_sni`, `retry_on_reset`, `timeout`. `Default` matches the executable's defaults. |
| `serve(listener, config)` | The accept loop itself, for callers that manage their own task. |
