#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{BufReader, Read};
use std::process::Command;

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

/// Pure recommendation logic (unit-tested across all device classes).
fn recommend_for_hardware(
    os: &str,
    arch: &str,
    ram_gb: u32,
    model: &str,
) -> (String, String, bool, String) {
    if os == "windows" && arch == "aarch64" {
        return (
            "pc-full".to_string(),
            "TAU ARM64 VM (Hyper-V .vhdx) or TAU Cloud VM (Remote Desktop)".to_string(),
            false,
            "Windows on ARM (Snapdragon) detected — bare-metal TAU OS isn't supported on Snapdragon yet. Run the native TAU ARM64 VM (.vhdx) in Hyper-V or connect to a TAU Cloud VM with Windows Remote Desktop (mstsc) — or pick any card below to build a USB/SD drive for another PC, Intel Mac, or Raspberry Pi.".to_string(),
        );
    }
    if os == "macos" && arch == "aarch64" {
        return (
            "pc-full".to_string(),
            "TAU ARM64 VM (UTM .qcow2) — or USB creator for other devices".to_string(),
            false,
            "Apple Silicon Mac detected — run TAU ARM64 VM (.qcow2) natively in UTM, or pick an older PC, Intel MacBook, or Raspberry Pi below to create a bootable USB/SD drive.".to_string(),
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

#[cfg(target_os = "windows")]
fn probe_hardware_details() -> (String, String, u32) {
    let ps = "$cs = Get-CimInstance Win32_ComputerSystem; $cpu = (Get-CimInstance Win32_Processor | Select-Object -First 1).Name; [PSCustomObject]@{ Model = ($cs.Manufacturer + ' ' + $cs.Model).Trim(); Cpu = $cpu; RamGb = [math]::Round($cs.TotalPhysicalMemory / 1GB) } | ConvertTo-Json -Compress";
    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-Command", ps]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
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
    let cpu = std::fs::read_to_string("/proc/cpuinfo")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("model name") || l.starts_with("Model"))
                .and_then(|l| l.split(':').nth(1))
                .map(|v| v.trim().to_string())
        })
        .unwrap_or_else(|| "Linux CPU".into());
    let model = std::fs::read_to_string("/sys/class/dmi/id/product_name")
        .or_else(|_| std::fs::read_to_string("/proc/device-tree/model"))
        .map(|s| s.trim_matches('\0').trim().to_string())
        .unwrap_or_else(|_| "Linux PC".into());
    let ram_gb = std::fs::read_to_string("/proc/meminfo")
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
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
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

/// Verify an image file's SHA-256 digest before flashing.
#[tauri::command]
fn verify_sha256(path: String, expected_hex: String) -> Result<bool, String> {
    let file = File::open(&path).map_err(|e| format!("open {}: {}", path, e))?;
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
    let actual = hex::encode(hasher.finalize());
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

/// Safety-checked flash entry point. Refuses any drive not in the current removable list.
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
    // v0.1: Returns a verified plan + tau-firstboot.json payload; privileged block writer plugs in once release ISO URLs are published.
    Ok(FlashPlan {
        target,
        drive_id,
        status: "verified_ready".into(),
        message: "Removable drive safety check passed. Ready to stream verified TAU OS image and write tau-firstboot.json.".into(),
        firstboot_json,
    })
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            detect_host,
            list_removable_drives,
            verify_sha256,
            prepare_flash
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
        assert!(["pc-full", "old-pc", "pc-lite", "intel-mac", "rpi-arm64"]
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
        assert_eq!(target, "pc-full");
        assert!(label.contains("Remote Desktop"));
        assert!(!bare_metal);
        assert!(note.contains("Snapdragon"));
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
