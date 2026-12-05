# TAU OS `v0.1.0-alpha` — Turn Anything Usable

> *When you think your device is obsolete, we revive it.*

First alpha draft release of **TAU OS** — a lightweight, scam-safe, web-first Debian 12 Linux OS with Rust-powered tooling and 3 switchable modernized 24-bit desktop skins.

## Highlights
- **3 Switchable 24-Bit Desktop Skins (`tau-ctl theme <win311|classic|modern>`):**
  - **TAU Win 3.11** (24-bit modernized cobalt-cyan bevels + ocean-teal desktop, 0% GPU blur)
  - **TAU Classic II** (System 7 pinstripe geometry + warm platinum + vivid color accents, 0% GPU blur)
  - **TAU Modern Color** (dark-teal aurora + clean dock)
- **Live USB 2-Button Boot Choice:** **TRY TAU OS** *(zero disk writes)* or **INSTALL TAU OS** with **Easy** *(guided GPT + 512 MiB EFI + ext4 + zRAM)* and **Pro** *(unassisted manual drive, GPT/MBR, partitions, ext4/btrfs/xfs, LUKS encryption)*.
- **Mainstream & Scam-Safe Defaults:** Quad9 malware-blocking DNS, Chromium with uBlock Origin Lite policy, `zRAM` compression, silent security updates, EN / FR (Québec) / VI languages, 1-click **Simple / Senior Mode**, and optional on-demand Android `.apk` support via Waydroid (`tau-ctl android`).
- **Rust-First Native Tooling:** Cross-platform **TAU Installer** (`.exe`, `.dmg`, `.AppImage`) with removable-drive-only safety checks + zero-dependency `tau-ctl` CLI (`detect`, `doctor`, `install`, `theme`, `simple-mode`, `android`).
- **OpenStack / OVHcloud VirtIO Cloud Image (`.qcow2`):** Pre-configured with VirtIO modules, `cloud-init`, `qemu-guest-agent`, `spice-vdagent`, and serial console.

## Verify Downloads
Always verify the checksum before flashing or uploading:
```bash
sha256sum -c SHA256SUMS.txt
```

## Alpha Caveats
- **Draft / Alpha build:** Please report hardware results using our **Device Revive / Hardware Report** issue form so we can build the verified hardware matrix.
- **2018–2020 Intel MacBooks (Apple T2 chip):** Planned as a separate `t2linux` variant after v1.
