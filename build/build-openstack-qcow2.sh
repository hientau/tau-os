#!/usr/bin/env bash
# Build a compressed OpenStack / KVM / Proxmox VirtIO .qcow2 image for TAU OS.
# Runs on native Linux (or Ubuntu GitHub Actions runner) using Debian's official
# bookworm genericcloud base image + TAU OS common/ and targets/openstack-qcow2/.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT_DIR="${OUT_DIR:-${ROOT_DIR}/dist}"
VERSION="${VERSION:-0.1}"
OUT_QCOW2="${OUT_DIR}/tau-os-${VERSION}-openstack-amd64.qcow2"
BASE_URL="${BASE_URL:-https://cloud.debian.org/images/cloud/bookworm/latest/debian-12-genericcloud-amd64.qcow2}"
WORK_DIR="${WORK_DIR:-/tmp/tau-openstack-build}"

if [[ "${EUID}" -ne 0 ]]; then
  echo "Run as root (requires qemu-nbd / chroot / qemu-img) or use .github/workflows/build-openstack-qcow2.yml" >&2
  exit 1
fi

for bin in curl qemu-img qemu-nbd parted resize2fs chroot; do
  command -v "${bin}" >/dev/null 2>&1 || { echo "Missing required tool: ${bin}" >&2; exit 1; }
done

mkdir -p "${OUT_DIR}" "${WORK_DIR}/mnt"
BASE_IMG="${WORK_DIR}/base.qcow2"
RAW_WORK="${WORK_DIR}/work.qcow2"

cleanup() {
  set +e
  umount -lf "${WORK_DIR}/mnt/dev/pts" "${WORK_DIR}/mnt/dev" "${WORK_DIR}/mnt/proc" "${WORK_DIR}/mnt/sys" "${WORK_DIR}/mnt" 2>/dev/null
  qemu-nbd --disconnect /dev/nbd0 2>/dev/null
}
trap cleanup EXIT

echo "[TAU OS OpenStack] Downloading Debian 12 genericcloud base image..."
curl -fsSL -o "${BASE_IMG}" "${BASE_URL}"
cp "${BASE_IMG}" "${RAW_WORK}"
qemu-img resize "${RAW_WORK}" 10G

modprobe nbd max_part=8
qemu-nbd --connect=/dev/nbd0 "${RAW_WORK}"
parted -s /dev/nbd0 resizepart 1 100% || true
e2fsck -f -y /dev/nbd0p1 || true
resize2fs /dev/nbd0p1 || true

mount /dev/nbd0p1 "${WORK_DIR}/mnt"
mount --bind /dev "${WORK_DIR}/mnt/dev"
mount --bind /dev/pts "${WORK_DIR}/mnt/dev/pts"
mount --bind /proc "${WORK_DIR}/mnt/proc"
mount --bind /sys "${WORK_DIR}/mnt/sys"
cp /etc/resolv.conf "${WORK_DIR}/mnt/etc/resolv.conf"

# Copy shared TAU OS base + OpenStack VirtIO layer
cp -a "${ROOT_DIR}/common/rootfs/." "${WORK_DIR}/mnt/"
cp -a "${ROOT_DIR}/targets/openstack-qcow2/rootfs/." "${WORK_DIR}/mnt/"
mkdir -p "${WORK_DIR}/mnt/usr/share/applications"
cp -a "${ROOT_DIR}/common/webapps/"*.desktop "${WORK_DIR}/mnt/usr/share/applications/"

PKGS="$(grep -hv '^[[:space:]]*#' "${ROOT_DIR}/common/packages.list" "${ROOT_DIR}/targets/openstack-qcow2/packages.list" | grep -v '^[[:space:]]*$' | tr '\n' ' ')"
DEBIAN_FRONTEND=noninteractive chroot "${WORK_DIR}/mnt" /bin/bash -c "apt-get update && apt-get install -y --no-install-recommends ${PKGS} && apt-get clean && rm -rf /var/lib/apt/lists/*"

cp "${ROOT_DIR}/common/hooks/apply-common.sh" "${WORK_DIR}/mnt/tmp/apply-common.sh"
cp "${ROOT_DIR}/targets/openstack-qcow2/hooks/apply-openstack.sh" "${WORK_DIR}/mnt/tmp/apply-openstack.sh"
chroot "${WORK_DIR}/mnt" /bin/bash /tmp/apply-common.sh
chroot "${WORK_DIR}/mnt" /bin/bash /tmp/apply-openstack.sh
rm -f "${WORK_DIR}/mnt/tmp/apply-common.sh" "${WORK_DIR}/mnt/tmp/apply-openstack.sh"

cleanup
trap - EXIT

echo "[TAU OS OpenStack] Compressing final qcow2 image..."
qemu-img convert -O qcow2 -c "${RAW_WORK}" "${OUT_QCOW2}"
sha256sum "${OUT_QCOW2}" > "${OUT_QCOW2}.sha256"

echo "[TAU OS OpenStack] Built: ${OUT_QCOW2}"
echo "[TAU OS OpenStack] Upload to OpenStack with:"
echo "  openstack image create \"TAU OS ${VERSION}\" --file \"${OUT_QCOW2}\" --disk-format qcow2 --container-format bare --property hw_disk_bus=scsi --property hw_scsi_model=virtio-scsi --property hw_vif_model=virtio --property hw_qemu_guest_agent=yes"
