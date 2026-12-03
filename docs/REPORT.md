# RAMMap — Báo cáo reverse-engineering & kiến trúc rewrite Rust

Trạng thái: **CHỈ PHÂN TÍCH — CHƯA VIẾT CODE IMPLEMENTATION** (theo yêu cầu "phân tích chưa thực hiện code").

Ngày phân tích: 2026-12-03. Đối tượng: RAMMap v1.63 (Sysinternals), thư mục C:\Users\taita\Downloads\RAMMap. Workspace: G:\Code\NghienCuu\RAMMap-RE-Analysis.

---

## 1. Tóm tắt điều hành

- RAMMap là tiện ích Windows **native Win32 C++ (MSVC)**, không phải .NET, chạy ở quyền Administrator (manifest requireAdministrator), hỗ trợ Windows Vista+.
- Toàn bộ dữ liệu "physical memory" không lấy được từ API Win32 công khai: công cụ cài/khởi động **driver hạt nhân FileInfo của Sysinternals** qua Service Control Manager, kết nối tới \Device\FileInfo bằng NtOpenFile và dùng DeviceIoControl để lấy PFN/thông tin trang vật lý.
- Các lệnh "Empty ..." dùng ntdll NtSetSystemInformation (SystemMemoryListInformation = 80) với các SYSTEM_MEMORY_LIST_COMMAND; cần SeProfileSingleProcessPrivilege (cùng SeDebugPrivilege, SeIncreaseQuotaPrivilege).
- Giao diện gồm 7 tab, menu File/Empty/Settings/Help, lưu/mở snapshot XML .RMP, cấu đổi màu lưu registry Software\Sysinternals\RamMap\ColorMap.
- **Quan trọng cho yêu cầu của bạn:** RAMMap gốc KHÔNG có tính năng tự động làm mới theo lịch, checkbox bật/tắt khởi động cùng Windows, hay chế độ khởi động minimize. Settings menu chỉ có "Colors". Đây là các tính năng phải **thiết kế mới** trong bản Rust.
- Bản x86 nhúng sẵn một PE **x64** trong resource BINRES/RCRAMMAP64 (397.848 byte tại offset 323.352, machine 0x8664); RAMMap64a.exe riêng là bản ARM64 (machine 0xAA64).

---

## 2. Phạm vi, phương pháp và mức độ tin cậy

Công cụ:
- REA 6.8.0 chạy qua Node 24 bundled: C:\Users\taita\.dsh\tools\rea\node-v24.22.2-win-x64\node.exe + C:\Users\taita\.dsh\tools\rea\runtime\node_modules\rea-agents\scripts\rea.mjs. Lệnh dùng: inspect-managed-artifact, inspect-pe-imports, inspect-pe-resources, inspect-pe-certificates, inspect-pe-load-config, list-directory.
- Không có MCP REA tools trong harness SDK; DSH registration cũ; không khởi động lại DSH. Không có engine Ghidra/Hopper/IDA/JADX; không có objdump/dumpbin/llvm-objdump trên máy → **không có pseudocode hàm, không đọc được mã máy để lấy IOCTL code chính xác**.
- Trích xuất chuỗi UTF-16/ASCII bằng Node; đối chiếu tài liệu chính thức https://learn.microsoft.com/en-us/sysinternals/downloads/rammap và tài liệu NtSetSystemInformation.

Nhãn evidence dùng trong báo cáo:
- **Observed** = thấy trực tiếp trong artifact (chuỗi, import, resource, PE header).
- **Inferred** = suy luận từ observed + kiến thức Windows internals/tài liệu công khai; chưa verify bằng disassembly/runtime.
- Không chạy RAMMap trong máy này; không dùng kỹ thuật dynamic tracing.

Files evidence đã lưu trong G:\Code\NghienCuu\RAMMap-RE-Analysis\: desktop.txt/.evidence.json, imports32.txt, imports64.txt, resources32.txt, resources64.txt, certs32.txt, certs64.txt, loadcfg32.txt, loadcfg64.txt, artifact32.txt, artifact64.txt (mỗi file là một dòng JSON Evidence của REA CLI).

---

## 3. Artifact inventory (Observed)

| File | Kích thước | SHA-256 | Kiểu PE | Ghi chú |
|---|---|---|---|---|
| C:\Users\taita\Downloads\RAMMap\RAMMap.exe | 743.488 | 29c9675e41224bedf1501f4bc84de6ae5107f49e8ad46707ea6bed5c61deceef | x86 PE32, 5 sections | Chương trình chính; nhúng resource RCRAMMAP64 (PE x64) |
| C:\Users\taita\Downloads\RAMMap\RAMMap64a.exe | 414.792 | 5847b681b59b91ee35e7d7ad9ab4c116e4d234b8e2a6cc772b4b2ce204c7672e | ARM64 PE32+ (0xAA64), 6 sections | Bản ARM64, cùng họ 기능 (275 imports) |
| C:\Users\taita\Downloads\RAMMap\Eula.txt | 7.490 | — | text | EULA; phải chấp nhận (/accepteula) |

Chi tiết PE:
- Cả hai không có CLI data directory → native, không phải .NET/Managed (inspect-managed-artifact: not-managed).
- PDB path trong binary: C:\__w\1\s\Win32\Release\RamMap.pdb và C:\__w\1\s\x64\Release\RamMap64.pdb → build MSVC C++ với STL/RTTI (class CTreeListData, CFileEntry, CPageEntry, CListViewData).
- Ký số Authenticode: Microsoft Code Signing PCA 2011 / Microsoft Corporation, SHA-256, cert 2025-06-19 → 2026-06-17.
- Load config (x86): security cookie, SEH 61 handler, Control Flow Guard instrumented (170 CF functions), TLS directory present nhưng callbacks rỗng.
- Manifest embedded: requireAdministrator, supportedOS Vista+.
- Resource BINRES/RCRAMMAP64 tại file offset 323.352, 397.848 byte: bắt đầu bằng "MZ", e_lfanew=0x100, machine=0x8664, PE32+ → **PE x64 nhúng nguyên (không nén)**. Đây là base để chạy bản 64-bit từ bản 32-bit.

Imports (Observed): x86 = 10 DLL/273 hàm; ARM64 = 275 hàm. Nhóm quan trọng:
- KERNEL32: DeviceIoControl, GetProcAddress, LoadLibraryExW, OpenProcess, CreateFileW, CreateThread, GetTickCount64, QueryPerformanceCounter.
- USER32: SetTimer, RegisterClassExW, DialogBox*, GetWindowPlacement/SetWindowPlacement, RegisterWindowMessageW.
- GDI32: CreateFontIndirectW, GetTextExtentPoint32W (custom-draw listview/graph).
- ADVAPI32: OpenProcessToken, AdjustTokenPrivileges, LookupPrivilegeValueW; RegOpenKeyExW/RegCreateKeyExW/RegSetValueExW/RegQueryValueExW/RegEnumValueW/RegDeleteKeyW; OpenSCManagerW, OpenServiceW, StartServiceW, ControlService, QueryServiceStatusEx, CloseServiceHandle.
- COMCTL32: ImageList_*, InitCommonControlsEx. COMDLG32: PrintDlgW. SHELL32, VERSION, ole32/OLEAUT32.
- **Không import ntdll tĩnh** → NtQuerySystemInformation, NtOpenFile, NtSetSystemInformation được lấy bằng GetProcAddress("ntdll.dll") lúc chạy (Observed qua chuỗi ASCII).

---

## 4. Giao diện & tính năng gốc (Observed)

Menu MAIN_MENU (resource RT4):
- File: Open... (40081), Save... (40082), Find Ctrl+F (40070), Refresh F5 (40068), Exit (1030).
- Empty: Empty Working Sets (40083), Empty System Working Set (40087), Empty Modified Page List (40084), Empty Standby List (40085), Empty Priority 0 Standby List (40086).
- Settings: Colors (1133) — **mục duy nhất**.
- Help: Usage (40089), About (40007).

7 tab ( chuỗi tại offset 0x3d842–0x3d990): Use Counts, Processes, Priority Summary, Physical Pages, Physical Ranges, File Summary, File Details. Screenshot bạn cung cấp khớp 6 tab nhìn thấy được (Priority Summary có thể ẩn/tùy phiên bản) và Empty menu 5 lệnh.

Dialog resources (RT5): ABOUT, ADD_DIALOG (Add Signature / File Name / Description), LISTVIEWFILTER_TAB (Filter:), LISTVIEWGRAPH_TAB, LISTVIEW_TAB, MAIN_WINDOW (class RamMapClass, title "RamMap - Sysinternals: www.sysinternals.com"), PROGRESS (Saving.../Initializing...), SUMMARY_TAB (12 legend rows), TREELIST_TAB, USAGE.

Nhãn dữ liệu (offset 0x3cd74–0x3cff8): Free, Standby, Modified, Active, Process Private, Mapped File, Shareable, Page Table, Paged Pool, Nonpaged Pool, System PTE, Session Private, Metafile, Driver Locked, Reserved1, Reserved2, Modified nowrite, Zeroed, Total. Screenshot: Process Private 4.447.276 K / Active 3.345.092 K / Standby 944.048 K; Mapped File 2.730.324 K; Shareable 185.888 K; Page Table 183.948 K; Paged Pool 344.548 K; Nonpaged Pool 613.052 K.

Command line (USAGE dialog, Observed):
- Usage: Rammap [[outputfile] | [[-run32] -o <inputfile.rmp>]]
- -run32: chạy bản 32-bit trên Windows 64-bit.
- Chế độ thực thi lệnh: Rammap -E[wsmt0]: -Ew = Empty Working Sets, -Es = Empty System Working Sets, -Em = Empty Modified Page List, -Et = Empty Standby List, -E0 = Empty Priority 0 Standby List.

Cấu hình & snapshot (Observed qua chuỗi):
- Registry: Software\Sysinternals\RamMap, Software\Sysinternals\%s, Software\Sysinternals\%s\ColorMap, EulaAccepted, /accepteula, -accepteula.
- XML .RMP nodes/tag: FileInfo, PhysRanges, ProcessList/Process/ProcessId, FileList/File, ListCounts, UseCounts, PageUseCounts, TotalStandby, TotalRepurposed; cấu hình cột: ProcessListColumns, RangeListColumns, PriorityColumns, FileSummaryColumns, UseListColumns, TreelistColumns; graph: ListGraph, UseGraph.
- Lỗi XML: "not a valid XML file", "not a RamMap export file", "file version not supported", "must be opened using the 64-bit version", "architecture not supported".
- Log: RAMMap.Logfile.1.

---

## 5. Cơ chế kỹ thuật (Observed + Inferred)

### 5.1 Khởi động & driver (Inferred, dựa trên chuỗi + imports)
1. Kiểm tra quyền admin, bật SeDebugPrivilege / SeIncreaseQuotaPrivilege / SeProfileSingleProcessPrivilege (OpenProcessToken → LookupPrivilegeValueW → AdjustTokenPrivileges).
2. OpenSCManagerW → OpenServiceW("FileInfo") → StartServiceW / QueryServiceStatusEx; registry service key SYSTEM\CurrentControlSet\Services\FileInfo.
3. Nếu driver chưa có: thông báo "You must reboot your system in order for the driver to load and RamMap to connect to it." + "Would you like RamMap to configure it to start at the next boot?" (đây là cơ chế **cài đặt driver lúc boot**, KHÔNG phải tính năng autorun của ứng dụng — cần phân biệt với yêu cầu checkbox khởi động cùng Windows của bạn).
4. NtOpenFile trên \Device\FileInfo → DeviceIoControl để lấy dữ liệu trang vật lý/PFN, process working set, file list, ranges. Nếu lỗi: "Unable to connect to the FileInfo driver."

Mức tin cậy: cao cho luồng SCM/driver device (chuỗi + import trùng khớp); **IOCTL code cụ thể chưa xác định** vì không có disassembly. Không nên tự bịa mã IOCTL khi viết bản Rust — hãy định nghĩa contract riêng cho driver tự viết hoặc thu thập bằng runtime trace có kiểm soát.

### 5.2 Lệnh Empty (Inferred)
NtSetSystemInformation(SystemInformationClass=80 SystemMemoryListInformation, &command, sizeof(ULONG)) với SYSTEM_MEMORY_LIST_COMMAND (theo public phnt/gist, Observed từ tài liệu):
- 0 MemoryCaptureAccessedBits
- 1 MemoryCaptureAndResetAccessedBits
- 2 MemoryEmptyWorkingSets → "Empty Working Sets"
- 3 MemoryFlushModifiedList → "Empty Modified Page List"
- 4 MemoryPurgeStandbyList → "Empty Standby List"
- 5 MemoryPurgeLowPriorityStandbyList → "Empty Priority 0 Standby List"
Yêu cầu SeProfileSingleProcessPrivilege; trả NTSTATUS. Nguồn: https://gist.github.com/bitshifter/c87aa396446bbebeab29 và https://learn.microsoft.com/en-us/windows/win32/sysinfo/ntsetsysteminformation (API không có trong SDK, phải tự khai báo, export từ ntdll).
"Empty System Working Set" (40087) có vẻ dùng SystemFlushInformation/SetSystemFileCacheSize (chuỗi ASCII SetSystemFileCacheSize tại 0x3cfb0) — **mức tin cậy thấp/trung bình**, chưa map được số information class cụ thể từ static analysis.

### 5.3 Refresh & snapshot
- Refresh = F5 / menu 40068; SetTimer import cho thấy timer nội bộ (có thể dùng cho progress/animation, không chứng minh auto-refresh). Không có UI cấu hình chu kỳ trong bản gốc.
- Save/Load .RMP: XML theo schema mục 4; phải xử lý version+architecture check như chuỗi lỗi.

---

## 6. Khoảng cách giữa RAMMap gốc và yêu cầu của bạn

| Yêu cầu | Có trong RAMMap gốc? | Hướng thiết kế trong bản Rust |
|---|---|---|
| 7 tab + Empty 5 lệnh + Find/Refresh + Save/Load .RMP | Có | Giữ nguyên footprint hành vi |
| Tự động lặp lịch (auto-refresh) | Không (chỉ F5 thủ công) | Timer/worker thread, interval cấu hình được, pause khi minimize |
| Checkbox bật/tắt khởi động cùng Windows | Không (chỉ setup driver tại boot) | Toggle ghi registry Run hoặc Task Scheduler task |
| Chạy chế độ minimize | Không có cờ riêng | Tham số --minimized + tray icon + ShowWindow(SW_MINIMIZE) |
| Settings menu | Chỉ Colors | Mở rộng thành Colors / Refresh / Startup / About |

---

## 7. Kiến trúc đề xuất cho bản rewrite Rust (chỉ thiết kế, chưa implement)

### 7.1 Nguyên tắc
- Không copy mã/asm/resource của Sysinternals; re-implement từ hành vi quan sát được. Cân nhắc pháp lý khi phân phối driver FileInfo của Microsoft — thiết kế cho phép dùng driver do người dùng cung cấp hoặc driver tự xây dựng thay vì bundle.
- Tách biệt hoàn toàn: collection (kernel/driver boundary) ↔ model ↔ UI ↔ persistence. Worker thread không bao giờ sửa UI state trực tiếp.
- Mặc định chạy x86_64-pc-windows-msvc; build thêm aarch64-pc-windows-msvc. Bỏ nhu cầu "-run32" vì Rust build native từng arch.

### 7.2 Cấu trúc crate/module đề xuất
C:\Users\taita\Downloads\RAMMap\ (sau này) hoặc workspace mới G:\Code\NghienCuu\rammap-rs\:
- Cargo.toml — crate "rammap-rs", dependencies: windows (windows-rs, features Win32_Foundation/Win32_System_Services/Win32_UI_WindowsAndMessaging/Win32_UI_Controls/Win32_Storage_FileSystem/Win32_Security/Win32_System_Threading/Win32_System_Diagnostics_ToolHelp +Win32_System_WindowsProgramming), tokio hoặc std thread + crossbeam-channel, serde + quick-xml, tray-icon, chrono, thiserror, clap.
- src/main.rs — entry, parse CLI (-Ew/-Es/-Em/-Et/-E0, -o input.rmp, outputfile, --minimized, --interval N, --no-autostart-check), manifest level requireAdministrator, single-instance named mutex.
- src/core/model.rs — structs Snapshot { use_counts, processes, priority_summary, physical_pages, physical_ranges, file_summary, file_details } và PageUse enum (Free/Standby/Modified/Active/ProcessPrivate/MappedFile/.../Zeroed).
- src/core/collector.rs — trait Collector { fn collect(&self) -> Result<Snapshot> } với hai impl: FileInfoCollector (DeviceIoControl) và FallbackCollector (NtQuerySystemInformation + PSAPI/WorkingSet, degraded: không có per-PFN).
- src/driver/service.rs — SCM open/start/stop FileInfo, query status, phát hiện driver missing, thông báo reboot/install như bản gốc.
- src/driver/ioctl.rs — định nghĩa contract IOCTL riêng (shared header với driver tự viết); KHÔNG hardcode IOCTL từ suy đoán.
- src/core/empty.rs — enable_privilege(SeProfileSingleProcessPrivilege...), NtSetSystemInformation(80, cmd) qua dynamic GetProcAddress; map 5 lệnh; xử lý NTSTATUS.
- src/snapshot/rmp_xml.rs — serialize/deserialize .RMP tương thích schema mục 4, version+arch guard, column config.
- src/config/store.rs — đọc/ghi HKCU\Software\<AppName> (interval, minimized, autostart flag, colors), mirror ColorMap.
- src/features/scheduler.rs — auto-refresh: SetTimer hoặc tokio::time::interval; debounce F5; pause-on-minimized; gửi Snapshot qua channel; tracker last_refresh.
- src/features/autostart.rs — check/enable/disable: hạ tầng chọn (a) HKCU Run key (không cần admin, chạy theo user) hoặc (b) Task Scheduler logon trigger với highest privileges (cần admin, phù hợp vì app đã requireAdministrator). UI checkbox gọi enable()/disable(); lưu lựa chọn vào config.
- src/features/minimized.rs — parse --minimized, ShowWindow(SW_MINIMIZE), Shell_NotifyIcon tray, double-click restore, single-instance IPC (WM_SHOWWINDOW qua RegisterWindowMessageW — import này có trong bản gốc).
- src/ui/* — Win32 native windows-rs: tab control (SysTabControl32), virtualized owner-draw listview/table, graph canvas, legend color map, dialogs (Open/Save/Find/Colors/Settings/Usage/About). Gợi ý module: ui/main_window.rs, ui/tabs/*.rs, ui/empty_menu.rs, ui/settings_dialog.rs.
- tests/ — theo quy tắc workspace: chỉ tạo test trong thư mục test, dọn file test tạm sau khi chạy.

### 7.4 Luồng dữ liệu (Inferred design)
UI (UI thread) --F5/timer--> Scheduler/Worker thread --Collector--> Snapshot --mpsc channel--> UI paint.
Empty command → privilege check → NtSetSystemInformation → bắn refresh ngay (tùy chọn).
Save → XML writer; Load → XML reader → UI state.
Config changes → registry write → scheduler/autostart/minimize modules apply.

### 7.5 Tính năng mới: chi tiết hóa
1. Auto-refresh: interval mặc định 5s (khoảng 1s–300s), checkbox Enable + input seconds, nút Refresh ngay, pause when minimized, hiển thị "Last updated". Dùng timer độc lập, hủy/ghi lại khi đổi interval; chống chồng collector bằng AtomicBool.
2. Autorun checkbox: hai chế độ chọn trong Settings → Startup: "Current user (registry Run)" và "Logon task (highest privileges)". Checkbox on/off gọi create/delete; không ghi đè task có sẵn của phần mềm khác; lưu lựa chọn trong config. Vì binary requireAdministrator, Task Scheduler là cách đáng tin cậy để bật tự chạy kèm quyền cao; registry Run chỉ phù hợp nếu bỏ elevate hoặc dùng scheduled task làm bridge.
3. Minimize: cờ --minimized truyền từ autostart; Hide window tới tray, không render nặng khi minimized (kết hợp pause-on-minimized), double-click tray → restore; thoát từ tray context menu.

### 7.6 Lộ trình (không phải code)
- Phase 0: xác thực driver contract (runtime trace có kiểm soát hoặc driver tự viết) — chặn tiến độ nếu thiếu.
- Phase 1: skeleton Win32 + model + collector fallback + 1 tab Use Counts.
- Phase 2: 6 tab còn lại + Empty commands + Find/Refresh.
- Phase 3: .RMP XML I/O + Colors + Settings dialog.
- Phase 4: auto-refresh scheduler + autorun checkbox + minimized/tray + CLI.
- Phase 5: ARM64 build, signing, tests, docs.

### 7.7 Rủi ro & câu hỏi mở
- IOCTL và cấu trúc buffer của FileInfo chưa biết → cần driver tự thiết kế hoặc trace; đây là rủi ro lớn nhất cho parity 100%.
- Quyền hạn: SeProfileSingleProcessPrivilege trên phiên bản Windows mới; UAC/elevation khi autostart.
- Phân phối driver: licensing; khuyến nghị không bundle FileInfo của Microsoft.
- ARM64: build được nhưng thiếu máy test thực tế.
- "Empty System Working Set" chưa map chắc chắn tới API → cần xác nhận runtime.

---

## 8. Phụ lục: evidence & nguồn

- Screenshot người dùng: C:\Users\taita\.dsh\attachments\v1\objects\c4\c4d52517c3b2e99d6ab449f3934eec4a817485cccf87e3ec3387a403048b42d7
- REA CLI evidence IDs tiêu biểu: ev_67f8e21ff97c72ccc04f3d1263f87ed31cb571b53722563f9d48366b818de3e0 (managed check x86), ev_0dbbd6dd91a7fadbc669088efc25063908e171fff46ed77c078f746a4ec9df18 (ARM64), ev_f762b2d9169208929523a80c8dad65f687a32a2816c9a5eaa7cd100031a36496 (imports x86).
- Offset chuỗi quan trọng trong RAMMap.exe (hex): 0x35ac4 registry root, 0x35c08 ColorMap, 0x3c610 ntdll.dll, 0x3c624 NtQuerySystemInformation, 0x3c640 NtOpenFile, 0x3c684 \Device\FileInfo, 0x3cd74–0x3cff8 labels, 0x3cf98 NtSetSystemInformation, 0x3cfb0 SetSystemFileCacheSize, 0x3d842–0x3d990 tabs, 0x3d990 service key, 0x3d9e8 driver connect error, 0x3db44 next-boot prompt, 0x3df28 registry RamMap, 0x3df68/0x3dfa8/0x3dfcc privileges.
- Nguồn web: https://learn.microsoft.com/en-us/sysinternals/downloads/rammap ; https://learn.microsoft.com/en-us/windows/win32/sysinfo/ntsetsysteminformation ; https://gist.github.com/bitshifter/c87aa396446bbebeab29 ; https://www.geoffchappell.com/studies/windows/km/ntoskrnl/api/ex/sysinfo/set.htm
- Ghi chú về retry/caching: đã thử đọc bài Zhihu "RAMMap分析详解之内存清理" nhưng bị chặn login; không dùng làm evidence.
