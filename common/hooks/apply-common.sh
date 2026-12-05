#!/usr/bin/env bash
# Shared chroot setup hook for TAU OS (runs inside Debian live-build AND Raspberry Pi pi-gen)
set -euo pipefail

echo "[TAU OS] Configuring locales (en_CA, en_US, fr_CA, vi_VN)..."
for loc in "en_CA.UTF-8 UTF-8" "en_US.UTF-8 UTF-8" "fr_CA.UTF-8 UTF-8" "vi_VN UTF-8"; do
  grep -q "^${loc}" /etc/locale.gen 2>/dev/null || echo "${loc}" >> /etc/locale.gen
done
locale-gen || true

echo "[TAU OS] Ensuring executable bit on TAU tools..."
chmod +x /usr/local/bin/tau-simple-mode /usr/local/bin/tau-welcome /usr/local/bin/tau-android-setup 2>/dev/null || true

echo "[TAU OS] Enabling Flathub remote for Flatpak..."
if command -v flatpak >/dev/null 2>&1; then
  flatpak remote-add --if-not-exists flathub https://flathub.org/repo/flathub.flatpakrepo || true
fi

echo "[TAU OS] Enabling systemd-resolved and unattended-upgrades..."
systemctl enable systemd-resolved.service 2>/dev/null || true
systemctl enable unattended-upgrades.service 2>/dev/null || true

echo "[TAU OS] Writing /etc/os-release branding note..."
cat >/etc/tau-os-release <<'EOF'
NAME="TAU OS"
TAGLINE="Turn Anything Usable"
SLOGAN="When you think your device is obsolete, we revive it."
VERSION="0.1"
BASE="Debian 12 (Bookworm)"
EOF

echo "[TAU OS] Common setup complete."
