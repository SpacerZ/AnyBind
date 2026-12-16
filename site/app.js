(function () {
  var REPO = "SpacerZ/AnyBind";
  var FALLBACK_URL = "https://github.com/" + REPO + "/releases/latest";

  var i18n = {
    en: {
      navFeatures: "Features",
      navDownload: "Download",
      navSafety: "Safety",
      heroTitle: "Driverless mouse & keyboard remapping, built to stay light.",
      heroLead: "Replace bloated vendor software with a fast native Rust engine. Create multi-step chords, macros, per-app profiles and Raw HID bindings while idling at ~5–12 MB RAM in the System Tray.",
      downloadInstaller: "Download Installer",
      downloadPortable: "Portable (.exe)",
      metaRam: "~5–12 MB tray RAM",
      metaSigned: "Ed25519 signed auto-update",
      metaOpen: "100% open source",
      featuresTitle: "Everything you need, zero background bloat",
      featuresLead: "Closing Settings destroys the WebView2 UI completely. Only the native low-level hook engine stays in memory.",
      f1Title: "Multi-step Chording",
      f1Body: "Hold one or more buttons and press another (e.g. Right Click + Left Click → PrintScreen) with tunable drag threshold and hold timeout.",
      f2Title: "Common Shortcuts",
      f2Body: "Built-in presets for Editing & Clipboard (Copy, Paste, Paste Plain Text, Undo, Clipboard History), Browser Tabs, and Window Snapping.",
      f3Title: "Raw HID Extra Buttons",
      f3Body: "Capture vendor-specific HID usages on multi-button mice (such as G502) without installing heavy vendor drivers.",
      f4Title: "Macro Sequencer",
      f4Body: "Live-record or edit key presses, mouse clicks and delays step by step, then bind in Once, WhileHeld, or Toggle mode.",
      f5Title: "Per-App Profiles & DPI",
      f5Body: "Switch profiles or pause remapping automatically per foreground app via SetWinEventHook, with software DPI stages and DPI Shift.",
      f6Title: "Selective Sync & Auto Update",
      f6Body: "Export and import specific rule groups with Merge/Overwrite preview, plus 1-click Ed25519-verified updates from GitHub Releases.",
      dlTitle: "Choose your Windows build",
      dlLead: "All binaries are built directly from public source via GitHub Actions.",
      pkgSetupTitle: "Installer (.exe)",
      recommended: "Recommended",
      pkgSetupDesc: "Standard NSIS Windows installer with 1-click Ed25519-signed auto-updates inside the app.",
      pkgPortableTitle: "Portable (.exe)",
      pkgPortableDesc: "Single standalone executable. Run immediately from any folder or USB drive without installing.",
      pkgMsiTitle: "MSI Package (.msi)",
      pkgMsiDesc: "Windows Installer package suitable for managed deployments and silent enterprise rollouts.",
      downloadBtn: "Download",
      safetyTitle: "Built-in Safety & Fail-safes",
      s1: "<strong>Emergency Panic Hotkey:</strong> Press <code>Ctrl + Alt + Shift + Pause</code> anytime to disable remapping, release held inputs, and restore pointer speed.",
      s2: "<strong>Self-window Bypass:</strong> Hooks pause automatically while AnyBind is focused so you never lock yourself out while editing rules.",
      s3: "<strong>Left Click Guard:</strong> Prevents standalone <code>Left Click → Disable</code> bindings.",
      s4: "<strong>Import Sandboxing:</strong> External app/link/email actions start disabled on import and require explicit opt-in.",
      limitsTitle: "Known Windows Limitations",
      l1: "<strong>UIPI / Elevated Apps:</strong> Standard-user hooks cannot inject input into Admin windows; use <em>Relaunch as Admin</em> when needed.",
      l2: "<strong>Secure Desktop / UAC:</strong> Windows blocks user-mode hooks on UAC prompts and the lock screen.",
      l3: "<strong>Onboard Mouse Memory:</strong> Buttons handled purely inside mouse firmware without sending OS/HID events cannot be captured.",
      l4: "<strong>Kernel Anti-cheat:</strong> Protected fullscreen games may block user-mode <code>SendInput</code> or hooks.",
      footerReleases: "Releases",
      footerArch: "Architecture",
      footerIssues: "Report Issue"
    },
    vi: {
      navFeatures: "Tính năng",
      navDownload: "Tải về",
      navSafety: "An toàn",
      heroTitle: "Remap chuột & bàn phím không cần driver hãng, siêu nhẹ.",
      heroLead: "Thay thế bộ phần mềm hãng nặng nề bằng engine Rust native tốc độ cao. Hỗ trợ tổ hợp nhiều bước, macro, cấu hình theo ứng dụng và học nút Raw HID — chạy nền ở khay hệ thống chỉ ~5–12 MB RAM.",
      downloadInstaller: "Tải bộ cài đặt",
      downloadPortable: "Bản Portable (.exe)",
      metaRam: "~5–12 MB RAM nền",
      metaSigned: "Auto-update ký số Ed25519",
      metaOpen: "100% mã nguồn mở",
      featuresTitle: "Đầy đủ sức mạnh, tối ưu tài nguyên tối đa",
      featuresLead: "Khi đóng cửa sổ Cài đặt, WebView2 được hủy hoàn toàn. Chỉ engine hook native ở lại trong bộ nhớ.",
      f1Title: "Tổ hợp nhiều bước",
      f1Body: "Nhấn giữ một hoặc nhiều nút rồi nhấn thêm nút cuối (ví dụ Chuột phải + Chuột trái → PrintScreen), tùy chỉnh được ngưỡng kéo và thời gian chờ.",
      f2Title: "Phím tắt thường dùng",
      f2Body: "Tích hợp sẵn nhóm Editing & Clipboard (Copy, Paste, Paste Plain Text, Undo, Clipboard History), Browser Tabs và Window Snapping.",
      f3Title: "Học nút lạ Raw HID",
      f3Body: "Nhận diện các nút phụ đặc biệt trên chuột nhiều nút (như Logitech G502) qua Raw Input mà không cần cài driver hãng.",
      f4Title: "Trình tạo Macro",
      f4Body: "Ghi trực tiếp hoặc chỉnh sửa từng bước nhấn/nhả phím, chuột và độ trễ (ms), hỗ trợ phát lại kiểu Once, WhileHeld hoặc Toggle.",
      f5Title: "Theo ứng dụng & DPI",
      f5Body: "Tự động chuyển hồ sơ hoặc tạm dừng theo cửa sổ đang mở bằng SetWinEventHook, kèm các mức DPI phần mềm và DPI Shift.",
      f6Title: "Đồng bộ & Auto Update",
      f6Body: "Xuất/nhập chọn lọc từng nhóm quy tắc có xem trước, cùng cập nhật 1-click xác thực chữ ký Ed25519 từ GitHub Releases.",
      dlTitle: "Chọn gói cài đặt Windows",
      dlLead: "Toàn bộ file phát hành được build trực tiếp từ mã nguồn công khai qua GitHub Actions.",
      pkgSetupTitle: "Bộ cài đặt (.exe)",
      recommended: "Khuyên dùng",
      pkgSetupDesc: "Trình cài đặt NSIS chuẩn Windows, hỗ trợ tự động cập nhật 1-click có xác thực chữ ký số Ed25519.",
      pkgPortableTitle: "Bản Portable (.exe)",
      pkgPortableDesc: "Một file chạy duy nhất. Mở dùng ngay từ bất kỳ thư mục hoặc USB nào mà không cần cài đặt.",
      pkgMsiTitle: "Gói MSI (.msi)",
      pkgMsiDesc: "Gói Windows Installer phù hợp cho triển khai quản trị hệ thống.",
      downloadBtn: "Tải xuống",
      safetyTitle: "An toàn & Bảo vệ người dùng",
      s1: "<strong>Phím khẩn cấp:</strong> Bấm <code>Ctrl + Alt + Shift + Pause</code> bất kỳ lúc nào để tắt ngay remap, nhả mọi phím đang giữ và trả lại tốc độ chuột.",
      s2: "<strong>Tự bỏ qua khi cấu hình:</strong> Hook tự tạm nghỉ khi đang mở cửa sổ AnyBind để bạn không bao giờ tự khóa chuột/phím.",
      s3: "<strong>Bảo vệ chuột trái:</strong> Chặn tạo hoặc bật quy tắc vô hiệu hóa <code>Left Click</code> đơn lẻ.",
      s4: "<strong>An toàn khi Import:</strong> Các hành động mở app/link/email luôn bị ép tắt khi nhập từ file ngoài.",
      limitsTitle: "Giới hạn của Windows",
      l1: "<strong>UIPI / App quyền Admin:</strong> Tiến trình thường không gửi phím vào cửa sổ Admin; hãy dùng nút <em>Mở lại với quyền quản trị</em> khi cần.",
      l2: "<strong>Secure Desktop / UAC:</strong> Windows không cho phép hook chạy trên màn hình UAC hoặc màn hình khóa.",
      l3: "<strong>Bộ nhớ Onboard chuột:</strong> Nút xử lý nội bộ trong firmware chuột không gửi tín hiệu OS/HID sẽ không nhận diện được.",
      l4: "<strong>Game Anti-cheat:</strong> Một số game toàn màn hình có anti-cheat nhân có thể chặn <code>SendInput</code> hoặc hook.",
      footerReleases: "Phiên bản",
      footerArch: "Kiến trúc",
      footerIssues: "Báo lỗi"
    }
  };

  var htmlKeys = { s1: true, s2: true, s3: true, s4: true, l1: true, l2: true, l3: true, l4: true };
  var savedLang = localStorage.getItem("anybind:site-lang");
  var lang = savedLang || ((navigator.language || "").toLowerCase().startsWith("vi") ? "vi" : "en");
  if (lang !== "en" && lang !== "vi") lang = "en";

  function applyLang(next) {
    lang = next;
    localStorage.setItem("anybind:site-lang", lang);
    document.documentElement.lang = lang;

    var dict = i18n[lang];
    document.querySelectorAll("[data-i18n]").forEach(function (el) {
      var key = el.getAttribute("data-i18n");
      if (!dict[key]) return;
      if (htmlKeys[key]) el.innerHTML = dict[key];
      else el.textContent = dict[key];
    });

    var langBtn = document.getElementById("lang-toggle");
    if (langBtn) langBtn.textContent = lang === "en" ? "VI" : "EN";

    var img = document.getElementById("app-screenshot");
    if (img) img.src = lang === "vi" ? "images/screenshot-vi.png" : "images/screenshot-en.png";
  }

  function formatMb(bytes) {
    if (!bytes) return "—";
    return (bytes / (1024 * 1024)).toFixed(1) + " MB";
  }

  function loadLatestRelease() {
    fetch("https://api.github.com/repos/" + REPO + "/releases/latest")
      .then(function (res) { return res.ok ? res.json() : null; })
      .then(function (rel) {
        if (!rel || !rel.tag_name) return;
        var badge = document.getElementById("version-badge");
        if (badge) badge.textContent = rel.tag_name + " · Windows 10/11 (x64) · MIT";

        var assets = Array.isArray(rel.assets) ? rel.assets : [];
        var setup = assets.find(function (a) { return /-setup\.exe$/i.test(a.name); });
        var portable = assets.find(function (a) { return /_portable\.exe$/i.test(a.name); });
        var msi = assets.find(function (a) { return /\.msi$/i.test(a.name); });

        if (setup) {
          document.getElementById("hero-setup-btn").href = setup.browser_download_url;
          document.getElementById("link-setup").href = setup.browser_download_url;
          document.getElementById("size-setup").textContent = formatMb(setup.size);
        }
        if (portable) {
          document.getElementById("hero-portable-btn").href = portable.browser_download_url;
          document.getElementById("link-portable").href = portable.browser_download_url;
          document.getElementById("size-portable").textContent = formatMb(portable.size);
        }
        if (msi) {
          document.getElementById("link-msi").href = msi.browser_download_url;
          document.getElementById("size-msi").textContent = formatMb(msi.size);
        }
      })
      .catch(function () {
        document.getElementById("hero-setup-btn").href = FALLBACK_URL;
      });
  }

  document.getElementById("lang-toggle").addEventListener("click", function () {
    applyLang(lang === "en" ? "vi" : "en");
  });

  document.getElementById("theme-toggle").addEventListener("click", function () {
    var dark = document.documentElement.classList.toggle("dark");
    localStorage.setItem("anybind:site-theme", dark ? "dark" : "light");
  });

  applyLang(lang);
  loadLatestRelease();
})();
