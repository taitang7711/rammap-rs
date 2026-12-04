// Section bodies: overview, processes, priority, pages, ranges, files, details.
use super::App;
use super::gfx::*;
use rammap_core::model::{format_kb, ProcessInfo};
use super::view::*;

pub struct Col<'a> {
    pub title: &'a str,
    pub w: i32,
    pub right: bool,
    pub id: Option<u16>,
}

impl App {
    pub fn visible(&self) -> Vec<&ProcessInfo> {
        let needle = self.find.trim().to_lowercase();
        let mut v: Vec<&ProcessInfo> = self
            .snap
            .processes
            .iter()
            .filter(|pr| {
                needle.is_empty()
                    || pr.name.to_lowercase().contains(&needle)
                    || pr.pid.to_string() == needle
            })
            .collect();
        let desc = self.sort_desc;
        match self.sort {
            1 => v.sort_by(|a, b| if desc { b.pid.cmp(&a.pid) } else { a.pid.cmp(&b.pid) }),
            2 => v.sort_by(|a, b| {
                if desc { b.working_set_kb.cmp(&a.working_set_kb) } else { a.working_set_kb.cmp(&b.working_set_kb) }
            }),
            3 => v.sort_by(|a, b| {
                if desc { b.private_kb.cmp(&a.private_kb) } else { a.private_kb.cmp(&b.private_kb) }
            }),
            _ => v.sort_by(|a, b| if desc { b.name.to_lowercase().cmp(&a.name.to_lowercase()) } else { a.name.to_lowercase().cmp(&b.name.to_lowercase()) }),
        }
        v
    }

    pub fn paint_section(&self, d: &Draw, hits: &mut Vec<Hit>, area: R) {
        match self.section {
            0 => self.sec_overview(d, hits, area),
            1 => self.sec_processes(d, hits, area),
            2 => self.sec_priority(d, area),
            3 => self.sec_pages(d, area),
            4 => self.sec_ranges(d, area),
            5 => self.sec_files(d, hits, area),
            _ => self.sec_details(d, area),
        }
    }

    fn sec_overview(&self, d: &Draw, hits: &mut Vec<Hit>, area: R) {
        let p = d.p;
        let gap = d.px(14.0);
        let right_w = ((area.w as f32 * 0.32) as i32).clamp(d.px(240.0), d.px(330.0));
        let left = R::new(area.x, area.y, area.w - right_w - gap, area.h);
        let right = R::new(left.right() + gap, area.y, right_w, area.h);

        self.card(d, left);
        let body = self.card_title(d, left, self.tr("Largest working sets", "Tập làm việc lớn nhất"), self.tr("live", "trực tiếp"));
        let procs = self.visible();
        let rows: Vec<Vec<String>> = procs
            .iter()
            .take(9)
            .map(|pr| vec![pr.name.clone(), format_kb(pr.working_set_kb), format_kb(pr.private_kb)])
            .collect();
        let cols = [
            Col { title: self.tr("Process", "Tiến trình"), w: 0, right: false, id: None },
            Col { title: self.tr("Working set", "Tập làm việc"), w: 108, right: true, id: None },
            Col { title: self.tr("Private", "Riêng"), w: 96, right: true, id: None },
        ];
        let footer_h = d.px(34.0);
        let table = R::new(body.x, body.y, body.w, body.h - footer_h);
        let mut end = self.table(d, hits, table, &cols, &rows, 30, 0, None);
        end += d.px(4.0);
        let link = R::new(body.x + d.px(18.0), body.bottom() - footer_h, body.w - d.px(36.0), footer_h);
        let hot = self.hover == ID_VIEW_ALL;
        d.text_left(
            &self.tr("View all {n} processes", "Xem tất cả {n} tiến trình").replace("{n}", &self.snap.processes.len().to_string()),
            link,
            d.f.small_bold,
            if hot { p.accent } else { p.text_dim },
        );
        d.icon(I_CHEVRON_RIGHT, link.right() - d.px(7.0), link.cy(), d.px(13.0), if hot { p.accent } else { p.text_muted });
        hits.push(Hit { id: ID_VIEW_ALL, r: link });

        self.card(d, right);
        let rb = self.card_title(d, right, self.tr("System", "Hệ thống"), "");
        let pad = d.px(18.0);
        let items = [
            (
                self.tr("Commit charge", "Mức cam kết"),
                format!(
                    "{:.1} / {:.1} GB",
                    self.snap.commit_total_kb as f32 / 1_048_576.0,
                    self.snap.commit_limit_kb as f32 / 1_048_576.0
                ),
            ),
            (self.tr("System cache", "Bộ nhớ đệm hệ thống"), format_kb(self.snap.system_cache_kb)),
            (self.tr("Handles", "Đối tượng"), group(self.snap.handle_count as u64)),
            (self.tr("Threads", "Luồng"), group(self.snap.thread_count as u64)),
            (self.tr("Processes", "Tiến trình"), group(self.snap.process_count as u64)),
            (self.tr("Load", "Tải"), format!("{}%", self.snap.load_percent)),
        ];
        let row_h = d.px(30.0);
        let mut y = rb.y + d.px(2.0);
        for (k, v) in items {
            let rr = R::new(rb.x + pad, y, rb.w - pad * 2, row_h);
            self.key_row(d, rr, k, &v);
            y += row_h;
            if y + row_h < rb.bottom() {
                d.hline(rr.x, rr.bottom() - 1, rr.w, d.p.line_soft);
            }
        }
        let used = self.snap.used_phys_kb();
        let meter_y = y + d.px(10.0);
        d.text_left(self.tr("RAM in use", "RAM đang dùng"), R::new(rb.x + pad, meter_y, rb.w - pad * 2, d.px(16.0)), d.f.caption, p.text_muted);
        self.meter(d, R::new(rb.x + pad, meter_y + d.px(20.0), rb.w - pad * 2, d.px(8.0)), frac(used, self.snap.total_phys_kb), p.accent);
    }

    fn sec_processes(&self, d: &Draw, hits: &mut Vec<Hit>, area: R) {
        let p = d.p;
        self.card(d, area);
        let pad = d.px(18.0);
        d.text_left(self.tr("Processes", "Tiến trình"), R::new(area.x + pad, area.y + d.px(14.0), d.px(200.0), d.px(22.0)), d.f.h2, p.text);

        let field = R::new(area.right() - pad - d.px(248.0), area.y + d.px(12.0), d.px(248.0), d.px(30.0));
        d.round(field, d.px(7.0) as f32, p.panel_soft);
        d.stroke_round(field, d.px(7.0) as f32, if self.find_focus { p.accent } else { p.line_soft }, 1.0);
        d.icon(I_SEARCH, field.x + d.px(14.0), field.cy(), d.px(14.0), p.text_muted);
        let text_r = R::new(field.x + d.px(28.0), field.y, field.w - d.px(38.0), field.h);
        if self.find.is_empty() && !self.find_focus {
            d.text_left(self.tr("Filter by name or PID", "Lọc theo tên hoặc PID"), text_r, d.f.small, p.text_muted);
        } else {
            let shown: String = if self.find_focus { format!("{}|", self.find) } else { self.find.clone() };
            d.text_left(&shown, text_r, d.f.small, p.text);
        }
        hits.push(Hit { id: ID_FIND, r: field });

        let procs = self.visible();
        let rows: Vec<Vec<String>> = procs
            .iter()
            .map(|pr| {
                vec![
                    pr.name.clone(),
                    pr.pid.to_string(),
                    format_kb(pr.working_set_kb),
                    format_kb(pr.private_kb),
                    format_kb(pr.pagefile_kb),
                    group(pr.faults as u64),
                ]
            })
            .collect();
        let cols = [
            Col { title: self.tr("Process", "Tiến trình"), w: 0, right: false, id: Some(ID_SORT_NAME) },
            Col { title: "PID", w: 74, right: true, id: Some(ID_SORT_PID) },
            Col { title: self.tr("Working set", "Tập làm việc"), w: 112, right: true, id: Some(ID_SORT_WS) },
            Col { title: self.tr("Private", "Riêng"), w: 98, right: true, id: Some(ID_SORT_PRIV) },
            Col { title: self.tr("Page file", "Tệp trang"), w: 96, right: true, id: None },
            Col { title: self.tr("Faults", "Lỗi trang"), w: 96, right: true, id: None },
        ];
        let sort_mark = match self.sort {
            1 => Some((1, self.sort_desc)),
            2 => Some((2, self.sort_desc)),
            3 => Some((3, self.sort_desc)),
            _ => Some((0, self.sort_desc)),
        };
        let head_h = d.px(34.0);
        let foot_h = d.px(30.0);
        let table = R::new(area.x, area.y + d.px(47.0), area.w, area.h - d.px(47.0) - head_h - foot_h + d.px(6.0));
        let end = self.table(d, hits, table, &cols, &rows, 29, self.scroll, sort_mark);
        let _ = end;

        let foot = R::new(area.x + pad, area.bottom() - foot_h - d.px(4.0), area.w - pad * 2, foot_h);
        d.text_left(
            &self.tr("Showing {shown} of {total} processes", "Đang hiển thị {shown} trong tổng số {total} tiến trình")
                .replace("{shown}", &rows.len().to_string())
                .replace("{total}", &self.snap.process_count.to_string()),
            foot,
            d.f.caption,
            p.text_muted,
        );
        d.text_right(self.tr("Click a column to sort · Esc clears the filter", "Nhấn vào cột để sắp xếp · Esc xóa bộ lọc"), foot, d.f.caption, p.text_muted);
    }

    fn sec_priority(&self, d: &Draw, area: R) {
        let p = d.p;
        self.card(d, area);
        let body = self.card_title(d, area, self.tr("Working set by priority class", "Tập làm việc theo lớp ưu tiên"), self.tr("processor scheduling class", "lớp ưu tiên của bộ xử lý"));
        let pad = d.px(20.0);
        let total: u64 = self.buckets.iter().map(|b| b.2).sum::<u64>().max(1);
        let row_h = ((body.h - d.px(16.0)) / self.buckets.len().max(1) as i32).clamp(d.px(40.0), d.px(56.0));
        let mut y = body.y + d.px(8.0);
        let bar_x = body.x + pad + d.px(300.0);
        let bar_w = (body.w - pad * 2 - d.px(300.0) - d.px(150.0)).max(d.px(120.0));
        for (i, (name, count, ws)) in self.buckets.iter().enumerate() {
            let r = R::new(body.x + pad, y, body.w - pad * 2, row_h);
            let color = [p.accent, p.coral, p.amber, p.blue, p.green, p.text_muted][i.min(5)];
            d.dot(r.x + d.px(4.0), r.cy(), d.px(9.0), color);
            d.text_left(name, R::new(r.x + d.px(16.0), r.y, d.px(150.0), r.h), d.f.body, p.text);
            d.text_left(
                &self.tr("{n} procs", "{n} tiến trình").replace("{n}", &group(*count as u64)),
                R::new(r.x + d.px(170.0), r.y, d.px(112.0), r.h),
                d.f.caption,
                p.text_muted,
            );
            let bar = R::new(bar_x, r.cy() - d.px(4.0), bar_w, d.px(8.0));
            self.meter(d, bar, frac(*ws, total), color);
            d.text_right(&format_kb(*ws), R::new(r.right() - d.px(96.0), r.y, d.px(96.0), r.h), d.f.small_bold, p.text);
            y += row_h;
        }
        let foot = R::new(body.x + pad, body.bottom() - d.px(26.0), body.w - pad * 2, d.px(18.0));
        d.text_left(
            self.tr("Classes come from GetPriorityClass; protected processes that deny access are skipped.", "Lớp ưu tiên lấy từ GetPriorityClass; các tiến trình được bảo vệ từ chối truy cập sẽ bị bỏ qua."),
            foot,
            d.f.caption,
            p.text_muted,
        );
    }

    fn sec_pages(&self, d: &Draw, area: R) {
        let p = d.p;
        let gap = d.px(12.0);
        let cols = if area.w >= d.px(720.0) { 4 } else { 2 };
        let cw = (area.w - gap * (cols as i32 - 1)) / cols as i32;
        let ch = d.px(88.0);
        let used = self.snap.used_phys_kb();
        let commit_pct = frac(self.snap.commit_total_kb, self.snap.commit_limit_kb) * 100.0;
        let stats = [
            (self.tr("INSTALLED", "ĐÃ LẮP ĐẶT"), format_kb(self.snap.total_phys_kb), self.tr("physical memory", "bộ nhớ vật lý").to_string()),
            (self.tr("AVAILABLE", "KHẢ DỤNG"), format_kb(self.snap.avail_phys_kb), self.tr("{pct}% free", "{pct}% trống").replace("{pct}", &format!("{:.0}", self.snap.avail_phys_kb as f32 / self.snap.total_phys_kb.max(1) as f32 * 100.0))),
            (self.tr("IN USE", "ĐANG DÙNG"), format_kb(used), self.tr("{pct}% of RAM", "{pct}% RAM").replace("{pct}", &self.snap.load_percent.to_string())),
            (self.tr("COMMIT", "CAM KẾT"), format_kb(self.snap.commit_total_kb), self.tr("{pct}% of limit", "{pct}% giới hạn").replace("{pct}", &format!("{:.0}", commit_pct))),
        ];
        for (i, (cap, val, note)) in stats.iter().enumerate() {
            let col = i as i32 % cols;
            let row = i as i32 / cols;
            let r = R::new(area.x + (cw + gap) * col, area.y + (ch + gap) * row, cw, ch);
            self.card(d, r);
            d.text_left(cap, R::new(r.x + d.px(16.0), r.y + d.px(13.0), r.w - d.px(32.0), d.px(14.0)), d.f.caption, p.text_muted);
            d.text_left(val, R::new(r.x + d.px(16.0), r.y + d.px(30.0), r.w - d.px(32.0), d.px(28.0)), d.f.h2, p.text);
            d.text_left(note, R::new(r.x + d.px(16.0), r.y + d.px(60.0), r.w - d.px(32.0), d.px(16.0)), d.f.caption, p.text_dim);
        }
        let used_h = ch * (if cols == 4 { 1 } else { 2 }) + gap * (if cols == 4 { 0 } else { 1 });
        let mut y = area.y + used_h + gap;

        let card = R::new(area.x, y, area.w, (area.bottom() - y).max(d.px(120.0)));
        self.card(d, card);
        let body = self.card_title(d, card, self.tr("Derived counters", "Bộ đếm suy luận"), self.tr("from the snapshot", "từ ảnh chụp"));
        let pad = d.px(18.0);
        let frames = self.snap.total_phys_kb * 1024 / 4096;
        let free_frames = self.snap.avail_phys_kb * 1024 / 4096;
        let rows = [
            (self.tr("Page size", "Kích thước trang"), self.tr("4096 bytes", "4096 byte").to_string()),
            (self.tr("Total page frames", "Tổng số khung trang"), group(frames)),
            (self.tr("Free page frames", "Khung trang trống"), group(free_frames)),
            (self.tr("Commit headroom", "Dự phòng cam kết"), format_kb(self.snap.commit_limit_kb.saturating_sub(self.snap.commit_total_kb))),
            (self.tr("Captured", "Thời điểm chụp"), self.snap.captured_at.clone()),
        ];
        let row_h = d.px(27.0);
        y = body.y + d.px(4.0);
        for (k, v) in rows {
            let rr = R::new(body.x + pad, y, body.w - pad * 2, row_h);
            self.key_row(d, rr, k, &v);
            y += row_h;
            d.hline(rr.x, rr.bottom() - 1, rr.w, p.line_soft);
        }
    }

    fn sec_ranges(&self, d: &Draw, area: R) {
        let p = d.p;
        self.card(d, area);
        let body = self.card_title(d, area, self.tr("Installed physical span", "Phạm vi vật lý đã lắp đặt"), "");
        let pad = d.px(20.0);
        let span = hex_span(self.snap.total_phys_kb);
        d.text_left(&span, R::new(body.x + pad, body.y + d.px(2.0), body.w - pad * 2, d.px(26.0)), d.f.h2, p.text);

        let bar = R::new(body.x + pad, body.y + d.px(40.0), body.w - pad * 2, d.px(12.0));
        self.meter(d, bar, frac(self.snap.used_phys_kb(), self.snap.total_phys_kb), p.accent);
        d.text_left("0 KB", R::new(bar.x, bar.bottom() + d.px(6.0), d.px(120.0), d.px(14.0)), d.f.caption, p.text_muted);
        d.text_right(&format_kb(self.snap.total_phys_kb), R::new(bar.right() - d.px(120.0), bar.bottom() + d.px(6.0), d.px(120.0), d.px(14.0)), d.f.caption, p.text_muted);

        let frames = self.snap.total_phys_kb * 1024 / 4096;
        let rows = [
            (self.tr("Page frames", "Khung trang"), group(frames)),
            (self.tr("In use", "Đang dùng"), format_kb(self.snap.used_phys_kb())),
            (self.tr("Available", "Khả dụng"), format_kb(self.snap.avail_phys_kb)),
            (self.tr("Snapshot", "Ảnh chụp"), self.snap.captured_at.clone()),
        ];
        let mut y = bar.bottom() + d.px(34.0);
        for (k, v) in rows {
            let rr = R::new(body.x + pad, y, body.w - pad * 2, d.px(28.0));
            self.key_row(d, rr, k, &v);
            y += d.px(28.0);
            d.hline(rr.x, rr.bottom() - 1, rr.w, p.line_soft);
        }

        let callout = R::new(body.x + pad, y + d.px(14.0), body.w - pad * 2, d.px(54.0));
        if callout.bottom() < area.bottom() - d.px(8.0) {
            self.callout(d, callout, self.tr("Exact PFN ranges and page-state counts need the FileInfo driver. This build reports the aggregate span it can measure without it.", "Phạm vi PFN chính xác và số lượng theo trạng thái trang cần trình điều khiển FileInfo. Bản dựng này chỉ báo cáo phạm vi tổng hợp có thể đo được khi không có trình điều khiển này."), 0);
        }
    }

    fn sec_files(&self, d: &Draw, hits: &mut Vec<Hit>, area: R) {
        let p = d.p;
        self.card(d, area);
        let cx = area.cx();
        let iy = area.y + (area.h / 2).min(d.px(150.0)) - d.px(50.0);
        d.fill_circle(cx, iy, d.px(54.0), p.panel_soft);
        d.circle_stroke(cx, iy, d.px(54.0), 1.0, p.line_soft);
        d.icon(I_FOLDER, cx, iy, d.px(24.0), if self.driver { p.accent } else { p.text_muted });

        let tw = (area.w - d.px(120.0)).min(d.px(520.0));
        d.text_center(
            if self.driver { self.tr("FileInfo driver is loaded", "Đã tải trình điều khiển FileInfo") } else { self.tr("File details need the FileInfo driver", "Chi tiết tệp cần trình điều khiển FileInfo") },
            R::new(cx - tw / 2, iy + d.px(40.0), tw, d.px(26.0)),
            d.f.h2,
            p.text,
        );
        let body_text = if self.driver {
            self.tr("The service is present, but this build does not query per-file page counts yet. The tab reports driver presence instead of inventing numbers.", "Dịch vụ đã có mặt, nhưng bản dựng này chưa truy vấn số trang cho từng tệp. Thẻ này chỉ báo cáo sự hiện diện của trình điều khiển thay vì bịa ra con số.")
        } else {
            self.tr("Microsoft's FileInfo driver exposes cached-page ownership per file. Without it, this tab cannot list files, and the other tabs keep working with the aggregate counters Windows reports.", "Trình điều khiển FileInfo của Microsoft cho biết trang đệm thuộc về tệp nào. Khi không có trình điều khiển này, thẻ không thể liệt kê tệp; các thẻ khác vẫn hoạt động với các bộ đếm tổng hợp do Windows cung cấp.")
        };
        d.text_wrap(
            body_text,
            R::new(cx - tw / 2, iy + d.px(70.0), tw, d.px(46.0)),
            d.f.small,
            p.text_dim,
        );
        let btn = R::new(cx - d.px(76.0), iy + d.px(126.0), d.px(152.0), d.px(32.0));
        self.button(d, hits, btn, ID_DRIVER_CHECK, None, self.tr("Re-check driver", "Kiểm tra lại trình điều khiển"), Btn::Soft);
    }

    fn sec_details(&self, d: &Draw, area: R) {
        let p = d.p;
        let gap = d.px(14.0);
        let lw = (area.w - gap) / 2;
        let left = R::new(area.x, area.y, lw, area.h);
        let right = R::new(left.right() + gap, area.y, area.w - lw - gap, area.h);

        self.card(d, left);
        let lb = self.card_title(d, left, self.tr("Application", "Ứng dụng"), "");
        let pad = d.px(18.0);
        let bits = if std::mem::size_of::<usize>() == 8 { "x64" } else { "x86" };
        let profile = if cfg!(debug_assertions) { "debug" } else { "release" };
        let rows = [
            (self.tr("Product", "Sản phẩm"), "RAMMap RS".to_string()),
            (self.tr("Version", "Phiên bản"), env!("CARGO_PKG_VERSION").to_string()),
            (self.tr("Runtime", "Môi trường chạy"), format!("Rust · Win32 · {} · {}", bits, profile)),
            (self.tr("Collector", "Bộ thu thập"), if self.live { self.tr("live counters", "bộ đếm trực tiếp").to_string() } else { self.tr("snapshot file", "tệp ảnh chụp").to_string() }),
            (self.tr("Executable", "Tệp thực thi"), self.exe.clone()),
        ];
        let mut y = lb.y + d.px(4.0);
        for (k, v) in rows {
            let rr = R::new(lb.x + pad, y, lb.w - pad * 2, d.px(28.0));
            self.key_row(d, rr, k, &v);
            y += d.px(28.0);
            d.hline(rr.x, rr.bottom() - 1, rr.w, p.line_soft);
        }
        y += d.px(14.0);
        d.text_left(self.tr("SHORTCUTS", "PHÍM TẮT"), R::new(lb.x + pad, y, lb.w - pad * 2, d.px(16.0)), d.f.caption, p.text_muted);
        y += d.px(20.0);
        let keys = [
            ("F5", self.tr("Refresh now", "Làm mới ngay")),
            ("Ctrl+F", self.tr("Focus the process filter", "Đặt tiêu điểm vào bộ lọc tiến trình")),
            ("Ctrl+S", self.tr("Save a snapshot", "Lưu ảnh chụp")),
            ("Ctrl+O", self.tr("Open a snapshot", "Mở ảnh chụp")),
            ("Esc", self.tr("Close the drawer or clear the filter", "Đóng ngăn cài đặt hoặc xóa bộ lọc")),
        ];
        for (key, what) in keys {
            let rr = R::new(lb.x + pad, y, lb.w - pad * 2, d.px(24.0));
            let chip = R::new(rr.x, rr.y + d.px(3.0), d.px(54.0), d.px(18.0));
            d.round(chip, d.px(5.0) as f32, p.panel_soft);
            d.text_center(key, chip, d.f.caption, p.text_dim);
            d.text_left(what, R::new(rr.x + d.px(64.0), rr.y, rr.w - d.px(64.0), rr.h), d.f.small, p.text_dim);
            y += d.px(24.0);
        }
        y += d.px(12.0);
        d.text_left(
            "Tác giả: Tài Tăng · RAMMap RS 0.3.2",
            R::new(lb.x + pad, y, lb.w - pad * 2, d.px(16.0)),
            d.f.caption,
            p.text_muted,
        );

        self.card(d, right);
        let rb = self.card_title(d, right, self.tr("Registry & files", "Registry & tệp"), "");
        let rows = [
            (self.tr("Settings key", "Khóa cài đặt"), "HKCU\\Software\\RamMapRs".to_string()),
            (self.tr("Colors", "Màu sắc"), "HKCU\\…\\RamMapRs\\ColorMap".to_string()),
            (self.tr("Autorun", "Tự chạy"), if self.autorun { self.tr("Enabled (HKCU Run)", "Đã bật (HKCU Run)").to_string() } else { self.tr("Disabled", "Đã tắt").to_string() }),
            (self.tr("Snapshot file", "Tệp ảnh chụp"), if self.snap_path.is_empty() { self.tr("none loaded", "chưa tải").to_string() } else { self.snap_path.clone() }),
        ];
        let mut y = rb.y + d.px(4.0);
        for (k, v) in rows {
            let rr = R::new(rb.x + pad, y, rb.w - pad * 2, d.px(28.0));
            self.key_row(d, rr, k, &v);
            y += d.px(28.0);
            d.hline(rr.x, rr.bottom() - 1, rr.w, p.line_soft);
        }
        let note = R::new(rb.x + pad, y + d.px(16.0), rb.w - pad * 2, rb.bottom() - y - d.px(24.0));
        if note.h > d.px(40.0) {
            self.callout(d, note, self.tr("Settings live in HKCU, so the app needs no elevation to remember your choices. Emptying cached lists still needs the SeProfileSingleProcess privilege and an elevated token.", "Cài đặt được lưu trong HKCU nên ứng dụng không cần quyền nâng cao để ghi nhớ lựa chọn của bạn. Tuy nhiên, việc dọn danh sách bộ nhớ đệm vẫn cần đặc quyền SeProfileSingleProcess và token ở chế độ nâng cao."), 0);
        }
    }

    pub fn callout(&self, d: &Draw, r: R, text: &str, tone: u8) {
        let p = d.p;
        let color = if tone == 1 { p.danger } else { p.text_muted };
        d.round(r, d.px(9.0) as f32, p.panel_soft);
        d.icon(if tone == 1 { I_WARNING } else { I_INFO }, r.x + d.px(20.0), r.cy(), d.px(15.0), color);
        d.text_wrap(text, R::new(r.x + d.px(38.0), r.y + d.px(7.0), r.w - d.px(52.0), r.h - d.px(10.0)), d.f.caption, p.text_dim);
    }

    pub fn table(
        &self,
        d: &Draw,
        hits: &mut Vec<Hit>,
        r: R,
        cols: &[Col<'_>],
        rows: &[Vec<String>],
        row_h: i32,
        scroll: i32,
        sort: Option<(usize, bool)>,
    ) -> i32 {
        let p = d.p;
        let mut widths: Vec<i32> = Vec::new();
        let fixed: i32 = cols.iter().filter(|c| c.w > 0).map(|c| d.px(c.w as f32)).sum();
        let flex = (r.w - fixed).max(d.px(90.0));
        for c in cols {
            widths.push(if c.w == 0 { flex } else { d.px(c.w as f32) });
        }
        let head_h = d.px(26.0);
        let x = r.x;
        let mut cx = x;
        for (i, c) in cols.iter().enumerate() {
            let cell = R::new(cx + d.px(10.0), r.y, widths[i] - d.px(20.0), head_h);
            let mut label = c.title.to_string();
            if let (Some((sc, desc)), Some(id)) = (sort, c.id) {
                if sc == i {
                    label.push(' ');
                    label.push(if desc { '↓' } else { '↑' });
                }
                if self.hover == id {
                    hits.push(Hit { id, r: R::new(cx, r.y, widths[i], head_h) });
                }
            }
            if c.right {
                d.text_right(&label, cell, d.f.caption, p.text_muted);
            } else {
                d.text_left(&label, cell, d.f.caption, p.text_muted);
            }
            cx += widths[i];
        }
        d.hline(x, r.y + head_h - 1, r.w, p.line);

        let body = R::new(r.x, r.y + head_h, r.w, r.h - head_h - d.px(2.0));
        self.scroll_area.set(body);
        let rh = d.px(row_h as f32);
        let visible = (body.h / rh).max(0);
        let max_scroll = (rows.len() as i32 - visible).max(0);
        self.max_scroll.set(max_scroll);
        let top = scroll.clamp(0, max_scroll);
        let end = (top + visible).min(rows.len() as i32);

        for i in top..end {
            let y = body.y + (i - top) * rh;
            let rr = R::new(body.x, y, body.w, rh);
            let id = ROW_BASE + (i - top) as u16;
            if self.hover == id {
                d.round(rr.inset_xy(d.px(6.0), 0), d.px(5.0) as f32, p.panel_hi);
            }
            let mut cx = x;
            for (ci, c) in cols.iter().enumerate() {
                let cell = R::new(cx + d.px(10.0), y, widths[ci] - d.px(20.0), rh);
                let val = rows[i as usize].get(ci).map(|s| s.as_str()).unwrap_or("");
                let font = if ci == 0 { d.f.body } else { d.f.small };
                let color = if ci == 0 { p.text } else { p.text_dim };
                if c.right {
                    d.text_right(val, cell, font, color);
                } else {
                    d.text_left(val, cell, font, color);
                }
                cx += widths[ci];
            }
            d.hline(body.x + d.px(6.0), rr.bottom() - 1, body.w - d.px(12.0), p.line_soft);
            hits.push(Hit { id, r: rr });
        }
        if rows.is_empty() {
            d.text_center(self.tr("No rows match the current filter", "Không có hàng nào khớp với bộ lọc hiện tại"), R::new(body.x, body.y + d.px(20.0), body.w, d.px(24.0)), d.f.small, p.text_muted);
        }

        if max_scroll > 0 {
            let track = R::new(body.right() - d.px(6.0), body.y + d.px(4.0), d.px(3.0), body.h - d.px(8.0));
            d.round(track, 2.0, p.line_soft);
            let thumb_h = ((track.h as f32) * (visible as f32 / rows.len() as f32)).max(d.px(16.0) as f32) as i32;
            let travel = track.h - thumb_h;
            let ty = track.y + ((top as f32 / max_scroll as f32) * travel as f32).round() as i32;
            d.round(R::new(track.x, ty, track.w, thumb_h), 2.0, p.text_muted);
        }
        body.bottom()
    }
}
