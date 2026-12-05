# TAU OS Installer (Cross-Platform Native Executable)

Single codebase producing tiny (~8 MB) native executables for everyday users — no Rufus, no Etcher, no terminal commands:

- **Windows:** `TAU-Installer.exe` (NSIS / portable `.exe`)
- **macOS:** `TAU-Installer.dmg` (Universal Intel + Apple Silicon)
- **Linux:** `TAU-Installer.AppImage`

## UX Philosophy
1. **3 simple screens, zero jargon:** Pick your device → Plug in USB / SD card → Revive!
2. **Built-in language switcher:** English, Français (Québec), Tiếng Việt.
3. **Hardware-safe by default:** The Rust backend lists **only removable USB/SD drives** and refuses to write to internal/OS disks.
4. **SHA-256 verified:** Every downloaded image is verified before a single byte is written.
5. **Visual reboot guide:** Shows exact boot keys for the chosen machine (`Option ⌥` on Intel Mac, `F12` / `Esc` on Windows PC, direct microSD power-on on Raspberry Pi).

## Preview UI Instantly (Zero Build Needed)
Open [`ui/index.html`](./ui/index.html) in any browser to click through the full interactive UX in demo mode.

## Build Native Executables
- **GitHub Actions ($0, all 3 OSes):** Run the manual **Build TAU OS Installer Executables** workflow in `.github/workflows/build-installer.yml`.
- **Local (requires Rust + Tauri CLI `cargo install tauri-cli`):**
  ```bash
  cd installer/src-tauri
  cargo tauri build
  ```
