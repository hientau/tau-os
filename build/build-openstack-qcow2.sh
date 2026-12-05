#!/usr/bin/env bash
# Build a compressed OpenStack / OVHcloud / KVM / Proxmox VirtIO .qcow2 image for TAU OS.
# Works directly on macOS (auto-uses Docker Desktop linux/amd64) AND native Linux / GitHub Actions.
# Usage: ./build/build-openstack-qcow2.sh [--out /Volumes/Seagate/tau-os-builds] [--version 0.1]
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT_DIR="${OUT_DIR:-${ROOT_DIR}/dist}"
VERSION="${VERSION:-0.1}"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --out) OUT_DIR="$2"; shift 2 ;;
    --version) VERSION="$2"; shift 2 ;;
    *) echo "Unknown arg: $1" >&2; exit 2 ;;
  esac
done

mkdir -p "${OUT_DIR}"

# Auto-launch privileged linux/amd64 Debian container on macOS or hosts without qemu-img
if [[ "$(uname -s)" != "Linux" ]] || ! command -v qemu-img >/dev/null 2>&1; then
  command -v docker >/dev/null 2>&1 || { echo "Docker is required to build on $(uname -s)." >&2; exit 1; }
  echo "[TAU OS OpenStack] Launching debian:bookworm-slim (linux/amd64) builder container..."
  exec docker run --rm --privileged --platform linux/amd64 \
    -v "${ROOT_DIR}:/src:ro" \
    -v "${OUT_DIR}:/out" \
    -e "VERSION=${VERSION}" \
    -e "OUT_DIR=/out" \
    -e "WORK_DIR=/tmp/tau-openstack-work" \
    debian:bookworm-slim bash -lc '
      set -euo pipefail
      export DEBIAN_FRONTEND=noninteractive
      apt-get update -qq
      apt-get install -y -qq --no-install-recommends curl ca-certificates qemu-utils parted gdisk cloud-guest-utils e2fsprogs util-linux kpartx
      /src/build/build-openstack-qcow2.sh --out /out --version "${VERSION}"
    '
fi

if [[ "${EUID}" -ne 0 ]]; then
  echo "Run as root on Linux (or let Docker mode run automatically on macOS)." >&2
  exit 1
fi

for bin in curl qemu-img losetup sgdisk growpart resize2fs chroot blkid; do
  command -v "${bin}" >/dev/null 2>&1 || { echo "Missing required tool: ${bin}" >&2; exit 1; }
done

BASE_URL="${BASE_URL:-https://cloud.debian.org/images/cloud/bookworm/latest/debian-12-genericcloud-amd64.qcow2}"
WORK_DIR="${WORK_DIR:-/tmp/tau-openstack-work}"
CACHE_BASE="${OUT_DIR}/debian-12-genericcloud-amd64.qcow2"
OUT_QCOW2="${OUT_DIR}/tau-os-${VERSION}-openstack-amd64.qcow2"

rm -rf "${WORK_DIR}"
mkdir -p "${WORK_DIR}/mnt"
BASE_IMG="${WORK_DIR}/base.qcow2"
RAW_IMG="${WORK_DIR}/work.raw"
TMP_QCOW2="${WORK_DIR}/out.qcow2"
LOOP_DEV=""

cleanup() {
  set +e
  umount -lf "${WORK_DIR}/mnt/dev/pts" "${WORK_DIR}/mnt/dev" "${WORK_DIR}/mnt/proc" "${WORK_DIR}/mnt/sys" "${WORK_DIR}/mnt" 2>/dev/null
  if [[ -n "${LOOP_DEV}" ]]; then
    kpartx -d "${LOOP_DEV}" 2>/dev/null || true
    losetup -d "${LOOP_DEV}" 2>/dev/null || true
  fi
}
trap cleanup EXIT

if [[ -f "${CACHE_BASE}" ]]; then
  echo "[TAU OS OpenStack] Using cached Debian 12 genericcloud base image..."
  cp "${CACHE_BASE}" "${BASE_IMG}"
else
  echo "[TAU OS OpenStack] Downloading Debian 12 genericcloud base image..."
  curl -fSL -o "${BASE_IMG}" "${BASE_URL}"
  cp "${BASE_IMG}" "${CACHE_BASE}" || true
fi

echo "[TAU OS OpenStack] Converting base image to 8 GiB raw disk for chroot customization..."
qemu-img convert -f qcow2 -O raw "${BASE_IMG}" "${RAW_IMG}"
qemu-img resize -f raw "${RAW_IMG}" 8G
sgdisk -e "${RAW_IMG}" >/dev/null 2>&1 || true

LOOP_DEV="$(losetup -f --show -P "${RAW_IMG}")"
echo "[TAU OS OpenStack] Attached loop device: ${LOOP_DEV}"

# Locate the ext4 root partition dynamically (works with Debian genericcloud GPT layout)
ROOT_PART=""
for p in "${LOOP_DEV}p1" "${LOOP_DEV}p2" "${LOOP_DEV}p3"; do
  if [[ -b "${p}" ]] && [[ "$(blkid -s TYPE -o value "${p}" 2>/dev/null || true)" == "ext4" ]]; then
    ROOT_PART="${p}"
    break
  fi
done
if [[ -z "${ROOT_PART}" ]]; then
  kpartx -av "${LOOP_DEV}" >/dev/null 2>&1 || true
  BASE_LOOP="$(basename "${LOOP_DEV}")"
  for p in "/dev/mapper/${BASE_LOOP}p1" "/dev/mapper/${BASE_LOOP}p2" "/dev/mapper/${BASE_LOOP}p3"; do
    if [[ -b "${p}" ]] && [[ "$(blkid -s TYPE -o value "${p}" 2>/dev/null || true)" == "ext4" ]]; then
      ROOT_PART="${p}"
      break
    fi
  done
fi
if [[ -z "${ROOT_PART}" ]]; then
  echo "Could not locate ext4 root partition on ${LOOP_DEV}" >&2
  exit 1
fi

PART_NUM="${ROOT_PART##*p}"
echo "[TAU OS OpenStack] Growing root partition ${ROOT_PART} (part ${PART_NUM})..."
growpart "${LOOP_DEV}" "${PART_NUM}" || true
if [[ "${ROOT_PART}" == /dev/mapper/* ]]; then
  kpartx -u "${LOOP_DEV}" || (kpartx -d "${LOOP_DEV}" && kpartx -av "${LOOP_DEV}")
else
  partprobe "${LOOP_DEV}" 2>/dev/null || true
fi
e2fsck -f -y "${ROOT_PART}" || true
resize2fs "${ROOT_PART}"

mount "${ROOT_PART}" "${WORK_DIR}/mnt"
df -h "${WORK_DIR}/mnt"
mount --bind /dev "${WORK_DIR}/mnt/dev"
mount --bind /dev/pts "${WORK_DIR}/mnt/dev/pts"
mount --bind /proc "${WORK_DIR}/mnt/proc"
mount --bind /sys "${WORK_DIR}/mnt/sys"

# Ensure DNS works inside chroot during package install
ORIG_RESOLV=""
if [[ -e "${WORK_DIR}/mnt/etc/resolv.conf" || -L "${WORK_DIR}/mnt/etc/resolv.conf" ]]; then
  mv "${WORK_DIR}/mnt/etc/resolv.conf" "${WORK_DIR}/mnt/etc/resolv.conf.tau-bak"
  ORIG_RESOLV="1"
fi
cp /etc/resolv.conf "${WORK_DIR}/mnt/etc/resolv.conf"

PKGS="$(grep -hv '^[[:space:]]*#' "${ROOT_DIR}/common/packages.list" "${ROOT_DIR}/targets/openstack-qcow2/packages.list" | grep -v '^[[:space:]]*$' | tr '\n' ' ')"
echo "[TAU OS OpenStack] Installing TAU OS packages inside chroot (this takes ~4-6 min)..."
DEBIAN_FRONTEND=noninteractive chroot "${WORK_DIR}/mnt" /bin/bash -c "
  set -euo pipefail
  apt-get update
  apt-get install -y --no-install-recommends \
    -o Dpkg::Options::='--force-confdef' \
    -o Dpkg::Options::='--force-confold' \
    ${PKGS}
  apt-get clean
  rm -rf /var/lib/apt/lists/*
"

echo "[TAU OS OpenStack] Copying TAU OS shared rootfs + OpenStack VirtIO layer..."
cp -a "${ROOT_DIR}/common/rootfs/." "${WORK_DIR}/mnt/"
cp -a "${ROOT_DIR}/targets/openstack-qcow2/rootfs/." "${WORK_DIR}/mnt/"
mkdir -p "${WORK_DIR}/mnt/usr/share/applications"
cp -a "${ROOT_DIR}/common/webapps/"*.desktop "${WORK_DIR}/mnt/usr/share/applications/"

echo "[TAU OS OpenStack] Running TAU OS common & OpenStack VirtIO hooks..."
cp "${ROOT_DIR}/common/hooks/apply-common.sh" "${WORK_DIR}/mnt/tmp/apply-common.sh"
cp "${ROOT_DIR}/targets/openstack-qcow2/hooks/apply-openstack.sh" "${WORK_DIR}/mnt/tmp/apply-openstack.sh"
chroot "${WORK_DIR}/mnt" /bin/bash /tmp/apply-common.sh
chroot "${WORK_DIR}/mnt" /bin/bash /tmp/apply-openstack.sh
rm -f "${WORK_DIR}/mnt/tmp/apply-common.sh" "${WORK_DIR}/mnt/tmp/apply-openstack.sh"

# Hard QA gate: refuse to package if grub.cfg points to a loopback device instead of UUID/PARTUUID
if [[ -f "${WORK_DIR}/mnt/boot/grub/grub.cfg" ]]; then
  if grep -qE 'root=/dev/(mapper/)?loop' "${WORK_DIR}/mnt/boot/grub/grub.cfg"; then
    echo "FATAL: /boot/grub/grub.cfg contains loopback root= device!" >&2
    exit 1
  fi
  grep -qE 'root=(PART)?UUID=' "${WORK_DIR}/mnt/boot/grub/grub.cfg" || { echo "FATAL: /boot/grub/grub.cfg missing root=UUID/PARTUUID!" >&2; exit 1; }
  echo "[TAU OS OpenStack] Verified grub.cfg uses UUID/PARTUUID root (zero loopback refs)."
fi

# Restore resolv.conf before unmounting
rm -f "${WORK_DIR}/mnt/etc/resolv.conf"
if [[ -n "${ORIG_RESOLV}" ]]; then
  mv "${WORK_DIR}/mnt/etc/resolv.conf.tau-bak" "${WORK_DIR}/mnt/etc/resolv.conf"
fi

# Zero free space so compressed qcow2 stays compact
dd if=/dev/zero of="${WORK_DIR}/mnt/zero.fill" bs=1M status=none 2>/dev/null || true
rm -f "${WORK_DIR}/mnt/zero.fill"
sync

cleanup
trap - EXIT

echo "[TAU OS OpenStack] Converting & compressing final qcow2 image..."
qemu-img convert -f raw -O qcow2 -c "${RAW_IMG}" "${TMP_QCOW2}"
HASH="$(sha256sum "${TMP_QCOW2}" | awk '{print $1}')"
cp "${TMP_QCOW2}" "${OUT_QCOW2}"
printf "%s  %s\n" "${HASH}" "$(basename "${OUT_QCOW2}")" > "${OUT_QCOW2}.sha256"
rm -rf "${WORK_DIR}"

echo "[TAU OS OpenStack] Built: ${OUT_QCOW2}"
ls -lh "${OUT_QCOW2}" "${OUT_QCOW2}.sha256"
echo ""
echo "[TAU OS OpenStack] Upload to OVHcloud / OpenStack with:"
echo "  openstack image create \"TAU OS ${VERSION}\" --file \"${OUT_QCOW2}\" --disk-format qcow2 --container-format bare --private --property distribution=debian --property hw_disk_bus=scsi --property hw_scsi_model=virtio-scsi --property hw_vif_model=virtio --property hw_qemu_guest_agent=yes --property image_original_user=tau"
