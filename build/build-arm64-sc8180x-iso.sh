#!/usr/bin/env bash
# Build TAU OS Experimental Qualcomm SC8180X (Snapdragon 8cx / 8cx Gen 2) ARM64 UEFI Bring-Up ISO.
# Uses Debian Trixie (Linux 6.12+) + mainline sc8180x DTBs + verbose efifb GRUB boot options.
# Usage: ./build/build-arm64-sc8180x-iso.sh [--profile public|personal] [--out ./dist]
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

if [[ "${PROFILE}" != "public" && "${PROFILE}" != "personal" ]]; then
  echo "Invalid --profile: ${PROFILE} (expected public or personal)" >&2
  exit 2
fi

mkdir -p "${OUT_DIR}"

# If not on native Linux arm64 with live-build, run inside a native arm64 Debian Trixie container
if [[ "$(uname -s)" != "Linux" ]] || [[ "$(uname -m)" != "aarch64" ]] || ! command -v lb >/dev/null 2>&1; then
  if ! command -v docker >/dev/null 2>&1; then
    echo "Docker is required to build SC8180X ARM64 ISO on $(uname -s)/$(uname -m)." >&2
    exit 1
  fi
  echo "[TAU OS SC8180X] Launching debian:trixie (linux/arm64) live-build container (profile=${PROFILE})..."
  exec docker run --rm --privileged --platform linux/arm64 \
    -v "${REPO_ROOT}:/src:ro" \
    -v "${OUT_DIR}:/out" \
    -e "TAU_PROFILE=${PROFILE}" \
    debian:trixie bash -lc '
      set -euo pipefail
      apt-get update
      DEBIAN_FRONTEND=noninteractive apt-get install -y live-build debootstrap squashfs-tools xorriso grub-efi-arm64-bin mtools dosfstools ca-certificates
      cp -a /src /work-src
      /work-src/build/build-arm64-sc8180x-iso.sh --profile "${TAU_PROFILE}" --out /out
    '
fi

WORK_DIR="/tmp/tau-os-lb-sc8180x-${PROFILE}"
rm -rf "${WORK_DIR}"
mkdir -p "${WORK_DIR}"
cd "${WORK_DIR}"

echo "[TAU OS SC8180X] Configuring Debian Trixie ARM64 live-build (profile=${PROFILE})..."
lb config \
  --distribution trixie \
  --architectures arm64 \
  --linux-flavours arm64 \
  --archive-areas "main contrib non-free non-free-firmware" \
  --debian-installer none \
  --bootloaders grub-efi \
  --binary-images iso-hybrid \
  --bootappend-live "boot=live components clk_ignore_unused pd_ignore_unused efi=novamap earlycon=efifb console=tty0 loglevel=7 locales=en_CA.UTF-8" \
  --iso-application "TAU OS SC8180X ARM64" \
  --iso-volume "TAU_OS_SC8180X" \
  --memtest none

mkdir -p config/package-lists config/includes.chroot/usr/share/applications config/includes.chroot/usr/local/bin config/hooks/live

grep -vE '^\s*(#|$)' "${REPO_ROOT}/common/packages.list" > config/package-lists/tau-common.list.chroot
grep -vE '^\s*(#|$)' "${REPO_ROOT}/targets/arm64-sc8180x/packages.list" > config/package-lists/tau-sc8180x.list.chroot

cp -a "${REPO_ROOT}/common/rootfs/." config/includes.chroot/
cp -a "${REPO_ROOT}/common/webapps/." config/includes.chroot/usr/share/applications/
cp -a "${REPO_ROOT}/targets/x86_64/rootfs/etc/calamares" config/includes.chroot/etc/
cp -a "${REPO_ROOT}/targets/x86_64/rootfs/etc/skel/.config/autostart/tau-live-launcher.desktop" config/includes.chroot/etc/skel/.config/autostart/
cp -a "${REPO_ROOT}/targets/x86_64/rootfs/usr/local/bin/." config/includes.chroot/usr/local/bin/
cp -a "${REPO_ROOT}/targets/x86_64/rootfs/usr/share/tau-os/." config/includes.chroot/usr/share/tau-os/

if [[ -x "${REPO_ROOT}/tools/tau-ctl/target/release/tau-ctl" ]]; then
  cp "${REPO_ROOT}/tools/tau-ctl/target/release/tau-ctl" config/includes.chroot/usr/local/bin/tau-ctl
fi

cp "${REPO_ROOT}/common/hooks/apply-common.sh" config/hooks/live/0100-tau-common.hook.chroot
cp "${REPO_ROOT}/targets/arm64-sc8180x/hooks/apply-arm64-sc8180x.sh" config/hooks/live/0200-tau-sc8180x.hook.chroot
cp "${REPO_ROOT}/targets/arm64-sc8180x/hooks/0900-sc8180x-grub.hook.binary" config/hooks/live/0900-sc8180x-grub.hook.binary
chmod +x config/hooks/live/*.hook.chroot config/hooks/live/*.hook.binary

if [[ "${PROFILE}" == "personal" ]]; then
  cp -a "${REPO_ROOT}/overlays/personal/rootfs/." config/includes.chroot/
  cp "${REPO_ROOT}/overlays/personal/apply-personal.sh" config/hooks/live/0300-tau-personal.hook.chroot
  chmod +x config/hooks/live/*.hook.chroot
fi

echo "[TAU OS SC8180X] Running lb build (Debian Trixie arm64 + SC8180X DTBs)..."
lb build

BUILT_ISO=""
for candidate in live-image-arm64.hybrid.iso live-image-arm64.iso; do
  if [[ -f "${candidate}" ]]; then
    BUILT_ISO="${candidate}"
    break
  fi
done
if [[ -z "${BUILT_ISO}" ]]; then
  echo "FATAL: live-build did not produce an arm64 ISO file." >&2
  ls -la
  exit 1
fi

ISO_OUT="${OUT_DIR}/tau-os-0.1-sc8180x-${PROFILE}-arm64.iso"
mv "${BUILT_ISO}" "${ISO_OUT}"
sha256sum "${ISO_OUT}" > "${ISO_OUT}.sha256"
echo "[TAU OS SC8180X] Build complete: ${ISO_OUT}"
ls -lh "${ISO_OUT}" "${ISO_OUT}.sha256"
