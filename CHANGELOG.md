# Changelog

All notable changes to **TAU OS — Turn Anything Usable** are documented here.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added
- **GitHub Draft Release Workflow:** Added `.github/workflows/draft-release.yml` (runs QA gate, builds OpenStack `.qcow2`, x86_64 `.iso`, and Windows/macOS/Linux Tauri installers, generates `SHA256SUMS.txt`, and creates an unpublished **Draft Release**) plus `docs/RELEASE-NOTES-v0.1.0-alpha.md`.
- **OpenStack / KVM / Proxmox VirtIO Image (`targets/openstack-qcow2/`):** Added compressed `.qcow2` builder (`build/build-openstack-qcow2.sh`, macOS Docker Desktop + native Linux loopback compatible), GitHub Actions workflow (`build-openstack-qcow2.yml`), `cloud-init` (`99-tau-openstack.cfg`), `qemu-guest-agent`, `spice-vdagent`, serial console GRUB config, and VirtIO initramfs modules (`virtio_blk/scsi/net/gpu/balloon/rng`).
- **3 Switchable Desktop Skins (`tau-ctl theme <classic|win311|modern>`):** Added **TAU Classic II** (`TAU-Classic-II` GTK3 theme + `tau-classic-dither.svg`), **TAU Win 3.11** (`TAU-Win311` GTK3 theme + `tau-win311-teal.svg`), and **TAU Modern Color** (`Arc-Dark` + `tau-wave.svg`) with Rust unit tests and QA validation.
- **Live USB Boot Choice (`TRY` vs `INSTALL` → `Easy` / `Pro`):** Added `tau-live-launcher` (only triggers on Live USB `/run/live/medium`), `tau-install-launch`, `tau-ctl install <easy|pro>`, and dedicated Calamares profiles (`partition-easy.conf` guided GPT+EFI+ext4 vs `partition-pro.conf` unassisted manual drive/partition/GPT-MBR/filesystem/LUKS control).
- **Rust-First Native Tooling (`tools/tau-ctl/`):** Zero-dependency Rust CLI (`detect`, `doctor`, `install`, `simple-mode`, `android`) with unit tests, plus unit tests in `installer/src-tauri` for removable-drive safety enforcement.
- **Open-Source License:** Added MIT `LICENSE` for TAU OS tools, scripts, and installer (noting upstream licenses for Debian/Linux packages).
- **Automated QA & CI:** Local + GitHub Actions test suite (`tests/qa.sh`, `.github/workflows/qa.yml`) covering shell syntax/ShellCheck, JSON/XML/SVG/YAML/`.desktop` validation, EN/FR/VI Installer UI completeness, secret/IP leak scanning, and Rust `cargo test`.
- **Release & Community Hygiene:** End-user Q&A (`docs/FAQ.md`), hardware/VM release-gate checklist (`docs/QA-CHECKLIST.md`), GitHub Issue Forms (`bug_report.yml`, `hardware_report.yml`, `feature_request.yml`, `config.yml`), Pull Request template (`.github/PULL_REQUEST_TEMPLATE.md`), `CONTRIBUTING.md`, and this `CHANGELOG.md`.
- **4 Hardware-Matched Editions Manifest (`releases.example.json`):** `TAU Lite` (2 GB RAM), `TAU Core` (4 GB+ PC), `TAU Mac` (2012–2017 Intel MacBook), and `TAU Pi` (`arm64`).
- **Cross-Platform TAU Installer (`installer/`):** Tauri 2 native USB/SD Creator scaffold (`.exe`, `.dmg`, `.AppImage`) with EN/FR/VI switcher, removable-drive-only safety filter, SHA-256 verification, and visual per-device boot guides, plus `.github/workflows/build-installer.yml`.
- **Desktop & Login UI/UX Polish:** Custom `tau-wave.svg` wallpaper, LightDM login theme, single `44px` bottom dock with `Arc-Dark` / `Papirus-Dark` / `Inter`, first-boot `tau-welcome` guide, and Calamares live-installer branding.
- **Optional Android `.apk` Support (`tau-android-setup`):** On-demand Waydroid + nested Wayland (`cage`) helper, disabled at boot to protect 4 GB RAM devices.

### Known Status (Honest Stage)
- **Automated static/config/UI tests:** Verified locally via `./tests/qa.sh`.
- **Not yet tested:** Full `.iso` / `.img.xz` build, Rust/Tauri native compile (`.exe` / `.dmg` / `.AppImage`), QEMU VM boot test, and real-hardware tests on Pentium Gold PC, Intel MacBook, and Raspberry Pi.

## [0.1.0-alpha] - 2026-12-05

### Added
- Initial `tau-os` repository scaffold (`docs/SPEC-PLAN-TASKS.md`, `common/`, `targets/x86_64/`, `targets/rpi-arm64/`, `overlays/personal/`, `build/build-x86-iso.sh`, `build/build-rpi-img.sh`, `.github/workflows/build-x86-iso.yml`).
- Shared Debian 12 + XFCE + Chromium (`Quad9` DNS + uBlock Origin Lite policy) + `zRAM` + `unattended-upgrades` + EN/FR_CA/VI locales + `tau-simple-mode` + mainstream PWA launchers.
- Brand tagline & slogan: **TAU OS — Turn Anything Usable** (*"When you think your device is obsolete, we revive it."*).
