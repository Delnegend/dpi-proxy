<div align="center">

# dpi-proxy

**An HTTP proxy for Linux and Windows that helps bypass ISP Deep Packet Inspection (DPI) blocking.**

[![CI](https://badgers.space/github/checks/Delnegend/dpi-proxy/main?corner_radius=0&label=build)](https://github.com/Delnegend/dpi-proxy/actions)
[![Release](https://badgers.space/github/release/Delnegend/dpi-proxy?corner_radius=0&color=ea7233)](https://github.com/Delnegend/dpi-proxy/releases)
[![License](https://badgers.space/badge/license/MIT%20%7C%20Apache-2.0/007ec6?corner_radius=0)](LICENSE-MIT)

</div>

---

## Quick Start

### Windows

Download and run the `.msi` installer from [GitHub Releases](https://github.com/Delnegend/dpi-proxy/releases/latest). The installer automatically starts the background service, configures your proxy settings, and enables Cloudflare DNS over HTTPS (DoH).

### Linux

Run the automated setup script (installs Homebrew if missing, starts the service, configures your desktop proxy, and enables Cloudflare encrypted DNS):
```bash
curl -fsSL https://raw.githubusercontent.com/Delnegend/dpi-proxy/refs/heads/main/scripts/install.sh | bash
```

**Verification:** Open any blocked website or service in your browser or application: pages will load on the first try without connection errors.

## Highlights

- Connect applications using ordinary HTTP proxy requests or HTTPS tunnels.
- Split outgoing TLS traffic to help connections pass traffic inspection.
- Run locally as a service, standalone executable, or non-root container.
- Embed it in a Rust program as a library (`dpi_proxy::Proxy`).
- Survives network drops with clean connection teardowns and safe retry invariants.

## Documentation

- **[Architecture](docs/architecture.md)**: HTTP proxying, TLS record splitting, and safe retry invariants.
- **[Development](docs/development.md)**: Building from source, running tests, cargo verification, and using it as a library.
- **[Deployment](docs/deployment.md)**: Installation via Homebrew, MSI, release archives, and container setups; see [configuration](docs/configuration.md) for client setup.

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
