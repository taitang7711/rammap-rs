// Window chrome, navigation, summary strip, overlays, and the hit-test map.
use super::App;
use super::gfx::*;
use super::theme::{self, Palette};
use rammap_core::model::format_kb;

#[link(name = "user32")]
extern "system" {
    fn DrawIconEx(hdc: isize, x: i32, y: i32, icon: isize, cx: i32, cy: i32, step: u32, brush: isize, flags: u32) -> i32;
}

// Element ids shared with the message loop.
pub const ID_MIN: u16 = 1;
pub const ID_MAX: u16 = 2;
pub const ID_CLOSE: u16 = 3;
pub const ID_REFRESH: u16 = 10;
pub const ID_EMPTY: u16 = 11;
pub const ID_MORE: u16 = 12;
pub const ID_SETTINGS: u16 = 13;
pub const ID_NAV_BASE: u16 = 20;
pub const ID_FIND: u16 = 30;
pub const ID_EMPTY_BASE: u16 = 40;
pub const ID_SAVE: u16 = 50;
pub const ID_OPEN: u16 = 51;
pub const ID_SET_CLOSE: u16 = 60;
pub const ID_THEME_DARK: u16 = 61;
pub const ID_THEME_LIGHT: u16 = 62;
pub const ID_AUTO: u16 = 63;
pub const ID_INT_MINUS: u16 = 64;
pub const ID_INT_PLUS: u16 = 65;
pub const ID_PAUSE_MIN: u16 = 66;
pub const ID_AUTORUN: u16 = 67;
pub const ID_START_MIN: u16 = 68;
pub const ID_RESET_COLORS: u16 = 69;
pub const ID_COLOR_BASE: u16 = 70;
pub const ID_SORT_NAME: u16 = 80;
pub const ID_SORT_PRIV: u16 = 81;
pub const ID_SORT_WS: u16 = 82;
pub const ID_SORT_PID: u16 = 83;
pub const ID_VIEW_ALL: u16 = 90;
pub const ID_DRIVER_CHECK: u16 = 100;
pub const ID_SET_GENERAL: u16 = 110;
pub const ID_SET_SCHEDULE: u16 = 111;
pub const ID_EMPTY_SCHED: u16 = 112;
pub const ID_EMPTY_INT_MINUS: u16 = 113;
pub const ID_EMPTY_INT_PLUS: u16 = 114;
pub const ID_EMPTY_KEY_BASE: u16 = 115;
pub const ID_EMPTY_RUN_NOW: u16 = 119;
pub const ID_LANG_EN: u16 = 120;
pub const ID_LANG_VI: u16 = 121;
// Main-toolbar quick Empty chips and their Run-now button.
pub const ID_QUICK_KEY_BASE: u16 = 122;
pub const ID_QUICK_RUN: u16 = 126;
pub const ROW_BASE: u16 = 500;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Btn {
    Primary,
    Ghost,
    Soft,
}

pub fn compact(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.2}M", n as f64 / 1_000_000.0)
    } else if n >= 100_000 {
        format!("{:.0}K", n as f64 / 1000.0)
    } else if n >= 10_000 {
        format!("{:.1}K", n as f64 / 1000.0)
    } else {
        group(n)
    }
}

pub fn group(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    let len = s.len();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (len - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

pub fn frac(part: u64, whole: u64) -> f32 {
    if whole == 0 {
        0.0
    } else {
        (part as f64 / whole as f64).clamp(0.0, 1.0) as f32
    }
}

pub fn clock_of(s: &str) -> String {
    if s.len() >= 19 {
        s[11..19].to_string()
    } else {
        s.to_string()
    }
}

pub fn hex_span(total_kb: u64) -> String {
    let bytes = total_kb.saturating_mul(1024);
    let last = bytes.saturating_sub(1);
    format!("0x0000_0000  –  0x{:04X}_{:04X}", (last >> 32) & 0xFFFF, last & 0xFFFF_FFFF)
}

impl App {
    fn tr_section_name(&self, i: usize) -> &str {
        match i {
            0 => self.tr("Overview", "Tổng quan"),
            1 => self.tr("Processes", "Tiến trình"),
            2 => self.tr("Priority summary", "Tóm tắt theo ưu tiên"),
            3 => self.tr("Physical pages", "Trang bộ nhớ vật lý"),
            4 => self.tr("Physical ranges", "Phạm vi vật lý"),
            5 => self.tr("File summary", "Tóm tắt tệp"),
            _ => self.tr("Details", "Chi tiết"),
        }
    }

    fn tr_section_sub(&self, i: usize) -> &str {
        match i {
            0 => self.tr("Live physical memory and the largest working sets.", "Bộ nhớ vật lý trực tiếp và các tập làm việc lớn nhất."),
            1 => self.tr("Working set and private bytes for every visible process.", "Tập làm việc và byte riêng của mọi tiến trình hiển thị."),
            2 => self.tr("Working set grouped by the priority class Windows reports.", "Tập làm việc được nhóm theo lớp ưu tiên do Windows báo cáo."),
            3 => self.tr("Page-frame inventory computed from the system counters.", "Danh sách khung trang được tính từ các bộ đếm hệ thống."),
            4 => self.tr("Physical address span of the installed memory.", "Phạm vi địa chỉ vật lý của bộ nhớ đã lắp đặt."),
            5 => self.tr("Per-file cached pages, available when the FileInfo driver is loaded.", "Trang đệm theo từng tệp, có khi trình điều khiển FileInfo được tải."),
            _ => self.tr("Build, runtime, and the registry values this app owns.", "Bản dựng, môi trường chạy và các giá trị registry do ứng dụng quản lý."),
        }
    }

    fn tr_empty_label(&self, i: usize) -> &str {
        match i {
            0 => self.tr("Empty Working Sets", "Dọn tập làm việc"),
            1 => self.tr("Flush Modified Page List", "Xả danh sách trang đã sửa"),
            2 => self.tr("Purge Standby List", "Dọn danh sách dự phòng"),
            _ => self.tr("Purge Priority 0 Standby List", "Dọn danh sách dự phòng ưu tiên 0"),
        }
    }

    pub fn paint(&mut self, hdc: isize) {
        let pal = self.pal();
        let w = self.client_w.max(1);
        let h = self.client_h.max(1);
        let mut d = match Draw::new(hdc, self.fonts, pal, self.scale, self.dark) {
            Some(d) => d,
            None => return,
        };
        let mut hits: Vec<Hit> = Vec::new();
        d.fill(R::new(0, 0, w, h), pal.bg);

        let th = d.px(theme::TITLE_H as f32);
        let sh = d.px(theme::STATUS_H as f32);
        let sw = d.px(theme::SIDEBAR_W as f32);
        let side = R::new(0, th, sw, h - th - sh);

        self.paint_titlebar(&d, &mut hits);
        self.paint_sidebar(&d, &mut hits, side);
        self.paint_content(&d, &mut hits, R::new(sw, th, w - sw, h - th - sh));
        self.paint_status(&d, R::new(0, h - sh, w, sh));

        if self.menu_empty {
            self.paint_menu_empty(&d, &mut hits, th);
        }
        if self.menu_more {
            self.paint_menu_more(&d, &mut hits, th);
        }
        if self.settings_open {
            self.paint_drawer(&d, &mut hits, th, h);
        }
        self.paint_toast(&d, R::new(0, h - sh, w, sh));
        self.hits = hits;
    }

    fn paint_titlebar(&self, d: &Draw, hits: &mut Vec<Hit>) {
        let p = d.p;
        let w = self.client_w;
        let th = d.px(theme::TITLE_H as f32);
        d.fill(R::new(0, 0, w, th), p.bg);

        let icon = d.px(20.0);
        let ix = d.px(18.0);
        let iy = (th - icon) / 2;
        self.draw_app_icon(d, R::new(ix, iy, icon, icon));

        let tx = ix + icon + d.px(11.0);
        let brand_w = d.measure("RAMMap RS", d.f.brand) + d.px(10.0);
        d.text_left("RAMMap RS", R::new(tx, 0, brand_w, th), d.f.brand, p.text);
        let chip = R::new(tx + brand_w, th / 2 - d.px(9.0), d.px(44.0), d.px(18.0));
        d.round(chip, d.px(9.0) as f32, p.panel_soft);
        d.stroke_round(chip, d.px(9.0) as f32, p.line_soft, 1.0);
        d.text_center("v0.3.2", chip, d.f.caption, p.text_muted);

        let bw = d.px(46.0);
        let buttons = [(ID_CLOSE, I_CLOSE, true), (ID_MAX, I_MAXIMIZE, false), (ID_MIN, I_MINIMIZE, false)];
        for (id, glyph, danger) in buttons {
            let r = R::new(w - bw * (match id { ID_CLOSE => 1, ID_MAX => 2, _ => 3 }), 0, bw, th);
            let hot = self.hover == id;
            if hot {
                d.fill(r, if danger { p.danger } else { p.panel_hi });
            }
            let color = if hot && danger { 0xFFFFFFFF } else { p.text_dim };
            d.icon(glyph, r.cx(), r.cy(), d.px(15.0), color);
            hits.push(Hit { id, r });
        }
        d.hline(0, th - 1, w, p.line_soft);
    }

    fn paint_sidebar(&self, d: &Draw, hits: &mut Vec<Hit>, area: R) {
        let p = d.p;
        d.fill(area, p.sidebar);
        d.vline(area.right() - 1, area.y, area.h, p.line_soft);

        let cap_y = area.y + d.px(18.0);
        d.text_left(
            self.tr("WORKSPACE", "KHÔNG GIAN LÀM VIỆC"),
            R::new(area.x + d.px(24.0), cap_y, area.w - d.px(40.0), d.px(16.0)),
            d.f.caption,
            p.text_muted,
        );

        let item_h = d.px(37.0);
        let gap = d.px(2.0);
        let mut y = cap_y + d.px(26.0);
        let iw = area.w - d.px(24.0);
        for i in 0..theme::SECTION_NAMES.len() {
            let r = R::new(area.x + d.px(12.0), y, iw, item_h);
            let id = ID_NAV_BASE + i as u16;
            let active = self.section == i;
            let hot = self.hover == id;
            if active {
                d.round(r, d.px(8.0) as f32, p.panel_hi);
            } else if hot {
                d.round(r, d.px(8.0) as f32, p.panel_soft);
            }
            let glyph = [I_GRID, I_LIST, I_BARS, I_LAYERS, I_RULER, I_FOLDER, I_INFO][i];
            let tint = if active { p.accent } else if hot { p.text } else { p.text_dim };
            let gx = r.x + d.px(19.0);
            d.icon(glyph, gx, r.cy(), d.px(16.0), tint);
            let label = R::new(gx + d.px(17.0), r.y, r.w - d.px(80.0), r.h);
            d.text_left(self.tr_section_name(i), label, if active { d.f.body_bold } else { d.f.body }, if active { p.text } else { p.text_dim });
            if i == 1 {
                let n = compact(self.snap.process_count as u64);
                d.text_right(&n, R::new(r.right() - d.px(46.0), r.y, d.px(30.0), r.h), d.f.small_bold, p.text_muted);
            }
            hits.push(Hit { id, r });
            y += item_h + gap;
        }

        // Footer: privilege + driver truth + build stamp.
        let footer_h = d.px(84.0);
        let fy = area.bottom() - footer_h;
        d.hline(area.x + d.px(16.0), fy - d.px(10.0), area.w - d.px(32.0), p.line_soft);
        let (label, dot) = if self.is_admin { (self.tr("Administrator", "Quản trị viên"), p.green) } else { (self.tr("Standard user", "Người dùng thường"), p.amber) };
        let py = fy + d.px(2.0);
        d.dot(area.x + d.px(26.0), py + d.px(8.0), d.px(7.0), dot);
        d.text_left(label, R::new(area.x + d.px(38.0), py, area.w - d.px(50.0), d.px(16.0)), d.f.small, p.text_dim);

        let drv = if self.driver { self.tr("FileInfo driver detected", "Đã phát hiện trình điều khiển FileInfo") } else { self.tr("FileInfo driver not detected", "Không phát hiện trình điều khiển FileInfo") };
        d.text_left(drv, R::new(area.x + d.px(24.0), py + d.px(20.0), area.w - d.px(36.0), d.px(14.0)), d.f.caption, p.text_muted);
        d.text_left("Rust · Win32 · GDI+", R::new(area.x + d.px(24.0), py + d.px(36.0), area.w - d.px(36.0), d.px(14.0)), d.f.caption, p.text_muted);
    }

    fn paint_content(&self, d: &Draw, hits: &mut Vec<Hit>, area: R) {
        let p = d.p;
        let pad = d.px(theme::PAD as f32);
        let x = area.x + pad;
        let cw = area.w - pad * 2;
        let mut y = area.y + d.px(20.0);

        let bh = d.px(34.0);
        let by = y + d.px(2.0);
        let settings_r = R::new(x + cw - bh, by, bh, bh);
        let empty_r = R::new(settings_r.x - d.px(8.0) - d.px(128.0), by, d.px(128.0), bh);
        let more_r = R::new(empty_r.x - d.px(8.0) - bh, by, bh, bh);
        let refresh_r = R::new(more_r.x - d.px(8.0) - d.px(104.0), by, d.px(104.0), bh);

        let text_w = (refresh_r.x - x - d.px(24.0)).max(d.px(120.0));
        d.text_left(self.tr_section_name(self.section), R::new(x, y, text_w, d.px(28.0)), d.f.h1, p.text);
        d.text_left(
            self.tr_section_sub(self.section),
            R::new(x, y + d.px(28.0), text_w, d.px(18.0)),
            d.f.small,
            p.text_dim,
        );

        self.button(d, hits, refresh_r, ID_REFRESH, Some(I_REFRESH), self.tr("Refresh", "Làm mới"), Btn::Ghost);
        self.icon_button(d, hits, more_r, ID_MORE, I_DOTS);
        self.button(d, hits, empty_r, ID_EMPTY, Some(I_BOLT), self.tr("Empty", "Dọn"), Btn::Primary);
        self.icon_button(d, hits, settings_r, ID_SETTINGS, I_SLIDERS);

        // Quick Empty row: four persisted command chips plus a one-click Run now.
        let qy = y + d.px(52.0);
        let qh = d.px(28.0);
        let gap = d.px(6.0);
        let run_w = d.px(104.0);
        let chip_w = ((cw - run_w - gap * 5) / 4).clamp(d.px(58.0), d.px(122.0));
        let keys = ["ew", "em", "et", "e0"];
        let labels = [
            self.tr("WS", "WS"),
            self.tr("Modified", "Đã sửa"),
            self.tr("Standby", "Dự phòng"),
            self.tr("Priority 0", "P0"),
        ];
        for i in 0..4usize {
            let cr = R::new(x + (i as i32) * (chip_w + gap), qy, chip_w, qh);
            let id = ID_QUICK_KEY_BASE + i as u16;
            let on = self.empty_keys.split(',').any(|k| k == keys[i]);
            if on {
                d.round(cr, d.px(7.0) as f32, p.accent_soft);
                d.stroke_round(cr, d.px(7.0) as f32, p.accent, 1.0);
            } else if self.hover == id {
                d.round(cr, d.px(7.0) as f32, p.panel_soft);
            } else {
                d.stroke_round(cr, d.px(7.0) as f32, p.line_soft, 1.0);
            }
            d.fill_circle(cr.x + d.px(10.0), cr.cy(), d.px(6.0), if on { p.accent } else { p.text_muted });
            d.text_left(labels[i], R::new(cr.x + d.px(18.0), cr.y, cr.w - d.px(22.0), cr.h),
                d.f.small, if on { p.text } else { p.text_dim });
            hits.push(Hit { id, r: cr });
        }
        let run_r = R::new(x + 4i32 * (chip_w + gap), qy, run_w, qh);
        self.button(d, hits, run_r, ID_QUICK_RUN, Some(I_BOLT), self.tr("Run now", "Chạy ngay"), Btn::Primary);

        y += d.px(96.0);
        if self.section <= 5 {
            let card = R::new(x, y, cw, d.px(theme::SUMMARY_H as f32));
            self.paint_summary(d, card);
            y += card.h + d.px(16.0);
        }
        let body = R::new(x, y, cw, (area.bottom() - d.px(16.0) - y).max(d.px(40.0)));
        self.paint_section(d, hits, body);
    }

    fn paint_summary(&self, d: &Draw, r: R) {
        let p = d.p;
        d.round(r, d.px(theme::CARD_R as f32) as f32, p.panel);
        d.stroke_round(r, d.px(theme::CARD_R as f32) as f32, p.line_soft, 1.0);
        let inner = r.inset(d.px(18.0));
        let used = self.snap.used_phys_kb();
        let total = self.snap.total_phys_kb;
        let f = frac(used, total);

        let dd = d.px(64.0);
        let dcx = inner.x + dd / 2;
        let dcy = inner.cy();
        let ring = 7.0;
        d.circle_stroke(dcx, dcy, dd, ring, p.line_soft);
        if f > 0.001 {
            d.arc(dcx, dcy, dd, ring, -90.0, 360.0 * f, p.accent);
        }
        d.text_center(&format!("{:.0}%", f * 100.0), R::new(dcx - dd / 2, dcy - d.px(9.0), dd, d.px(18.0)), d.f.body_bold, p.text);

        let stats_w = if inner.w >= d.px(820.0) { d.px(156.0) } else { 0 };
        let c2 = R::new(inner.x + dd + d.px(18.0), inner.y, d.px(196.0), inner.h);
        d.text_left(self.tr("PHYSICAL MEMORY", "BỘ NHỚ VẬT LÝ"), R::new(c2.x, c2.y + d.px(4.0), c2.w, d.px(14.0)), d.f.caption, p.text_muted);
        d.text_left(&format_kb(used), R::new(c2.x, c2.y + d.px(18.0), c2.w, d.px(32.0)), d.f.num, p.text);
        d.text_left(
            &self.tr("of {total}  ·  load {pct}%", "trong {total}  ·  tải {pct}%")
                .replace("{total}", &format_kb(total))
                .replace("{pct}", &self.snap.load_percent.to_string()),
            R::new(c2.x, c2.y + d.px(52.0), c2.w, d.px(16.0)),
            d.f.small,
            p.text_dim,
        );

        let legend_x = c2.right() + d.px(20.0);
        let avail_w = inner.right() - legend_x - if stats_w > 0 { stats_w + d.px(24.0) } else { 0 };
        if avail_w > d.px(180.0) {
            let bw = avail_w;
            let bar = R::new(legend_x, inner.y + d.px(10.0), bw, d.px(10.0));
            d.round(bar, d.px(5.0) as f32, p.line_soft);
            let fill_w = ((bw as f32) * f).round() as i32;
            if fill_w > 0 {
                d.round(R::new(bar.x, bar.y, fill_w.max(d.px(10.0)), bar.h), d.px(5.0) as f32, p.accent);
            }
            let items = [
                (self.tr("In use", "Đang dùng"), format_kb(used), p.accent),
                (self.tr("Available", "Khả dụng"), format_kb(self.snap.avail_phys_kb), p.text_muted),
                (self.tr("System cache", "Bộ nhớ đệm hệ thống"), format_kb(self.snap.system_cache_kb), p.blue),
                (self.tr("Commit", "Cam kết"), format_kb(self.snap.commit_total_kb), p.green),
            ];
            let cell_w = bw / 2;
            for (i, (name, val, color)) in items.iter().enumerate() {
                let col = i % 2;
                let row = i / 2;
                let cx = legend_x + cell_w * col as i32;
                let cy = inner.y + d.px(34.0) + d.px(24.0) * row as i32;
                d.dot(cx + d.px(4.0), cy + d.px(9.0), d.px(8.0), *color);
                d.text_left(name, R::new(cx + d.px(15.0), cy, cell_w - d.px(80.0), d.px(18.0)), d.f.small, p.text_dim);
                d.text_right(val, R::new(cx + cell_w - d.px(76.0), cy, d.px(72.0), d.px(18.0)), d.f.small_bold, p.text);
            }
        }

        if stats_w > 0 {
            let sx = inner.right() - stats_w;
            let rows = [
                (self.tr("Processes", "Tiến trình"), compact(self.snap.process_count as u64)),
                (self.tr("Handles", "Đối tượng"), compact(self.snap.handle_count as u64)),
                (self.tr("Threads", "Luồng"), compact(self.snap.thread_count as u64)),
            ];
            for (i, (k, v)) in rows.iter().enumerate() {
                let ry = inner.y + d.px(2.0) + d.px(26.0) * i as i32;
                d.text_left(k, R::new(sx, ry, stats_w - d.px(58.0), d.px(20.0)), d.f.small, p.text_dim);
                d.text_right(v, R::new(sx + stats_w - d.px(54.0), ry, d.px(54.0), d.px(20.0)), d.f.small_bold, p.text);
            }
            d.vline(sx - d.px(18.0), inner.y + d.px(2.0), inner.h - d.px(6.0), p.line_soft);
        }
    }

    fn paint_status(&self, d: &Draw, r: R) {
        let p = d.p;
        d.fill(r, p.bg);
        d.hline(r.x, r.y, r.w, p.line_soft);
        let (color, text) = if let Some(err) = &self.err {
            (p.danger, format!("{}: {}", self.tr("Last refresh failed", "Lần làm mới gần nhất thất bại"), err))
        } else if self.live {
            (p.green, self.tr("Live  ·  updated {time}  ·  {n} processes tracked", "Trực tiếp  ·  cập nhật {time}  ·  đang theo dõi {n} tiến trình")
                .replace("{time}", &clock_of(&self.snap.captured_at))
                .replace("{n}", &self.snap.process_count.to_string()))
        } else {
            (p.amber, self.tr("Snapshot loaded  ·  {path}  ·  {time}", "Đã tải ảnh chụp  ·  {path}  ·  {time}")
                .replace("{path}", &self.snap_path)
                .replace("{time}", &clock_of(&self.snap.captured_at)))
        };
        d.dot(r.x + d.px(20.0), r.cy(), d.px(7.0), color);
        let avail = r.w - d.px(320.0);
        d.text_left(&text, R::new(r.x + d.px(32.0), r.y, avail, r.h), d.f.small, p.text_dim);

        let mut rx = r.right() - d.px(18.0);
        let chips: Vec<(String, u32, u32)> = vec![
            (if self.auto_refresh { self.tr("Auto {}s", "Tự động {}s").replace("{}", &self.interval.to_string()) } else { self.tr("Auto off", "Tắt tự động").to_string() },
                if self.auto_refresh { p.accent_soft } else { p.panel_soft },
                if self.auto_refresh { p.accent } else { p.text_muted }),
            (if self.is_admin { self.tr("Admin", "Quản trị").to_string() } else { self.tr("User", "Người dùng").to_string() },
                if self.is_admin { p.panel_soft } else { p.accent_soft },
                if self.is_admin { p.text_dim } else { p.accent }),
        ];
        for (label, bg, fg) in chips {
            let tw = d.measure(&label, d.f.caption) + d.px(18.0);
            let cr = R::new(rx - tw, r.y + d.px(6.0), tw, r.h - d.px(12.0));
            d.round(cr, d.px(6.0) as f32, bg);
            d.text_center(&label, cr, d.f.caption, fg);
            rx = cr.x - d.px(8.0);
        }
    }

    fn paint_toast(&self, d: &Draw, status: R) {
        let p = d.p;
        let Some((msg, born)) = &self.toast else { return };
        if self.now_ms.saturating_sub(*born) > 4200 {
            return;
        }
        let tw = (d.measure(msg, d.f.small) + d.px(64.0)).min(self.client_w - d.px(80.0)).max(d.px(180.0));
        let r = R::new(self.client_w - tw - d.px(20.0), status.y - d.px(54.0), tw, d.px(42.0));
        d.round(r, d.px(9.0) as f32, p.panel_hi);
        d.stroke_round(r, d.px(9.0) as f32, if self.toast_bad { p.danger } else { p.line }, 1.0);
        let icon = if self.toast_bad { I_WARNING } else { I_CHECK };
        d.icon(icon, r.x + d.px(19.0), r.cy(), d.px(15.0), if self.toast_bad { p.danger } else { p.green });
        d.text_left(msg, R::new(r.x + d.px(36.0), r.y, r.w - d.px(50.0), r.h), d.f.small, p.text);
    }

    // ---- small controls -------------------------------------------------

    pub fn button(&self, d: &Draw, hits: &mut Vec<Hit>, r: R, id: u16, icon: Option<u8>, label: &str, kind: Btn) {
        let p = d.p;
        let hot = self.hover == id || self.pressed == id;
        let (bg, fg) = match kind {
            Btn::Primary => (if hot { theme::mix(p.accent, 0xFFFFFFFF, 0.12) } else { p.accent }, p.on_accent),
            Btn::Ghost => (if hot { p.panel_hi } else { 0x00000000 }, p.text),
            Btn::Soft => (if hot { p.panel_hi } else { p.panel_soft }, p.text),
        };
        if theme::alpha(bg) > 0 {
            d.round(r, d.px(8.0) as f32, bg);
        }
        if kind != Btn::Primary {
            d.stroke_round(r, d.px(8.0) as f32, p.line, 1.0);
        }
        let tw = d.measure(label, d.f.body_bold);
        let iw = if icon.is_some() { d.px(16.0) + d.px(8.0) } else { 0 };
        let start = r.cx() - (tw + iw) / 2;
        if let Some(g) = icon {
            d.icon(g, start + d.px(8.0), r.cy(), d.px(15.0), fg);
        }
        d.text_left(label, R::new(start + iw, r.y, tw + d.px(4.0), r.h), d.f.body_bold, fg);
        hits.push(Hit { id, r });
    }

    pub fn icon_button(&self, d: &Draw, hits: &mut Vec<Hit>, r: R, id: u16, glyph: u8) {
        let p = d.p;
        let hot = self.hover == id || self.pressed == id;
        if hot {
            d.round(r, d.px(8.0) as f32, p.panel_hi);
        }
        d.stroke_round(r, d.px(8.0) as f32, p.line, 1.0);
        d.icon(glyph, r.cx(), r.cy(), d.px(16.0), if hot { p.text } else { p.text_dim });
        hits.push(Hit { id, r });
    }

    pub fn switch(&self, d: &Draw, r: R, on: bool) {
        let p = d.p;
        let track = R::new(r.x, r.cy() - d.px(11.0), d.px(38.0), d.px(22.0));
        d.round(track, d.px(11.0) as f32, if on { p.accent } else { p.line });
        let knob = d.px(16.0);
        let kx = if on { track.right() - knob - d.px(3.0) } else { track.x + d.px(3.0) };
        d.fill_circle(kx + knob / 2, track.cy(), knob, if on { p.on_accent } else { p.text_muted });
    }

    pub fn row_label(&self, d: &Draw, r: R, title: &str, note: Option<&str>) {
        let p = d.p;
        d.text_left(title, R::new(r.x, r.y, r.w - d.px(58.0), d.px(20.0)), d.f.body, p.text);
        if let Some(n) = note {
            d.text_left(n, R::new(r.x, r.y + d.px(17.0), r.w - d.px(58.0), d.px(16.0)), d.f.caption, p.text_muted);
        }
    }

    pub fn key_row(&self, d: &Draw, r: R, key: &str, value: &str) {
        let p = d.p;
        d.text_left(key, R::new(r.x, r.y, (r.w - d.px(12.0)) / 2, r.h), d.f.small, p.text_dim);
        d.text_right(value, R::new(r.x + r.w / 2, r.y, r.w / 2, r.h), d.f.small_bold, p.text);
    }

    pub fn meter(&self, d: &Draw, r: R, f: f32, color: u32) {
        let p = d.p;
        d.round(r, (r.h as f32) / 2.0, p.line_soft);
        let w = ((r.w as f32) * f.clamp(0.0, 1.0)).round() as i32;
        if w > 0 {
            d.round(R::new(r.x, r.y, w.max(r.h), r.h), (r.h as f32) / 2.0, color);
        }
    }

    pub fn card(&self, d: &Draw, r: R) {
        let p = d.p;
        d.round(r, d.px(theme::CARD_R as f32) as f32, p.panel);
        d.stroke_round(r, d.px(theme::CARD_R as f32) as f32, p.line_soft, 1.0);
    }

    pub fn card_title(&self, d: &Draw, r: R, title: &str, note: &str) -> R {
        let p = d.p;
        let pad = d.px(18.0);
        d.text_left(title, R::new(r.x + pad, r.y + d.px(14.0), r.w - pad * 2 - d.px(140.0), d.px(22.0)), d.f.h2, p.text);
        if !note.is_empty() {
            d.text_right(note, R::new(r.right() - pad - d.px(200.0), r.y + d.px(14.0), d.px(200.0), d.px(22.0)), d.f.caption, p.text_muted);
        }
        R::new(r.x, r.y + d.px(44.0), r.w, r.h - d.px(44.0))
    }

    fn draw_app_icon(&self, d: &Draw, r: R) {
        if self.icon_big != 0 {
            unsafe {
                DrawIconEx(d.hdc, r.x, r.y, self.icon_big, r.w, r.h, 0, 0, 3);
            }
            return;
        }
        d.round(r, d.px(5.0) as f32, d.p.accent);
    }

    fn paint_menu_empty(&self, d: &Draw, hits: &mut Vec<Hit>, top: i32) {
        let p = d.p;
        let w = d.px(322.0);
        let item_h = d.px(50.0);
        let head = d.px(34.0);
        let h = head + item_h * 4 + d.px(8.0);
        let r = R::new(self.client_w - d.px(26.0) - d.px(360.0), top + d.px(50.0), w, h);
        d.round(r, d.px(11.0) as f32, p.panel_hi);
        d.stroke_round(r, d.px(11.0) as f32, p.line, 1.0);
        d.text_left(
            self.tr("EMPTY LISTS", "DANH SÁCH TRỐNG"),
            R::new(r.x + d.px(16.0), r.y + d.px(9.0), r.w - d.px(32.0), d.px(16.0)),
            d.f.caption,
            p.text_muted,
        );
        let notes = [
            self.tr("Trim the working set of every process", "Thu gọn tập làm việc của mọi tiến trình"),
            self.tr("Write modified pages back to disk", "Ghi các trang đã sửa trở lại đĩa"),
            self.tr("Discard the standby list", "Bỏ danh sách dự phòng"),
            self.tr("Drop priority-0 standby pages first", "Xóa trước các trang dự phòng ưu tiên 0"),
        ];
        for i in 0..4 {
            let ir = R::new(r.x + d.px(6.0), r.y + head + item_h * i as i32, r.w - d.px(12.0), item_h);
            let id = ID_EMPTY_BASE + i as u16;
            if self.hover == id {
                d.round(ir, d.px(7.0) as f32, p.panel_soft);
            }
            d.text_left(self.tr_empty_label(i), R::new(ir.x + d.px(12.0), ir.y + d.px(7.0), ir.w - d.px(24.0), d.px(20.0)), d.f.body_bold, p.text);
            d.text_left(notes[i], R::new(ir.x + d.px(12.0), ir.y + d.px(25.0), ir.w - d.px(24.0), d.px(16.0)), d.f.caption, p.text_muted);
            hits.push(Hit { id, r: ir });
        }
    }

    fn paint_menu_more(&self, d: &Draw, hits: &mut Vec<Hit>, top: i32) {
        let p = d.p;
        let w = d.px(268.0);
        let item_h = d.px(38.0);
        let h = d.px(10.0) + item_h * 2;
        let r = R::new(self.client_w - d.px(26.0) - d.px(402.0), top + d.px(50.0), w, h);
        d.round(r, d.px(11.0) as f32, p.panel_hi);
        d.stroke_round(r, d.px(11.0) as f32, p.line, 1.0);
        let items = [
            (ID_SAVE, I_SAVE, self.tr("Save snapshot…", "Lưu ảnh chụp…"), "Ctrl+S"),
            (ID_OPEN, I_OPEN, self.tr("Open snapshot…", "Mở ảnh chụp…"), "Ctrl+O"),
        ];
        for (i, (id, glyph, label, hint)) in items.iter().enumerate() {
            let ir = R::new(r.x + d.px(6.0), r.y + d.px(5.0) + item_h * i as i32, r.w - d.px(12.0), item_h);
            if self.hover == *id {
                d.round(ir, d.px(7.0) as f32, p.panel_soft);
            }
            d.icon(*glyph, ir.x + d.px(18.0), ir.cy(), d.px(15.0), p.text_dim);
            d.text_left(label, R::new(ir.x + d.px(34.0), ir.y, ir.w - d.px(90.0), ir.h), d.f.body, p.text);
            d.text_right(hint, R::new(ir.right() - d.px(54.0), ir.y, d.px(44.0), ir.h), d.f.caption, p.text_muted);
            hits.push(Hit { id: *id, r: ir });
        }
    }

    fn paint_drawer(&self, d: &Draw, hits: &mut Vec<Hit>, top: i32, bottom: i32) {
        let p = d.p;
        d.fill(R::new(0, top, self.client_w, bottom - top), 0x66000000);
        let w = d.px(theme::DRAWER_W as f32);
        let r = R::new(self.client_w - w, top, w, bottom - top);
        d.fill(r, p.panel);
        d.vline(r.x, r.y, r.h, p.line);
        let pad = d.px(22.0);
        let mut y = r.y + d.px(20.0);

        d.text_left(self.tr("Settings", "Cài đặt"), R::new(r.x + pad, y, r.w - pad * 2 - d.px(40.0), d.px(28.0)), d.f.h1, p.text);
        let tab_w = d.px(94.0);
        let tabs_x = r.x + pad + d.px(104.0);
        for i in 0..2u16 {
            let (id, label, on) = if i == 0 {
                (ID_SET_GENERAL, self.tr("General", "Chung"), self.settings_tab == 0)
            } else {
                (ID_SET_SCHEDULE, self.tr("Schedule", "Lịch trình"), self.settings_tab == 1)
            };
            let tr = R::new(tabs_x + (tab_w + d.px(4.0)) * i as i32, y + d.px(1.0), tab_w, d.px(26.0));
            if on {
                d.round(tr, d.px(7.0) as f32, p.panel_hi);
                d.stroke_round(tr, d.px(7.0) as f32, p.line, 1.0);
            } else if self.hover == id {
                d.round(tr, d.px(7.0) as f32, p.panel_soft);
            }
            d.text_center(label, tr, d.f.small_bold, if on { p.text } else { p.text_dim });
            hits.push(Hit { id, r: tr });
        }
        let close = R::new(r.right() - pad - d.px(30.0), y + d.px(2.0), d.px(30.0), d.px(30.0));
        if self.hover == ID_SET_CLOSE {
            d.round(close, d.px(7.0) as f32, p.panel_hi);
        }
        d.icon(I_CLOSE, close.cx(), close.cy(), d.px(14.0), p.text_dim);
        hits.push(Hit { id: ID_SET_CLOSE, r: close });
        y += d.px(46.0);
        d.hline(r.x, y, r.w, p.line_soft);
        y += d.px(16.0);

        let col_w = r.w - pad * 2;
        if self.settings_tab == 1 {
            self.paint_settings_schedule(d, hits, r, pad, col_w, y);
            return;
        }
        // Appearance
        d.text_left(self.tr("APPEARANCE", "GIAO DIỆN"), R::new(r.x + pad, y, col_w, d.px(16.0)), d.f.caption, p.text_muted);
        let lang_w = d.px(48.0);
        let lang_h = d.px(20.0);
        let vi_r = R::new(r.right() - pad - lang_w, y + d.px(1.0), lang_w, lang_h);
        let en_r = R::new(vi_r.x - d.px(6.0) - lang_w, vi_r.y, lang_w, lang_h);
        d.text_left(
            self.tr("Language", "Ngôn ngữ"),
            R::new(en_r.x - d.px(66.0), y + d.px(2.0), d.px(60.0), d.px(16.0)),
            d.f.caption,
            p.text_muted,
        );
        self.button(d, hits, en_r, ID_LANG_EN, None, "EN", if self.lang == 0 { Btn::Primary } else { Btn::Ghost });
        self.button(d, hits, vi_r, ID_LANG_VI, None, "VI", if self.lang == 1 { Btn::Primary } else { Btn::Ghost });
        y += d.px(22.0);
        let seg = R::new(r.x + pad, y, col_w, d.px(32.0));
        d.round(seg, d.px(8.0) as f32, p.panel_soft);
        d.stroke_round(seg, d.px(8.0) as f32, p.line_soft, 1.0);
        let half = col_w / 2;
        for i in 0..2 {
            let (id, label, on) = if i == 0 { (ID_THEME_DARK, self.tr("Dark", "Tối"), self.dark) } else { (ID_THEME_LIGHT, self.tr("Light", "Sáng"), !self.dark) };
            let sr = R::new(seg.x + half * i, seg.y + d.px(3.0), half - d.px(3.0), seg.h - d.px(6.0));
            if on {
                d.round(sr, d.px(6.0) as f32, p.panel_hi);
                d.stroke_round(sr, d.px(6.0) as f32, p.line, 1.0);
            }
            d.text_center(label, sr, d.f.small_bold, if on { p.text } else { p.text_dim });
            hits.push(Hit { id, r: sr });
        }
        y += seg.h + d.px(18.0);

        // Refresh
        d.text_left(self.tr("REFRESH", "LÀM MỚI"), R::new(r.x + pad, y, col_w, d.px(16.0)), d.f.caption, p.text_muted);
        y += d.px(20.0);
        let row_h = d.px(44.0);
        let row1 = R::new(r.x + pad, y, col_w, row_h);
        self.row_label(d, row1, self.tr("Auto refresh", "Tự động làm mới"), Some(self.tr("Collects a new snapshot on a timer", "Thu thập ảnh chụp mới theo chu kỳ")));
        self.switch(d, row1.split_right(d.px(38.0)), self.auto_refresh);
        hits.push(Hit { id: ID_AUTO, r: row1 });
        y += row_h;

        let row2 = R::new(r.x + pad, y, col_w, row_h);
        self.row_label(d, row2, self.tr("Interval", "Khoảng cách"), Some(self.tr("1–300 seconds between refreshes", "1–300 giây giữa các lần làm mới")));
        let step_w = d.px(96.0);
        let step = R::new(row2.right() - step_w, row2.y + d.px(9.0), step_w, d.px(26.0));
        d.round(step, d.px(7.0) as f32, p.panel_soft);
        d.stroke_round(step, d.px(7.0) as f32, p.line_soft, 1.0);
        let minus = R::new(step.x, step.y, d.px(28.0), step.h);
        let plus = R::new(step.right() - d.px(28.0), step.y, d.px(28.0), step.h);
        if self.hover == ID_INT_MINUS {
            d.round(minus, d.px(6.0) as f32, p.panel_hi);
        }
        if self.hover == ID_INT_PLUS {
            d.round(plus, d.px(6.0) as f32, p.panel_hi);
        }
        d.icon(I_MINIMIZE, minus.cx(), minus.cy(), d.px(12.0), p.text_dim);
        d.line(plus.cx() - d.px(4.0), plus.cy(), plus.cx() + d.px(4.0), plus.cy(), 1.5, p.text_dim);
        d.line(plus.cx(), plus.cy() - d.px(4.0), plus.cx(), plus.cy() + d.px(4.0), 1.5, p.text_dim);
        d.text_center(&self.tr("{} s", "{} giây").replace("{}", &self.interval.to_string()), R::new(minus.right(), step.y, step.w - d.px(56.0), step.h), d.f.small_bold, p.text);
        hits.push(Hit { id: ID_INT_MINUS, r: minus });
        hits.push(Hit { id: ID_INT_PLUS, r: plus });
        y += row_h;

        let row3 = R::new(r.x + pad, y, col_w, row_h);
        self.row_label(d, row3, self.tr("Pause when minimized", "Tạm dừng khi thu nhỏ"), Some(self.tr("Skip refresh while hidden", "Bỏ qua làm mới khi ẩn")));
        self.switch(d, row3.split_right(d.px(38.0)), self.pause_when_min);
        hits.push(Hit { id: ID_PAUSE_MIN, r: row3 });
        y += row_h + d.px(12.0);

        // Startup
        d.text_left(self.tr("STARTUP", "KHỞI ĐỘNG"), R::new(r.x + pad, y, col_w, d.px(16.0)), d.f.caption, p.text_muted);
        y += d.px(20.0);
        let row4 = R::new(r.x + pad, y, col_w, row_h);
        self.row_label(d, row4, self.tr("Run at Windows startup", "Chạy cùng Windows"),
            Some(self.tr("Task Scheduler - highest privileges", "Task Scheduler - quyền cao nhất")));
        self.switch(d, row4.split_right(d.px(38.0)), self.autorun);
        hits.push(Hit { id: ID_AUTORUN, r: row4 });
        y += row_h;

        let row5 = R::new(r.x + pad, y, col_w, row_h);
        self.row_label(d, row5, self.tr("Start minimized to tray", "Khởi động thu nhỏ vào khay"), Some(self.tr("Launches with --minimized", "Khởi chạy với --minimized")));
        self.switch(d, row5.split_right(d.px(38.0)), self.start_minimized);
        hits.push(Hit { id: ID_START_MIN, r: row5 });
        y += row_h + d.px(12.0);

        // Colors
        d.text_left(self.tr("COLORS", "MÀU SẮC"), R::new(r.x + pad, y, col_w, d.px(16.0)), d.f.caption, p.text_muted);
        y += d.px(20.0);
        let names = [
            self.tr("Active", "Đang hoạt động"),
            self.tr("Standby", "Dự phòng"),
            self.tr("Modified", "Đã sửa"),
            self.tr("Free", "Trống"),
        ];
        for i in 0..4 {
            let cr = R::new(r.x + pad, y, col_w, d.px(30.0));
            let id = ID_COLOR_BASE + i as u16;
            if self.hover == id {
                d.round(cr, d.px(6.0) as f32, p.panel_soft);
            }
            d.fill_circle(cr.x + d.px(9.0), cr.cy(), d.px(14.0), self.colors[i]);
            d.text_left(names[i], R::new(cr.x + d.px(24.0), cr.y, d.px(90.0), cr.h), d.f.small, p.text_dim);
            d.text_right(&format!("#{:06X}", self.colors[i] & 0xFFFFFF), R::new(cr.right() - d.px(78.0), cr.y, d.px(78.0), cr.h), d.f.mono, p.text_muted);
            hits.push(Hit { id, r: cr });
            y += d.px(30.0);
        }
        y += d.px(6.0);
        let reset = R::new(r.x + pad, y, d.px(128.0), d.px(30.0));
        if self.hover == ID_RESET_COLORS {
            d.round(reset, d.px(7.0) as f32, p.panel_hi);
        }
        d.stroke_round(reset, d.px(7.0) as f32, p.line, 1.0);
        d.text_center(self.tr("Reset palette", "Đặt lại bảng màu"), reset, d.f.small_bold, p.text_dim);
        hits.push(Hit { id: ID_RESET_COLORS, r: reset });

        // Footer note
        let note = if self.autorun {
            self.tr("Logon task runs elevated, so Empty works after restart. Settings save to HKCU immediately.",
                "Tác vụ khi đăng nhập chạy với quyền cao, nên dọn bộ nhớ vẫn hoạt động sau khởi động lại. Cài đặt lưu ngay vào HKCU.")
        } else {
            self.tr("Enable to register an elevated logon task. Settings save to HKCU immediately.",
                "Bật để đăng ký tác vụ đăng nhập với quyền cao. Cài đặt lưu ngay vào HKCU.")
        };
        d.text_wrap(note, R::new(r.x + pad, r.bottom() - d.px(52.0), col_w, d.px(34.0)), d.f.caption, p.text_muted);
    }

    fn paint_settings_schedule(&self, d: &Draw, hits: &mut Vec<Hit>, r: R, pad: i32, col_w: i32, mut y: i32) {
        let p = d.p;
        let row_h = d.px(44.0);

        let row1 = R::new(r.x + pad, y, col_w, row_h);
        self.row_label(d, row1, self.tr("Scheduled empty", "Dọn theo lịch trình"), Some(self.tr("Runs selected cache lists on a timer", "Chạy các danh sách bộ nhớ đệm đã chọn theo chu kỳ")));
        self.switch(d, row1.split_right(d.px(38.0)), self.empty_sched);
        hits.push(Hit { id: ID_EMPTY_SCHED, r: row1 });
        y += row_h;

        let row2 = R::new(r.x + pad, y, col_w, row_h);
        self.row_label(d, row2, self.tr("Every", "Mỗi"), Some(self.tr("1-1440 minutes - default 30", "1-1440 phút - mặc định 30")));
        let step_w = d.px(112.0);
        let step = R::new(row2.right() - step_w, row2.y + d.px(9.0), step_w, d.px(26.0));
        d.round(step, d.px(7.0) as f32, p.panel_soft);
        d.stroke_round(step, d.px(7.0) as f32, p.line_soft, 1.0);
        let minus = R::new(step.x, step.y, d.px(28.0), step.h);
        let plus = R::new(step.right() - d.px(28.0), step.y, d.px(28.0), step.h);
        if self.hover == ID_EMPTY_INT_MINUS { d.round(minus, d.px(6.0) as f32, p.panel_hi); }
        if self.hover == ID_EMPTY_INT_PLUS { d.round(plus, d.px(6.0) as f32, p.panel_hi); }
        d.icon(I_MINIMIZE, minus.cx(), minus.cy(), d.px(12.0), p.text_dim);
        d.line(plus.cx() - d.px(4.0), plus.cy(), plus.cx() + d.px(4.0), plus.cy(), 1.5, p.text_dim);
        d.line(plus.cx(), plus.cy() - d.px(4.0), plus.cx(), plus.cy() + d.px(4.0), 1.5, p.text_dim);
        d.text_center(&self.tr("{} min", "{} phút").replace("{}", &(self.empty_interval / 60).to_string()),
            R::new(minus.right(), step.y, step.w - d.px(56.0), step.h), d.f.small_bold, p.text);
        hits.push(Hit { id: ID_EMPTY_INT_MINUS, r: minus });
        hits.push(Hit { id: ID_EMPTY_INT_PLUS, r: plus });
        y += row_h + d.px(10.0);

        d.text_left(self.tr("COMMANDS", "LỆNH"), R::new(r.x + pad, y, col_w, d.px(16.0)), d.f.caption, p.text_muted);
        y += d.px(20.0);
        let keys = ["ew", "em", "et", "e0"];
        let labels = [
            self.tr("Working sets", "Tập làm việc"),
            self.tr("Modified pages", "Trang đã sửa"),
            self.tr("Standby list", "Danh sách dự phòng"),
            self.tr("Priority 0", "Ưu tiên 0"),
        ];
        let cell_w = col_w / 2;
        for i in 0..4usize {
            let cr = R::new(r.x + pad + (i % 2) as i32 * cell_w, y + (i / 2) as i32 * d.px(34.0),
                cell_w - d.px(6.0), d.px(30.0));
            let id = ID_EMPTY_KEY_BASE + i as u16;
            let on = self.empty_keys.split(',').any(|k| k == keys[i]);
            if on {
                d.round(cr, d.px(7.0) as f32, p.accent_soft);
                d.stroke_round(cr, d.px(7.0) as f32, p.accent, 1.0);
            } else if self.hover == id {
                d.round(cr, d.px(7.0) as f32, p.panel_soft);
            } else {
                d.stroke_round(cr, d.px(7.0) as f32, p.line_soft, 1.0);
            }
            d.fill_circle(cr.x + d.px(12.0), cr.cy(), d.px(7.0), if on { p.accent } else { p.text_muted });
            d.text_left(labels[i], R::new(cr.x + d.px(22.0), cr.y, cr.w - d.px(26.0), cr.h),
                d.f.small, if on { p.text } else { p.text_dim });
            hits.push(Hit { id, r: cr });
        }
        y += d.px(80.0);

        self.button(d, hits, R::new(r.x + pad, y, d.px(132.0), d.px(32.0)),
            ID_EMPTY_RUN_NOW, Some(I_BOLT), self.tr("Run now", "Chạy ngay"), Btn::Primary);
        y += d.px(42.0);

        let last = match &self.last_empty {
            Some(t) => format!("{}: {}", self.tr("Last run", "Lần chạy gần nhất"), t),
            None => self.tr("No scheduled run yet this session", "Chưa có lần chạy theo lịch trình trong phiên này").to_string(),
        };
        d.text_left(&last, R::new(r.x + pad, y, col_w, d.px(18.0)), d.f.small, p.text_dim);
        y += d.px(22.0);
        let note = if self.empty_sched {
            self.tr("On timer, even while hidden in the tray. Needs Administrator.", "Chạy theo chu kỳ, ngay cả khi ẩn trong khay. Cần quyền Quản trị viên.")
        } else {
            self.tr("Paused. Use Run now for a one-off clean.", "Đã tạm dừng. Dùng Chạy ngay để dọn một lần.")
        };
        d.text_wrap(note, R::new(r.x + pad, y, col_w, d.px(46.0)), d.f.caption, p.text_muted);
    }
}
