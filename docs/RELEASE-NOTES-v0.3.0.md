# RAMMap RS v0.3.0

**Tác giả:** Tài Tăng — Copyright © 2026.

Bản phát hành chính thức đầu tiên. Ứng dụng giám sát bộ nhớ Windows viết bằng Rust, giao diện Win32 tự vẽ bằng GDI/GDI+, hỗ trợ song ngữ Tiếng Việt/English.

## Tải và cài đặt

- **Khuyến nghị:** tải `RAMMapRS-0.3.0-x64.msi` rồi chạy bằng quyền Administrator. Bộ cài x64, cài vào Program Files và tạo shortcut Start Menu.
- Hoặc tải `rammap-rs.exe` để chạy portable (không cần cài đặt).
- `RAMMapRS-0.3.0-x64-portable.zip`: gồm `rammap-rs.exe`, `rammap-cli.exe` và `README.txt`.
- **Xem giao diện trước khi tải:** https://taitang7711.github.io/rammap-rs/ — ảnh chụp thật trong `shots/`.
- Checksum đầy đủ 4 asset: `SHA256SUMS-v0.3.0.txt`.
- Yêu cầu Windows x64. Một số lệnh Empty cần quyền Administrator.

## Tính năng nổi bật

- 7 màn hình: Overview, Processes, Priority summary, Physical pages, Physical ranges, File summary, Details.
- Refresh thủ công (F5) và tự động 1–300 giây; tạm dừng khi ẩn cửa sổ.
- 4 lệnh Empty thật qua `NtSetSystemInformation`: Empty Working Sets, Flush Modified Page List, Purge Standby List, Purge Priority 0 Standby List.
- Lập lịch Empty: mặc định bật, cứ 30 phút/lần, lệnh `et`; đổi chu kỳ và tổ hợp lệnh trong Settings → Schedule.
- Snapshot `.rmp` XML riêng; lưu/mở qua GUI hoặc CLI.
- Dark/Light, bảng màu tuỳ chỉnh, song ngữ EN/VI (mặc định Tiếng Việt), lưu cấu hình khi thoát.
- Khởi động cùng Windows, chạy minimize, thu nhỏ xuống system tray, icon 16→256 px nhúng trong exe.

## Kiểm chứng

- `cargo test --release --test functional_tests`: **12/12 PASS**.
- `rammap-cli selftest`: **34/34 PASS** (`SELFTEST: ALL PASS`).
- `rammap-rs.exe --gui-selftest`: **38/38 PASS**, exit code 0.
- MSI: WiX 5.0.2 build exit 0; admin-extract trích exe khớp SHA-256; Manufacturer = `Tài Tăng`.
- Báo cáo đầy đủ: `docs/FINAL-EVIDENCE.md` (25 vòng test, 32 dòng chức năng/minh chứng).

## Giới hạn

Physical pages/ranges là số tổng hợp; File summary chỉ nhận diện driver FileInfo; `.rmp` không tương thích nhị phân với RAMMap của Sysinternals; CLI in tiếng Anh (chỉ GUI song ngữ); lịch Empty chỉ chạy khi ứng dụng đang mở, kể cả ẩn tray.

## Mã nguồn

https://github.com/taitang7711/rammap-rs — MIT License.
