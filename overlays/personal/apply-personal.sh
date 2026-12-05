#!/usr/bin/env bash
# Optional Personal overlay hook: installs Tailscale repository + client (stays logged out until 'sudo tailscale up')
set -euo pipefail

echo "[TAU OS personal] Setting up Tailscale apt repository..."
install -m 0755 -d /usr/share/keyrings
curl -fsSL https://pkgs.tailscale.com/stable/debian/bookworm.noarmor.gpg -o /usr/share/keyrings/tailscale-archive-keyring.gpg
curl -fsSL https://pkgs.tailscale.com/stable/debian/bookworm.tailscale-keyring.list -o /etc/apt/sources.list.d/tailscale.list
apt-get update
DEBIAN_FRONTEND=noninteractive apt-get install -y tailscale
systemctl enable tailscaled.service 2>/dev/null || true

chmod +x /usr/local/bin/tau-connect-home 2>/dev/null || true
echo "[TAU OS personal] Ready. Run 'sudo tailscale up' and 'tau-connect-home <host>' after install."
