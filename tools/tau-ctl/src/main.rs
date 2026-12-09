use std::env;
use std::fs;
use std::path::Path;
use std::process::{Command, ExitCode};

#[derive(Debug, PartialEq, Eq)]
pub struct HardwareProfile {
    pub arch: String,
    pub ram_mb: u64,
    pub is_apple_mac: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum TauEdition {
    PcLite,
    PcCore,
    PcFull,
    IntelMac,
    RpiArm64,
}

impl TauEdition {
    pub fn id(&self) -> &'static str {
        match self {
            TauEdition::PcLite => "pc-lite",
            TauEdition::PcCore => "pc-core",
            TauEdition::PcFull => "pc-full",
            TauEdition::IntelMac => "intel-mac",
            TauEdition::RpiArm64 => "rpi-arm64",
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            TauEdition::PcLite => "TAU OS Lite (2 GB RAM / ultra-light)",
            TauEdition::PcCore => "TAU OS Core (4-7 GB RAM Windows PC)",
            TauEdition::PcFull => "TAU OS Full (8 GB+ RAM / AIOS & Windows Apps)",
            TauEdition::IntelMac => "TAU OS Mac Edition (Intel MacBook 2012-2017)",
            TauEdition::RpiArm64 => "TAU OS Pi (Raspberry Pi arm64)",
        }
    }
}

/// Pure hardware-to-edition recommender (fully unit-tested).
pub fn recommend_edition(hw: &HardwareProfile) -> TauEdition {
    if hw.arch == "aarch64" {
        return TauEdition::RpiArm64;
    }
    if hw.is_apple_mac {
        return TauEdition::IntelMac;
    }
    if hw.ram_mb > 0 && hw.ram_mb <= 2600 {
        return TauEdition::PcLite;
    }
    if hw.ram_mb >= 7500 {
        return TauEdition::PcFull;
    }
    TauEdition::PcCore
}

fn read_linux_ram_mb() -> u64 {
    if let Ok(meminfo) = fs::read_to_string("/proc/meminfo") {
        for line in meminfo.lines() {
            if let Some(rest) = line.strip_prefix("MemTotal:") {
                if let Some(kb_str) = rest.split_whitespace().next() {
                    if let Ok(kb) = kb_str.parse::<u64>() {
                        return kb / 1024;
                    }
                }
            }
        }
    }
    0
}

fn detect_is_apple_mac() -> bool {
    if env::consts::OS == "macos" {
        return true;
    }
    if let Ok(vendor) = fs::read_to_string("/sys/class/dmi/id/sys_vendor") {
        return vendor.to_lowercase().contains("apple");
    }
    false
}

fn detect_profile() -> HardwareProfile {
    HardwareProfile {
        arch: env::consts::ARCH.to_string(),
        ram_mb: read_linux_ram_mb(),
        is_apple_mac: detect_is_apple_mac(),
    }
}

fn cmd_detect() -> ExitCode {
    let hw = detect_profile();
    let ed = recommend_edition(&hw);
    println!("TAU OS Hardware Detector");
    println!("  Architecture : {}", hw.arch);
    if hw.ram_mb > 0 {
        println!("  Detected RAM : {} MB", hw.ram_mb);
    } else {
        println!("  Detected RAM : unknown (non-Linux host)");
    }
    println!("  Apple Mac    : {}", if hw.is_apple_mac { "yes" } else { "no" });
    println!("  Recommended  : {} [{}]", ed.display_name(), ed.id());
    ExitCode::SUCCESS
}

fn cmd_doctor() -> ExitCode {
    let hw = detect_profile();
    let ed = recommend_edition(&hw);
    let zram_active = Path::new("/dev/zram0").exists();
    let resolv = fs::read_to_string("/etc/resolv.conf").unwrap_or_default();
    let quad9 = resolv.contains("9.9.9.9") || resolv.contains("149.112.112.112");
    let waydroid_installed = Command::new("which")
        .arg("waydroid")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);

    println!("=== TAU OS Doctor ===");
    println!("Slogan      : When you think your device is obsolete, we revive it.");
    println!("Edition fit : {} [{}]", ed.display_name(), ed.id());
    println!(
        "Memory      : {}",
        if hw.ram_mb > 0 {
            format!("{} MB RAM", hw.ram_mb)
        } else {
            "N/A on this OS".to_string()
        }
    );
    println!("zRAM active : {}", if zram_active { "YES" } else { "no" });
    println!(
        "Quad9 DNS   : {}",
        if quad9 {
            "YES (scam & malware blocking active)"
        } else {
            "not detected in /etc/resolv.conf"
        }
    );
    let vulkan_ready = fs::read_dir("/usr/share/vulkan/icd.d")
        .map(|mut d| d.next().is_some())
        .unwrap_or(false);
    println!(
        "Android APK : {}",
        if waydroid_installed {
            "Waydroid installed (on-demand)"
        } else {
            "not installed (optional: tau-ctl android install)"
        }
    );
    println!(
        "Vulkan/Wine : {}",
        if vulkan_ready {
            "Vulkan ICD detected (Proton/DXVK ready via tau-ctl windows install)"
        } else {
            "no Vulkan ICD detected (light Windows apps via Bottles/WineD3D)"
        }
    );
    ExitCode::SUCCESS
}

fn run_xfconf(channel: &str, prop: &str, val_type: &str, val: &str) {
    let _ = Command::new("xfconf-query")
        .args(["-c", channel, "-p", prop, "-n", "-t", val_type, "-s", val])
        .status();
}

fn cmd_simple_mode(arg: Option<&str>) -> ExitCode {
    let flag_path = env::var("HOME")
        .map(|h| format!("{}/.config/tau-os/simple-mode", h))
        .unwrap_or_else(|_| "/tmp/tau-simple-mode".to_string());

    match arg {
        Some("on") => {
            run_xfconf("xsettings", "/Gtk/FontName", "string", "Inter 13");
            run_xfconf("xfce4-desktop", "/desktop-icons/icon-size", "uint", "64");
            run_xfconf("xfce4-panel", "/panels/panel-1/size", "uint", "54");
            run_xfconf("xfce4-panel", "/panels/panel-1/position-locked", "bool", "true");
            if let Some(parent) = Path::new(&flag_path).parent() {
                let _ = fs::create_dir_all(parent);
            }
            let _ = fs::write(&flag_path, "on\n");
            println!("[TAU OS] Simple / Senior Mode enabled.");
            ExitCode::SUCCESS
        }
        Some("off") => {
            run_xfconf("xsettings", "/Gtk/FontName", "string", "Inter 10");
            run_xfconf("xfce4-desktop", "/desktop-icons/icon-size", "uint", "44");
            run_xfconf("xfce4-panel", "/panels/panel-1/size", "uint", "44");
            run_xfconf("xfce4-panel", "/panels/panel-1/position-locked", "bool", "true");
            let _ = fs::write(&flag_path, "off\n");
            println!("[TAU OS] Standard Mode restored.");
            ExitCode::SUCCESS
        }
        Some("status") => {
            let state = fs::read_to_string(&flag_path)
                .unwrap_or_else(|_| "off".to_string())
                .trim()
                .to_string();
            println!("Simple / Senior Mode: {}", state);
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("Usage: tau-ctl simple-mode <on|off|status>");
            ExitCode::FAILURE
        }
    }
}

fn cmd_android(args: &[String]) -> ExitCode {
    let sub = args.first().map(|s| s.as_str()).unwrap_or("");
    let helper = "/usr/local/bin/tau-android-setup";
    if !Path::new(helper).exists() {
        eprintln!("Android helper '{}' is only available inside TAU OS.", helper);
        return ExitCode::FAILURE;
    }
    let mut cmd = Command::new(helper);
    cmd.arg(sub);
    for a in args.iter().skip(1) {
        cmd.arg(a);
    }
    match cmd.status() {
        Ok(s) if s.success() => ExitCode::SUCCESS,
        _ => ExitCode::FAILURE,
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum InstallMode {
    Easy,
    Pro,
}

impl InstallMode {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "easy" => Some(InstallMode::Easy),
            "pro" => Some(InstallMode::Pro),
            _ => None,
        }
    }

    pub fn profile_path(&self) -> &'static str {
        match self {
            InstallMode::Easy => "/etc/calamares/modules/partition-easy.conf",
            InstallMode::Pro => "/etc/calamares/modules/partition-pro.conf",
        }
    }
}

fn cmd_install(arg: Option<&str>) -> ExitCode {
    let Some(raw) = arg else {
        eprintln!("Usage: tau-ctl install <easy|pro>");
        return ExitCode::FAILURE;
    };
    let Some(mode) = InstallMode::parse(raw) else {
        eprintln!("Invalid install mode '{}'. Use 'easy' or 'pro'.", raw);
        return ExitCode::FAILURE;
    };
    let launcher = "/usr/local/bin/tau-install-launch";
    if !Path::new(launcher).exists() {
        eprintln!(
            "Installer launcher '{}' is only available when booted from TAU OS Live USB (profile: {}).",
            launcher,
            mode.profile_path()
        );
        return ExitCode::FAILURE;
    }
    let arg_str = match mode {
        InstallMode::Easy => "easy",
        InstallMode::Pro => "pro",
    };
    match Command::new(launcher).arg(arg_str).status() {
        Ok(s) if s.success() => ExitCode::SUCCESS,
        _ => ExitCode::FAILURE,
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum TauTheme {
    Classic,
    Win311,
    Modern,
    MacOS,
}

impl TauTheme {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "classic" | "classic-ii" | "mac-classic" => Some(TauTheme::Classic),
            "win311" | "win-311" | "3.11" | "windows311" => Some(TauTheme::Win311),
            "modern" | "dark" | "modern-dark" | "windows" => Some(TauTheme::Modern),
            "macos" | "mac" | "mac-modern" | "darwin" => Some(TauTheme::MacOS),
            _ => None,
        }
    }

    pub fn id(&self) -> &'static str {
        match self {
            TauTheme::Classic => "classic",
            TauTheme::Win311 => "win311",
            TauTheme::Modern => "modern",
            TauTheme::MacOS => "macos",
        }
    }

    pub fn gtk_theme(&self) -> &'static str {
        match self {
            TauTheme::Classic => "TAU-Classic-II",
            TauTheme::Win311 => "TAU-Win311",
            TauTheme::Modern => "Arc-Dark",
            TauTheme::MacOS => "TAU-MacOS",
        }
    }

    pub fn icon_theme(&self) -> &'static str {
        match self {
            TauTheme::Classic | TauTheme::Win311 => "Papirus-Light",
            TauTheme::Modern | TauTheme::MacOS => "Papirus-Dark",
        }
    }

    pub fn wallpaper(&self) -> &'static str {
        match self {
            TauTheme::Classic => "/usr/share/backgrounds/tau-os/tau-classic-dither.svg",
            TauTheme::Win311 => "/usr/share/backgrounds/tau-os/tau-win311-teal.svg",
            TauTheme::Modern | TauTheme::MacOS => "/usr/share/backgrounds/tau-os/tau-wave.svg",
        }
    }

    pub fn panel_position(&self) -> &'static str {
        match self {
            TauTheme::Classic | TauTheme::MacOS => "p=6;x=0;y=0", // Top menu bar
            TauTheme::Win311 | TauTheme::Modern => "p=8;x=0;y=0", // Bottom taskbar
        }
    }

    pub fn panel_size(&self) -> &'static str {
        match self {
            TauTheme::Classic | TauTheme::MacOS => "28",
            TauTheme::Win311 => "34",
            TauTheme::Modern => "42",
        }
    }

    pub fn xfwm_theme(&self) -> &'static str {
        match self {
            TauTheme::Classic => "TAU-Classic-II",
            TauTheme::Win311 => "TAU-Win311",
            TauTheme::Modern => "Default",
            TauTheme::MacOS => "TAU-MacOS",
        }
    }

    pub fn button_layout(&self) -> &'static str {
        match self {
            // Classic Mac II & Win 3.11: left square close box, right minimize/maximize
            TauTheme::Classic | TauTheme::Win311 => "C|HM",
            // Modern macOS: left red/yellow/green traffic lights
            TauTheme::MacOS => "CHM|",
            // Modern Windows-style: menu on left, minimize/maximize/close on right
            TauTheme::Modern => "O|HMC",
        }
    }

    pub fn uses_plank(&self) -> bool {
        matches!(self, TauTheme::MacOS)
    }

    pub fn dark_panel(&self) -> &'static str {
        match self {
            TauTheme::Modern | TauTheme::MacOS => "true",
            TauTheme::Classic | TauTheme::Win311 => "false",
        }
    }
}

fn cmd_theme(arg: Option<&str>) -> ExitCode {
    let flag_path = env::var("HOME")
        .map(|h| format!("{}/.config/tau-os/theme", h))
        .unwrap_or_else(|_| "/tmp/tau-theme".to_string());

    if arg == Some("status") {
        let cur = fs::read_to_string(&flag_path)
            .unwrap_or_else(|_| "modern".to_string())
            .trim()
            .to_string();
        println!("Current TAU OS skin: {}", cur);
        return ExitCode::SUCCESS;
    }

    if arg == Some("sources") {
        println!("TAU OS Built-in Wallpapers (/usr/share/backgrounds/tau-os/):");
        println!("  Modern/macOS : tau-wave.svg, tau-mac-aqua-blue.svg, tau-mac-os9-stripes.svg, tau-classic-dither.svg");
        println!("  Old Skool Win: tau-win311-teal.svg, tau-win95-teal.svg, tau-win95-clouds.jpg, tau-winxp-hills.jpg\n");
        println!("Community XFCE Theme & Icon Sources (extract to ~/.themes or ~/.icons):");
        println!("  Xfce-Look.org (all XFCE themes/icons) : https://www.xfce-look.org/");
        println!("  Chicago95     (Windows 95/98 pack)    : https://github.com/grassmunk/Chicago95");
        println!("  xfce-winxp-tc (Windows XP Luna)       : https://github.com/rozniak/xfce-winxp-tc");
        println!("  Platinum9     (Mac OS 8/9 Platinum)   : https://github.com/grassmunk/Platinum9");
        println!("  WhiteSur      (Modern macOS GTK/Plank): https://github.com/vinceliuice/WhiteSur-gtk-theme");
        return ExitCode::SUCCESS;
    }

    let Some(raw) = arg else {
        eprintln!("Usage: tau-ctl theme <modern|macos|classic|win311|status|sources>");
        return ExitCode::FAILURE;
    };
    let Some(theme) = TauTheme::parse(raw) else {
        eprintln!("Unknown skin '{}'. Choose: modern (Windows-style), macos (Plank dock), classic (Mac II), or win311.", raw);
        return ExitCode::FAILURE;
    };

    run_xfconf("xsettings", "/Net/ThemeName", "string", theme.gtk_theme());
    run_xfconf("xsettings", "/Net/IconThemeName", "string", theme.icon_theme());
    run_xfconf("xfwm4", "/general/theme", "string", theme.xfwm_theme());
    run_xfconf("xfwm4", "/general/button_layout", "string", theme.button_layout());
    run_xfconf("xfwm4", "/general/title_alignment", "string", "center");
    run_xfconf("xfce4-panel", "/panels/dark-mode", "bool", theme.dark_panel());
    run_xfconf("xfce4-panel", "/panels/panel-1/position", "string", theme.panel_position());
    run_xfconf("xfce4-panel", "/panels/panel-1/size", "uint", theme.panel_size());
    for monitor in [
        "monitor0",
        "monitorrdp0",
        "monitorVNC-0",
        "monitorVirtual-1",
        "monitorVirtual1",
    ] {
        run_xfconf(
            "xfce4-desktop",
            &format!("/backdrop/screen0/{monitor}/workspace0/last-image"),
            "string",
            theme.wallpaper(),
        );
        run_xfconf(
            "xfce4-desktop",
            &format!("/backdrop/screen0/{monitor}/workspace0/image-style"),
            "int",
            "5",
        );
    }

    if let Some(parent) = Path::new(&flag_path).parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(&flag_path, format!("{}\n", theme.id()));
    if let Ok(home) = env::var("HOME") {
        let autostart = format!("{}/.config/autostart/tau-plank.desktop", home);
        if theme.uses_plank() {
            if let Some(parent) = Path::new(&autostart).parent() {
                let _ = fs::create_dir_all(parent);
            }
            let _ = fs::write(
                &autostart,
                "[Desktop Entry]\nType=Application\nName=TAU macOS Dock (Plank)\nExec=plank\nOnlyShowIn=XFCE;\nX-GNOME-Autostart-enabled=true\n",
            );
            let _ = Command::new("sh").args(["-c", "pgrep -x plank >/dev/null || nohup plank >/dev/null 2>&1 &"]).status();
        } else {
            let _ = fs::remove_file(&autostart);
            let _ = Command::new("pkill").args(["-x", "plank"]).status();
        }
    }
    let _ = Command::new("/usr/local/bin/tau-apply-wallpaper").status();
    println!(
        "[TAU OS] Skin switched to '{}' (GTK: {}, Wallpaper: {}).",
        theme.id(),
        theme.gtk_theme(),
        theme.wallpaper()
    );
    ExitCode::SUCCESS
}

fn cmd_aios(args: &[String]) -> ExitCode {
    if args.first().map(|s| s.as_str()) != Some("init") {
        eprintln!("Usage: tau-ctl aios init [target-dir]");
        return ExitCode::FAILURE;
    }
    let mut cmd = Command::new("/usr/local/bin/tau-aios-setup");
    if let Some(dir) = args.get(1) {
        cmd.arg(dir);
    }
    match cmd.status() {
        Ok(s) if s.success() => ExitCode::SUCCESS,
        Ok(_) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("Could not run /usr/local/bin/tau-aios-setup: {e}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_windows(args: &[String]) -> ExitCode {
    if args.first().map(|s| s.as_str()) != Some("install") {
        eprintln!("Usage: tau-ctl windows install");
        return ExitCode::FAILURE;
    }
    match Command::new("/usr/local/bin/tau-windows-setup").status() {
        Ok(s) if s.success() => ExitCode::SUCCESS,
        Ok(_) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("Could not run /usr/local/bin/tau-windows-setup: {e}");
            ExitCode::FAILURE
        }
    }
}

fn print_usage() {
    println!("TAU OS Control Utility (tau-ctl 0.1.0 — Rust)");
    println!("When you think your device is obsolete, we revive it.\n");
    println!("Commands:");
    println!("  tau-ctl detect                     Detect hardware and recommend TAU edition");
    println!("  tau-ctl doctor                     Check RAM, zRAM, Quad9 DNS, Vulkan, and Android helper");
    println!("  tau-ctl install <easy|pro>         Launch Easy (guided) or Pro (manual partition) installer");
    println!("  tau-ctl theme <modern|macos|classic|win311|status|sources>  Switch desktop style or list theme sources");
    println!("  tau-ctl simple-mode <on|off|status> Toggle Simple / Senior Mode");
    println!("  tau-ctl aios init [dir]            Initialize 4-Cs AIOS workspace in ~/AIOS");
    println!("  tau-ctl windows install            Install Bottles + Steam/Proton (x86_64, 8 GB+ RAM)");
    println!("  tau-ctl android <install|launch|install-apk|stop>  Optional Waydroid .apk helper");
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        Some("detect") => cmd_detect(),
        Some("doctor") => cmd_doctor(),
        Some("install") => cmd_install(args.get(1).map(|s| s.as_str())),
        Some("theme") => cmd_theme(args.get(1).map(|s| s.as_str())),
        Some("simple-mode") => cmd_simple_mode(args.get(1).map(|s| s.as_str())),
        Some("aios") => cmd_aios(&args[1..]),
        Some("windows") => cmd_windows(&args[1..]),
        Some("android") => cmd_android(&args[1..]),
        Some("--help") | Some("-h") | None => {
            print_usage();
            ExitCode::SUCCESS
        }
        Some(other) => {
            eprintln!("Unknown command: {}", other);
            print_usage();
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recommends_lite_for_2gb_pc() {
        let hw = HardwareProfile {
            arch: "x86_64".into(),
            ram_mb: 2048,
            is_apple_mac: false,
        };
        assert_eq!(recommend_edition(&hw), TauEdition::PcLite);
    }

    #[test]
    fn recommends_core_for_4gb_pc() {
        let hw = HardwareProfile {
            arch: "x86_64".into(),
            ram_mb: 4096,
            is_apple_mac: false,
        };
        assert_eq!(recommend_edition(&hw), TauEdition::PcCore);
    }

    #[test]
    fn recommends_full_for_8gb_pc() {
        let hw = HardwareProfile {
            arch: "x86_64".into(),
            ram_mb: 8192,
            is_apple_mac: false,
        };
        assert_eq!(recommend_edition(&hw), TauEdition::PcFull);
    }

    #[test]
    fn recommends_mac_for_intel_macbook() {
        let hw = HardwareProfile {
            arch: "x86_64".into(),
            ram_mb: 4096,
            is_apple_mac: true,
        };
        assert_eq!(recommend_edition(&hw), TauEdition::IntelMac);
    }

    #[test]
    fn recommends_pi_for_arm64() {
        let hw = HardwareProfile {
            arch: "aarch64".into(),
            ram_mb: 4096,
            is_apple_mac: false,
        };
        assert_eq!(recommend_edition(&hw), TauEdition::RpiArm64);
    }

    #[test]
    fn resolves_easy_and_pro_install_modes() {
        assert_eq!(InstallMode::parse("easy"), Some(InstallMode::Easy));
        assert_eq!(InstallMode::parse("PRO"), Some(InstallMode::Pro));
        assert_eq!(InstallMode::parse("invalid"), None);
        assert!(InstallMode::Easy.profile_path().ends_with("partition-easy.conf"));
        assert!(InstallMode::Pro.profile_path().ends_with("partition-pro.conf"));
    }

    #[test]
    fn resolves_three_desktop_skins() {
        let c = TauTheme::parse("classic").unwrap();
        assert_eq!(c.gtk_theme(), "TAU-Classic-II");
        assert_eq!(c.xfwm_theme(), "TAU-Classic-II");
        assert_eq!(c.button_layout(), "C|HM");
        assert!(c.wallpaper().ends_with("tau-classic-dither.svg"));

        let w = TauTheme::parse("win311").unwrap();
        assert_eq!(w.gtk_theme(), "TAU-Win311");
        assert_eq!(w.xfwm_theme(), "TAU-Win311");
        assert_eq!(w.button_layout(), "C|HM");
        assert!(w.wallpaper().ends_with("tau-win311-teal.svg"));

        let m = TauTheme::parse("modern").unwrap();
        assert_eq!(m.gtk_theme(), "Arc-Dark");
        assert_eq!(m.xfwm_theme(), "Default");
        assert_eq!(m.button_layout(), "O|HMC");
        assert!(!m.uses_plank());
        assert_eq!(m.dark_panel(), "true");

        let mac = TauTheme::parse("macos").unwrap();
        assert_eq!(mac.gtk_theme(), "TAU-MacOS");
        assert_eq!(mac.xfwm_theme(), "TAU-MacOS");
        assert_eq!(mac.button_layout(), "CHM|");
        assert!(mac.uses_plank());
        assert_eq!(mac.panel_position(), "p=6;x=0;y=0");
        assert_eq!(TauTheme::parse("unknown"), None);
    }
}
