# TAU OS v1 — Spec, Plan & Tasks

## 1. Spec (What & Why)
Build **TAU OS** (*Turn Anything Usable* — *"When you think your device is obsolete, we revive it."*), a free, lightweight, mainstream web-first OS that revives older 4 GB laptops (Pentium Gold / Celeron / 2012–2017 Intel MacBooks) and Raspberry Pi 4/5/400 without Windows bloat or technical maintenance.

### Requirements & Acceptance Checks
1. **Low-RAM responsiveness:** Boots cleanly on 4 GB RAM with `zRAM` (`zstd`) enabled and idle RAM under ~550 MB.
   - *Check:* Boot ISO in QEMU/VM with `-m 4096`, verify `zramctl` shows active zRAM device and `free -m` idle usage < 550 MB.
2. **Mainstream web-first usability:** Ships Chromium with Memory Saver ON, uBlock Origin Lite pre-configured via managed policy, pinned web apps (Gmail, YouTube, Google Docs, Cloud/Web Gaming, Hien Labs), plus LibreOffice, VLC, Evince, and Flatpak store.
   - *Check:* Chromium opens with `uBlock Origin Lite` active and `/etc/chromium/policies/managed/tau-policy.json` loaded (`chrome://policy`).
3. **Scam-safe & zero-maintenance defaults:** Uses malware-blocking DNS (Quad9) and automatic unattended security updates.
   - *Check:* `resolvectl status` / `/etc/systemd/resolved.conf.d/tau-dns.conf` shows Quad9; `unattended-upgrades --dry-run` exits 0.
4. **Hardware support (Pentium Gold + 2012–2017 Intel MacBook + Pi):** Includes Intel/Realtek/Broadcom Wi-Fi firmware, Intel VA-API hardware video decode, `mbpfan`, and `hid_apple` defaults on `x86_64`; shared `common/` layer works on `arm64` `pi-gen`.
   - *Check:* Package list includes `firmware-linux`, `firmware-iwlwifi`, `firmware-brcm80211`, `intel-media-va-driver`, `mbpfan`.
5. **Simple / Senior Mode & Multilingual (EN / FR_CA / VI):** One-command `tau-simple-mode on|off` switches DPI/fonts and panel lock; `en_CA`, `fr_CA`, and `vi_VN` locales are generated.
   - *Check:* `tau-simple-mode on` applies clean XFCE font/panel settings; `locale -a` includes `en_CA.utf8`, `fr_CA.utf8`, `vi_VN.utf8`.
6. **Clean Public / Personal separation:** Public ISO has zero personal IPs, tokens, or Tailscale config. `--profile personal` (or post-install script) adds Tailscale + configurable Mac mini web-app shortcuts.
   - *Check:* `grep -rn "100\.109\|htau" common/ targets/` returns zero matches.

## 2. Plan (How)
- **OS base:** Debian 12 (Bookworm) 64-bit (`non-free-firmware` enabled for real laptop Wi-Fi/GPU chips).
- **Desktop:** XFCE4 minimal (`xfce4` + `xfce4-whiskermenu-plugin` + `lightdm` + `network-manager-gnome`).
- **x86_64 builder:** Debian `live-build` + `calamares` graphical installer inside a reproducible Debian container (runs locally via Docker or natively on GitHub Actions `ubuntu-latest`).
- **Raspberry Pi builder:** Official `RPi-Distro/pi-gen` (64-bit `arm64` branch) invoking `common/hooks/apply-common.sh`.
- **Personal overlay:** Optional layer (`overlays/personal/`) installing Tailscale repo + `tau-personal-setup.sh` so secrets and private tailnet auth never enter the image.

## 3. Tasks
- [x] **T1:** Scaffold `tau-os/` repo, `README.md`, and `docs/SPEC-PLAN-TASKS.md`.
- [x] **T2:** Create shared `common/` package list, `zRAM`/sysctl/DNS/Chromium policies, web-app `.desktop` launchers, `tau-simple-mode`, and `apply-common.sh`.
- [x] **T3:** Create `targets/x86_64/` (`live-build` config, Intel MacBook hardware packages + `mbpfan`/Apple keyboard tweaks, Calamares installer hook) and `build/build-x86-iso.sh`.
- [x] **T4:** Create `targets/rpi-arm64/` (`pi-gen` custom stage reusing `common/`) and `build/build-rpi-img.sh`.
- [x] **T5:** Create `overlays/personal/` (Tailscale + configurable Mac mini Hub/Dashboard/Immich shortcuts, zero hardcoded secrets) and `.github/workflows/build-x86-iso.yml`.
- [x] **T6:** Validate all scripts (`bash -n`), JSON policies, and zero-personal-data check in `common/` & `targets/`.
- [ ] **T7 (Next, after Hien's go):** Build first `tau-os-v0.1-x86_64.iso` (Docker or GitHub Actions), test-boot in 4 GB QEMU VM, then flash to USB and test on the Pentium Gold 4 GB laptop.
