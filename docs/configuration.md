# Configuration

## Client setup

Configure your system to use `steam.pac`. The script routes only Steam-related domains (store, community, downloads, CDNs) through `dpi-proxy` on port `18118` and sends everything else directly. The installers (MSI and `install.sh`) use it by default.

To route all traffic through the proxy instead (still bypassing local CIDR ranges, localhost, and Tailscale), use `scripts/proxy.pac` with the same URL pattern.

PAC script URL:
`https://raw.githubusercontent.com/Delnegend/dpi-proxy/refs/heads/main/scripts/steam.pac`

### Windows

The MSI installer automatically configures the PAC script and sets physical network adapters to use Cloudflare DNS (`1.1.1.1` / `1.0.0.1`, plus `2606:4700:4700::1111` / `2606:4700:4700::1001` when IPv6 is routed) with Windows DNS over HTTPS (DoH) enabled. Virtual adapters such as Tailscale are left untouched, and uninstalling restores the previous DNS settings.

#### Automatic PAC script
- **GUI:** In Windows Search, type **Proxy settings** and open it. Under **Automatic proxy setup**, turn on **Use setup script**, paste the PAC URL into **Script address**, and click **Save**.
- **CLI (PowerShell):**
  ```powershell
  Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Internet Settings' -Name AutoConfigURL -Value 'https://raw.githubusercontent.com/Delnegend/dpi-proxy/refs/heads/main/scripts/steam.pac'
  ```

#### Manual system proxy
Windows Search → **Proxy settings** → under **Manual proxy setup**, click **Set up** → turn on **Use a proxy server**, enter IP `127.0.0.1` and Port `18118`, and click **Save**.

---

### KDE Plasma

#### Automatic PAC script (Recommended)
- **GUI:** **System Settings** → **Network** → **Proxy** → select **Use proxy configuration script** → enter the PAC URL → click **Apply**.
- **CLI:**
  ```bash
  kwriteconfig6 --file kioslaverc --group "Proxy Settings" --key "ProxyType" 2
  kwriteconfig6 --file kioslaverc --group "Proxy Settings" --key "Proxy Config Script" "https://raw.githubusercontent.com/Delnegend/dpi-proxy/refs/heads/main/scripts/steam.pac"
  qdbus org.kde.kded6 /kded org.kde.kded6.reconfigure
  ```

#### Inverted domain allowlist (Optional)
If you prefer to route only specific blocked domains through the proxy using KDE's inverted bypass:
- **GUI:** **System Settings** → **Network** → **Proxy** → select **Manually specify proxy configuration** → set `127.0.0.1:18118` → paste your target domains into **Exceptions** → check **Use proxy only for entries in exception list**.
- **CLI:**
  ```bash
  kwriteconfig6 --file kioslaverc --group "Proxy Settings" --key "ProxyType" 1
  kwriteconfig6 --file kioslaverc --group "Proxy Settings" --key "httpProxy" "http://127.0.0.1 18118"
  kwriteconfig6 --file kioslaverc --group "Proxy Settings" --key "httpsProxy" "http://127.0.0.1 18118"
  kwriteconfig6 --file kioslaverc --group "Proxy Settings" --key "ReversedException" "true"
  kwriteconfig6 --file kioslaverc --group "Proxy Settings" --key "NoProxyFor" "<domain-list>"
  qdbus org.kde.kded6 /kded org.kde.kded6.reconfigure
  ```

---

### GNOME

#### Automatic PAC script (Recommended)
- **GUI:** **Settings** → **Network** → **Network Proxy** → select **Automatic** → enter the PAC URL.
- **CLI:**
  ```bash
  gsettings set org.gnome.system.proxy mode 'auto'
  gsettings set org.gnome.system.proxy autoconfig-url 'https://raw.githubusercontent.com/Delnegend/dpi-proxy/refs/heads/main/scripts/steam.pac'
  ```

#### Manual system proxy
- **GUI:** **Settings** → **Network** → **Network Proxy** → **Manual** → set host `127.0.0.1`, port `18118`.
- **CLI:**
  ```bash
  gsettings set org.gnome.system.proxy mode 'manual'
  gsettings set org.gnome.system.proxy.http host '127.0.0.1'
  gsettings set org.gnome.system.proxy.http port 18118
  gsettings set org.gnome.system.proxy.https host '127.0.0.1'
  gsettings set org.gnome.system.proxy.https port 18118
  ```

---

### Environment variables for CLI and background applications

Many command-line utilities, background daemons, and desktop applications honor standard proxy environment variables:

```bash
env http_proxy=http://127.0.0.1:18118 https_proxy=http://127.0.0.1:18118 no_proxy=localhost,127.0.0.1 <command>
```

### Steam on Linux

The installer configures Steam's application launchers (`steam.desktop`, `bazzite-steam-bpm.desktop`, Flatpak `com.valvesoftware.Steam`, and any Desktop shortcut) as well as user and system (`/etc/xdg/autostart/steam.desktop`) autostart entries to use `127.0.0.1:18118`, and disables `DBusActivatable` on user overrides so GNOME honors the `Exec=` line. Steam must be fully exited and restarted to pick up the settings. The proxy service must be running whenever Steam uses these launchers.

Steam's download traffic uses the proxy, while games may also inherit the proxy settings and use them if they support them. If Steam recreates its autostart entry without the settings, rerun the installer and restart Steam.

### Encrypted DNS on Linux

When `systemd-resolved` is active, the Linux installer writes `/etc/systemd/resolved.conf.d/dpi-proxy.conf` to route DNS through Cloudflare (`1.1.1.1#cloudflare-dns.com` and `1.0.0.1#cloudflare-dns.com`, plus IPv6 when an IPv6 default route is present). It uses DNS over HTTPS (DoH) if supported by `systemd-resolved` and falls back to DNS over TLS (DoT) otherwise. Running `scripts/install.sh --disable` removes this drop-in file and restarts `systemd-resolved`.

## DPI Proxy configuration

Set environment variables directly or place a `.env` file in the process's current directory. `dotenv-ng` loads the file if it exists; variables already present in the environment take precedence. Invalid values and malformed `.env` files stop startup.

| Variable | Default | Purpose |
|---|---|---|
| `DPI_PROXY_HOST` | `127.0.0.1` (`0.0.0.0` in the container) | Address to listen on |
| `DPI_PROXY_PORT` | `18118` | TCP port to listen on |
| `DPI_PROXY_SPLIT_SNI` | `true` | Split the initial TLS record after the first byte of the server name |
| `DPI_PROXY_RETRY_ON_RESET` | `true` | Retry once after a reset or timeout, preserving the split when enabled |
| `DPI_PROXY_TIMEOUT_SECS` | `6` | Seconds to wait for the first TLS response; fractional values are allowed |

These defaults apply to direct executable launches, containers, and the Homebrew service.

Boolean values are `true` or `false`. Ordinary HTTP requests are forwarded without replaying them. Command-line arguments are not supported.

For a container, pass settings with `-e` or `--env-file`:

```bash
podman run --rm -p 127.0.0.1:18118:18118 \
  -e DPI_PROXY_TIMEOUT_SECS=6 \
  ghcr.io/delnegend/dpi-proxy:latest
```

The proxy does not authenticate clients or encrypt the client-to-proxy connection. Publish it only to a trusted interface and restrict network access. It handles one ordinary HTTP request per connection and closes it after the response; HTTPS `CONNECT` remains a byte stream.