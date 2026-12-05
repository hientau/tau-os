# Contributing to TAU OS

> *When you think your device is obsolete, we revive it.*

## Ground Rules
1. **UI/UX comes first:** Everyday users should never need a terminal for normal setup, Wi-Fi, updates, or browsing.
2. **Never break 4 GB RAM performance:** Keep idle RAM near ~400 MB on TAU Core (~260 MB on TAU Lite). Optional heavy features (like Waydroid `.apk` support) stay OFF at boot.
3. **Keep public builds clean:** Zero personal keys, tokens, or private Tailscale IPs anywhere in public files.
4. **Update `CHANGELOG.md`:** Every user-visible change gets one bullet under `[Unreleased]`.

## Before Opening a Pull Request
1. Create a branch from `main` (`feat/...`, `fix/...`, `ux/...`).
2. Run the local QA suite:
   ```bash
   ./tests/qa.sh
   ```
3. For OS image or installer changes, test against [`docs/QA-CHECKLIST.md`](docs/QA-CHECKLIST.md) and attach a screenshot for any UI change.
4. Open a PR using the template — GitHub Actions (`qa.yml`) automatically runs ShellCheck, config/i18n tests, secret scanning, and Rust `cargo check`.
