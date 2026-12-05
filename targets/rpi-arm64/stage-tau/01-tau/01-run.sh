#!/usr/bin/env bash
# Raspberry Pi pi-gen custom stage script (installs TAU OS shared layer on arm64)
set -euo pipefail

# Copy shared rootfs and webapps into pi-gen ROOTFS_DIR
cp -a "${STAGE_DIR}/files/rootfs/." "${ROOTFS_DIR}/"
mkdir -p "${ROOTFS_DIR}/usr/share/applications"
cp -a "${STAGE_DIR}/files/webapps/." "${ROOTFS_DIR}/usr/share/applications/"
cp "${STAGE_DIR}/files/apply-common.sh" "${ROOTFS_DIR}/tmp/apply-common.sh"
chmod +x "${ROOTFS_DIR}/tmp/apply-common.sh"

on_chroot <<'EOF'
/tmp/apply-common.sh
rm -f /tmp/apply-common.sh
EOF

if [[ -f "${STAGE_DIR}/files/apply-personal.sh" ]]; then
  cp -a "${STAGE_DIR}/files/personal-rootfs/." "${ROOTFS_DIR}/"
  cp "${STAGE_DIR}/files/apply-personal.sh" "${ROOTFS_DIR}/tmp/apply-personal.sh"
  chmod +x "${ROOTFS_DIR}/tmp/apply-personal.sh"
  on_chroot <<'EOF'
/tmp/apply-personal.sh
rm -f /tmp/apply-personal.sh
EOF
fi
