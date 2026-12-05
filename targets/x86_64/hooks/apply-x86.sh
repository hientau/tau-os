#!/usr/bin/env bash
# x86_64-specific chroot hook (laptops + 2012-2017 Intel MacBooks)
set -euo pipefail

echo "[TAU OS x86_64] Enabling TLP power management and thermald..."
systemctl enable tlp.service 2>/dev/null || true
systemctl enable thermald.service 2>/dev/null || true

# Run mbpfan only on Apple hardware (harmless no-op on Windows laptops)
mkdir -p /etc/systemd/system/mbpfan.service.d
cat >/etc/systemd/system/mbpfan.service.d/apple-only.conf <<'EOF'
[Unit]
ConditionPathExists=/sys/devices/platform/applesmc.768
EOF
systemctl enable mbpfan.service 2>/dev/null || true

echo "[TAU OS x86_64] Ensuring executable bit on Live USB TRY/INSTALL launchers..."
chmod +x /usr/local/bin/tau-live-launcher /usr/local/bin/tau-install-launch 2>/dev/null || true

echo "[TAU OS x86_64] Done."
