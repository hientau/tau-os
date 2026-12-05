# TAU OS — Turn Anything Usable

> *When you think your device is obsolete, we revive it.*

Lightweight, scam-safe, web-first Linux OS built on **Debian 64-bit** to give old laptops (2–4 GB RAM Windows PCs, 2012–2017 Intel MacBooks) and **Raspberry Pi 4/5/400** a fast, zero-maintenance second life.

## Design Goals
- **Runs fast on 4 GB RAM:** ~350–450 MB RAM at idle (XFCE + `zRAM` `zstd` compression + Chromium Memory Saver).
- **One shared base, three targets:**
  - **`x86_64` (`.iso`):** Old Intel/AMD PCs (e.g., Pentium Gold 4 GB laptops), Intel/AMD Chromebooks (with MrChromebox UEFI), and **2012–2017 Intel MacBooks** (Broadcom Wi-Fi firmware + `mbpfan` + Apple Fn/trackpad defaults baked in).
  - **`arm64` (`.img.xz`):** **Raspberry Pi 4 / 5 / 400** via Raspberry Pi `pi-gen`.
  - **OpenStack / KVM / Proxmox VirtIO (`.qcow2`):** Cloud desktop image with VirtIO drivers, `cloud-init`, QEMU Guest Agent, Xorg/LightDM, and `xrdp` ready out of the box (verified on OVHcloud `BHS5`).
- **1-click Pure-Rust Craft App Suite (`tau-craft-apps`):** Optional installer for [PdfCraft](https://github.com/storytold/pdfcraft) *(Acrobat Pro replacement)*, [LightCraft](https://github.com/storytold/lightcraft) *(Adobe Lightroom replacement)*, [WordCraft](https://github.com/storytold/wordcraft), [PhotoCraft](https://github.com/storytold/photocraft), and [CraftVNC](https://github.com/hientau/CraftVNC) *(pure-Rust VNC + SSH tunnel client)*.
- **Mainstream & scam-safe out of the box:** Quad9 malware-blocking DNS, Chromium **uBlock Origin Lite** policy, silent security updates (`unattended-upgrades`), Flatpak app store, and pinned web apps (Gmail, YouTube, Docs, Cloud/Web Gaming, Hien Labs).
- **Multilingual ready:** English (`en_CA`/`en_US`), French (`fr_CA` Quebec), and Vietnamese (`vi_VN`) locales + input support.
- **Simple / Senior Mode (`tau-simple-mode`):** One-command toggle for larger text, cleaner desktop, and locked taskbar so non-technical users cannot accidentally break the UI.
- **UI/UX First & 3 Switchable Skins (`tau-ctl theme`):** Choose **TAU Classic II** *(warm platinum retro, 0% GPU blur)*, **TAU Win 3.11** *(classic navy/silver/teal workgroups look)*, or **TAU Modern Color** *(vibrant dark-teal desktop & dock)* — paired with the Rust/Tauri USB/SD Creator (`installer/`) and zero-dependency Rust CLI (`tools/tau-ctl`).
- **Open Source (MIT):** TAU OS scripts, configs, and Rust apps are MIT-licensed (`LICENSE`); bundled Debian Linux packages keep their upstream open-source licenses.
- **Optional Android `.apk` support (`tau-android-setup`):** 1-click Waydroid + nested Wayland (`cage`) helper, kept OFF at boot so 4 GB RAM machines stay fast.
- **Clean Public vs Personal split:** Public builds contain zero personal data, keys, or private IPs. Pass `--profile personal` (or run `overlays/personal/apply-personal.sh` post-install) to add **Tailscale** and personal Mac mini shortcuts.

## Repository Layout
```
tau-os/
├── docs/SPEC-PLAN-TASKS.md        # Spec -> Plan -> Tasks (HOWTO.md format)
├── common/                        # Shared OS layer for BOTH x86_64 and Raspberry Pi
│   ├── packages.list              # Core lightweight packages (~400 MB idle)
│   ├── rootfs/                    # Files copied straight into target /
│   │   ├── etc/                   # zRAM, sysctl, DNS, Chromium policy, auto-updates
│   │   └── usr/local/bin/         # tau-simple-mode, tau-firstboot
│   ├── webapps/                   # Mainstream PWA .desktop launchers
│   └── hooks/apply-common.sh      # Idempotent hook run inside live-build & pi-gen
├── targets/
│   ├── x86_64/                    # Debian live-build + Calamares + Intel MacBook extras
│   └── rpi-arm64/                 # Raspberry Pi pi-gen stage integrating common/
├── overlays/
│   └── personal/                  # Optional Tailscale + Mac mini shortcuts (zero secrets)
├── build/
│   ├── build-x86-iso.sh           # Build bootable x86_64 ISO via Docker (or native Linux)
│   └── build-rpi-img.sh           # Build flashable Raspberry Pi arm64 image via Docker/Linux
└── .github/workflows/
    └── build-x86-iso.yml          # Free native x86_64 GitHub Actions ISO builder
```

## Quick Build (x86_64 `.iso` for Pentium Gold / Intel MacBook)
- **Fastest ($0):** Push to GitHub and run the manual **Build TAU OS x86_64 ISO** workflow (native x86_64 runner, ~15–20 min).
- **Local via Docker (Linux or Mac mini with Docker Desktop):**
  ```bash
  ./build/build-x86-iso.sh --profile public
  # or with Personal overlay (Tailscale + Mac mini shortcuts):
  ./build/build-x86-iso.sh --profile personal
  ```

## Known Hardware Caveats
- **2018–2020 Intel MacBooks with Apple T2 chip** need the `t2linux` patched kernel for internal keyboard/trackpad/SSD/audio (planned as a separate variant after v1).
- **Locked devices** (PS4/PS5, iPhones, locked Android tablets) cannot boot custom OS images.
