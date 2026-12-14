# AnyBind v1.0.0

> 🌐 **Ngôn ngữ:** [English](../README.md) | **Tiếng Việt**

**AnyBind** là tiện ích nhẹ, không cần cài driver hãng, giúp remap phím và chuột trên Windows 10/11 — được xây dựng bằng **Rust + Tauri v2 + React 19 + shadcn v4 (`base-nova`, `@base-ui/react`) + Tailwind CSS v4**.

## Tính năng chính

- **Remap Chuột & Bàn phím**: Ánh xạ nút chuột (Left, Right, Middle, X1, X2), cuộn 4 hướng, và phím bàn phím (kể cả F13–F24) sang thao tác chuột, phím đơn, tổ hợp phím (`Shortcut`), **Common Shortcuts** (Editing & Clipboard, Browser & Tabs, Window & OS), Multimedia, Macro, hoặc `Disable`.
- **Tổ hợp nhiều bước (Multi-step Combo)**: Hỗ trợ giữ 1 hoặc nhiều nút (`HOLD` + `extra_holds`) rồi nhấn nút cuối (`PRESS`), kèm cấu hình `drag_threshold_px` và `hold_timeout_ms` để không làm hỏng thao tác kéo/click thường.
- **Nhận diện nút lạ (Raw HID Learn Mode)**: Dùng Windows Raw Input (`WM_INPUT` + `HidP_GetUsagesEx`) để học các nút phụ trên chuột nhiều nút (ví dụ G502).
- **Macro**: Ghi/tạo chuỗi phím, nút chuột, độ trễ (`DelayMs`) và gán vào Binding với 3 chế độ `Once`, `WhileHeld`, `Toggle`.
- **DPI phần mềm (Software DPI)**: Cấu hình các mức tốc độ chuột (`1..=20`) và `DPI Shift` khi giữ nút; tự động khôi phục tốc độ chuột gốc của Windows khi tạm dừng, khóa màn hình hoặc thoát.
- **Quy tắc theo từng ứng dụng (Per-App)**: Tự động tắt hoặc chuyển sang Profile riêng theo ứng dụng đang mở (`EVENT_SYSTEM_FOREGROUND`, không polling).
- **Export / Import theo nhóm**: Chọn từng nhóm (`Mouse`, `Keyboard`, `Combo`, `Macros`, `Per-App`, `General/DPI`) với chế độ `Merge` / `Overwrite`, có màn hình xem trước thay đổi trước khi áp dụng.
- **Tối ưu tài nguyên nền**: Khi đóng cửa sổ về System Tray, cửa sổ WebView2 được hủy hoàn toàn để RAM nền chỉ còn khoảng ~5–12 MB; mở lại từ Tray khi cần chỉnh sửa.
- **Giao diện hiện đại**: Hỗ trợ Dark / Light / System theme, song ngữ Việt / Anh (nhãn phần cứng & Output giữ chuẩn tiếng Anh như `PrintScreen`, `Backspace`, `Left Click`, `Play/Pause`, `Disable`).
- **Tự động cập nhật (Auto Update)**: Kiểm tra và tải bản mới từ GitHub Releases — hỗ trợ 1-click tải và cài đặt có xác thực chữ ký số Ed25519 cho bản cài đặt NSIS (`-setup.exe`), hoặc mở trang Releases cho bản Portable và MSI.

## An toàn & Bảo vệ người dùng

- **Phím khẩn cấp cố định (`Ctrl + Alt + Shift + Pause`)**: Không bao giờ bị nuốt hay remap; bấm bất kỳ lúc nào để tắt ngay `global_enabled` và nhả toàn bộ phím/nút đang giữ.
- **Tự động bỏ qua khi đang mở AnyBind**: Khi cửa sổ AnyBind đang focus (và không ở chế độ Listen), hook tự tạm nghỉ để tránh tự khóa chuột/phím khi cấu hình.
- **Chặn vô hiệu hóa `Left Click` đơn lẻ**: Ngăn tạo hoặc bật quy tắc khóa mất chuột trái cơ bản.
- **Bảo mật khi Import**: Tùy chọn `allow_app_launch` mặc định **tắt (`false`)**; mọi quy tắc `LaunchApp` / `WebLink` / `Email` trong file Import đều bị ép `enabled = false` và cảnh báo trong hộp thoại xem trước.
- **Sao lưu cấu hình lỗi**: Nếu `%APPDATA%\AnyBind\config.json` bị hỏng JSON, ứng dụng tự sao lưu thành `config.json.corrupt.<timestamp>.bak` trước khi tạo mới.

## Phát triển, Kiểm thử & Build Release

Yêu cầu trên Windows: **Rust (`rustc` / `cargo`)**, **Node.js / npm**, và **WebView2 Runtime**.

```powershell
# Cài dependencies frontend
npm install

# Chạy chế độ phát triển (dev)
npm run tauri dev

# Chạy unit test lõi Rust
cargo test --manifest-path src-tauri/Cargo.toml

# Kiểm tra TypeScript & build frontend
npm run build

# Build bản Release (.exe & installer)
npx tauri build --ignore-version-mismatches
```

File cấu hình người dùng được lưu tại `%APPDATA%\AnyBind\config.json`.

## Giới hạn đã biết

- **UIPI / Cửa sổ quyền Administrator**: Windows chặn ứng dụng quyền thường gửi phím/chuột vào cửa sổ đang chạy với quyền Admin. Cần bật **Run as Admin** trong Cài đặt nếu muốn remap hoạt động trong các ứng dụng elevated.
- **UAC / Secure Desktop**: Vì lý do bảo mật của Windows, low-level hook không chạy trên màn hình UAC hoặc màn hình khóa.
- **Nút lưu trong Onboard Memory của chuột**: Một số nút đặc biệt (như nút đổi DPI phần cứng) nếu bị firmware chuột giữ nội bộ không gửi tín hiệu HID/OS ra Windows thì phần mềm sẽ không nhận diện được.
- **Game toàn màn hình / Anti-cheat**: Một số hệ thống anti-cheat nhân (kernel-level) có thể chặn sự kiện giả lập từ `SendInput` hoặc `WH_KEYBOARD_LL` / `WH_MOUSE_LL`.
