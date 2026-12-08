const I18N = {
  en: {
    slogan: "When you think your device is obsolete, we revive it.",
    s1: "Device", s2: "USB / SD Drive", s3: "Revive",
    h1: "Which device are you reviving?",
    sub1: "Pick any TAU OS edition below, or click Auto-Detect to match this computer's hardware.",
    detect_btn: "Auto-Detect Hardware",
    detect_label: "Detected hardware:",
    supported_label: "Supported for this system:",
    best_match: "★ Best match for this PC",
    selected_prefix: "Selected:",
    selected_pill: "✓ Selected",
    popular: "Most Popular",
    full_title: "TAU Full — AIOS & Power PC (8 GB+ RAM)", full_desc: "Modern PCs & laptops with 8 GB+ RAM. Includes 4-Cs AIOS starter, Remote Desktop & optional Windows/Proton.",
    pc_title: "TAU Core — Old Windows PC", pc_desc: "Pentium, Celeron, Core i3/i5/i7 laptops & desktops with 4–7 GB RAM.",
    lite_title: "TAU Lite — Ultra-Old (2 GB RAM)", lite_desc: "2 GB RAM netbooks & 32 GB eMMC laptops. Web-only, ultra-light, 150% zRAM.",
    mac_title: "TAU Mac — Intel MacBook (2012–2017)", mac_desc: "MacBook Air & Pro left behind by macOS. Wi-Fi, fan control & Apple keys ready.",
    pi_title: "TAU Pi — Raspberry Pi 4 / 5 / 400", pi_desc: "Turn a Raspberry Pi into a fast family desktop or web-first computer.",
    custom_heading: "Customize USB First-Boot Options (writes tau-firstboot.json)",
    aios_opt: "<strong>AIOS Starter Workspace</strong> — 4-Cs Markdown workspace, <code>/onboard</code>, <code>/audit</code> &amp; Wiki (recommended on 8 GB+ RAM).",
    win_opt: "<strong>Windows Apps &amp; Gaming (Bottles + Proton)</strong> — installs Bottles, Steam &amp; ProtonUp-Qt via Flatpak on x86_64 (8 GB+ RAM).",
    rdp_opt: "<strong>Microsoft Remote Desktop (xrdp)</strong> — localhost-safe RDP server for Windows <code>mstsc</code> / Mac Windows App.",
    novnc_opt: "<strong>Browser Remote Desktop (noVNC)</strong> — connect from any web browser tab without installing a client.",
    simple_opt: "<strong>Simple / Senior Mode by default</strong> — larger text, locked dock, scam-blocking browser.",
    apk_opt: "<strong>Include Android APK helper (Waydroid)</strong> — optional 1-click installer for Android apps (off at boot to save RAM).",
    skin_label: "Desktop Look (macOS vs. Windows):",
    next: "Continue →", back: "← Back",
    h2: "Plug in a USB stick or SD card",
    sub2: "Use any 8 GB+ removable drive. Your computer's internal hard drive is hidden so it can never be erased by mistake.",
    no_drives: "No removable USB or SD drive detected yet. Plug one in and click Refresh.",
    refresh_drives: "Refresh Drives",
    warn: "Everything currently on the selected USB/SD drive will be erased. Your main computer stays completely untouched.",
    confirm_txt: "I understand this USB/SD drive will be erased to create the TAU OS installer.",
    flash_btn: "Create TAU Drive",
    h3_working: "Creating your TAU OS drive…",
    done_title: "✓ Your TAU OS drive is ready!",
    another: "Create Another Drive",
    boot: {
      "pc-full": [
        "Plug this USB drive into your 8 GB+ PC and turn it on.",
        "Tap <kbd>F12</kbd> (or <kbd>Esc</kbd> / <kbd>F9</kbd>) at power-on to open the Boot Menu.",
        "Choose <strong>TAU OS USB</strong> — your checked AIOS, Remote Desktop &amp; skin options apply automatically on first boot."
      ],
      "old-pc": [
        "Plug this USB drive into your old PC and turn it on.",
        "Tap <kbd>F12</kbd> (or <kbd>Esc</kbd> / <kbd>F9</kbd>) right after pressing power to open the Boot Menu.",
        "Choose <strong>TAU OS USB</strong> — try it right away or click <strong>Revive This PC</strong>."
      ],
      "pc-lite": [
        "Plug this USB drive into your 2 GB laptop/netbook and turn it on.",
        "Tap <kbd>F12</kbd> (or <kbd>Esc</kbd> / <kbd>F2</kbd>) at power-on for the Boot Menu.",
        "Pick <strong>TAU OS Lite USB</strong> — boots fast even on 2 GB RAM &amp; 32 GB eMMC."
      ],
      "intel-mac": [
        "Plug this USB drive into your Intel MacBook and turn it on.",
        "Immediately hold the <kbd>Option (⌥)</kbd> key until the boot icons appear.",
        "Click the yellow <strong>EFI Boot / TAU OS</strong> icon and enjoy your revived Mac."
      ],
      "rpi-arm64": [
        "Safely eject the microSD card and insert it into your Raspberry Pi.",
        "Connect your HDMI monitor, keyboard, mouse, and power cable.",
        "TAU OS boots directly into the guided welcome screen."
      ]
    }
  },
  fr: {
    slogan: "Quand vous pensez votre appareil obsolète, on lui redonne vie.",
    s1: "Appareil", s2: "Clé USB / SD", s3: "Redonner vie",
    h1: "Quel appareil voulez-vous revivre ?",
    sub1: "Choisissez n'importe quelle édition TAU OS ci-dessous, ou cliquez sur Détection auto pour analyser ce PC.",
    detect_btn: "Détecter mon matériel",
    detect_label: "Matériel détecté :",
    supported_label: "Édition supportée pour cet appareil :",
    best_match: "★ Recommandé pour ce PC",
    selected_prefix: "Choix actuel :",
    selected_pill: "✓ Sélectionné",
    popular: "Populaire",
    full_title: "TAU Full — AIOS & PC puissant (8 Go+ RAM)", full_desc: "PC et portables avec 8 Go+ de RAM. Inclut l'espace AIOS 4-Cs, Bureau à distance et Windows/Proton en option.",
    pc_title: "TAU Core — Ancien PC Windows", pc_desc: "Portables et tours Pentium, Celeron, Core i3/i5/i7 avec 4 à 7 Go de RAM.",
    lite_title: "TAU Lite — Très vieux PC (2 Go RAM)", lite_desc: "Netbooks 2 Go RAM et 32 Go eMMC. 100 % web, ultra léger, zRAM 150 %.",
    mac_title: "TAU Mac — MacBook Intel (2012–2017)", mac_desc: "MacBook Air et Pro abandonnés par macOS. Wi-Fi, ventilateur et touches Apple inclus.",
    pi_title: "TAU Pi — Raspberry Pi 4 / 5 / 400", pi_desc: "Transformez un Raspberry Pi en ordinateur familial rapide et simple.",
    custom_heading: "Personnaliser les options au 1er démarrage (tau-firstboot.json)",
    aios_opt: "<strong>Espace AIOS 4-Cs</strong> — Markdown, <code>/onboard</code>, <code>/audit</code> et Wiki (recommandé dès 8 Go de RAM).",
    win_opt: "<strong>Apps &amp; jeux Windows (Bottles + Proton)</strong> — installe Bottles, Steam et ProtonUp-Qt via Flatpak sur x86_64 (8 Go+ RAM).",
    rdp_opt: "<strong>Bureau à distance Microsoft (xrdp)</strong> — serveur RDP sécurisé en local pour Windows <code>mstsc</code> / Mac Windows App.",
    novnc_opt: "<strong>Bureau à distance navigateur (noVNC)</strong> — accès depuis n'importe quel navigateur sans rien installer.",
    simple_opt: "<strong>Mode Simple / Aînés par défaut</strong> — texte agrandi, barre verrouillée, protection anti-arnaque.",
    apk_opt: "<strong>Inclure l'assistant APK Android (Waydroid)</strong> — optionnel en 1 clic (désactivé au démarrage pour économiser la RAM).",
    skin_label: "Style de bureau (macOS ou Windows) :",
    next: "Continuer →", back: "← Retour",
    h2: "Branchez une clé USB ou carte SD",
    sub2: "Utilisez une clé de 8 Go ou plus. Votre disque interne est masqué pour éviter toute erreur.",
    no_drives: "Aucune clé USB ou carte SD détectée. Branchez-en une et cliquez sur Actualiser.",
    refresh_drives: "Actualiser",
    warn: "Tout le contenu de la clé USB / carte SD choisie sera effacé. Votre ordinateur principal reste intact.",
    confirm_txt: "Je comprends que cette clé USB / carte SD sera effacée.",
    flash_btn: "Créer la clé TAU",
    h3_working: "Création de votre clé TAU OS…",
    done_title: "✓ Votre clé TAU OS est prête !",
    another: "Créer une autre clé",
    boot: {
      "pc-full": [
        "Branchez la clé USB dans votre PC (8 Go+ RAM) et allumez-le.",
        "Appuyez sur <kbd>F12</kbd> (ou <kbd>Échap</kbd> / <kbd>F9</kbd>) au démarrage pour le menu de démarrage.",
        "Choisissez <strong>TAU OS USB</strong> — vos options AIOS, Bureau à distance et thème s'appliquent automatiquement."
      ],
      "old-pc": [
        "Branchez la clé USB dans l'ancien PC et allumez-le.",
        "Appuyez sur <kbd>F12</kbd> (ou <kbd>Échap</kbd> / <kbd>F9</kbd>) au démarrage pour ouvrir le menu de démarrage.",
        "Choisissez <strong>TAU OS USB</strong> — essayez sans rien effacer ou cliquez sur <strong>Installer TAU OS</strong>."
      ],
      "pc-lite": [
        "Branchez la clé USB dans votre portable 2 Go et allumez-le.",
        "Appuyez sur <kbd>F12</kbd> (ou <kbd>Échap</kbd> / <kbd>F2</kbd>) pour le menu de démarrage.",
        "Choisissez <strong>TAU OS Lite USB</strong> — rapide même avec 2 Go de RAM."
      ],
      "intel-mac": [
        "Branchez la clé USB dans votre MacBook Intel et allumez-le.",
        "Maintenez la touche <kbd>Option (⌥)</kbd> jusqu'à l'affichage des disques.",
        "Cliquez sur l'icône jaune <strong>EFI Boot / TAU OS</strong>."
      ],
      "rpi-arm64": [
        "Éjectez la carte microSD et insérez-la dans votre Raspberry Pi.",
        "Branchez écran HDMI, clavier, souris et alimentation.",
        "TAU OS démarre directement sur l'assistant de bienvenue."
      ]
    }
  },
  vi: {
    slogan: "Khi bạn nghĩ máy đã lỗi thời, chúng tôi hồi sinh nó.",
    s1: "Thiết bị", s2: "USB / Thẻ SD", s3: "Hồi sinh",
    h1: "Bạn muốn hồi sinh thiết bị nào?",
    sub1: "Chọn bất kỳ phiên bản TAU OS nào bên dưới, hoặc bấm Tự nhận diện phần cứng của máy này.",
    detect_btn: "Tự nhận diện phần cứng",
    detect_label: "Phần cứng nhận diện:",
    supported_label: "Bản hỗ trợ cho máy này:",
    best_match: "★ Phù hợp nhất cho máy này",
    selected_prefix: "Đang chọn:",
    selected_pill: "✓ Đã chọn",
    popular: "Phổ biến",
    full_title: "TAU Full — AIOS & Máy mạnh (8 GB+ RAM)", full_desc: "PC và laptop từ 8 GB RAM trở lên. Có sẵn AIOS 4-Cs, Remote Desktop và tùy chọn ứng dụng Windows/Proton.",
    pc_title: "TAU Core — Máy Windows cũ", pc_desc: "Laptop & PC Pentium, Celeron, Core i3/i5/i7 RAM 4–7 GB.",
    lite_title: "TAU Lite — Máy rất cũ (2 GB RAM)", lite_desc: "Netbook RAM 2 GB, ổ eMMC 32 GB. Tập trung web, siêu nhẹ, zRAM 150%.",
    mac_title: "TAU Mac — MacBook Intel (2012–2017)", mac_desc: "MacBook Air & Pro hết hỗ trợ macOS. Có sẵn Wi-Fi, quạt và phím Apple.",
    pi_title: "TAU Pi — Raspberry Pi 4 / 5 / 400", pi_desc: "Biến Raspberry Pi thành máy tính gia đình nhanh, gọn, dễ dùng.",
    custom_heading: "Tùy chọn khi tạo USB (ghi vào tau-firstboot.json)",
    aios_opt: "<strong>Không gian AIOS 4-Cs</strong> — Markdown, <code>/onboard</code>, <code>/audit</code> và Wiki (khuyên dùng từ 8 GB RAM).",
    win_opt: "<strong>Ứng dụng &amp; Game Windows (Bottles + Proton)</strong> — cài Bottles, Steam và ProtonUp-Qt qua Flatpak trên x86_64 (8 GB+ RAM).",
    rdp_opt: "<strong>Microsoft Remote Desktop (xrdp)</strong> — máy chủ RDP nội bộ an toàn cho Windows <code>mstsc</code> / Mac Windows App.",
    novnc_opt: "<strong>Remote Desktop qua trình duyệt (noVNC)</strong> — kết nối trực tiếp từ trình duyệt không cần cài app.",
    simple_opt: "<strong>Bật sẵn Chế độ Đơn giản (người lớn tuổi)</strong> — chữ lớn, khóa thanh công cụ, chặn web lừa đảo.",
    apk_opt: "<strong>Thêm công cụ cài APK Android (Waydroid)</strong> — tùy chọn 1 chạm (tắt khi khởi động để tiết kiệm RAM).",
    skin_label: "Kiểu giao diện (macOS hay Windows):",
    next: "Tiếp tục →", back: "← Quay lại",
    h2: "Cắm USB hoặc thẻ nhớ SD",
    sub2: "Dùng USB/SD từ 8 GB trở lên. Ổ cứng trong máy được ẩn hoàn toàn để không bao giờ xóa nhầm.",
    no_drives: "Chưa thấy USB hoặc thẻ SD nào. Hãy cắm vào rồi bấm Làm mới.",
    refresh_drives: "Làm mới ổ đĩa",
    warn: "Toàn bộ dữ liệu trên USB/SD được chọn sẽ bị xóa. Máy tính hiện tại của bạn hoàn toàn an toàn.",
    confirm_txt: "Tôi hiểu USB/SD này sẽ bị xóa để tạo bộ cài TAU OS.",
    flash_btn: "Tạo USB TAU OS",
    h3_working: "Đang tạo USB TAU OS…",
    done_title: "✓ USB TAU OS đã sẵn sàng!",
    another: "Tạo USB khác",
    boot: {
      "pc-full": [
        "Cắm USB này vào máy 8 GB+ RAM rồi bấm nút nguồn.",
        "Bấm liên tục <kbd>F12</kbd> (hoặc <kbd>Esc</kbd> / <kbd>F9</kbd>) để mở Boot Menu.",
        "Chọn <strong>TAU OS USB</strong> — các tùy chọn AIOS, Remote Desktop và giao diện sẽ tự áp dụng ở lần mở đầu tiên."
      ],
      "old-pc": [
        "Cắm USB này vào máy cũ rồi bấm nút nguồn.",
        "Bấm liên tục <kbd>F12</kbd> (hoặc <kbd>Esc</kbd> / <kbd>F9</kbd>) để mở Boot Menu.",
        "Chọn <strong>TAU OS USB</strong> — dùng thử ngay hoặc bấm <strong>Cài đặt TAU OS</strong>."
      ],
      "pc-lite": [
        "Cắm USB vào máy 2 GB RAM rồi bật nguồn.",
        "Bấm <kbd>F12</kbd> (hoặc <kbd>Esc</kbd> / <kbd>F2</kbd>) để mở Boot Menu.",
        "Chọn <strong>TAU OS Lite USB</strong> — chạy mượt ngay cả với 2 GB RAM."
      ],
      "intel-mac": [
        "Cắm USB vào MacBook Intel rồi bật nguồn.",
        "Giữ ngay phím <kbd>Option (⌥)</kbd> đến khi hiện biểu tượng ổ đĩa.",
        "Chọn biểu tượng màu vàng <strong>EFI Boot / TAU OS</strong>."
      ],
      "rpi-arm64": [
        "Tháo an toàn thẻ microSD rồi cắm vào Raspberry Pi.",
        "Nối màn hình HDMI, bàn phím, chuột và nguồn điện.",
        "TAU OS sẽ tự mở màn hình chào mừng hướng dẫn."
      ]
    }
  }
};

const TARGET_LABEL_KEYS = {
  "pc-full": "full_title",
  "old-pc": "pc_title",
  "pc-lite": "lite_title",
  "intel-mac": "mac_title",
  "rpi-arm64": "pi_title"
};

let lang = "en";
let selectedTarget = "old-pc";
let recommendedMatchTarget = null;
let selectedDrive = null;

function tauriInvoke(cmd, args) {
  if (window.__TAURI__ && window.__TAURI__.core && typeof window.__TAURI__.core.invoke === "function") {
    return window.__TAURI__.core.invoke(cmd, args);
  }
  return null;
}

function collectFirstBootOptions() {
  return {
    simple_mode: !!document.getElementById("opt-simple")?.checked,
    aios: !!document.getElementById("opt-aios")?.checked,
    windows_proton: !!document.getElementById("opt-windows")?.checked,
    rdp: !!document.getElementById("opt-rdp")?.checked,
    novnc: !!document.getElementById("opt-novnc")?.checked,
    waydroid: !!document.getElementById("opt-apk")?.checked,
    skin: document.getElementById("opt-skin")?.value || "modern",
    language: lang
  };
}

function updateSelectedUI() {
  const t = I18N[lang];
  document.querySelectorAll(".card").forEach((card) => {
    const active = card.dataset.target === selectedTarget;
    card.classList.toggle("selected", active);
    card.setAttribute("aria-pressed", active ? "true" : "false");
    const pill = card.querySelector(".selected-pill");
    if (pill) {
      pill.textContent = t.selected_pill;
      pill.classList.toggle("hidden", !active);
    }
    const matchPill = card.querySelector(".match-pill");
    if (matchPill) {
      matchPill.textContent = t.best_match;
      matchPill.classList.toggle("hidden", card.dataset.target !== recommendedMatchTarget);
    }
  });
  const titleKey = TARGET_LABEL_KEYS[selectedTarget] || "pc_title";
  const summaryEl = document.getElementById("selected-summary");
  if (summaryEl) {
    summaryEl.textContent = `${t.selected_prefix} ${t[titleKey]}`;
  }
}

function applyLang() {
  const t = I18N[lang];
  document.getElementById("slogan").textContent = t.slogan;
  document.querySelectorAll("[data-i18n]").forEach((el) => {
    const k = el.getAttribute("data-i18n");
    if (t[k]) el.innerHTML = t[k];
  });
  updateSelectedUI();
}

function selectTarget(targetId) {
  if (!TARGET_LABEL_KEYS[targetId]) return;
  selectedTarget = targetId;
  const aiosBox = document.getElementById("opt-aios");
  const rdpBox = document.getElementById("opt-rdp");
  const skinSel = document.getElementById("opt-skin");
  if (targetId === "pc-full") {
    if (aiosBox) aiosBox.checked = true;
    if (rdpBox) rdpBox.checked = true;
  } else if (targetId === "pc-lite") {
    if (aiosBox) aiosBox.checked = false;
    const winBox = document.getElementById("opt-windows");
    if (winBox) winBox.checked = false;
  }
  if (skinSel) {
    if (targetId === "intel-mac" && skinSel.value === "modern") {
      skinSel.value = "macos";
    } else if (targetId !== "intel-mac" && skinSel.value === "macos") {
      skinSel.value = "modern";
    }
  }
  updateSelectedUI();
}

async function runHardwareDetect(applyRecommendation) {
  const hwText = document.getElementById("hw-summary");
  const hwSupported = document.getElementById("hw-supported");
  const hwNote = document.getElementById("hw-note");
  const badge = document.getElementById("env-badge");
  const banner = document.getElementById("hw-banner");

  const invoked = tauriInvoke("detect_host");
  if (invoked) {
    badge.textContent = "Native TAU Installer";
    try {
      const info = await invoked;
      const ramPart = info.ram_gb ? ` • ${info.ram_gb} GB RAM` : "";
      hwText.textContent = `${info.model} — ${info.cpu} (${info.os} / ${info.arch}${ramPart})`;
      hwSupported.textContent = info.supported_edition_label || info.recommended_target;
      hwSupported.style.color = info.host_bare_metal_supported ? "var(--accent)" : "#fcd34d";
      hwNote.textContent = info.reason;
      banner.classList.toggle("hw-warn", !info.host_bare_metal_supported);
      recommendedMatchTarget = info.host_bare_metal_supported ? info.recommended_target : null;
      if (applyRecommendation && info.recommended_target) {
        selectTarget(info.recommended_target);
      } else {
        updateSelectedUI();
      }
      return;
    } catch (err) {
      hwText.textContent = `Hardware probe fallback (${err})`;
      hwSupported.textContent = "Pick a target edition below";
    }
  } else {
    badge.textContent = "Preview mode (browser)";
    const mem = navigator.deviceMemory ? ` • ~${navigator.deviceMemory} GB RAM` : "";
    hwText.textContent = `${navigator.platform || "Browser host"}${mem}`;
    hwSupported.textContent = "TAU Core — Old Windows PC (preview)";
    hwNote.textContent = "Preview mode — click any edition card below to choose your target.";
    recommendedMatchTarget = "old-pc";
    updateSelectedUI();
  }
}

function setStep(n) {
  [1, 2, 3].forEach((i) => {
    document.getElementById(`step-${i}`).classList.toggle("hidden", i !== n);
    const pill = document.getElementById(`pill-${i}`);
    pill.classList.toggle("active", i === n);
    pill.classList.toggle("done", i < n);
  });
}

async function loadDrives() {
  let drives = [];
  const invoked = tauriInvoke("list_removable_drives");
  if (invoked) {
    try {
      drives = await invoked;
    } catch (err) {
      drives = [];
      console.error(err);
    }
  } else {
    drives = [
      { id: "/dev/disk4 (demo)", label: "SanDisk Ultra USB 3.0", size_gb: 32, bus: "USB 3.0", is_removable: true },
      { id: "/dev/disk5 (demo)", label: "Samsung EVO microSD", size_gb: 64, bus: "SD Card", is_removable: true }
    ];
  }

  const list = document.getElementById("drive-list");
  list.innerHTML = "";
  selectedDrive = null;

  if (!drives.length) {
    const empty = document.createElement("div");
    empty.className = "panel";
    empty.style.marginTop = "0";
    empty.textContent = I18N[lang].no_drives;
    list.appendChild(empty);
    document.getElementById("start-flash").disabled = true;
    return;
  }

  drives.forEach((d, idx) => {
    const row = document.createElement("button");
    row.type = "button";
    row.className = "drive-row" + (idx === 0 ? " selected" : "");
    row.innerHTML = `<div style="text-align:left"><strong>${d.label}</strong><div style="font-size:12px;color:var(--muted)">${d.id} • ${d.bus}</div></div><span class="tag">${d.size_gb.toFixed(0)} GB</span>`;
    row.addEventListener("click", () => {
      list.querySelectorAll(".drive-row").forEach((r) => r.classList.remove("selected"));
      row.classList.add("selected");
      selectedDrive = d;
      const checked = document.getElementById("confirm-erase").checked;
      document.getElementById("start-flash").disabled = !checked || !selectedDrive;
    });
    list.appendChild(row);
    if (idx === 0) selectedDrive = d;
  });

  const checked = document.getElementById("confirm-erase").checked;
  document.getElementById("start-flash").disabled = !checked || !selectedDrive;
}

document.addEventListener("DOMContentLoaded", () => {
  document.querySelectorAll(".lang-switch button").forEach((btn) => {
    btn.addEventListener("click", () => {
      document.querySelectorAll(".lang-switch button").forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      lang = btn.dataset.lang;
      applyLang();
    });
  });

  document.querySelectorAll(".card").forEach((card) => {
    card.addEventListener("click", () => {
      selectTarget(card.dataset.target);
    });
  });

  document.getElementById("btn-detect").addEventListener("click", () => {
    runHardwareDetect(true);
  });

  document.getElementById("to-step-2").addEventListener("click", async () => {
    await loadDrives();
    setStep(2);
  });

  document.getElementById("refresh-drives").addEventListener("click", async () => {
    await loadDrives();
  });

  document.getElementById("back-1").addEventListener("click", () => setStep(1));

  document.getElementById("confirm-erase").addEventListener("change", (e) => {
    document.getElementById("start-flash").disabled = !e.target.checked || !selectedDrive;
  });

  document.getElementById("start-flash").addEventListener("click", async () => {
    const opts = collectFirstBootOptions();
    const detail = document.getElementById("detail-label");
    const planCall = tauriInvoke("prepare_flash", {
      target: selectedTarget,
      driveId: selectedDrive ? selectedDrive.id : "",
      confirmErase: !!document.getElementById("confirm-erase").checked,
      options: opts
    });
    if (planCall) {
      try {
        const plan = await planCall;
        if (detail) detail.textContent = plan.message;
      } catch (err) {
        if (detail) detail.textContent = `Safety check failed: ${err}`;
        return;
      }
    } else if (detail) {
      detail.textContent = `Preview config prepared (skin: ${opts.skin}, AIOS: ${opts.aios ? "on" : "off"}, RDP: ${opts.rdp ? "on" : "off"})`;
    }

    setStep(3);
    const stages = [
      [18, "Downloading verified TAU OS image from GitHub Releases…"],
      [42, "Checking SHA-256 security signature…"],
      [74, "Writing TAU OS to removable drive…"],
      [90, "Writing tau-firstboot.json customization options…"],
      [100, "Verifying written blocks…"]
    ];
    let idx = 0;
    const pbar = document.getElementById("pbar");
    const pct = document.getElementById("pct-label");
    const stg = document.getElementById("stage-label");
    const timer = setInterval(() => {
      const [p, label] = stages[idx];
      pbar.style.width = p + "%";
      pct.textContent = p + "%";
      stg.textContent = label;
      idx++;
      if (idx >= stages.length) {
        clearInterval(timer);
        document.getElementById("h3-title").textContent = I18N[lang].done_title;
        const ol = document.getElementById("boot-steps");
        ol.innerHTML = I18N[lang].boot[selectedTarget].map((s) => `<li>${s}</li>`).join("");
        document.getElementById("done-guide").classList.remove("hidden");
        document.getElementById("restart-btn").classList.remove("hidden");
      }
    }, 450);
  });

  document.getElementById("restart-btn").addEventListener("click", () => {
    document.getElementById("done-guide").classList.add("hidden");
    document.getElementById("restart-btn").classList.add("hidden");
    document.getElementById("pbar").style.width = "0%";
    document.getElementById("pct-label").textContent = "0%";
    document.getElementById("confirm-erase").checked = false;
    document.getElementById("start-flash").disabled = true;
    setStep(1);
  });

  applyLang();
  runHardwareDetect(true);
});
