#!/usr/bin/env bash
# Build TAU OS Raspberry Pi 4/5/400 64-bit image using official RPi-Distro/pi-gen
# Usage: ./build/build-rpi-img.sh [--profile public|personal] [--out ./dist]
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

mkdir -p "$OUT_DIR"
PIGEN_DIR="${REPO_ROOT}/.cache/pi-gen"

if [[ ! -d "$PIGEN_DIR" ]]; then
  mkdir -p "$(dirname "$PIGEN_DIR")"
  git clone --depth 1 --branch arm64 https://github.com/RPi-Distro/pi-gen.git "$PIGEN_DIR"
fi

STAGE_DST="${PIGEN_DIR}/stage-tau"
rm -rf "$STAGE_DST"
mkdir -p "${STAGE_DST}/01-tau/files"

# Package list from shared common/packages.list
grep -vE '^\s*(#|$)' "${REPO_ROOT}/common/packages.list" > "${STAGE_DST}/01-tau/00-packages"
cp "${REPO_ROOT}/targets/rpi-arm64/stage-tau/01-tau/01-run.sh" "${STAGE_DST}/01-tau/01-run.sh"
chmod +x "${STAGE_DST}/01-tau/01-run.sh"
cp -a "${REPO_ROOT}/common/rootfs" "${STAGE_DST}/01-tau/files/rootfs"
cp -a "${REPO_ROOT}/common/webapps" "${STAGE_DST}/01-tau/files/webapps"
cp "${REPO_ROOT}/common/hooks/apply-common.sh" "${STAGE_DST}/01-tau/files/apply-common.sh"

if [[ "$PROFILE" == "personal" ]]; then
  cp -a "${REPO_ROOT}/overlays/personal/rootfs" "${STAGE_DST}/01-tau/files/personal-rootfs"
  cp "${REPO_ROOT}/overlays/personal/apply-personal.sh" "${STAGE_DST}/01-tau/files/apply-personal.sh"
fi

touch "${STAGE_DST}/EXPORT_IMAGE"
cat > "${PIGEN_DIR}/config" <<EOF
IMG_NAME="tau-os-0.1-${PROFILE}-rpi-arm64"
RELEASE="bookworm"
ARCH="arm64"
DEPLOY_COMPRESSION="xz"
LOCALE_DEFAULT="en_CA.UTF-8"
TARGET_HOSTNAME="tau-pi"
FIRST_USER_NAME="tau"
STAGE_LIST="stage0 stage1 stage2 stage-tau"
EOF

cd "$PIGEN_DIR"
echo "[TAU OS] Building Raspberry Pi arm64 image via pi-gen Docker runner..."
./build-docker.sh
cp -a deploy/*.img.xz "${OUT_DIR}/"
echo "[TAU OS] Raspberry Pi image ready in ${OUT_DIR}/"
