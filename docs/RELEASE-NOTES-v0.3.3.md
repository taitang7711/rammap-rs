# RAMMap RS v0.3.3

Bản sửa lỗi cho v0.3.2. Giữ nguyên toàn bộ tính năng quản lý bộ nhớ, Empty, lịch trình, autorun và tray.

## Thay đổi

- MSI: chạy custom action `LaunchApplication` sau `InstallFinalize` với điều kiện `NOT Installed AND NOT WIX_UPGRADE_DETECTED`, nên ứng dụng tự mở ngay sau khi cài lần đầu, không mở lại khi repair/uninstall.
- MSI: thêm shortcut Desktop và giữ shortcut Start Menu; cả hai trỏ tới exe đã cài. Build thêm `-platform x64` để cài đúng `C:\Program Files\RAMMap RS\rammap-rs.exe`.
- README: sửa đường dẫn ảnh từ `shots/...` sang `docs/shots/...`; cập nhật hướng dẫn cài và link tải v0.3.3.
- Trang docs: cập nhật badge/link v0.3.3 và mô tả MSI tự mở ứng dụng + tạo shortcut.
- Bump VERSIONINFO, CLI, GUI badge và test lên `0.3.3.0`.

## Kiểm thử

- `cargo build --release --bins`: EXIT 0.
- `cargo test --release --test functional_tests -- --nocapture`: 13/13 PASS; T12 kiểm tra VERSIONINFO `0.3.3.0`.
- `rammap-cli.exe selftest`: `SELFTEST: ALL PASS`, `is_admin = 1`, EXIT 0.
- `rammap-rs.exe --gui-selftest docs\gui-selftest-v033.txt`: `GUI-SELFTEST: ALL PASS (43/43)`, EXIT 0.
- Cài MSI bằng `msiexec /i ... /qn`, kiểm tra process tự chạy (`LAUNCHED_PID=7936`), shortcut `C:\Users\Public\Desktop\RAMMap RS.lnk` và `C:\ProgramData\Microsoft\Windows\Start Menu\Programs\RAMMap RS\RAMMap RS.lnk` đều trỏ tới `C:\Program Files\RAMMap RS\rammap-rs.exe`; gỡ cài bằng `msiexec /x ... /qn` trả EXIT 0 và xoá cả hai shortcut.

## File phát hành

- `RAMMapRS-0.3.3-x64.msi` — bộ cài x64 (WiX 5), tự launch + shortcut Desktop/Start Menu.
- `RAMMapRS-0.3.3-x64-portable.zip` — gồm exe, CLI và README.txt.
- `docs/SHA256SUMS-v0.3.3.txt` — checksum đầy đủ 4 file.
