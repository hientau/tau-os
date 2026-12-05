#!/usr/bin/env bash
# Chroot hook for TAU OS OpenStack / KVM / Proxmox VirtIO .qcow2 image.
set -euo pipefail

echo "[TAU OS OpenStack] Ensuring VirtIO modules in initramfs..."
mkdir -p /etc/initramfs-tools
for mod in virtio_pci virtio_blk virtio_scsi virtio_net virtio_gpu virtio_balloon virtio_rng virtio_console; do
  grep -qxF "${mod}" /etc/initramfs-tools/modules 2>/dev/null || echo "${mod}" >> /etc/initramfs-tools/modules
done
update-initramfs -u || true

echo "[TAU OS OpenStack] Configuring GRUB serial console for OpenStack console logs..."
if [[ -f /etc/default/grub ]]; then
  sed -i 's/^GRUB_CMDLINE_LINUX_DEFAULT=.*/GRUB_CMDLINE_LINUX_DEFAULT="quiet console=tty0 console=ttyS0,115200n8"/' /etc/default/grub
  grep -q '^GRUB_TERMINAL=' /etc/default/grub || echo 'GRUB_TERMINAL="console serial"' >> /etc/default/grub
  update-grub || true
fi

echo "[TAU OS OpenStack] Enabling cloud-init, qemu-guest-agent, and spice-vdagent..."
systemctl enable cloud-init.service cloud-init-local.service cloud-config.service cloud-final.service 2>/dev/null || true
systemctl enable qemu-guest-agent.service 2>/dev/null || true
systemctl enable spice-vdagent.service 2>/dev/null || true

echo "[TAU OS OpenStack] Cleaning machine-id and SSH host keys for fresh cloud first-boot..."
truncate -s 0 /etc/machine-id || true
rm -f /var/lib/dbus/machine-id /etc/ssh/ssh_host_* || true
cloud-init clean --logs || true

echo "[TAU OS OpenStack] Done."
