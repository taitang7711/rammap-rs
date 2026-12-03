# RAMMap RS 0.3.0 — bảng chức năng và minh chứng

Ngày kiểm thử: 2026-12-03 (Asia/Saigon). Máy: Windows x64, ~47,7 GB RAM, quyền Administrator.
Mã nguồn: `G:\Code\NghienCuu\RAMMap-RE-Analysis\rammap-rs`. Binary: `target\release\rammap-rs.exe` (GUI) và `rammap-cli.exe`.

Phiên bản 0.3.0 bổ sung so với 0.2.1: **lưu cấu hình khi thoát ứng dụng**, **giao diện song ngữ Anh/Việt (mặc định Tiếng Việt)**, **ghi tác giả Tài Tăng** trong VERSIONINFO/MSI/footer, và **bộ cài .msi**.

## 1. Kết quả tổng

| Hạng mục | Kết quả |
|---|---|
| Build release | Exit 0; chỉ cảnh báo `non_snake_case` có sẵn ở khai báo FFI |
| `cargo test --release` | **12/12 PASS**, 0 failed |
| `rammap-cli selftest` | **34/34 PASS**, dòng cuối `SELFTEST: ALL PASS` |
| `--gui-selftest` | **38/38 PASS**, exit code 0 |
| Lưu cấu hình khi thoát | Cửa sổ thật nhận `WM_CLOSE` → log `window destroyed; settings persisted`; registry đọc lại đủ giá trị |
| Ngôn ngữ | Mặc định `Language=1` (Tiếng Việt); nút EN/VI ghi `Language=0/1` và đọc lại khi khởi động; 143 điểm gọi `self.tr(en, vi)` |
| Tác giả | Test `t12` PASS: VERSIONINFO trong exe có UTF-16 `Tài Tăng`, `RAMMap RS`, `0.3.0.0` |
| Bộ cài MSI | WiX 5.0.2 build exit 0; admin-extract trích exe **khớp SHA-256**; Manufacturer = `Tài Tăng` |
| Chức năng cũ | Refresh 4/4, lịch Empty 2/2 + tick thật, snapshot 10/10, 4 lệnh Empty `NTSTATUS 0`, autorun đúng (xem evidence 0.2.1) |
| Icon | Nhúng trong exe, log `icon loaded from embedded resource` |

Giao diện **không còn giống RAMMap**: cửa sổ tự vẽ GDI+, nav rail dọc, thẻ số liệu, drawer cài đặt 2 tab General/Schedule, dark/light, song ngữ. Ảnh đối chiếu: `rammap-rs/shots/compare.png`.

## 2. Môi trường và artifact

- rustc/cargo 1.100.1 (GNU), MinGW-w64 GCC 16.2.0, GNU windres 2.47, WiX 5.0.2.
- Không dùng crate ngoài; Win32/GDI+/GDI gọi qua FFI trong `src/win.rs`, `src/bin/gui/gfx.rs`, `theme.rs`.
- `rammap-rs.exe`: **1.300.480 B**, SHA-256 `44BD3EB51325484D3F92FAE8D6A08E14516F6B75B7BFB32911E34DEDAF1DB54C`.
- `rammap-cli.exe`: 1.094.144 B.
- `installer/RAMMapRS-0.3.0-x64.msi`: **638.976 B**, SHA-256 `5C4E2BB14D2C95D20AF6988B6FBECA8E818B309CC2CBD00A470B40BA6E590B79`, Manufacturer `Tài Tăng`.
- Icon: `assets/rammap.ico` 122.980 B, 9 khung 16/20/24/32/40/48/64/128/256; `assets/rammap.rc` (mã hoá cp1258 để windres ghi đúng UTF-16 tiếng Việt) + `build.rs`.
- Cấu hình HKCU `Software\RamMapRs`: AutoRefresh, Interval, PauseWhenMinimized, StartMinimized, Autorun, **Language**, **Section**, **SortColumn**, **SortDesc**, WinX/WinY/WinW/WinH; `ColorMap` 4 màu; EmptySchedule/EmptyIntervalSec/EmptyKeys.
- CLI mới: `rammap-cli config` (dump) và `rammap-cli config --set-lang en|vi`.

## 3. Các vòng kiểm thử

| Vòng | Nội dung | Lệnh / hành động | Kết quả | Minh chứng |
|---|---|---|---|---|
| 1–14 | Các vòng 0.2.1 (build, unit, selftest, refresh, snapshot, autorun, Empty, lịch Empty, GUI thật, icon, schedule) | Xem bảng dưới và evidence `-021` | Đều PASS | `EVIDENCE-*-021.txt` |
| 15 | Build 0.3.0 | `cargo build --release --bins` | Exit 0 | `EVIDENCE-BUILD.txt` |
| 16 | Unit + integration | `cargo test --release --test functional_tests` | **12/12 PASS** | `EVIDENCE-CARGO-TEST-030.txt` |
| 17 | Selftest lõi | `rammap-cli selftest` | **34/34 PASS** | `EVIDENCE-CLI-030.txt` |
| 18 | GUI self-test | `rammap-rs.exe --gui-selftest ...` | **38/38 PASS**, exit 0 | `rammap-rs/gui-selftest-030.txt`, `EVIDENCE-GUI-030.txt` |
| 19 | Dump cấu hình sau selftest | `rammap-cli config` | Đủ 20 khoá, `Language=1` | `EVIDENCE-CONFIG-030.txt` |
| 20 | Thoát cửa sổ thật | Launch → `WM_CLOSE` → đọc log/registry | `window destroyed; settings persisted`, `EXITED=True` | `EVIDENCE-PERSIST-LIVE-030.txt`, `gui-debug.log` |
| 21 | Ngôn ngữ lưu qua khởi động | `config --set-lang en/vi` → render không truyền `--lang` | Ảnh EN khi `Language=0`, ảnh VI khi `Language=1` | `EVIDENCE-LOCALE-030.txt`, `shots/030-startup-en.png`, `shots/030-startup-vi.png` |
| 22 | Giao diện song ngữ | `--render ... --lang en/vi` + nút EN/VI trong drawer | 143 điểm dịch; nút 120/121 lưu `Language` | `EVIDENCE-LOCALE-030.txt`, `shots/030-main-vi.png`, `shots/030-main-en.png`, `shots/030-drawer-vi.png` |
| 23 | Tác giả trong binaries | `cargo test ... t12` | VERSIONINFO có `Tài Tăng` / `RAMMap RS` / `0.3.0.0` | `EVIDENCE-CARGO-TEST-030.txt` |
| 24 | Bộ cài MSI | `wix build` → `msiexec /a` → query Property | Exit 0, hash trích khớp exe, Manufacturer `Tài Tăng` | `EVIDENCE-MSI-030.txt` |
| 25 | Ảnh giao diện 0.3.0 | `--render` 1180×780 | 8 ảnh VI/EN/drawer/schedule/empty/light/startup | `rammap-rs/shots/030-*.png` |

## 4. Bảng chức năng → minh chứng

| # | Chức năng | Cơ chế | Minh chứng cụ thể | Kết quả |
|---|---|---|---|---|
| 1 | Tổng quan bộ nhớ sống | GlobalMemoryStatusEx + GetPerformanceInfo + EnumProcesses + GetProcessMemoryInfo | `shots/030-main-vi.png`, `030-main-en.png` | PASS |
| 2 | Bảy màn hình làm việc | Tự vẽ toàn bộ, không TabControl | GUI selftest 02–08; `shots/processes.png` … `details.png` | PASS |
| 3 | Bảng tiến trình | Working set / Private / PID, sắp xếp theo cột | GUI selftest 23 | PASS |
| 4 | Lọc tiến trình (Find) | So khớp tên hoặc PID | GUI selftest 24; CLI `find opera` | PASS |
| 5 | Priority summary thật | `OpenProcess` + `GetPriorityClass`, 6 lớp | `shots/priority.png`; footer nêu process bị từ chối | PASS (bỏ qua process được bảo vệ) |
| 6 | Physical pages | Bộ đếm hệ thống | `shots/pages.png` | PASS (tổng hợp) |
| 7 | Physical ranges | Khoảng địa chỉ vật lý từ tổng RAM | `shots/ranges.png` | PASS (tổng hợp) |
| 8 | File summary | Phát hiện driver FileInfo qua SCM | `shots/files.png`; selftest 22 | Một phần (xem mục 6) |
| 9 | Refresh thủ công | Nút Refresh + F5 gọi collector | GUI selftest 09/10; log `F5 refresh at ...` | PASS |
| 10 | Tự động lặp lịch làm mới | WM_TIMER + scheduler 1–300 s | 4/4 vòng; GUI selftest 12–14 | PASS |
| 11 | Tạm dừng làm mới khi minimize | `PauseWhenMinimized` trong HKCU | GUI selftest 15; drawer “Skip refresh while hidden” | PASS |
| 12 | Khởi động cùng Windows | Ghi/xoá `HKCU\...\Run\RamMapRs` | GUI selftest 16/17; `EVIDENCE-CLI2.txt` | PASS |
| 13 | Chạy minimize | `--minimized` + tuỳ chọn trong Run value | Process sống, `MainWindowHandle=0` | PASS |
| 14 | Thu nhỏ xuống tray / khôi phục | `Shell_NotifyIconW` + menu tray | Log `tray icon added`, `minimized to tray`; restore visible | PASS |
| 15 | 4 lệnh Empty | `NtSetSystemInformation` class 80, code 2/3/4/5 | `EVIDENCE-EMPTY.txt`: `NTSTATUS 0` | PASS |
| 16 | Lưu / mở snapshot .rmp | XML riêng, comdlg32 hoặc CLI | 10/10 trường `diff=0`; GUI selftest 19 | PASS |
| 17 | Dark / light | Token trong `theme.rs` | GUI selftest 18; `shots/030-light-vi.png` | PASS |
| 18 | Bảng màu | `HKCU\Software\RamMapRs\ColorMap` | CLI colors get/set/reset; `EVIDENCE-CONFIG-030.txt` | PASS |
| 19 | Toast + status bar | Trạng thái Live/Admin/Auto | `shots/live-f5.png` có toast F5 | PASS |
| 20 | Phát hiện admin / driver | `IsUserAnAdmin`, SCM query | Footer sidebar + status bar | PASS |
| 21 | Icon ứng dụng | 9 khung, nhúng resource qua windres | Log `icon loaded from embedded resource`; `assets/icon-preview.png` | PASS |
| 22 | CLI đầy đủ | info, snapshot, refresh-test, autorun, empty, colors, find, selftest, schedule, **config** | `EVIDENCE-CLI-030.txt`, `EVIDENCE-CLI2.txt` | PASS |
| 23 | Lập lịch Empty — cấu hình | Tab Schedule; bật/tắt, stepper, 4 chip lệnh, Run now | `shots/030-schedule-vi.png`; GUI selftest 26–34 | PASS |
| 24 | Lập lịch Empty — mặc định | 1800 s (30 phút), bật sẵn, `et` | `schedule status = enabled:true interval:1800s keys:et` | PASS |
| 25 | Lập lịch Empty — chạy thật | Timer riêng id 2, không bị PauseWhenMinimized chặn | `EVIDENCE-SCHEDULE-LIVE-021.txt`: HWND=0, tick 60 s, `et: OK` | PASS |
| 26 | Lưu cấu hình lịch | HKCU EmptySchedule/EmptyIntervalSec/EmptyKeys | GUI selftest 29/31/33; `EVIDENCE-CLI-021.txt` | PASS |
| 27 | **Lưu cấu hình khi thoát** | `WM_DESTROY → App::persist_all()`; `WM_CLOSE →` lưu geometry | `EVIDENCE-PERSIST-LIVE-030.txt`: log `window destroyed; settings persisted`; đọc lại Language/Section/Sort/WinW | PASS |
| 28 | **Ngôn ngữ mặc định Tiếng Việt** | `Language` mặc định 1 khi khoá chưa có | GUI selftest 37; `EVIDENCE-CLI-030.txt` PASS “language default Vietnamese” | PASS |
| 29 | **Đổi Anh/Việt trong cài đặt** | Nút ID 120 (EN) / 121 (VI) ghi DWORD `Language` | GUI selftest 35/36; `EVIDENCE-LOCALE-030.txt` (`LANG_AFTER_SET_EN=0`, `LANG_AFTER_SET_VI=1`) | PASS |
| 30 | **Dịch toàn bộ giao diện** | `self.tr(en, vi)` ở view.rs/sections.rs; render theo registry khi không truyền `--lang` | 143 điểm dịch; `030-main-vi.png`, `030-main-en.png`, `030-startup-*.png`, `030-drawer-vi.png`, `030-schedule-vi.png` | PASS |
| 31 | **Ghi tác giả Tài Tăng** | VERSIONINFO (cp1258 → UTF-16), MSI Manufacturer, footer Details | Test `t12` PASS; `MSI_MANUFACTURER: Tài Tăng`; `sections.rs:382` | PASS |
| 32 | **Bộ cài .msi** | WiX 5.0.2, Program Files x64 + Start Menu, icon | `EVIDENCE-MSI-030.txt`: build exit 0, admin extract, hash khớp, 638.976 B | PASS |

## 5. Giao diện, ngôn ngữ và tác giả

**Khác RAMMap gốc:** nav rail dọc (226 px) với caption `WORKSPACE` (VI: `KHÔNG GIAN LÀM VIỆC`), badge số tiến trình, footer admin/driver/tác giả; header có Refresh / ⋮ / Empty / Settings; thẻ tổng quan với donut, GB dùng/tổng, thanh phân đoạn 4 màu; bảng “Largest working sets” + thẻ System; drawer Settings trượt từ phải với 2 tab nhỏ General | Schedule; toast và status bar.

**Hai chế độ ngôn ngữ:** mặc định Tiếng Việt; trong Settings → General có cặp nút **EN | VI**. Mọi chuỗi người dùng đều đi qua `tr(EN, VI)`; lựa chọn lưu trong `HKCU\Software\RamMapRs\Language` và được đọc khi khởi động (kiểm chứng bằng render không truyền `--lang`). CLI vẫn in tiếng Anh; chỉ giao diện đồ hoạ song ngữ.

**Tác giả:** dòng `Tác giả: Tài Tăng · RAMMap RS 0.3.0` ở màn hình Details; VERSIONINFO ghi CompanyName/FileDescription/LegalCopyright; MSI Manufacturer = `Tài Tăng`.

**Icon:** tile tối bo góc, ba thanh amber/blue/coral, 9 kích thước 16→256; `assets/icon-preview.png`.

**Phương pháp:** `unslop-design` dùng làm tiêu chí craft nhưng canon phục vụ qua MCP server `unslop` **không có trong session này**, nên không tuyên bố “pass theo canon”. `modern-web-guidance` không áp dụng cho binary Win32/GDI+.

## 6. Giới hạn trung thực

- Physical pages/ranges là số tổng hợp, không phải PFN từng trang (chưa reverse được IOCTL FileInfo).
- File summary chỉ xác nhận driver FileInfo có mặt; không có số trang theo từng file; không bundle driver Microsoft.
- Priority summary bỏ qua ~15–19 tiến trình được bảo vệ.
- Snapshot .rmp là XML riêng, không tương thích nhị phân với RAMMap gốc.
- Khởi động cùng Windows dùng HKCU Run (user hiện tại), chưa có Task Scheduler.
- Lịch Empty chỉ chạy khi ứng dụng mở (kể cả ẩn tray); tối thiểu 60 s; cần Administrator.
- Bộ cài MSI là x64, cài vào Program Files; mới kiểm chứng bằng `msiexec /a` (admin extract), chưa chạy cài đặt/uninstall thật.
- CLI chưa dịch; chỉ GUI có 2 chế độ ngôn ngữ.
- DPI mới kiểm chứng ở 96; glyph 16 px vẽ tay còn thô.

## 7. Danh mục minh chứng

| File | Nội dung |
|---|---|
| `EVIDENCE-BUILD.txt` | Build release |
| `EVIDENCE-CARGO-TEST-030.txt` | 12/12 PASS, gồm t12 tác giả/phiên bản |
| `EVIDENCE-CLI-030.txt` | 34/34 PASS + “language default Vietnamese” |
| `EVIDENCE-GUI-030.txt`, `rammap-rs/gui-selftest-030.txt` | 38/38 GUI checks |
| `EVIDENCE-CONFIG-030.txt` | 20 khoá HKCU sau khi chạy/thoát |
| `EVIDENCE-PERSIST-LIVE-030.txt` | Thoát cửa sổ thật → log + registry |
| `EVIDENCE-LOCALE-030.txt` | EN/VI persistence, 143 điểm dịch, 2 ảnh startup |
| `EVIDENCE-MSI-030.txt` | WiX build, hash, admin extract, Manufacturer |
| `EVIDENCE-*-021.txt`, `EVIDENCE-EMPTY.txt`, `EVIDENCE-REFRESH.txt`, `EVIDENCE-CLI2.txt` | Chức năng 0.2.1 vẫn giữ nguyên |
| `rammap-rs/shots/030-*.png` | 8 ảnh 0.3.0 (VI/EN/drawer/schedule/empty/light/startup) |
| `rammap-rs/shots/compare.png` | So sánh RAMMap gốc và bản rewrite |
| `rammap-rs/assets/icon-preview.png` | Thang icon 16→256 px |
| `REPORT.md` | Báo cáo reverse-engineering RAMMap v1.63 |

File test chính thống: `G:\Code\NghienCuu\test\rammap_functional_tests.rs` (khai báo `[[test]]` trong Cargo.toml). Các file probe/render tạm đã dọn.