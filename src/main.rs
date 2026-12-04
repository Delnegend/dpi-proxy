//! The `dpi-proxy` executable: reads its settings from the environment (or a
//! `.env` file) and runs the proxy from the `dpi_proxy` library until stopped.

#[cfg(windows)]
mod windows_service;

use std::error::Error;
use std::io;
use std::str::FromStr;
use std::time::Duration;

use dotenv::{EnvLoader, EnvMap};
use dpi_proxy::BypassConfig;
use tokio::net::TcpListener;

/// Settings read from the environment.
struct Options {
    /// Address to listen on.
    address: String,
    /// Port to listen on.
    port: u16,
    /// How connections are altered.
    bypass: BypassConfig,
}

/// Read environment setting `name`, or parse `default` when it is unset.
fn setting<T: FromStr>(env: &EnvMap, name: &str, default: &str) -> Result<T, io::Error> {
    let value = env.get(name).map_or(default, String::as_str);
    value.parse().map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("invalid {name}: {value}"),
        )
    })
}

/// Build [`Options`] from the environment and an optional `.env` file.
fn load_config() -> Result<Options, Box<dyn Error>> {
    let env = EnvLoader::new().required(false).load()?;
    let seconds: f64 = setting(&env, "DPI_PROXY_TIMEOUT_SECS", "6")?;
    let timeout = Duration::try_from_secs_f64(seconds).map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid DPI_PROXY_TIMEOUT_SECS",
        )
    })?;
    Ok(Options {
        address: env
            .get("DPI_PROXY_HOST")
            .cloned()
            .unwrap_or_else(|| String::from("127.0.0.1")),
        port: setting(&env, "DPI_PROXY_PORT", "18118")?,
        bypass: BypassConfig {
            split_sni: setting(&env, "DPI_PROXY_SPLIT_SNI", "true")?,
            retry_on_reset: setting(&env, "DPI_PROXY_RETRY_ON_RESET", "true")?,
            timeout: Some(timeout),
        },
    })
}

/// Wait for SIGTERM or SIGINT.
#[cfg(unix)]
async fn shutdown_signal() -> io::Result<()> {
    let mut terminate = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())?;
    let mut interrupt = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::interrupt())?;
    tokio::select! {
        _ = terminate.recv() => Ok(()),
        _ = interrupt.recv() => Ok(()),
    }
}

/// Wait for Ctrl+C.
#[cfg(not(unix))]
async fn shutdown_signal() -> io::Result<()> {
    tokio::signal::ctrl_c().await?;
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    if std::env::args_os().nth(1).is_some() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "command-line arguments are not supported; use environment variables",
        )
        .into());
    }

    #[cfg(windows)]
    if windows_service::run()? {
        return Ok(());
    }

    run_console()
}

/// Run the proxy in the foreground until it is stopped.
fn run_console() -> Result<(), Box<dyn Error>> {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    rt.block_on(async {
        let options = load_config()?;
        let listener = TcpListener::bind((options.address.as_str(), options.port)).await?;
        eprintln!("dpi-proxy listening on {}", listener.local_addr()?);
        tokio::select! {
            result = dpi_proxy::serve(listener, options.bypass) => result?,
            result = shutdown_signal() => result?,
        }
        Ok(())
    })
}
