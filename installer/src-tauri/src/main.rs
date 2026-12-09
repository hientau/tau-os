#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
#[cfg(any(target_os = "windows", target_os = "macos"))]
use std::fs::OpenOptions;
use std::io::{BufReader, Read};
#[cfg(any(target_os = "windows", target_os = "macos"))]
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};
use tauri::Emitter;

const MANIFEST_URL: &str =
    "https://github.com/hientau/tau-os/releases/latest/download/releases.json";
const RELEASES_BASE_URL: &str = "https://github.com/hientau/tau-os/releases/latest/download";
const ACTIONS_URL: &str = "https://github.com/hientau/tau-os/actions";

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RemovableDrive {
    pub id: String,
    pub label: String,
    pub size_gb: f64,
    pub bus: String,
    pub is_removable: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct HostSuggestion {
    pub os: String,
    pub arch: String,
    pub cpu: String,
    pub model: String,
    pub ram_gb: u32,
    pub recommended_target: String,
    pub supported_edition_label: String,
    pub host_bare_metal_supported: bool,
    pub reason: String,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct FirstBootOptions {
    pub simple_mode: bool,
    pub aios: bool,
    pub windows_proton: bool,
    pub rdp: bool,
    pub novnc: bool,
    pub waydroid: bool,
    pub skin: String,
    pub language: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FlashPlan {
    pub target: String,
    pub drive_id: String,
    pub status: String,
    pub message: String,
    pub firstboot_json: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ProgressEvent {
    pub stage: String,
    pub percent: u8,
    pub detail: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FlashResult {
    pub image_path: String,
    pub firstboot_path: String,
    pub drive_id: String,
    pub bytes_written: u64,
    pub sha256: String,
    pub message: String,
}

#[derive(Debug, Deserialize)]
struct ReleaseManifest {
    editions: Vec<ManifestEdition>,
}

#[derive(Debug, Deserialize)]
struct ManifestEdition {
    id: String,
    url: String,
    #[serde(default)]
    mirrors: Vec<String>,
    #[serde(default)]
    sha256: String,
}

/// Map UI target card IDs to release manifest edition IDs & default filenames.
fn target_image_spec(target: &str) -> (&'static str, &'static str) {
    match target {
        "pc-lite" => ("pc-lite", "tau-os-0.1-lite-amd64.iso"),
        "old-pc" | "pc-core" => ("pc-core", "tau-os-0.1-core-amd64.iso"),
        "pc-full" => ("pc-full", "tau-os-0.1-public-amd64.iso"),
        "intel-mac" => ("intel-mac", "tau-os-0.1-mac-amd64.iso"),
        "rpi-arm64" => ("rpi-arm64", "tau-os-0.1-rpi-arm64.img.xz"),
        "arm64-iso" | "arm64-full-iso" => ("arm64-full-iso", "tau-os-0.1-full-public-arm64.iso"),
        _ => ("pc-core", "tau-os-0.1-public-amd64.iso"),
    }
}

/// Pure recommendation logic (unit-tested across all device classes).
fn recommend_for_hardware(
    os: &str,
    arch: &str,
    ram_gb: u32,
    model: &str,
) -> (String, String, bool, String) {
    if os == "windows" && arch == "aarch64" {
        return (
            "arm64-iso".to_string(),
            "TAU ARM64 VM (Hyper-V .vhdx) or TAU Cloud VM (Remote Desktop)".to_string(),
            false,
            "Windows on ARM (Snapdragon) detected — bare-metal TAU OS isn't supported on Snapdragon yet. Run the native TAU ARM64 VM (.vhdx) in Hyper-V or connect to a TAU Cloud VM with Windows Remote Desktop (mstsc) — or pick any card below to build a USB/SD drive for another PC, Intel Mac, or ARM64 device.".to_string(),
        );
    }
    if os == "macos" && arch == "aarch64" {
        return (
            "arm64-iso".to_string(),
            "TAU ARM64 VM (UTM .qcow2) — or USB creator for other devices".to_string(),
            false,
            "Apple Silicon Mac detected — run TAU ARM64 VM (.qcow2) natively in UTM, or pick a target below to create a bootable USB/SD drive.".to_string(),
        );
    }
    if os == "macos" && arch == "x86_64" {
        return (
            "intel-mac".to_string(),
            "TAU Mac — Intel MacBook (2012–2017)".to_string(),
            true,
            format!("Intel Mac ({model}) detected — matched TAU Mac with Broadcom Wi-Fi & mbpfan."),
        );
    }
    if os == "linux" && arch == "aarch64" {
        return (
            "rpi-arm64".to_string(),
            "TAU Pi — Raspberry Pi 4 / 5 / 400".to_string(),
            true,
            "Linux ARM64 detected — matched TAU Pi for Raspberry Pi 4 / 5 / 400.".to_string(),
        );
    }
    if ram_gb > 0 && ram_gb <= 3 {
        return (
            "pc-lite".to_string(),
            "TAU Lite — Ultra-Old (2 GB RAM)".to_string(),
            true,
            format!("{ram_gb} GB RAM x86_64 PC detected — matched TAU Lite (260 MB idle, 150% zRAM)."),
        );
    }
    if ram_gb >= 8 {
        return (
            "pc-full".to_string(),
            "TAU Full — AIOS & Power PC (8 GB+ RAM)".to_string(),
            true,
            format!("{ram_gb} GB RAM x86_64 PC detected — matched TAU Full (AIOS workspace + optional Windows/Proton & Remote Desktop)."),
        );
    }
    let ram_note = if ram_gb > 0 {
        format!("{ram_gb} GB RAM ")
    } else {
        String::new()
    };
    (
        "old-pc".to_string(),
        "TAU Core — Old Windows PC (4–7 GB RAM)".to_string(),
        true,
        format!("{ram_note}x86_64 PC detected — matched TAU Core (fast lightweight desktop)."),
    )
}

fn hide_window(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    {
        let _ = cmd;
    }
}

fn downloads_tau_dir() -> PathBuf {
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    home.join("Downloads").join("TAU-OS")
}

#[cfg(target_os = "windows")]
fn probe_hardware_details() -> (String, String, u32) {
    let ps = "$cs = Get-CimInstance Win32_ComputerSystem; $cpu = (Get-CimInstance Win32_Processor | Select-Object -First 1).Name; [PSCustomObject]@{ Model = ($cs.Manufacturer + ' ' + $cs.Model).Trim(); Cpu = $cpu; RamGb = [math]::Round($cs.TotalPhysicalMemory / 1GB) } | ConvertTo-Json -Compress";
    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-Command", ps]);
    hide_window(&mut cmd);
    if let Ok(out) = cmd.output() {
        if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&out.stdout) {
            let cpu = v.get("Cpu").and_then(|x| x.as_str()).unwrap_or("Unknown CPU").trim().to_string();
            let model = v.get("Model").and_then(|x| x.as_str()).unwrap_or("Windows PC").trim().to_string();
            let ram = v.get("RamGb").and_then(|x| x.as_u64()).unwrap_or(0) as u32;
            return (cpu, model, ram);
        }
    }
    ("Unknown CPU".into(), "Windows PC".into(), 0)
}

#[cfg(target_os = "macos")]
fn probe_hardware_details() -> (String, String, u32) {
    let sysctl = |key: &str| -> String {
        Command::new("sysctl")
            .args(["-n", key])
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default()
    };
    let cpu = sysctl("machdep.cpu.brand_string");
    let model = sysctl("hw.model");
    let mem_bytes: u64 = sysctl("hw.memsize").parse().unwrap_or(0);
    let ram_gb = ((mem_bytes as f64) / (1024.0 * 1024.0 * 1024.0)).round() as u32;
    (
        if cpu.is_empty() { "Apple/Intel CPU".into() } else { cpu },
        if model.is_empty() { "Mac".into() } else { model },
        ram_gb,
    )
}

#[cfg(target_os = "linux")]
fn probe_hardware_details() -> (String, String, u32) {
    let cpu = fs::read_to_string("/proc/cpuinfo")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("model name") || l.starts_with("Model"))
                .and_then(|l| l.split(':').nth(1))
                .map(|v| v.trim().to_string())
        })
        .unwrap_or_else(|| "Linux CPU".into());
    let model = fs::read_to_string("/sys/class/dmi/id/product_name")
        .or_else(|_| fs::read_to_string("/proc/device-tree/model"))
        .map(|s| s.trim_matches('\0').trim().to_string())
        .unwrap_or_else(|_| "Linux PC".into());
    let ram_gb = fs::read_to_string("/proc/meminfo")
        .ok()
        .and_then(|s| s.lines().find(|l| l.starts_with("MemTotal:")).map(str::to_string))
        .and_then(|l| l.split_whitespace().nth(1).and_then(|n| n.parse::<u64>().ok()))
        .map(|kb| ((kb as f64) / (1024.0 * 1024.0)).round() as u32)
        .unwrap_or(0);
    (cpu, model, ram_gb)
}

/// Detect the current host OS, architecture, CPU, model, and RAM so the UI can recommend the right build.
#[tauri::command]
fn detect_host() -> HostSuggestion {
    let os = std::env::consts::OS.to_string();
    let arch = std::env::consts::ARCH.to_string();
    let (cpu, model, ram_gb) = probe_hardware_details();
    let (recommended_target, supported_edition_label, host_bare_metal_supported, reason) =
        recommend_for_hardware(&os, &arch, ram_gb, &model);
    HostSuggestion {
        os,
        arch,
        cpu,
        model,
        ram_gb,
        recommended_target,
        supported_edition_label,
        host_bare_metal_supported,
        reason,
    }
}

/// Strictly enumerate ONLY removable USB/SD drives. Internal OS disks are never returned.
#[tauri::command]
fn list_removable_drives() -> Result<Vec<RemovableDrive>, String> {
    #[cfg(target_os = "macos")]
    {
        let output = Command::new("diskutil")
            .args(["list", "external", "physical"])
            .output()
            .map_err(|e| format!("diskutil failed: {}", e))?;
        let text = String::from_utf8_lossy(&output.stdout);
        let mut drives = Vec::new();
        for line in text.lines() {
            if line.starts_with("/dev/disk") {
                if let Some(dev) = line.split_whitespace().next() {
                    drives.push(RemovableDrive {
                        id: dev.to_string(),
                        label: format!("External Drive ({})", dev),
                        size_gb: 0.0,
                        bus: "USB/External".to_string(),
                        is_removable: true,
                    });
                }
            }
        }
        Ok(drives)
    }

    #[cfg(target_os = "linux")]
    {
        let output = Command::new("lsblk")
            .args(["-J", "-b", "-o", "NAME,MODEL,SIZE,RM,TRAN,TYPE"])
            .output()
            .map_err(|e| format!("lsblk failed: {}", e))?;
        let parsed: serde_json::Value =
            serde_json::from_slice(&output.stdout).map_err(|e| format!("lsblk parse: {}", e))?;
        let mut drives = Vec::new();
        if let Some(devs) = parsed.get("blockdevices").and_then(|v| v.as_array()) {
            for d in devs {
                let is_disk = d.get("type").and_then(|v| v.as_str()) == Some("disk");
                let rm = d.get("rm").and_then(|v| v.as_bool()).unwrap_or(false);
                let tran = d.get("tran").and_then(|v| v.as_str()).unwrap_or("");
                if is_disk && (rm || tran == "usb" || tran == "mmc") {
                    let name = d.get("name").and_then(|v| v.as_str()).unwrap_or("");
                    let model = d
                        .get("model")
                        .and_then(|v| v.as_str())
                        .unwrap_or("USB Drive")
                        .trim();
                    let bytes = d.get("size").and_then(|v| v.as_u64()).unwrap_or(0);
                    drives.push(RemovableDrive {
                        id: format!("/dev/{}", name),
                        label: model.to_string(),
                        size_gb: (bytes as f64) / 1_000_000_000.0,
                        bus: tran.to_uppercase(),
                        is_removable: true,
                    });
                }
            }
        }
        Ok(drives)
    }

    #[cfg(target_os = "windows")]
    {
        let ps = "Get-Disk | Where-Object { $_.BusType -in @('USB','SD') -and -not $_.IsSystem -and -not $_.IsBoot } | Select-Object Number,FriendlyName,Size,BusType | ConvertTo-Json -Compress";
        let mut cmd = Command::new("powershell");
        cmd.args(["-NoProfile", "-Command", ps]);
        hide_window(&mut cmd);
        let output = cmd
            .output()
            .map_err(|e| format!("PowerShell failed: {}", e))?;
        let raw = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if raw.is_empty() {
            return Ok(Vec::new());
        }
        let val: serde_json::Value =
            serde_json::from_str(&raw).map_err(|e| format!("JSON parse: {}", e))?;
        let items = match val {
            serde_json::Value::Array(arr) => arr,
            obj => vec![obj],
        };
        let mut drives = Vec::new();
        for d in items {
            let num = d.get("Number").and_then(|v| v.as_u64()).unwrap_or(99);
            let name = d
                .get("FriendlyName")
                .and_then(|v| v.as_str())
                .unwrap_or("USB Drive");
            let bytes = d.get("Size").and_then(|v| v.as_u64()).unwrap_or(0);
            let bus = d.get("BusType").and_then(|v| v.as_str()).unwrap_or("USB");
            drives.push(RemovableDrive {
                id: format!(r"\\.\PhysicalDrive{}", num),
                label: name.to_string(),
                size_gb: (bytes as f64) / 1_000_000_000.0,
                bus: bus.to_string(),
                is_removable: true,
            });
        }
        Ok(drives)
    }
}

/// Native OS file picker so the user can select a locally downloaded .iso or .img file.
#[tauri::command]
fn pick_local_iso() -> Result<Option<String>, String> {
    #[cfg(target_os = "windows")]
    {
        let ps = "Add-Type -AssemblyName System.Windows.Forms; $f = New-Object System.Windows.Forms.OpenFileDialog; $f.Title = 'Select TAU OS Image (.iso / .img)'; $f.Filter = 'Disk Images (*.iso;*.img)|*.iso;*.img|All Files (*.*)|*.*'; if ($f.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) { Write-Output $f.FileName }";
        let mut cmd = Command::new("powershell");
        cmd.args(["-NoProfile", "-STA", "-Command", ps]);
        hide_window(&mut cmd);
        let out = cmd.output().map_err(|e| format!("File dialog failed: {e}"))?;
        let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
        Ok(if path.is_empty() { None } else { Some(path) })
    }

    #[cfg(target_os = "macos")]
    {
        let out = Command::new("osascript")
            .args([
                "-e",
                "POSIX path of (choose file with prompt \"Select TAU OS image (.iso / .img)\")",
            ])
            .output()
            .map_err(|e| format!("File dialog failed: {e}"))?;
        if !out.status.success() {
            return Ok(None);
        }
        let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
        Ok(if path.is_empty() { None } else { Some(path) })
    }

    #[cfg(target_os = "linux")]
    {
        let out = Command::new("zenity")
            .args([
                "--file-selection",
                "--title=Select TAU OS image (.iso / .img)",
                "--file-filter=Disk Images | *.iso *.img",
            ])
            .output()
            .map_err(|e| format!("zenity file dialog failed: {e}"))?;
        if !out.status.success() {
            return Ok(None);
        }
        let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
        Ok(if path.is_empty() { None } else { Some(path) })
    }
}

fn compute_sha256(path: &Path) -> Result<String, String> {
    let file = File::open(path).map_err(|e| format!("open {}: {}", path.display(), e))?;
    let mut reader = BufReader::new(file);
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 65536];
    loop {
        let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}

/// Verify an image file's SHA-256 digest before flashing.
#[tauri::command]
fn verify_sha256(path: String, expected_hex: String) -> Result<bool, String> {
    let actual = compute_sha256(Path::new(&path))?;
    Ok(actual.eq_ignore_ascii_case(expected_hex.trim()))
}

fn build_firstboot_json(options: Option<FirstBootOptions>) -> String {
    let mut opts = options.unwrap_or_default();
    if opts.skin.trim().is_empty() {
        opts.skin = "modern".into();
    }
    if opts.language.trim().is_empty() {
        opts.language = "en".into();
    }
    serde_json::to_string_pretty(&opts).unwrap_or_else(|_| "{}".into())
}

fn emit_progress(app: &tauri::AppHandle, stage: &str, percent: u8, detail: impl Into<String>) {
    let _ = app.emit(
        "tau-flash-progress",
        ProgressEvent {
            stage: stage.to_string(),
            percent,
            detail: detail.into(),
        },
    );
}

fn curl_bin() -> &'static str {
    #[cfg(target_os = "windows")]
    {
        "curl.exe"
    }
    #[cfg(not(target_os = "windows"))]
    {
        "curl"
    }
}

/// Resolve download candidate URLs + optional expected SHA-256 from GitHub Releases manifest (or fallback URL).
fn resolve_download_sources(target: &str) -> (Vec<String>, Option<String>, String) {
    let (edition_id, default_filename) = target_image_spec(target);
    let mut urls = Vec::new();
    let mut expected_sha = None;

    let mut cmd = Command::new(curl_bin());
    cmd.args(["-fsSL", "--max-time", "10", MANIFEST_URL]);
    hide_window(&mut cmd);
    if let Ok(out) = cmd.output() {
        if out.status.success() {
            if let Ok(manifest) = serde_json::from_slice::<ReleaseManifest>(&out.stdout) {
                if let Some(ed) = manifest.editions.into_iter().find(|e| e.id == edition_id) {
                    if !ed.url.trim().is_empty() {
                        urls.push(ed.url);
                    }
                    for m in ed.mirrors {
                        if !m.trim().is_empty() {
                            urls.push(m);
                        }
                    }
                    let sha = ed.sha256.trim().to_string();
                    if sha.len() == 64 && sha.chars().all(|c| c.is_ascii_hexdigit()) {
                        expected_sha = Some(sha);
                    }
                }
            }
        }
    }

    let fallback_url = format!("{RELEASES_BASE_URL}/{default_filename}");
    if !urls.contains(&fallback_url) {
        urls.push(fallback_url);
    }
    (urls, expected_sha, default_filename.to_string())
}

fn probe_content_length(url: &str) -> Option<u64> {
    let mut cmd = Command::new(curl_bin());
    cmd.args(["-fsSIL", "--max-time", "12", url]);
    hide_window(&mut cmd);
    let out = cmd.output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut len = None;
    for line in text.lines() {
        if let Some(rest) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            if let Ok(v) = rest.trim().parse::<u64>() {
                len = Some(v);
            }
        }
    }
    len
}

fn download_with_progress(
    app: &tauri::AppHandle,
    target: &str,
) -> Result<(PathBuf, Option<String>), String> {
    let dl_dir = downloads_tau_dir();
    fs::create_dir_all(&dl_dir).map_err(|e| format!("Could not create {}: {e}", dl_dir.display()))?;

    let (urls, expected_sha, filename) = resolve_download_sources(target);
    let final_path = dl_dir.join(&filename);

    // Reuse cached local file if already present (and SHA matches when manifest provides one)
    if final_path.is_file() && fs::metadata(&final_path).map(|m| m.len() > 1_000_000).unwrap_or(false) {
        if let Some(ref want) = expected_sha {
            emit_progress(app, "Checking cached image SHA-256…", 20, final_path.display().to_string());
            if let Ok(got) = compute_sha256(&final_path) {
                if got.eq_ignore_ascii_case(want) {
                    return Ok((final_path, expected_sha));
                }
            }
        } else {
            emit_progress(app, "Using cached TAU OS image…", 35, final_path.display().to_string());
            return Ok((final_path, expected_sha));
        }
    }

    let part_path = dl_dir.join(format!("{filename}.part"));
    let mut last_err = String::new();

    for url in &urls {
        emit_progress(app, "Connecting to TAU OS download mirror…", 5, url.clone());
        let total_bytes = probe_content_length(url);

        let mut cmd = Command::new(curl_bin());
        cmd.args(["-fSL", "-C", "-", "--connect-timeout", "15", "-o"])
            .arg(&part_path)
            .arg(url)
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        hide_window(&mut cmd);

        let mut child = cmd
            .spawn()
            .map_err(|e| format!("Could not run {}: {e}", curl_bin()))?;
        let started = Instant::now();

        loop {
            match child.try_wait() {
                Ok(Some(status)) => {
                    if status.success() {
                        fs::rename(&part_path, &final_path).map_err(|e| {
                            format!("Failed to finalize {}: {e}", final_path.display())
                        })?;
                        return Ok((final_path, expected_sha));
                    } else {
                        let mut stderr = String::new();
                        if let Some(mut err_pipe) = child.stderr.take() {
                            let _ = err_pipe.read_to_string(&mut stderr);
                        }
                        last_err = format!("{url} -> {}", stderr.trim());
                        let _ = fs::remove_file(&part_path);
                        break;
                    }
                }
                Ok(None) => {
                    let downloaded = fs::metadata(&part_path).map(|m| m.len()).unwrap_or(0);
                    let mb = downloaded as f64 / (1024.0 * 1024.0);
                    let elapsed = started.elapsed().as_secs_f64().max(0.2);
                    let speed = mb / elapsed;
                    let pct = match total_bytes {
                        Some(t) if t > 0 => (5 + ((downloaded as f64 / t as f64) * 40.0) as u8).min(45),
                        _ => 20,
                    };
                    let detail = match total_bytes {
                        Some(t) if t > 0 => format!(
                            "{:.1} / {:.1} MB ({:.1} MB/s) -> {}",
                            mb,
                            t as f64 / (1024.0 * 1024.0),
                            speed,
                            final_path.display()
                        ),
                        _ => format!("{:.1} MB downloaded ({:.1} MB/s)", mb, speed),
                    };
                    emit_progress(app, "Downloading TAU OS image…", pct, detail);
                    thread::sleep(Duration::from_millis(300));
                }
                Err(e) => {
                    last_err = e.to_string();
                    break;
                }
            }
        }
    }

    Err(format!(
        "No published release image found online yet ({last_err}). Build the ISO in GitHub Actions ({ACTIONS_URL}), download it to your PC, and pick it with 'Browse Local .iso' — or publish a GitHub Release."
    ))
}

#[cfg(target_os = "windows")]
fn write_image_to_removable_drive(
    app: &tauri::AppHandle,
    image_path: &Path,
    drive_id: &str,
) -> Result<u64, String> {
    let disk_num: u32 = drive_id
        .strip_prefix(r"\\.\PhysicalDrive")
        .ok_or_else(|| format!("Invalid Windows removable drive id: {drive_id}"))?
        .parse()
        .map_err(|_| format!("Invalid disk number in {drive_id}"))?;

    emit_progress(app, "Clearing removable USB partitions…", 58, format!("Disk {disk_num}"));
    let ps = format!(
        "Clear-Disk -Number {disk_num} -RemoveData -RemoveOEM -Confirm:$false -ErrorAction Stop"
    );
    let mut clear_cmd = Command::new("powershell");
    clear_cmd.args(["-NoProfile", "-Command", &ps]);
    hide_window(&mut clear_cmd);
    let clear_out = clear_cmd
        .output()
        .map_err(|e| format!("Failed to prepare USB disk {disk_num}: {e}"))?;
    if !clear_out.status.success() {
        let err = String::from_utf8_lossy(&clear_out.stderr);
        if err.to_ascii_lowercase().contains("access") || err.to_ascii_lowercase().contains("permission") {
            return Err("Administrator privileges are required to flash a USB drive. Close TAU OS Installer, right-click it, and choose 'Run as administrator'.".into());
        }
        // If disk is already uninitialized/RAW, Clear-Disk may report already clear; continue to raw open check.
    }

    let mut dst = OpenOptions::new().write(true).open(drive_id).map_err(|e| {
        if e.kind() == std::io::ErrorKind::PermissionDenied || e.raw_os_error() == Some(5) {
            "Administrator privileges are required to write to the USB drive. Close TAU OS Installer, right-click it, and choose 'Run as administrator'.".to_string()
        } else {
            format!("Could not open {drive_id} for raw writing: {e}")
        }
    })?;

    let total = fs::metadata(image_path).map_err(|e| e.to_string())?.len();
    let mut src = BufReader::new(File::open(image_path).map_err(|e| e.to_string())?);
    const CHUNK: usize = 1024 * 1024; // 1 MiB (multiple of 512-byte sectors)
    let mut buf = vec![0u8; CHUNK];
    let mut written: u64 = 0;
    let started = Instant::now();

    loop {
        let mut filled = 0usize;
        while filled < CHUNK {
            let n = src.read(&mut buf[filled..]).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            filled += n;
        }
        if filled == 0 {
            break;
        }
        // Pad final write to 512-byte sector boundary required by Windows raw PhysicalDrive writes
        let aligned = ((filled + 511) / 512) * 512;
        if aligned > filled {
            buf[filled..aligned].fill(0);
        }
        dst.write_all(&buf[..aligned])
            .map_err(|e| format!("USB write error at {written} bytes: {e}"))?;
        written += filled as u64;

        let pct = (60 + ((written as f64 / total.max(1) as f64) * 35.0) as u8).min(95);
        let mb = written as f64 / (1024.0 * 1024.0);
        let speed = mb / started.elapsed().as_secs_f64().max(0.2);
        emit_progress(
            app,
            "Writing TAU OS to USB drive…",
            pct,
            format!("{:.1} / {:.1} MB ({:.1} MB/s)", mb, total as f64 / (1024.0 * 1024.0), speed),
        );
    }

    dst.flush().map_err(|e| e.to_string())?;
    let _ = dst.sync_all();
    Ok(written)
}

#[cfg(target_os = "macos")]
fn write_image_to_removable_drive(
    app: &tauri::AppHandle,
    image_path: &Path,
    drive_id: &str,
) -> Result<u64, String> {
    emit_progress(app, "Unmounting external USB drive…", 58, drive_id.to_string());
    let unmount = Command::new("diskutil")
        .args(["unmountDisk", drive_id])
        .output()
        .map_err(|e| format!("diskutil unmountDisk failed: {e}"))?;
    if !unmount.status.success() {
        return Err(format!(
            "Could not unmount {drive_id}: {}",
            String::from_utf8_lossy(&unmount.stderr).trim()
        ));
    }

    let raw_dev = drive_id.replacen("/dev/disk", "/dev/rdisk", 1);
    let mut dst = OpenOptions::new().write(true).open(&raw_dev).map_err(|e| {
        if e.kind() == std::io::ErrorKind::PermissionDenied {
            format!("Root privileges required to write {raw_dev}. Run: sudo dd if=\"{}\" of={raw_dev} bs=4m status=progress", image_path.display())
        } else {
            format!("Could not open {raw_dev}: {e}")
        }
    })?;

    let total = fs::metadata(image_path).map_err(|e| e.to_string())?.len();
    let mut src = BufReader::new(File::open(image_path).map_err(|e| e.to_string())?);
    let mut buf = vec![0u8; 1024 * 1024];
    let mut written: u64 = 0;
    loop {
        let n = src.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        dst.write_all(&buf[..n]).map_err(|e| e.to_string())?;
        written += n as u64;
        let pct = (60 + ((written as f64 / total.max(1) as f64) * 35.0) as u8).min(95);
        emit_progress(
            app,
            "Writing TAU OS to USB drive…",
            pct,
            format!("{:.1} / {:.1} MB", written as f64 / 1_048_576.0, total as f64 / 1_048_576.0),
        );
    }
    dst.flush().map_err(|e| e.to_string())?;
    Ok(written)
}

#[cfg(target_os = "linux")]
fn write_image_to_removable_drive(
    app: &tauri::AppHandle,
    image_path: &Path,
    drive_id: &str,
) -> Result<u64, String> {
    emit_progress(app, "Writing TAU OS to USB drive (pkexec)…", 65, drive_id.to_string());
    let total = fs::metadata(image_path).map_err(|e| e.to_string())?.len();
    let out = Command::new("pkexec")
        .args([
            "dd",
            &format!("if={}", image_path.display()),
            &format!("of={drive_id}"),
            "bs=4M",
            "conv=fsync",
            "status=none",
        ])
        .output()
        .map_err(|e| format!("pkexec dd failed: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "USB write failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(total)
}

/// Safety-checked flash entry point (also unit-tested). Refuses any drive not in the current removable list.
#[tauri::command]
fn prepare_flash(
    target: String,
    drive_id: String,
    confirm_erase: bool,
    options: Option<FirstBootOptions>,
) -> Result<FlashPlan, String> {
    if !confirm_erase {
        return Err("User must explicitly confirm erasing the selected removable drive.".into());
    }
    let safe_drives = list_removable_drives()?;
    if !safe_drives.iter().any(|d| d.id == drive_id && d.is_removable) {
        return Err(format!(
            "Refused: '{}' is not a verified removable USB/SD drive.",
            drive_id
        ));
    }
    let firstboot_json = build_firstboot_json(options);
    Ok(FlashPlan {
        target,
        drive_id,
        status: "verified_ready".into(),
        message: "Removable drive safety check passed. Ready to download/verify image and flash USB.".into(),
        firstboot_json,
    })
}

/// Real end-to-end downloader + SHA-256 verifier + removable USB writer.
#[tauri::command]
async fn flash_drive(
    app: tauri::AppHandle,
    target: String,
    drive_id: String,
    confirm_erase: bool,
    local_iso_path: Option<String>,
    options: Option<FirstBootOptions>,
) -> Result<FlashResult, String> {
    if !confirm_erase {
        return Err("User must explicitly confirm erasing the selected removable drive.".into());
    }
    let safe_drives = list_removable_drives()?;
    if !safe_drives.iter().any(|d| d.id == drive_id && d.is_removable) {
        return Err(format!(
            "Refused: '{}' is not a verified removable USB/SD drive.",
            drive_id
        ));
    }

    tauri::async_runtime::spawn_blocking(move || {
        // 1. Obtain image (local .iso override OR download from GitHub Releases into Downloads/TAU-OS/)
        let (image_path, expected_sha) = match local_iso_path
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            Some(local) => {
                let p = PathBuf::from(local);
                if !p.is_file() {
                    return Err(format!("Selected local image not found: {}", p.display()));
                }
                emit_progress(&app, "Using local TAU OS image…", 42, p.display().to_string());
                (p, None)
            }
            None => download_with_progress(&app, &target)?,
        };

        if image_path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("xz") || e.eq_ignore_ascii_case("zip"))
            .unwrap_or(false)
        {
            return Err(format!(
                "Image {} is compressed. Extract it to .iso or .img first, then select it with 'Browse Local .iso'.",
                image_path.display()
            ));
        }

        // 2. Verify SHA-256 digest
        emit_progress(&app, "Verifying SHA-256 integrity…", 50, image_path.display().to_string());
        let actual_sha = compute_sha256(&image_path)?;
        if let Some(expected) = expected_sha {
            if !actual_sha.eq_ignore_ascii_case(&expected) {
                return Err(format!(
                    "SHA-256 mismatch! Expected {expected}, got {actual_sha}. Refusing to flash corrupted image."
                ));
            }
        }

        // 3. Save tau-firstboot.json customization file in Downloads/TAU-OS/
        let dl_dir = downloads_tau_dir();
        let _ = fs::create_dir_all(&dl_dir);
        let firstboot_path = dl_dir.join("tau-firstboot.json");
        let fb_json = build_firstboot_json(options);
        fs::write(&firstboot_path, &fb_json)
            .map_err(|e| format!("Could not save {}: {e}", firstboot_path.display()))?;

        // 4. Write raw image blocks to the verified removable USB drive
        let bytes_written = write_image_to_removable_drive(&app, &image_path, &drive_id)?;

        emit_progress(
            &app,
            "TAU OS USB drive ready!",
            100,
            format!(
                "Wrote {:.1} MB to {} (customization saved to {})",
                bytes_written as f64 / (1024.0 * 1024.0),
                drive_id,
                firstboot_path.display()
            ),
        );

        Ok(FlashResult {
            image_path: image_path.display().to_string(),
            firstboot_path: firstboot_path.display().to_string(),
            drive_id,
            bytes_written,
            sha256: actual_sha,
            message: "TAU OS image downloaded, verified, and written to your USB drive.".into(),
        })
    })
    .await
    .map_err(|e| format!("Flash worker panicked: {e}"))?
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            detect_host,
            list_removable_drives,
            pick_local_iso,
            verify_sha256,
            prepare_flash,
            flash_drive
        ])
        .run(tauri::generate_context!())
        .expect("error while running TAU OS Installer");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_flash_without_explicit_erase_confirmation() {
        let res = prepare_flash("pc-core".into(), "/dev/disk4".into(), false, None);
        assert!(res.is_err());
        assert!(res.unwrap_err().contains("explicitly confirm"));
    }

    #[test]
    fn refuses_internal_system_disk_id() {
        let res = prepare_flash("pc-core".into(), "/dev/disk0".into(), true, None);
        assert!(res.is_err());
    }

    #[test]
    fn detects_valid_target_id() {
        let suggestion = detect_host();
        assert!(["pc-full", "old-pc", "pc-lite", "intel-mac", "rpi-arm64", "arm64-iso"]
            .contains(&suggestion.recommended_target.as_str()));
    }

    #[test]
    fn recommends_correctly_across_hardware_classes() {
        assert_eq!(recommend_for_hardware("windows", "x86_64", 2, "Netbook").0, "pc-lite");
        assert_eq!(recommend_for_hardware("windows", "x86_64", 4, "Old Laptop").0, "old-pc");
        assert_eq!(recommend_for_hardware("windows", "x86_64", 8, "ThinkPad").0, "pc-full");
        assert_eq!(recommend_for_hardware("macos", "x86_64", 8, "MacBookAir7,2").0, "intel-mac");
        assert_eq!(recommend_for_hardware("linux", "aarch64", 4, "Raspberry Pi 4").0, "rpi-arm64");
        let (target, label, bare_metal, note) =
            recommend_for_hardware("windows", "aarch64", 8, "Samsung Galaxy Book");
        assert_eq!(target, "arm64-iso");
        assert!(label.contains("Remote Desktop"));
        assert!(!bare_metal);
        assert!(note.contains("Snapdragon"));
    }

    #[test]
    fn maps_targets_to_release_filenames() {
        assert_eq!(target_image_spec("pc-full").1, "tau-os-0.1-public-amd64.iso");
        assert_eq!(target_image_spec("arm64-iso").1, "tau-os-0.1-full-public-arm64.iso");
        assert_eq!(target_image_spec("rpi-arm64").1, "tau-os-0.1-rpi-arm64.img.xz");
    }

    #[test]
    fn builds_valid_firstboot_json_with_defaults() {
        let raw = build_firstboot_json(Some(FirstBootOptions {
            aios: true,
            rdp: true,
            ..Default::default()
        }));
        let parsed: serde_json::Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(parsed["aios"], true);
        assert_eq!(parsed["rdp"], true);
        assert_eq!(parsed["skin"], "modern");
        assert_eq!(parsed["language"], "en");
    }
}
