<div align="center">

# AnyBind

**Tiện ích remap chuột & bàn phím gọn nhẹ, không cần driver hãng cho Windows 10/11 — hỗ trợ tổ hợp nhiều bước (chording), macro, Raw HID và DPI phần mềm.**

[English](../README.md) | **Tiếng Việt**

[![Latest Release](https://img.shields.io/github/v/release/SpacerZ/AnyBind?style=flat-square&color=indigo)](https://github.com/SpacerZ/AnyBind/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/SpacerZ/AnyBind/total?style=flat-square&color=emerald)](https://github.com/SpacerZ/AnyBind/releases)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11%20(x64)-blue?style=flat-square)](https://github.com/SpacerZ/AnyBind/releases/latest)
[![Build & Release](https://img.shields.io/github/actions/workflow/status/SpacerZ/AnyBind/release.yml?branch=master&style=flat-square)](https://github.com/SpacerZ/AnyBind/actions)
[![License: MIT](https://img.shields.io/badge/license-MIT-green?style=flat-square)](../LICENSE)

<br />

![Giao diện chính AnyBind](images/screenshot-vi.png)

</div>

---

## Tải về & Cài đặt

Tải phiên bản Windows (x64) mới nhất tại **[GitHub Releases](https://github.com/SpacerZ/AnyBind/releases/latest)**:

| Gói tải | Phù hợp với | Tự động cập nhật |
| --- | --- | --- |
| **`AnyBind_<ver>_x64-setup.exe`** *(Khuyên dùng)* | Cài đặt sử dụng hằng ngày (NSIS) | Có — cập nhật 1-click kèm chữ ký Ed25519 ngay trong app |
| **`AnyBind_<ver>_x64_portable.exe`** | Chạy ngay không cần cài đặt | Thông báo & mở trang Releases khi có bản mới |
| **`AnyBind_<ver>_x64_en-US.msi`** | Cài đặt chuẩn Windows Installer (MSI) | Thông báo & mở trang Releases khi có bản mới |

---

## Vì sao chọn AnyBind?

Nhiều mẫu chuột/phím yêu cầu cài bộ phần mềm hãng rất nặng (như Logitech G HUB, Razer Synapse) chỉ để gán vài nút phụ hoặc phím tắt. **AnyBind** thay thế bằng engine native viết bằng Rust gọn nhẹ:

- **Siêu nhẹ khi chạy nền**: Khi đóng cửa sổ về System Tray, WebView2 được hủy hoàn toàn — AnyBind chỉ chiếm khoảng **~5–12 MB RAM** và không chạy timer nền khi rảnh.
- **Không cần driver hãng**: Hoạt động với mọi chuột và bàn phím chuẩn, đồng thời hỗ trợ **Raw HID** để học các nút phụ trên chuột nhiều nút (ví dụ G502).
- **Tổ hợp nhiều bước (Multi-step Combo)**: Nhấn giữ 1 hoặc nhiều nút rồi nhấn thêm nút cuối (ví dụ: `Right Click + Left Click → PrintScreen`, `Mouse X1 + Left Click → Ctrl + C`), tùy chỉnh được ngưỡng kéo (`dragThresholdPx`) và thời gian chờ (`holdTimeoutMs`) để không làm hỏng thao tác click/kéo chuột bình thường.

## Tính năng chính

- **Remap Chuột & Bàn phím**: Ánh xạ nút chuột (`Left`, `Right`, `Middle`, `X1`, `X2`), cuộn 4 hướng, và phím bàn phím (kể cả `F13–F24`) sang thao tác chuột, phím đơn, tổ hợp phím, Multimedia, hành động hệ thống, Macro, hoặc `Disable`.
- **Phím tắt thường dùng (Common Shortcuts)**: Tích hợp sẵn 3 nhóm phím tắt hay dùng (**Editing & Clipboard**: `Copy`, `Paste`, `Paste Plain Text`, `Undo`, `Clipboard History`...; **Browser & Tabs**; **Window & OS**), hoặc tự ghi nhận tổ hợp `Key chord` tùy ý.
- **Nhận diện nút lạ (Raw HID Learn Mode)**: Dùng Windows Raw Input (`WM_INPUT` + `HidP_GetUsagesEx`) để học các nút phụ ngoài 5 nút chuột chuẩn.
- **Macro**: Ghi trực tiếp hoặc chỉnh sửa từng bước nhấn/nhả phím, chuột và độ trễ (ms); hỗ trợ 3 chế độ `Once`, `WhileHeld`, `Toggle`.
- **Quy tắc theo từng ứng dụng (Per-App)**: Tự động tạm dừng hoặc chuyển sang Profile riêng theo ứng dụng đang mở (`SetWinEventHook`, không polling).
- **DPI phần mềm & DPI Shift**: Cấu hình các mức tốc độ con trỏ (`1..=20`) và giảm tốc độ tạm thời khi giữ nút; tự động khôi phục tốc độ gốc của Windows khi tạm dừng, khóa màn hình hoặc thoát.
- **Đồng bộ chọn lọc (Export / Import)**: Xuất và nhập theo từng nhóm (`Mouse`, `Keyboard`, `Combo`, `Macros`, `Per-App`, `General & DPI`) ra tệp JSON với chế độ `Merge` / `Overwrite` và xem trước thay đổi.
- **Tự động cập nhật**: Tự kiểm tra khi mở app và từ thanh tiêu đề; hỗ trợ tải & cài đặt 1-click có xác thực chữ ký **Ed25519** cho bản NSIS.
- **Giao diện hiện đại**: Hỗ trợ Dark / Light / System theme, song ngữ Việt / Anh (nhãn phần cứng & Output giữ chuẩn tiếng Anh như `PrintScreen`, `Backspace`, `Left Click`, `Play/Pause`, `Disable`).

## An toàn & Bảo vệ người dùng

- **Phím khẩn cấp cố định (`Ctrl + Alt + Shift + Pause`)**: Kiểm tra trước mọi quy tắc và không bao giờ bị remap; bấm bất kỳ lúc nào để tắt ngay `globalEnabled`, nhả toàn bộ phím/nút đang giữ và khôi phục tốc độ chuột.
- **Tự động bỏ qua khi đang mở AnyBind**: Khi cửa sổ AnyBind đang focus (và không ở chế độ Lắng nghe), hook tự tạm nghỉ để tránh tự khóa chuột/phím lúc cấu hình.
- **Chặn vô hiệu hóa `Left Click` đơn lẻ**: Ngăn tạo hoặc bật quy tắc khóa mất chuột trái cơ bản.
- **Bảo mật khi Import**: Tùy chọn `allowAppLaunch` mặc định **tắt (`false`)**; mọi quy tắc `LaunchApp` / `WebLink` / `Email` khi Import đều bị ép `enabled = false` và cảnh báo trong màn hình xem trước.
- **Sao lưu cấu hình lỗi**: Nếu `%APPDATA%\AnyBind\config.json` bị hỏng JSON, ứng dụng tự sao lưu thành `config.json.corrupt.<timestamp>.bak` trước khi tạo mới.

## Hướng dẫn nhanh

1. Tải và cài **`AnyBind_<ver>_x64-setup.exe`** (hoặc chạy ngay `_portable.exe`).
2. Bấm **Thêm quy tắc** → dùng **Lắng nghe** (hoặc **Học Raw HID**) để bắt nút đầu vào, hoặc bấm **Thêm bước giữ** để tạo tổ hợp nhiều nút.
3. Chọn đầu ra trong **Common Shortcuts**, **Mouse Actions**, **Keyboard Remap**, **Multimedia**, **Macro**, hoặc **Shortcut** rồi bấm **Lưu**.
4. Đóng cửa sổ bất kỳ lúc nào — AnyBind vẫn chạy ngầm nhẹ nhàng ở System Tray.

## Giới hạn đã biết

- **UIPI / Cửa sổ quyền Administrator**: Windows chặn ứng dụng quyền thường gửi phím/chuột vào cửa sổ đang chạy với quyền Admin. Cần bấm **Mở lại với quyền quản trị** ở góc dưới bên trái nếu muốn remap hoạt động trong các ứng dụng elevated.
- **UAC / Secure Desktop**: Vì lý do bảo mật của Windows, low-level hook không chạy trên màn hình UAC hoặc màn hình khóa.
- **Nút lưu trong Onboard Memory của chuột**: Một số nút đặc biệt nếu bị firmware chuột xử lý nội bộ không gửi tín hiệu HID/OS ra Windows thì phần mềm sẽ không nhận diện được.
- **Game toàn màn hình / Anti-cheat**: Một số hệ thống anti-cheat nhân (kernel-level) có thể chặn sự kiện giả lập từ `SendInput` hoặc `WH_KEYBOARD_LL` / `WH_MOUSE_LL`.
- **DPI phần mềm**: Thay đổi tốc độ con trỏ Windows (`SPI_SETMOUSESPEED`); DPI phần cứng cảm biến chuột vẫn do phần cứng hoặc phần mềm hãng quản lý.

## Phát triển & Build Release

Phát triển bằng **Rust + Tauri v2 + React 19 + shadcn v4 (`base-nova`, `@base-ui/react`) + Tailwind CSS v4**.

Yêu cầu trên Windows: Rust (MSVC toolchain), Visual Studio C++ Build Tools + Windows SDK, Node.js 22+, và WebView2 Runtime.

```powershell
npm ci
npm run tauri dev
```

Chạy unit test lõi Rust và kiểm tra TypeScript / build frontend:

```powershell
cargo test --manifest-path src-tauri/Cargo.toml
npm run build
```

Build bản Release (`.exe` & installer tại `src-tauri/target/release/bundle/`):

```powershell
npx tauri build --ignore-version-mismatches
```

File cấu hình người dùng được lưu tại `%APPDATA%\AnyBind\config.json`. Xem thêm thiết kế chi tiết tại [ARCHITECTURE.md](ARCHITECTURE.md).

## Giấy phép

Phát hành theo giấy phép [MIT License](../LICENSE).
