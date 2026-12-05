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
    pub recommended_target: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FlashPlan {
    pub target: String,
    pub drive_id: String,
    pub status: String,
    pub message: String,
}

/// Detect the current host OS/architecture so the UI can highlight the most likely device.
#[tauri::command]
fn detect_host() -> HostSuggestion {
    let os = std::env::consts::OS.to_string();
    let arch = std::env::consts::ARCH.to_string();
    let recommended_target = if os == "macos" && arch == "x86_64" {
        "intel-mac".to_string()
    } else if arch == "aarch64" && os == "linux" {
        "rpi-arm64".to_string()
    } else {
        "old-pc".to_string()
    };
    HostSuggestion {
        os,
        arch,
        recommended_target,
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
        let output = Command::new("powershell")
            .args(["-NoProfile", "-Command", ps])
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

/// Safety-checked flash entry point. Refuses any drive not in the current removable list.
#[tauri::command]
fn prepare_flash(target: String, drive_id: String, confirm_erase: bool) -> Result<FlashPlan, String> {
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
    // v0.1: Returns a verified plan; privileged block writer (UAC / pkexec / diskutil) plugs in once release ISO URLs are published.
    Ok(FlashPlan {
        target,
        drive_id,
        status: "verified_ready".into(),
        message: "Removable drive safety check passed. Ready to stream verified TAU OS image once release URL is configured.".into(),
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
        let res = prepare_flash("pc-core".into(), "/dev/disk4".into(), false);
        assert!(res.is_err());
        assert!(res.unwrap_err().contains("explicitly confirm"));
    }

    #[test]
    fn refuses_internal_system_disk_id() {
        let res = prepare_flash("pc-core".into(), "/dev/disk0".into(), true);
        assert!(res.is_err());
    }

    #[test]
    fn detects_valid_target_id() {
        let suggestion = detect_host();
        assert!(["old-pc", "intel-mac", "rpi-arm64"].contains(&suggestion.recommended_target.as_str()));
    }
}
