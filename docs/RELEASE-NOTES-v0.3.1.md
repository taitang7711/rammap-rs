# RAMMap RS v0.3.1

**Tác giả:** Tài Tăng. Bản phát hành tập trung vào khởi động với quyền Administrator.

## Thay đổi so với v0.3.0

- Thay khởi động `HKCU Run` (không thể elevate) bằng tác vụ Task Scheduler `RamMapRs-Startup`:
  `schtasks /Create /TN RamMapRs-Startup /TR "<exe> [--minimized]" /SC ONLOGON /RL HIGHEST /F`.
- Ứng dụng tự yêu cầu UAC (`ShellExecuteW("runas")`) khi mở bằng tay; khi chạy từ tác vụ đăng nhập đã có quyền cao nhất nên không hỏi UAC lại.
- Mọi lệnh Empty (`ew`, `em`, `et`, `e0`) vì vậy vẫn hoạt động ngay sau khi khởi động lại máy.
- Toggle “Chạy cùng Windows” trong Settings tạo/xoá tác vụ có quyền cao nhất; toggle “Khởi động thu nhỏ vào khay” vẫn gửi cờ `--minimized`.
- Cập nhật nhãn phiên bản `0.3.1` trên giao diện, VERSIONINFO, CLI và MSI.

## Kiểm thử

- `cargo build --release --bins`: exit 0, không còn cảnh báo manifest trùng.
- `cargo test --release --test functional_tests`: **13/13 PASS**, gồm T13 tạo/query/xoá tác vụ elevate và T12 VERSIONINFO 0.3.1.0.
- `rammap-cli.exe selftest`: **ALL PASS** (36 dòng PASS), `is_admin = 1`.
- `rammap-rs.exe --gui-selftest docs/gui-selftest-v031.txt`: **ALL PASS (38/38)**, trong đó test 16/17 kiểm tra tác vụ Task Scheduler được tạo/xoá.
- Kiểm tra XML tác vụ thật: `<RunLevel>HighestAvailable</RunLevel>`, `<LogonTrigger>`, `<Arguments>--minimized</Arguments>`.

## File phát hành

- `RAMMapRS-0.3.1-x64.msi` — bộ cài x64 (WiX 5).
- `rammap-rs.exe` — bản portable GUI.
- `rammap-cli.exe` — CLI kiểm thử/cấu hình.
- `RAMMapRS-0.3.1-x64-portable.zip` — gồm exe, CLI và README.txt.
- `SHA256SUMS-v0.3.1.txt` — checksum đầy đủ 4 file.

Xem trang giới thiệu: https://taitang7711.github.io/rammap-rs/
