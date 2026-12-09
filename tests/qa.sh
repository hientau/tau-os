#!/usr/bin/env bash
# TAU OS automated QA suite — runs locally AND in GitHub Actions on every PR.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${ROOT_DIR}"

PASS=0
FAIL=0
SKIP=0

ok()   { echo "  [PASS] $*"; PASS=$((PASS + 1)); }
fail() { echo "  [FAIL] $*" >&2; FAIL=$((FAIL + 1)); }
skip() { echo "  [SKIP] $*"; SKIP=$((SKIP + 1)); }

echo "=== TAU OS QA Suite ==="

echo "[1/7] Shell script syntax & strict-mode checks"
while IFS= read -r -d '' f; do
  if bash -n "$f"; then
    if grep -q "set -euo pipefail" "$f"; then
      ok "bash syntax + strict mode: $f"
    else
      fail "missing 'set -euo pipefail': $f"
    fi
  else
    fail "bash syntax error: $f"
  fi
done < <(find build common targets overlays tests -type f \( -name "*.sh" -o -path "*/usr/local/bin/*" \) -print0)

echo "[2/7] ShellCheck static analysis (optional locally, required in CI)"
if command -v shellcheck >/dev/null 2>&1; then
  if find build common targets overlays tests -type f \( -name "*.sh" -o -path "*/usr/local/bin/*" \) -print0 | xargs -0 shellcheck -S warning; then
    ok "shellcheck passed with zero warnings"
  else
    fail "shellcheck reported issues"
  fi
else
  skip "shellcheck not installed locally (runs in GitHub Actions QA workflow)"
fi

echo "[3/7] JSON, XML, SVG, YAML & .desktop validation"
if python3 - <<'PY'
import glob, json, pathlib, sys, xml.etree.ElementTree as ET

errors = []

for jf in ["releases.example.json", "installer/src-tauri/tauri.conf.json", "common/rootfs/etc/chromium/policies/managed/tau-policy.json"]:
    try:
        data = json.load(open(jf, encoding="utf-8"))
        if jf == "releases.example.json":
            ids = [e["id"] for e in data.get("editions", [])]
            assert ids == ["pc-lite", "pc-core", "pc-full", "intel-mac", "rpi-arm64", "openstack-virtio", "arm64-vm", "arm64-full-iso"], f"Unexpected editions: {ids}"
            for e in data.get("editions", []):
                assert isinstance(e.get("mirrors"), list), f"Edition {e.get('id')} missing mirrors array"
    except Exception as e:
        errors.append(f"JSON {jf}: {e}")

for xf in glob.glob("common/rootfs/etc/skel/.config/xfce4/xfconf/xfce-perchannel-xml/*.xml"):
    try:
        ET.parse(xf)
    except Exception as e:
        errors.append(f"XML {xf}: {e}")

for sf in glob.glob("common/rootfs/usr/share/backgrounds/tau-os/*.svg"):
    try:
        ET.parse(sf)
    except Exception as e:
        errors.append(f"SVG {sf}: {e}")

for css in (
    "common/rootfs/usr/share/themes/TAU-Classic-II/gtk-3.0/gtk.css",
    "common/rootfs/usr/share/themes/TAU-Win311/gtk-3.0/gtk.css",
    "common/rootfs/usr/share/themes/TAU-MacOS/gtk-3.0/gtk.css",
    "common/rootfs/usr/share/themes/TAU-Classic-II/xfwm4/themerc",
    "common/rootfs/usr/share/themes/TAU-Win311/xfwm4/themerc",
    "common/rootfs/usr/share/themes/TAU-MacOS/xfwm4/themerc",
    "common/rootfs/usr/share/themes/TAU-Classic-II/xfwm4/title-1-active.xpm",
    "common/rootfs/usr/share/themes/TAU-Win311/xfwm4/title-1-active.xpm",
    "common/rootfs/usr/share/themes/TAU-MacOS/xfwm4/title-1-active.xpm",
):
    if not pathlib.Path(css).is_file():
        errors.append(f"Missing theme asset: {css}")

for df in glob.glob("common/webapps/*.desktop") + glob.glob("common/rootfs/etc/skel/.config/autostart/*.desktop") + glob.glob("targets/**/autostart/*.desktop", recursive=True):
    txt = pathlib.Path(df).read_text(encoding="utf-8")
    for req in ("[Desktop Entry]", "Name=", "Exec="):
        if req not in txt:
            errors.append(f".desktop {df} missing {req}")

try:
    import yaml
    for yf in (
        glob.glob(".github/**/*.yml", recursive=True)
        + glob.glob("targets/**/branding.desc", recursive=True)
        + glob.glob("targets/**/partition-*.conf", recursive=True)
        + glob.glob("targets/**/99-tau-openstack.cfg", recursive=True)
    ):
        data = yaml.safe_load(open(yf, encoding="utf-8"))
        if yf.endswith("partition-easy.conf"):
            assert data.get("allowManualPartitioning") is False, "easy must disable manual partitioning"
        if yf.endswith("partition-pro.conf"):
            assert data.get("allowManualPartitioning") is True, "pro must enable manual partitioning"
except ImportError:
    print("  [INFO] PyYAML not installed; skipped YAML parse check")
except Exception as e:
    errors.append(f"YAML parse error: {e}")

if errors:
    for err in errors:
        print("  ERROR:", err, file=sys.stderr)
    sys.exit(1)
PY
then
  ok "JSON, XML, SVG, YAML, and .desktop files valid"
else
  fail "config validation failed"
fi

echo "[4/7] Installer UI i18n & edition completeness check"
if command -v node >/dev/null 2>&1; then
  if node - <<'JS'
const fs = require("fs");
const html = fs.readFileSync("installer/ui/index.html", "utf8");
const js = fs.readFileSync("installer/ui/app.js", "utf8");
const m = js.match(/const I18N = (\{[\s\S]*?\n\});/);
if (!m) { console.error("Could not locate I18N block in installer/ui/app.js"); process.exit(1); }
const I18N = Function("return " + m[1])();
const langs = ["en", "fr", "vi"];
const targets = ["pc-full", "old-pc", "pc-lite", "intel-mac", "arm64-iso", "rpi-arm64"];
const baseKeys = Object.keys(I18N.en).sort();

for (const l of langs) {
  if (!I18N[l]) { console.error("Missing lang:", l); process.exit(1); }
  const keys = Object.keys(I18N[l]).sort();
  if (JSON.stringify(keys) !== JSON.stringify(baseKeys)) {
    console.error(`Key mismatch in ${l}:`, keys);
    process.exit(1);
  }
  for (const t of targets) {
    if (!Array.isArray(I18N[l].boot[t]) || I18N[l].boot[t].length < 3) {
      console.error(`Missing boot guide for ${l}/${t}`);
      process.exit(1);
    }
  }
}
for (const t of targets) {
  if (!html.includes(`data-target="${t}"`)) {
    console.error(`Missing UI card for target: ${t}`);
    process.exit(1);
  }
}
JS
  then
    ok "Installer UI has complete EN/FR/VI translations and all 6 device targets"
  else
    fail "Installer UI i18n/target check failed"
  fi
else
  skip "node not installed; skipped Installer UI JS check"
fi

echo "[5/7] Privacy & secret leak scan (public layers)"
if grep -rnE '100\.109\.|100\.117\.|hiens-mac-mini|hientau/CraftVNC|AIza|\bsk-|ghp_|ntfy_topic|BEGIN (RSA|OPENSSH) PRIVATE KEY' \
    installer/ common/ targets/ build/ docs/ overlays/ .github/ releases.example.json CHANGELOG.md README.md; then
  fail "Found potential secret, private host, or dead link in public files!"
else
  ok "Zero secrets, private hosts, or dead CraftVNC links in repo"
fi

echo "[6/7] Required repo hygiene files (FAQ, QA checklist, Forms, PR template, CHANGELOG)"
missing_docs=0
for req in \
  "LICENSE" \
  "CHANGELOG.md" \
  "CONTRIBUTING.md" \
  "docs/FAQ.md" \
  "docs/QA-CHECKLIST.md" \
  ".github/PULL_REQUEST_TEMPLATE.md" \
  ".github/ISSUE_TEMPLATE/bug_report.yml" \
  ".github/ISSUE_TEMPLATE/hardware_report.yml" \
  ".github/ISSUE_TEMPLATE/feature_request.yml" \
  ".github/ISSUE_TEMPLATE/config.yml"; do
  if [[ ! -f "${req}" ]]; then
    fail "Missing required file: ${req}"
    missing_docs=1
  fi
done
if [[ "${missing_docs}" -eq 0 ]]; then
  ok "All QA, FAQ, Issue Forms, PR template, and CHANGELOG files present"
fi

echo "[7/7] Rust checks & unit tests (tau-ctl + tau-installer)"
if command -v cargo >/dev/null 2>&1; then
  if (cd tools/tau-ctl && cargo test --quiet); then
    ok "cargo test passed for tools/tau-ctl"
  else
    fail "cargo test failed for tools/tau-ctl"
  fi
  if (cd installer/src-tauri && cargo test --quiet); then
    ok "cargo test passed for installer/src-tauri"
  else
    fail "cargo test failed for installer/src-tauri"
  fi
else
  skip "cargo/rustc not installed locally (runs in GitHub Actions QA workflow)"
fi

echo ""
echo "=== Summary: ${PASS} passed, ${FAIL} failed, ${SKIP} skipped ==="
if [[ "${FAIL}" -gt 0 ]]; then
  exit 1
fi
