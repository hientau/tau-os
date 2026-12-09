#!/usr/bin/env bash
# Chroot hook for TAU OS Full ARM64 UEFI bootable live installer (.iso).
set -euo pipefail

echo "[TAU OS ARM64 Full] Enabling TLP power management and live installer launchers..."
systemctl enable tlp.service 2>/dev/null || true
chmod +x /usr/local/bin/tau-live-launcher /usr/local/bin/tau-install-launch /usr/local/bin/tau-ctl 2>/dev/null || true

echo "[TAU OS ARM64 Full] Initializing 4-Cs AIOS workspace in /etc/skel/AIOS..."
if [[ -x /usr/local/bin/tau-aios-setup ]]; then
  /usr/local/bin/tau-aios-setup /etc/skel/AIOS || true
fi

echo "[TAU OS ARM64 Full] Configuring clean XFCE .xsession and localhost-only tuned xrdp..."
cat >/etc/skel/.xsession <<'EOF'
unset DBUS_SESSION_BUS_ADDRESS
unset XDG_RUNTIME_DIR
exec startxfce4
EOF
chmod 644 /etc/skel/.xsession

if [[ -f /etc/xrdp/xrdp.ini ]]; then
  sed -i -E \
    -e 's|^port=3389$|port=tcp://127.0.0.1:3389|' \
    -e 's|^tcp_nodelay=.*|tcp_nodelay=true|' \
    -e 's|^#?tcp_send_buffer_bytes=.*|tcp_send_buffer_bytes=4194304|' \
    -e 's|^max_bpp=.*|max_bpp=24|' \
    -e 's|^crypt_level=.*|crypt_level=none|' \
    /etc/xrdp/xrdp.ini
fi
if getent passwd xrdp >/dev/null 2>&1 && getent group ssl-cert >/dev/null 2>&1; then
  usermod -aG ssl-cert xrdp || true
fi
systemctl enable xrdp.service 2>/dev/null || true

echo "[TAU OS ARM64 Full] Done."
