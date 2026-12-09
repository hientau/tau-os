# TAU OS — Turn Anything Usable

> *When you think your device is obsolete, we revive it.*

Lightweight, scam-safe, web-first Linux OS built on **Debian 64-bit** to give old laptops (2–4 GB RAM Windows PCs, 2012–2017 Intel MacBooks) and **Raspberry Pi 4/5/400** a fast, zero-maintenance second life.

## TAU OS Installer (USB / SD Creator)

Create a bootable TAU OS USB drive or microSD card in 3 guided steps (English, Français, Tiếng Việt) with built-in removable-drive safety checks and SHA-256 verification.

![TAU OS Installer — Choose your device to revive](docs/images/tau-installer.png)

### Download Installer by Operating System
Automated native builds are produced by [**Build TAU OS Installer Executables**](https://github.com/hientau/tau-os/actions/workflows/build-installer.yml) (click the latest green run → **Artifacts** — or grab tagged releases from [Releases](https://github.com/hientau/tau-os/releases)):

| Operating System | Architecture | Package / Artifact | Notes |
|---|---|---|---|
| **Windows 10 / 11** | `x86_64` (Intel / AMD) | `tau-installer-windows-x64-exe` (`.exe` NSIS setup) | Standard Windows laptops & desktops |
| **Windows 11 on ARM** | `ARM64` (`aarch64`) | `tau-installer-windows-arm64-exe` (`.exe` NSIS setup) | Native for Snapdragon laptops (e.g., Samsung Galaxy Book) |
| **Linux (Debian / Ubuntu / TAU OS)** | `x86_64` | `tau-installer-linux-x64-deb` (`.deb`) | Install via `sudo apt install ./tau-installer_*.deb` |
| **macOS** | Apple Silicon (`arm64`) / Intel | `tau-installer-macos-arm64-dmg` (`.dmg`) or build locally (`cd installer/src-tauri && cargo tauri build`) | macOS CI runner depends on GitHub Actions macOS quota |

## Design Goals
- **Runs fast on 4 GB RAM:** ~350–450 MB RAM at idle (XFCE + `zRAM` `zstd` compression + Chromium Memory Saver).
- **One shared base, three targets:**
  - **`x86_64` (`.iso`):** Old Intel/AMD PCs (e.g., Pentium Gold 4 GB laptops), Intel/AMD Chromebooks (with MrChromebox UEFI), and **2012–2017 Intel MacBooks** (Broadcom Wi-Fi firmware + `mbpfan` + Apple Fn/trackpad defaults baked in).
  - **`arm64` (`.img.xz`):** **Raspberry Pi 4 / 5 / 400** via Raspberry Pi `pi-gen`.
  - **OpenStack / KVM / Proxmox VirtIO (`.qcow2`):** Cloud desktop image with VirtIO drivers, `cloud-init`, QEMU Guest Agent, Xorg/LightDM, and `xrdp` ready out of the box (verified on OVHcloud `BHS5`).
- **1-click Pure-Rust Craft App Suite (`tau-craft-apps`):** Optional installer for [PdfCraft](https://github.com/storytold/pdfcraft) *(Acrobat Pro replacement)*, [LightCraft](https://github.com/storytold/lightcraft) *(Adobe Lightroom replacement)*, [WordCraft](https://github.com/storytold/wordcraft), and [PhotoCraft](https://github.com/storytold/photocraft).
- **Optional 4-Cs AIOS & Windows Compatibility (TAU Full, 8 GB+ RAM):** Initialize a Markdown AI Operating System workspace (`tau-ctl aios init`) or install **Bottles + Steam/Valve Proton** via Flatpak (`tau-ctl windows install`), or pre-select them as checkboxes while building your USB key in `tau-installer` (`tau-firstboot.json`).
- **Mainstream & scam-safe out of the box:** Quad9 malware-blocking DNS, Chromium **uBlock Origin Lite** policy, silent security updates (`unattended-upgrades`), Flatpak app store, and pinned web apps (Gmail, YouTube, Docs, Cloud/Web Gaming, Hien Labs).
- **Multilingual ready:** English (`en_CA`/`en_US`), French (`fr_CA` Quebec), and Vietnamese (`vi_VN`) locales + input support.
- **Simple / Senior Mode (`tau-simple-mode`):** One-command toggle for larger text, cleaner desktop, and locked taskbar so non-technical users cannot accidentally break the UI.
- **UI/UX First & 4 Switchable Desktop Styles (`tau-ctl theme` + `tau-installer`):** Let users pick **TAU Modern** *(Windows-style bottom taskbar + `Super + Arrow` snap tiling)*, **TAU macOS** *(slim top bar + centered floating **Plank** dock + left traffic-light buttons + `Super + Space` Spotlight)*, **TAU Classic II** *(Macintosh II warm platinum & pinstripes)*, or **TAU Win 3.11** *(cobalt titlebar & 3D bevels)* — paired with our built-in MIT **Old Skool SVG Wallpaper Pack** (`common/rootfs/usr/share/backgrounds/tau-os/`) and curated community theme sources ([Xfce-Look.org](https://www.xfce-look.org/), [Chicago95](https://github.com/grassmunk/Chicago95), [Platinum9](https://github.com/grassmunk/Platinum9), [WhiteSur](https://github.com/vinceliuice/WhiteSur-gtk-theme) via `tau-ctl theme sources`).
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
│   ├── rpi-arm64/                 # Raspberry Pi pi-gen stage integrating common/
│   └── openstack-qcow2/           # OpenStack / OVHcloud / KVM VirtIO + cloud-init + xrdp
├── overlays/
│   └── personal/                  # Optional Tailscale + Mac mini shortcuts (zero secrets)
├── build/
│   ├── build-x86-iso.sh           # Build bootable x86_64 ISO via Docker (or native Linux)
│   ├── build-rpi-img.sh           # Build flashable Raspberry Pi arm64 image via Docker/Linux
│   └── build-openstack-qcow2.sh   # Build VirtIO OpenStack .qcow2 cloud desktop image
└── .github/workflows/
    ├── build-x86-iso.yml          # Free native x86_64 GitHub Actions ISO builder
    └── build-openstack-qcow2.yml  # Free GitHub Actions OpenStack QCOW2 builder
```

## Quick Build (x86_64 `.iso` for Pentium Gold / Intel MacBook)
- **Fastest ($0):** Run the manual **Build TAU OS x86_64 ISO** workflow in GitHub Actions (native x86_64 runner, ~15–20 min).
- **Local via Docker (Linux or macOS with Docker Desktop):**
  ```bash
  ./build/build-x86-iso.sh --profile public
  # or with Personal overlay (Tailscale + Mac mini shortcuts):
  ./build/build-x86-iso.sh --profile personal
  ```

## Upload & Boot on OVHcloud Public Cloud / OpenStack (`.qcow2`)
TAU OS includes a dedicated **VirtIO + `cloud-init` + QEMU Guest Agent + LightDM/xrdp** cloud desktop image verified on **OVHcloud Public Cloud** (also works on KVM and Proxmox).

### 1. Build the `.qcow2` image
- **GitHub Actions:** Run **Build TAU OS OpenStack QCOW2** (`.github/workflows/build-openstack-qcow2.yml`) and download `tau-os-0.1-openstack-amd64.qcow2` + `.sha256`.
- **Or locally via Docker / Linux:**
  ```bash
  ./build/build-openstack-qcow2.sh --profile public
  ```

### 2. Upload to OVHcloud via OpenStack CLI (`openrc.sh` — Recommended for 1+ GB images)
1. In the **OVHcloud Control Panel → Public Cloud → Users & Roles**, download your project's **`openrc.sh`** for your target region (e.g., `BHS5`, `GRA11`, `SBG5`).
2. Source it and upload with OVHcloud's VirtIO & `cloud-init` metadata properties:
   ```bash
   source openrc.sh
   openstack image create "TAU OS 0.1" \
     --file tau-os-0.1-openstack-amd64.qcow2 \
     --disk-format qcow2 \
     --container-format bare \
     --private \
     --property distribution=debian \
     --property hw_disk_bus=scsi \
     --property hw_scsi_model=virtio-scsi \
     --property hw_vif_model=virtio \
     --property hw_qemu_guest_agent=yes \
     --property image_original_user=tau
   ```
3. **Alternative (OVHcloud Horizon Web UI):** Open [horizon.cloud.ovh.net](https://horizon.cloud.ovh.net/) → select your region → **Compute → Images → Create Image** → choose **QCOW2 - QEMU Emulator**, upload the `.qcow2` file, and add the same metadata keys above (note: CLI is much more reliable than browser uploads for 1+ GB files).

### 3. Launch & Connect to the Remote Desktop
1. Launch a new instance from your **`TAU OS 0.1`** private image (e.g., `b2-7` or `b3-8`), attach your **SSH keypair**, and attach `Ext-Net` (plus any private vRack network).
2. Connect via SSH and set a desktop password for user `tau`:
   ```bash
   ssh tau@<your-instance-public-ip>
   sudo passwd tau
   ```
3. Connect securely to your TAU OS desktop without exposing public RDP/VNC ports:
   - **With Microsoft Remote Desktop (`xrdp`, recommended):** open `ssh -N -L 13389:127.0.0.1:3389 tau@<your-instance-public-ip>` (or connect over Tailscale) and open Windows Remote Desktop (`mstsc`) or macOS **Windows App** to **`127.0.0.1:13389`**.
   - **With Browser Remote Desktop (`noVNC`, optional):** run `sudo apt install -y novnc websockify` and forward port `6080` over SSH or `tailscale serve` to connect from any browser tab with zero client install.

## Run on Windows 11 ARM64 (Samsung Galaxy Book / Snapdragon), Apple Silicon Macs & UEFI ARM64 PCs
- **Bootable Full ARM64 UEFI `.iso` (Live USB + Calamares installer):** Run **Build TAU OS Full ARM64 UEFI ISO** (`.github/workflows/build-arm64-iso.yml` on native `ubuntu-24.04-arm`, or `./build/build-arm64-iso.sh --profile public`) for generic UEFI ARM64 PCs, workstations, and UEFI VMs (UTM / QEMU / Hyper-V Gen2). Ships with **4-Cs AIOS**, **4 desktop styles**, **Calamares Easy/Pro**, tuned `xrdp`, and `noVNC`.
- **Pre-installed ARM64 VM (`.vhdx.xz` / `.qcow2`):** For Snapdragon laptops (e.g., Samsung Galaxy Book) that cannot boot generic bare-metal Linux USBs due to proprietary board DTBs, use the **ARM64 VM target** (`.github/workflows/build-arm64-vm.yml` / `./build/build-arm64-vm.sh`):
  - **Windows 11 ARM64 (Hyper-V):** Extract `tau-os-0.1-arm64-vm.vhdx.xz` → open **Hyper-V Manager → New → Virtual Machine (Generation 2)** → disable Secure Boot → attach the `.vhdx` disk → boot and sign in as `tau` (initial password `tau`, prompted to change on first login).
  - **Apple Silicon Mac (UTM):** Import `tau-os-0.1-arm64-vm.qcow2` into [UTM](https://mac.getutm.app/) (Virtualize → Linux → UEFI boot).

## Known Hardware Caveats
- **Intel / AMD (`x86_64`) Chromebooks:** Supported after enabling Developer Mode and flashing MrChromebox open-source UEFI firmware (some models need `chromebook-linux-audio` for internal speakers).
- **Windows-on-ARM laptops (e.g., Samsung Galaxy Book Snapdragon) & ARM Chromebooks:** Bare-metal USB boot is not supported due to per-board proprietary device-tree blobs (DTBs) and firmware; use the **TAU ARM64 VM (`.vhdx` in Hyper-V)** or connect to a TAU OS cloud VM using built-in **Windows Remote Desktop (`mstsc`)** instead.
- **2018–2020 Intel MacBooks with Apple T2 chip** need the `t2linux` patched kernel for internal keyboard/trackpad/SSD/audio (planned as a separate variant after v1).
- **Locked devices** (PS4/PS5, iPhones, locked Android tablets) cannot boot custom OS images.
