# RAMMap RS

Ứng dụng Win32 native viết bằng Rust, tự vẽ giao diện bằng GDI/GDI+ và đọc số liệu bộ nhớ qua API Windows. Đây là bản rewrite độc lập, **không phải** sản phẩm của Sysinternals và không đi kèm driver FileInfo của Microsoft.

**Tác giả:** Tài Tăng (Copyright © 2026).

English: a native Windows memory monitor in Rust with a custom-drawn Win32/GDI+ UI, bilingual EN/VI interface, scheduled cache Empty, tray mode and an MSI installer.

## Tính năng chính

- 7 màn hình: Overview, Processes, Priority summary, Physical pages, Physical ranges, File summary, Details.
- Refresh thủ công (F5) và tự động theo chu kỳ 1–300 giây; có thể tạm dừng khi ẩn cửa sổ.
- 4 lệnh Empty thật qua `NtSetSystemInformation` class 80: `ew`, `em`, `et`, `e0` (cần Administrator).
- Lập lịch Empty: mặc định bật, mỗi 30 phút, lệnh `et`; cấu hình được chu kỳ và tổ hợp lệnh trong Settings → Schedule.
- Snapshot `.rmp` dạng XML riêng: lưu/mở qua CLI hoặc hộp thoại.
- Dark/Light, song ngữ **Tiếng Việt / English** (mặc định Tiếng Việt), bảng màu tuỳ chỉnh.
- Lưu toàn bộ cấu hình trong `HKCU\Software\RamMapRs` khi đóng ứng dụng.
- Khởi động cùng Windows (HKCU Run), chế độ `--minimized`, thu nhỏ xuống system tray.
- Icon 9 kích thước 16→256 px, nhúng vào exe qua windres.

## Build

Yêu cầu: Windows x64, Rust toolchain GNU, MinGW-w64 (có `windres`). WiX 5 chỉ cần khi đóng gói MSI.

```powershell
$env:PATH = "C:\Program Files\Rust stable GNU 1.100\bin;G:\Code\NghienCuu\RAMMap-RE-Analysis\toolchain\mingw\mingw64\bin;$env:PATH"
cargo build --release --bins
cargo test --release --test functional_tests
```

Chạy nhanh:

```powershell
.\target\release\rammap-rs.exe
.\target\release\rammap-rs.exe --minimized
.\target\release\rammap-cli.exe selftest
.\target\release\rammap-cli.exe config
.\target\release\rammap-rs.exe --gui-selftest docs\gui-selftest-030.txt
```

Đóng gói MSI (WiX 5):

```powershell
wix build installer\Product.wxs `
  -d ExePath=target\release\rammap-rs.exe `
  -d IconPath=assets\rammap.ico `
  -o RAMMapRS-0.3.0-x64.msi
```

## Cấu hình

Khoá registry `HKCU\Software\RamMapRs`: `AutoRefresh`, `Interval` (giây), `PauseWhenMinimized`, `StartMinimized`, `Autorun`, `Language` (0=EN, 1=VI), `Section`, `SortColumn`, `SortDesc`, `WinX/WinY/WinW/WinH`. Lịch Empty dùng `EmptySchedule`, `EmptyIntervalSec` (mặc định 1800), `EmptyKeys` (mặc định `et`). Bảng màu ở `ColorMap`.

## Tài liệu và minh chứng

- `docs/FINAL-EVIDENCE.md` — 25 vòng test, bảng 32 chức năng/minh chứng.
- `docs/REPORT.md` — báo cáo reverse-engineering RAMMap v1.63.
- `docs/EVIDENCE-*-030.txt`, `docs/gui-selftest-030.txt` — log kiểm thử thật.
- `shots/` — ảnh giao diện 1180×780 (VI/EN, drawer, schedule, dark/light), ảnh đối chiếu `compare.png`.
- `assets/icon-preview.png` — thang icon 16→256 px.

## Giới hạn

Physical pages/ranges là số tổng hợp; File summary chỉ nhận diện driver FileInfo; snapshot `.rmp` không tương thích nhị phân với RAMMap gốc; CLI in tiếng Anh (chỉ GUI song ngữ); lịch Empty chỉ chạy khi ứng dụng đang mở (kể cả ẩn tray).

## License

MIT — xem `LICENSE`.
