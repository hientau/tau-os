#!/usr/bin/env bash
# Chroot hook for TAU OS Experimental Qualcomm SC8180X (Snapdragon 8cx Gen 2) ARM64 bring-up ISO.
set -euo pipefail

echo "[TAU OS SC8180X] Enabling TLP and live launchers..."
systemctl enable tlp.service 2>/dev/null || true
chmod +x /usr/local/bin/tau-live-launcher /usr/local/bin/tau-install-launch /usr/local/bin/tau-ctl 2>/dev/null || true

echo "[TAU OS SC8180X] Installing optional Qualcomm userspace daemons (best-effort)..."
DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
  protection-domain-mapper rmtfs tqftpserv qrtr-tools 2>/dev/null || true

echo "[TAU OS SC8180X] Initializing 4-Cs AIOS workspace in /etc/skel/AIOS..."
if [[ -x /usr/local/bin/tau-aios-setup ]]; then
  /usr/local/bin/tau-aios-setup /etc/skel/AIOS || true
fi

echo "[TAU OS SC8180X] Installing helper to import Windows Qualcomm firmware blobs..."
cat >/usr/local/bin/tau-sc8180x-import-firmware <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
SRC="${1:-}"
if [[ -z "$SRC" || ! -d "$SRC" ]]; then
  echo "Usage: sudo tau-sc8180x-import-firmware /path/to/gbgo5g-firmware" >&2
  exit 2
fi
mkdir -p /lib/firmware/qcom/sc8180x/samsung
cp -rv "$SRC"/* /lib/firmware/qcom/sc8180x/samsung/
update-initramfs -u || true
echo "[TAU OS SC8180X] Firmware copied to /lib/firmware/qcom/sc8180x/samsung/. Reboot to test."
EOF
chmod 755 /usr/local/bin/tau-sc8180x-import-firmware

echo "[TAU OS SC8180X] Configuring clean XFCE .xsession and localhost-only tuned xrdp..."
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

echo "[TAU OS SC8180X] Done."
