# RAMMap RS v0.3.2

**Tác giả:** Tài Tăng. Bản phát hành tập trung vào thao tác Empty nhanh trên thanh công cụ và hành vi thu nhỏ/thoát qua system tray.

## Thay đổi so với v0.3.1

- Thanh công cụ chính có 4 chip `WS / Đã sửa / Dự phòng / P0` (`ew`, `em`, `et`, `e0`) và nút **Chạy ngay**. Mỗi lần bấm chip lưu ngay tổ hợp vào `HKCU\Software\RamMapRs\EmptyKeys`; nút Chạy ngay thực hiện tổ hợp đã chọn mà không cần mở Settings → Schedule.
- Nút **X** giờ chỉ ẩn cửa sổ xuống system tray (không thoát). Khi ẩn, bấm chuột trái vào icon khay mở popup: **Open RAMMap RS**, đường kẻ, **Exit RAMMap RS**. Bấm Exit gửi `WM_APP_EXIT` để đóng ứng dụng sạch; bấm phải vẫn mở tray menu đầy đủ (Open / Refresh / Settings / Exit).
- Toạ độ cửa sổ chỉ được lưu khi cửa sổ còn visible, nên bấm X không ghi đè hình học bằng toạ độ của cửa sổ đã ẩn.
- Cập nhật nhãn phiên bản `0.3.2` trên giao diện, VERSIONINFO, CLI, MSI và tài liệu.

## Kiểm thử

- `cargo build --release --bins`: exit 0.
- `cargo test --release --test functional_tests -- --nocapture`: **13/13 PASS**; T12 kiểm tra VERSIONINFO `0.3.2.0`, T13 kiểm tra tác vụ Task Scheduler elevate.
- `rammap-cli.exe selftest`: **ALL PASS**, `is_admin = 1`, EXIT=0.
- `rammap-rs.exe --gui-selftest docs\gui-selftest-v032.txt`: **ALL PASS (43/43)**. Các dòng 35–39 kiểm tra 4 chip, nút Chạy ngay, click chip, lưu `EmptyKeys` và thực thi lệnh.
- Win32 behavior test (ctypes): `WINDOW_FOUND pid=21032 hwnd=4852094`, sau `WM_CLOSE` → `AFTER_X alive=True visible=False`, sau `WM_APP_EXIT` → `AFTER_EXIT exit_code=0`, `TRAY-BEHAVIOR: ALL PASS`.
- Win32 popup probe: `MENU_HWND=3148170`, `MENU_RECT=(0,0,188,57)`, `MENU_ITEMS=3`, `ITEM[0]='Open RAMMap RS'`, `ITEM[1]=''`, `ITEM[2]='Exit RAMMap RS'`; popup lớp `#32768` tồn tại và có đúng hai mục mở/thoát.
- Ảnh giao diện thật: `docs/shots/032-quick-vi.png` (57959 bytes) và `docs/shots/032-quick-en.png` (55285 bytes), đều 1180×780.

## File phát hành

- `RAMMapRS-0.3.2-x64.msi` — bộ cài x64 (WiX 5).
- `rammap-rs.exe` — bản portable GUI.
- `rammap-cli.exe` — CLI kiểm thử/cấu hình.
- `RAMMapRS-0.3.2-x64-portable.zip` — gồm exe, CLI và README.txt.
- `docs/SHA256SUMS-v0.3.2.txt` — checksum đầy đủ 4 file.

Xem trang giới thiệu: https://taitang7711.github.io/rammap-rs/
