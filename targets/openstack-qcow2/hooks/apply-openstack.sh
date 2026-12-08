#!/usr/bin/env bash
# Chroot hook for TAU OS OpenStack / KVM / Proxmox VirtIO .qcow2 image.
set -euo pipefail

echo "[TAU OS OpenStack] Ensuring VirtIO modules in initramfs..."
mkdir -p /etc/initramfs-tools
for mod in virtio_pci virtio_blk virtio_scsi virtio_net virtio_gpu virtio_balloon virtio_rng virtio_console; do
  grep -qxF "${mod}" /etc/initramfs-tools/modules 2>/dev/null || echo "${mod}" >> /etc/initramfs-tools/modules
done
update-initramfs -u || true

echo "[TAU OS OpenStack] Verifying GRUB uses UUID root (never loopback device)..."
# Debian genericcloud already ships serial console (tty0 + ttyS0,115200) and root=UUID=... in grub.cfg.
# Running update-grub inside a kpartx/loopback chroot would hardcode root=/dev/mapper/loop0p1 and break boot!
if [[ -f /boot/grub/grub.cfg ]] && grep -qE 'root=/dev/(mapper/)?loop' /boot/grub/grub.cfg; then
  ROOT_UUID="$(findmnt -no UUID / 2>/dev/null || blkid -s UUID -o value "$(findmnt -no SOURCE /)" 2>/dev/null || true)"
  if [[ -n "${ROOT_UUID}" ]]; then
    sed -i -E "s|root=/dev/(mapper/)?loop[^ ]+|root=UUID=${ROOT_UUID}|g" /boot/grub/grub.cfg
  fi
fi

echo "[TAU OS OpenStack] Configuring XFCE session for LightDM and localhost-only xrdp..."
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
if [[ -f /etc/skel/.config/xfce4/xfconf/xfce-perchannel-xml/xfwm4.xml ]]; then
  sed -i -E \
    -e 's|name="use_compositing" type="bool" value="true"|name="use_compositing" type="bool" value="false"|' \
    -e 's|name="show_frame_shadow" type="bool" value="true"|name="show_frame_shadow" type="bool" value="false"|' \
    /etc/skel/.config/xfce4/xfconf/xfce-perchannel-xml/xfwm4.xml
fi
if getent passwd xrdp >/dev/null 2>&1 && getent group ssl-cert >/dev/null 2>&1; then
  usermod -aG ssl-cert xrdp || true
fi

echo "[TAU OS OpenStack] Enabling cloud-init, qemu-guest-agent, spice-vdagent, lightdm, and xrdp..."
systemctl enable cloud-init.service cloud-init-local.service cloud-config.service cloud-final.service 2>/dev/null || true
systemctl enable qemu-guest-agent.service 2>/dev/null || true
systemctl enable spice-vdagent.service 2>/dev/null || true
systemctl enable lightdm.service xrdp.service 2>/dev/null || true

echo "[TAU OS OpenStack] Cleaning machine-id and SSH host keys for fresh cloud first-boot..."
truncate -s 0 /etc/machine-id || true
rm -f /var/lib/dbus/machine-id /etc/ssh/ssh_host_* || true
cloud-init clean --logs || true

echo "[TAU OS OpenStack] Done."
