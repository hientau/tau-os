#!/usr/bin/env bash
# Chroot hook for TAU OS ARM64 VM image (Hyper-V .vhdx & UTM/QEMU .qcow2).
set -euo pipefail

echo "[TAU OS ARM64 VM] Ensuring VirtIO & Hyper-V modules in initramfs..."
mkdir -p /etc/initramfs-tools
for mod in virtio_pci virtio_blk virtio_scsi virtio_net virtio_gpu virtio_balloon virtio_rng virtio_console hv_vmbus hv_storvsc hv_netvsc hv_utils; do
  grep -qxF "${mod}" /etc/initramfs-tools/modules 2>/dev/null || echo "${mod}" >> /etc/initramfs-tools/modules
done
update-initramfs -u || true

echo "[TAU OS ARM64 VM] Verifying GRUB uses UUID/PARTUUID root (never loopback)..."
if [[ -f /boot/grub/grub.cfg ]] && grep -qE 'root=/dev/(mapper/)?loop' /boot/grub/grub.cfg; then
  ROOT_UUID="$(findmnt -no UUID / 2>/dev/null || blkid -s UUID -o value "$(findmnt -no SOURCE /)" 2>/dev/null || true)"
  if [[ -n "${ROOT_UUID}" ]]; then
    sed -i -E "s|root=/dev/(mapper/)?loop[^ ]+|root=UUID=${ROOT_UUID}|g" /boot/grub/grub.cfg
  fi
fi

echo "[TAU OS ARM64 VM] Configuring XFCE desktop session and localhost-only xrdp..."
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

# Create local desktop user 'tau' for local Hyper-V / UTM console login (forced password change on first login; SSH password auth stays disabled)
if ! id -u tau >/dev/null 2>&1; then
  useradd -m -s /bin/bash -G sudo,adm,audio,video,netdev,plugdev tau
  echo "tau:tau" | chpasswd
  chage -d 0 tau || true
  cp /etc/skel/.xsession /home/tau/.xsession
  chown tau:tau /home/tau/.xsession
fi

echo "[TAU OS ARM64 VM] Enabling guest agents, LightDM, and xrdp..."
systemctl enable cloud-init.service cloud-init-local.service cloud-config.service cloud-final.service 2>/dev/null || true
systemctl enable qemu-guest-agent.service spice-vdagent.service 2>/dev/null || true
systemctl enable lightdm.service xrdp.service 2>/dev/null || true

echo "[TAU OS ARM64 VM] Cleaning machine-id and SSH host keys for clean first boot..."
truncate -s 0 /etc/machine-id || true
rm -f /var/lib/dbus/machine-id /etc/ssh/ssh_host_* || true
cloud-init clean --logs || true

echo "[TAU OS ARM64 VM] Done."
