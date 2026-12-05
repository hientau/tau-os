#!/usr/bin/env bash
# Build TAU OS bootable x86_64 ISO (Debian Bookworm live-build + Calamares)
# Usage: ./build/build-x86-iso.sh [--profile public|personal] [--out ./dist]
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PROFILE="public"
OUT_DIR="${REPO_ROOT}/dist"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --profile) PROFILE="$2"; shift 2 ;;
    --out) OUT_DIR="$2"; shift 2 ;;
    *) echo "Unknown arg: $1" >&2; exit 2 ;;
  esac
done

if [[ "$PROFILE" != "public" && "$PROFILE" != "personal" ]]; then
  echo "Invalid --profile: $PROFILE (expected public or personal)" >&2
  exit 2
fi

mkdir -p "$OUT_DIR"

# If not on Linux x86_64 with live-build, run inside an amd64 Debian container
if [[ "$(uname -s)" != "Linux" ]] || ! command -v lb >/dev/null 2>&1; then
  if ! command -v docker >/dev/null 2>&1; then
    echo "Docker is required to build x86_64 ISO on $(uname -s)." >&2
    exit 1
  fi
  echo "[TAU OS] Launching debian:bookworm (linux/amd64) live-build container (profile=${PROFILE})..."
  exec docker run --rm --privileged --platform linux/amd64 \
    -v "${REPO_ROOT}:/src:ro" \
    -v "${OUT_DIR}:/out" \
    -e "TAU_PROFILE=${PROFILE}" \
    debian:bookworm bash -lc '
      set -euo pipefail
      apt-get update
      DEBIAN_FRONTEND=noninteractive apt-get install -y live-build debootstrap squashfs-tools xorriso grub-pc-bin grub-efi-amd64-bin mtools dosfstools ca-certificates
      cp -a /src /work-src
      /work-src/build/build-x86-iso.sh --profile "${TAU_PROFILE}" --out /out
    '
fi

WORK_DIR="/tmp/tau-os-lb-${PROFILE}"
rm -rf "$WORK_DIR"
mkdir -p "$WORK_DIR"
cd "$WORK_DIR"

echo "[TAU OS] Configuring Debian Bookworm live-build (profile=${PROFILE})..."
lb config \
  --distribution bookworm \
  --architectures amd64 \
  --archive-areas "main contrib non-free non-free-firmware" \
  --debian-installer none \
  --binary-images iso-hybrid \
  --bootappend-live "boot=live components quiet splash locales=en_CA.UTF-8" \
  --iso-application "TAU OS" \
  --iso-volume "TAU_OS_0_1" \
  --memtest none

mkdir -p config/package-lists config/includes.chroot/usr/share/applications config/hooks/live

# Strip comments & empty lines into package lists
grep -vE '^\s*(#|$)' "${REPO_ROOT}/common/packages.list" > config/package-lists/tau-common.list.chroot
grep -vE '^\s*(#|$)' "${REPO_ROOT}/targets/x86_64/packages.list" > config/package-lists/tau-x86.list.chroot

# Copy shared + x86_64 rootfs overlays
cp -a "${REPO_ROOT}/common/rootfs/." config/includes.chroot/
cp -a "${REPO_ROOT}/common/webapps/." config/includes.chroot/usr/share/applications/
cp -a "${REPO_ROOT}/targets/x86_64/rootfs/." config/includes.chroot/

# Copy chroot hooks
cp "${REPO_ROOT}/common/hooks/apply-common.sh" config/hooks/live/0100-tau-common.hook.chroot
cp "${REPO_ROOT}/targets/x86_64/hooks/apply-x86.sh" config/hooks/live/0200-tau-x86.hook.chroot
chmod +x config/hooks/live/*.hook.chroot

if [[ "$PROFILE" == "personal" ]]; then
  echo "[TAU OS] Applying optional Personal overlay (Tailscale + configurable shortcuts)..."
  cp -a "${REPO_ROOT}/overlays/personal/rootfs/." config/includes.chroot/
  cp "${REPO_ROOT}/overlays/personal/apply-personal.sh" config/hooks/live/0300-tau-personal.hook.chroot
  chmod +x config/hooks/live/0300-tau-personal.hook.chroot
fi

echo "[TAU OS] Running lb build (this takes ~15-25 min)..."
lb build

ISO_OUT="${OUT_DIR}/tau-os-0.1-${PROFILE}-amd64.iso"
mv live-image-amd64.hybrid.iso "${ISO_OUT}"
sha256sum "${ISO_OUT}" > "${ISO_OUT}.sha256"
echo "[TAU OS] Build complete: ${ISO_OUT}"
