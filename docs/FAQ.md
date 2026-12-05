# TAU OS — Questions & Answers (Q&A / FAQ)

> **TAU OS — Turn Anything Usable**
> *When you think your device is obsolete, we revive it.*

## 1. Will trying TAU OS erase my Windows or Mac files?
**No.** When you boot from the TAU OS USB, the first screen gives you two clear choices:
- **TRY TAU OS:** Opens the full live desktop straight from USB without touching your internal drive.
- **INSTALL TAU OS:** Lets you choose **Easy Install** *(guided automatic GPT + 512 MB EFI + `ext4` root)* or **Pro Install** *(unassisted manual control: pick exact drive, GPT/MBR table, custom partitions, `ext4`/`btrfs`/`xfs`, and optional LUKS encryption)*.

## 2. Which TAU OS edition should I pick?
The **TAU Installer** app (`.exe` / `.dmg` / `.AppImage`) matches your device automatically, or you can choose:
- **TAU Lite (`x86_64`, ~0.9 GB):** Ultra-old 2 GB RAM laptops and 32 GB eMMC netbooks (web-first, ~260 MB idle RAM).
- **TAU Core (`x86_64`, ~1.4 GB):** Most old Windows PCs with 4–8 GB RAM (Chromium, LibreOffice, VLC, Flatpak App Store).
- **TAU Mac (`x86_64`, ~1.5 GB):** 2012–2017 Intel MacBook Air & Pro (adds Broadcom Wi-Fi firmware, `mbpfan` cooling, Apple Fn/Command keys).
- **TAU Pi (`arm64`, ~1.3 GB):** Raspberry Pi 4, 5, and 400 microSD desktop image.

## 3. Can I run Android `.apk` apps?
**Yes, optionally.** Run `sudo tau-android-setup install` (or enable the helper) to install **Waydroid** inside a lightweight nested Wayland window.
- It stays **OFF at boot** so it uses **0 MB RAM** until you launch it (~1–1.5 GB while running).
- **Raspberry Pi (`arm64`)** runs ARM `.apk` files natively; `x86_64` PCs need x86 or ARM-translated APKs.
- For WhatsApp, Gmail, YouTube, Docs, and Cloud Gaming, the built-in web apps use 5x less RAM.

## 4. Can I boot TAU OS directly from an Android phone?
- **Creating a USB stick from a phone (no root):** Yes — with an Android USB-OTG adapter and an `.img`/`.iso` flasher (like EtchDroid), a phone can flash a USB stick to revive a dead laptop.
- **Booting a PC directly from the phone as a virtual USB drive:** Only possible on **rooted** Android phones with a custom USB-gadget kernel (e.g., DriveDroid). Unrooted phones cannot present an `.iso` to a PC BIOS.

## 5. What about 2018–2020 Intel MacBooks (Apple T2 chip), iPads, or PS4/PS5?
- **2018–2020 T2 Intel MacBooks:** Require the `t2linux` patched kernel for internal keyboard/trackpad/SSD — planned as a separate variant after v1.
- **Locked devices** (iPhones, iPads, locked Android tablets, unmodded consoles) have locked bootloaders and cannot install custom OS images.

## 6. How do desktop skins and Simple / Senior Mode work?
- **3 built-in skins (`tau-ctl theme <classic|win311|modern>`):** Switch anytime between **TAU Classic II** *(warm platinum System 7 retro look, 0% GPU blur)*, **TAU Win 3.11** *(classic navy titlebars + 3D beveled silver + teal desktop)*, and **TAU Modern Color** *(rich dark-teal & vibrant color desktop with floating dock)*.
- **Simple / Senior Mode:** Run `tau-ctl simple-mode on` (or check the box in TAU Installer). It enlarges fonts/icons, hides technical tools like Terminal from the dock, locks the taskbar so nothing gets accidentally dragged away, and keeps Quad9 scam-blocking DNS + uBlock Origin Lite active.

## 7. How do I switch between English, French (Quebec), and Vietnamese?
All three locales (`en_CA`, `fr_CA`, `vi_VN` + Unikey Vietnamese typing via `fcitx5`) are pre-installed. Click the language indicator at the bottom-right of the taskbar or switch during setup.

## 8. Is TAU OS free, and does it track me?
**100% free and open source, zero telemetry, zero ads.** Public builds contain no personal accounts, keys, or private servers.
