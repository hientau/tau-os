# TAU OS — Release QA Checklist

No release tag or public download link ships until the relevant checks below are marked **PASS** with real test evidence.

## Gate 1 — Automated CI & Static Checks
- [ ] `./tests/qa.sh` passes with **0 failures** (`bash -n`, `shellcheck`, JSON/XML/SVG/YAML/`.desktop`, EN/FR/VI i18n check, zero secrets/private IPs).
- [ ] GitHub Actions `qa.yml` passes on the PR (including `cargo check` for `installer/src-tauri`).
- [ ] `CHANGELOG.md` updated with version, date, and known caveats.

## Gate 2 — TAU Installer App (`.exe`, `.dmg`, `.AppImage`)
- [ ] Launches cleanly on **Windows 10/11**, **macOS**, and **Linux** without SmartScreen/crash blockers.
- [ ] **Safety check:** Internal OS disk NEVER appears in the drive list; `prepare_flash` refuses any non-removable path.
- [ ] **SHA-256 check:** Corrupt/tampered test file is rejected before any disk write starts.
- [ ] Language switcher (`EN` / `FR` / `VI`) updates all screens and boot instructions cleanly.
- [ ] Flashed USB stick boots cleanly on target hardware.

## Gate 3 — VM Smoke Test (Before Touching Real Hardware)
- [ ] **TAU Core (`x86_64`):** Boots in QEMU VM with **4 GB RAM**, idle RAM <= 500 MB, `zRAM` active (`zramctl`), Quad9 DNS active, Chromium opens with uBlock Origin Lite.
- [ ] **TAU Lite (`x86_64`):** Boots in QEMU VM with **2 GB RAM**, idle RAM <= 320 MB.
- [ ] **Live USB TRY / INSTALL Choice:** Booting Live USB shows 2-button **TRY** vs **INSTALL** prompt (`tau-live-launcher`), and does NOT show after installation.
- [ ] **Easy vs Pro Install:** **Easy** uses guided auto-partition (`partition-easy.conf`, GPT + 512 MiB EFI + ext4, no manual partitioning); **Pro** opens unassisted manual drive/partition/filesystem/LUKS controls (`partition-pro.conf`).
- [ ] **Calamares Installer:** Completes clean install to virtual disk and reboots into installed system without error.
- [ ] **First-Boot UX:** `tau-welcome` opens once on first login and does NOT reopen on second login.
- [ ] **Simple / Senior Mode:** `tau-simple-mode on` enlarges UI and locks panel; `tau-simple-mode off` restores defaults cleanly.
- [ ] **Multilingual:** Switching `en_CA`, `fr_CA`, and `vi_VN` (Unikey) works without logout.

## Gate 4 — Real Hardware Smoke Tests
- [ ] **Old Windows PC (e.g., Pentium Gold 4 GB):** Live USB boot, Wi-Fi, audio, sleep/wake, 1080p YouTube playback.
- [ ] **Intel MacBook (2012–2017):** Boot via `Option (⌥)`, Broadcom Wi-Fi connects, `mbpfan` runs quietly, Fn/brightness/volume keys work, trackpad palm rejection feels natural.
- [ ] **Raspberry Pi 4 / 5 / 400 (`arm64`):** microSD boots straight to welcome screen, HDMI audio + Wi-Fi work, Chromium smooth.
- [ ] **Optional `.apk` (Waydroid):** `sudo tau-android-setup install` succeeds, test `.apk` launches inside `cage`, and `tau-android-setup stop` returns RAM to baseline.
