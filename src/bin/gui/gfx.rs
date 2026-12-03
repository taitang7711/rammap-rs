// Vector drawing layer: GDI+ for shapes, GDI for text, hand-drawn glyphs for icons.
use super::theme::{self, Fonts, Palette};
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct R {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl R {
    pub fn new(x: i32, y: i32, w: i32, h: i32) -> R {
        R { x, y, w: w.max(0), h: h.max(0) }
    }
    pub fn right(&self) -> i32 {
        self.x + self.w
    }
    pub fn bottom(&self) -> i32 {
        self.y + self.h
    }
    pub fn cx(&self) -> i32 {
        self.x + self.w / 2
    }
    pub fn cy(&self) -> i32 {
        self.y + self.h / 2
    }
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && y >= self.y && x < self.right() && y < self.bottom()
    }
    pub fn inset(&self, d: i32) -> R {
        self.inset_xy(d, d)
    }
    pub fn inset_xy(&self, dx: i32, dy: i32) -> R {
        R::new(self.x + dx, self.y + dy, self.w - dx * 2, self.h - dy * 2)
    }
    pub fn pad(&self, l: i32, t: i32, r: i32, b: i32) -> R {
        R::new(self.x + l, self.y + t, self.w - l - r, self.h - t - b)
    }
    pub fn at(&self, x: i32, y: i32) -> R {
        R::new(self.x + x, self.y + y, self.w, self.h)
    }
    pub fn row(&self, i: i32, rh: i32) -> R {
        R::new(self.x, self.y + i * rh, self.w, rh)
    }
    pub fn split_left(&self, w: i32) -> R {
        R::new(self.x, self.y, w.min(self.w), self.h)
    }
    pub fn split_right(&self, w: i32) -> R {
        let w = w.min(self.w);
        R::new(self.right() - w, self.y, w, self.h)
    }
    pub fn shrink_to(&self, h: i32) -> R {
        R::new(self.x, self.y, self.w, h.min(self.h))
    }
    pub fn shift(&self, dx: i32, dy: i32) -> R {
        R::new(self.x + dx, self.y + dy, self.w, self.h)
    }
    pub fn clamp_inside(&self, outer: R) -> R {
        let x = self.x.max(outer.x).min(outer.right() - self.w.min(outer.w));
        let y = self.y.max(outer.y).min(outer.bottom() - self.h.min(outer.h));
        R::new(x, y, self.w.min(outer.w), self.h.min(outer.h))
    }
}

pub const DT_LEFT: u32 = 0x0000;
pub const DT_CENTER: u32 = 0x0001;
pub const DT_RIGHT: u32 = 0x0002;
pub const DT_VCENTER: u32 = 0x0004;
pub const DT_WORDBREAK: u32 = 0x0010;
pub const DT_SINGLELINE: u32 = 0x0020;
pub const DT_NOPREFIX: u32 = 0x0800;
pub const DT_END_ELLIPSIS: u32 = 0x8000;

// Glyph ids.
pub const I_GRID: u8 = 1;
pub const I_LIST: u8 = 2;
pub const I_BARS: u8 = 3;
pub const I_LAYERS: u8 = 4;
pub const I_RULER: u8 = 5;
pub const I_FOLDER: u8 = 6;
pub const I_INFO: u8 = 7;
pub const I_REFRESH: u8 = 8;
pub const I_SLIDERS: u8 = 9;
pub const I_CHEVRON_DOWN: u8 = 10;
pub const I_CHEVRON_RIGHT: u8 = 11;
pub const I_CLOSE: u8 = 12;
pub const I_MINIMIZE: u8 = 13;
pub const I_MAXIMIZE: u8 = 14;
pub const I_SEARCH: u8 = 15;
pub const I_SAVE: u8 = 16;
pub const I_OPEN: u8 = 17;
pub const I_BOLT: u8 = 18;
pub const I_CHECK: u8 = 19;
pub const I_CLOCK: u8 = 20;
pub const I_DOTS: u8 = 21;
pub const I_CHEVRON_UP: u8 = 22;
pub const I_WARNING: u8 = 23;

#[repr(C)]
struct StartupInput {
    version: u32,
    callback: *const c_void,
    no_thread: i32,
    no_codecs: i32,
}

#[repr(C)]
struct GpPointI {
    x: i32,
    y: i32,
}

#[link(name = "gdiplus")]
extern "system" {
    fn GdiplusStartup(token: *mut usize, input: *const StartupInput, output: *mut c_void) -> i32;
    fn GdipCreateFromHDC(hdc: isize, graphics: *mut *mut c_void) -> i32;
    fn GdipDeleteGraphics(graphics: *mut c_void) -> i32;
    fn GdipSetSmoothingMode(graphics: *mut c_void, mode: i32) -> i32;
    fn GdipSetPixelOffsetMode(graphics: *mut c_void, mode: i32) -> i32;
    fn GdipCreateSolidFill(color: u32, brush: *mut *mut c_void) -> i32;
    fn GdipDeleteBrush(brush: *mut c_void) -> i32;
    fn GdipCreatePen1(color: u32, width: f32, unit: i32, pen: *mut *mut c_void) -> i32;
    fn GdipDeletePen(pen: *mut c_void) -> i32;
    fn GdipSetPenLineCap197819(pen: *mut c_void, start: i32, end: i32, dash: i32) -> i32;
    fn GdipFillRectangleI(g: *mut c_void, brush: *mut c_void, x: i32, y: i32, w: i32, h: i32) -> i32;
    fn GdipFillEllipseI(g: *mut c_void, brush: *mut c_void, x: i32, y: i32, w: i32, h: i32) -> i32;
    fn GdipDrawLineI(g: *mut c_void, pen: *mut c_void, x1: i32, y1: i32, x2: i32, y2: i32) -> i32;
    fn GdipDrawArcI(
        g: *mut c_void,
        pen: *mut c_void,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        start: f32,
        sweep: f32,
    ) -> i32;
    fn GdipDrawEllipseI(g: *mut c_void, pen: *mut c_void, x: i32, y: i32, w: i32, h: i32) -> i32;
    fn GdipCreatePath(fill_mode: i32, path: *mut *mut c_void) -> i32;
    fn GdipDeletePath(path: *mut c_void) -> i32;
    fn GdipAddPathArc(
        path: *mut c_void,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        start: f32,
        sweep: f32,
    ) -> i32;
    fn GdipAddPathRectangle(path: *mut c_void, x: f32, y: f32, w: f32, h: f32) -> i32;
    fn GdipClosePathFigure(path: *mut c_void) -> i32;
    fn GdipFillPath(g: *mut c_void, brush: *mut c_void, path: *mut c_void) -> i32;
    fn GdipDrawPath(g: *mut c_void, pen: *mut c_void, path: *mut c_void) -> i32;
    fn GdipFillPolygonI(
        g: *mut c_void,
        brush: *mut c_void,
        points: *const GpPointI,
        count: i32,
        fill_mode: i32,
    ) -> i32;
}

#[link(name = "user32")]
extern "system" {
    fn DrawTextW(hdc: isize, text: *const u16, len: i32, rect: *mut i32, fmt: u32) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    fn SetTextColor(hdc: isize, color: u32) -> u32;
    fn SetBkMode(hdc: isize, mode: i32) -> i32;
    fn SelectObject(hdc: isize, obj: isize) -> isize;
    fn GetTextExtentPoint32W(hdc: isize, s: *const u16, len: i32, size: *mut i32) -> i32;
}

static STARTED: AtomicBool = AtomicBool::new(false);

pub fn init() {
    if STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    unsafe {
        let mut token: usize = 0;
        let input = StartupInput { version: 1, callback: std::ptr::null(), no_thread: 0, no_codecs: 0 };
        GdiplusStartup(&mut token, &input, std::ptr::null_mut());
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

pub fn measure(hdc: isize, font: isize, s: &str) -> i32 {
    let w = wide(s);
    let mut size = [0i32; 2];
    unsafe {
        let old = SelectObject(hdc, font);
        GetTextExtentPoint32W(hdc, w.as_ptr(), w.len() as i32, size.as_mut_ptr());
        SelectObject(hdc, old);
    }
    size[0]
}

#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub id: u16,
    pub r: R,
}

pub struct Draw {
    pub hdc: isize,
    g: *mut c_void,
    pub f: Fonts,
    pub p: Palette,
    pub sc: f32,
    pub dark: bool,
}

impl Draw {
    pub fn new(hdc: isize, f: Fonts, p: Palette, sc: f32, dark: bool) -> Option<Draw> {
        init();
        let mut g: *mut c_void = std::ptr::null_mut();
        unsafe {
            if GdipCreateFromHDC(hdc, &mut g) != 0 || g.is_null() {
                return None;
            }
            GdipSetSmoothingMode(g, 4);
            GdipSetPixelOffsetMode(g, 2);
            SetBkMode(hdc, 1);
        }
        Some(Draw { hdc, g, f, p, sc, dark })
    }

    /// Design pixels -> device pixels.
    pub fn px(&self, v: f32) -> i32 {
        (v * self.sc).round() as i32
    }

    pub fn fill(&self, r: R, color: u32) {
        if r.w <= 0 || r.h <= 0 {
            return;
        }
        unsafe {
            let mut b: *mut c_void = std::ptr::null_mut();
            if GdipCreateSolidFill(color, &mut b) == 0 {
                GdipFillRectangleI(self.g, b, r.x, r.y, r.w, r.h);
                GdipDeleteBrush(b);
            }
        }
    }

    pub fn fill_circle(&self, cx: i32, cy: i32, d: i32, color: u32) {
        unsafe {
            let mut b: *mut c_void = std::ptr::null_mut();
            if GdipCreateSolidFill(color, &mut b) == 0 {
                GdipFillEllipseI(self.g, b, cx - d / 2, cy - d / 2, d, d);
                GdipDeleteBrush(b);
            }
        }
    }

    /// Rounded rectangle built from two overlapping bars plus four corner
    /// discs. GDI+ path filling treats disjoint arcs as separate figures, so
    /// compositing primitives is both simpler and exact.
    pub fn round(&self, r: R, radius: f32, color: u32) {
        if r.w <= 0 || r.h <= 0 {
            return;
        }
        let rad = radius.min(r.w as f32 / 2.0).min(r.h as f32 / 2.0).max(0.0);
        if rad <= 0.5 {
            self.fill(r, color);
            return;
        }
        let ri = (rad.round() as i32).min(r.w / 2).min(r.h / 2).max(1);
        let d = ri * 2;
        self.fill(R::new(r.x + ri, r.y, (r.w - d).max(0), r.h), color);
        self.fill(R::new(r.x, r.y + ri, r.w, (r.h - d).max(0)), color);
        self.fill_circle(r.x + ri, r.y + ri, d, color);
        self.fill_circle(r.right() - ri, r.y + ri, d, color);
        self.fill_circle(r.x + ri, r.bottom() - ri, d, color);
        self.fill_circle(r.right() - ri, r.bottom() - ri, d, color);
    }

    pub fn stroke_round(&self, r: R, radius: f32, color: u32, width: f32) {
        if r.w <= 0 || r.h <= 0 {
            return;
        }
        let rad = radius.min(r.w as f32 / 2.0).min(r.h as f32 / 2.0).max(0.0);
        if rad <= 0.5 {
            self.hline(r.x, r.y, r.w, color);
            self.hline(r.x, r.bottom(), r.w, color);
            self.vline(r.x, r.y, r.h, color);
            self.vline(r.right(), r.y, r.h, color);
            return;
        }
        let ri = (rad.round() as i32).min(r.w / 2).min(r.h / 2).max(1);
        let d = ri * 2;
        self.line(r.x + ri, r.y, r.right() - ri, r.y, width, color);
        self.line(r.x + ri, r.bottom(), r.right() - ri, r.bottom(), width, color);
        self.line(r.x, r.y + ri, r.x, r.bottom() - ri, width, color);
        self.line(r.right(), r.y + ri, r.right(), r.bottom() - ri, width, color);
        self.arc(r.x + ri, r.y + ri, d, width, 180.0, 90.0, color);
        self.arc(r.right() - ri, r.y + ri, d, width, 270.0, 90.0, color);
        self.arc(r.right() - ri, r.bottom() - ri, d, width, 0.0, 90.0, color);
        self.arc(r.x + ri, r.bottom() - ri, d, width, 90.0, 90.0, color);
    }

    pub fn hline(&self, x: i32, y: i32, w: i32, color: u32) {
        self.fill(R::new(x, y, w, 1), color);
    }

    pub fn vline(&self, x: i32, y: i32, h: i32, color: u32) {
        self.fill(R::new(x, y, 1, h), color);
    }

    pub fn line(&self, x1: i32, y1: i32, x2: i32, y2: i32, width: f32, color: u32) {
        unsafe {
            let mut pen: *mut c_void = std::ptr::null_mut();
            if GdipCreatePen1(color, width * self.sc, 2, &mut pen) == 0 {
                GdipSetPenLineCap197819(pen, 2, 2, 0);
                GdipDrawLineI(self.g, pen, x1, y1, x2, y2);
                GdipDeletePen(pen);
            }
        }
    }

    /// Degrees, 0 = 3 o'clock, positive = clockwise (screen space).
    pub fn arc(&self, cx: i32, cy: i32, d: i32, width: f32, start: f32, sweep: f32, color: u32) {
        unsafe {
            let mut pen: *mut c_void = std::ptr::null_mut();
            if GdipCreatePen1(color, width * self.sc, 2, &mut pen) == 0 {
                GdipSetPenLineCap197819(pen, 2, 2, 0);
                GdipDrawArcI(self.g, pen, cx - d / 2, cy - d / 2, d, d, start, sweep);
                GdipDeletePen(pen);
            }
        }
    }

    pub fn circle_stroke(&self, cx: i32, cy: i32, d: i32, width: f32, color: u32) {
        unsafe {
            let mut pen: *mut c_void = std::ptr::null_mut();
            if GdipCreatePen1(color, width * self.sc, 2, &mut pen) == 0 {
                GdipDrawEllipseI(self.g, pen, cx - d / 2, cy - d / 2, d, d);
                GdipDeletePen(pen);
            }
        }
    }

    pub fn polygon(&self, pts: &[(i32, i32)], color: u32) {
        if pts.len() < 3 {
            return;
        }
        let v: Vec<GpPointI> = pts.iter().map(|(x, y)| GpPointI { x: *x, y: *y }).collect();
        unsafe {
            let mut b: *mut c_void = std::ptr::null_mut();
            if GdipCreateSolidFill(color, &mut b) == 0 {
                GdipFillPolygonI(self.g, b, v.as_ptr(), v.len() as i32, 0);
                GdipDeleteBrush(b);
            }
        }
    }

    pub fn text(&self, s: &str, r: R, font: isize, color: u32, fmt: u32) {
        if r.w <= 0 || r.h <= 0 || s.is_empty() {
            return;
        }
        let w = wide(s);
        let mut rc = [r.x, r.y, r.right(), r.bottom()];
        unsafe {
            let old = SelectObject(self.hdc, font);
            SetTextColor(self.hdc, theme::rgb(color));
            SetBkMode(self.hdc, 1);
            DrawTextW(self.hdc, w.as_ptr(), w.len() as i32, rc.as_mut_ptr(), fmt | DT_NOPREFIX);
            SelectObject(self.hdc, old);
        }
    }

    pub fn text_left(&self, s: &str, r: R, font: isize, color: u32) {
        self.text(s, r, font, color, DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
    }

    pub fn text_right(&self, s: &str, r: R, font: isize, color: u32) {
        self.text(s, r, font, color, DT_RIGHT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
    }

    pub fn text_center(&self, s: &str, r: R, font: isize, color: u32) {
        self.text(s, r, font, color, DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
    }

    pub fn text_wrap(&self, s: &str, r: R, font: isize, color: u32) {
        self.text(s, r, font, color, DT_LEFT | DT_WORDBREAK);
    }

    pub fn measure(&self, s: &str, font: isize) -> i32 {
        measure(self.hdc, font, s)
    }

    /// A small filled capsule used for legend keys and status pills.
    pub fn dot(&self, cx: i32, cy: i32, d: i32, color: u32) {
        self.fill_circle(cx, cy, d, color);
    }

    pub fn icon(&self, id: u8, cx: i32, cy: i32, size: i32, color: u32) {
        let s = size as f32;
        let w = 1.45;
        let r = s * 0.5;
        unsafe {
            match id {
                I_GRID => {
                    let q = (s * 0.34).round().max(3.0) as i32;
                    let gap = (s * 0.12).round() as i32;
                    let x0 = cx - q - gap / 2;
                    let y0 = cy - q - gap / 2;
                    for (dx, dy) in [(0, 0), (q + gap, 0), (0, q + gap), (q + gap, q + gap)] {
                        self.round(R::new(x0 + dx, y0 + dy, q, q), 1.5, color);
                    }
                }
                I_LIST => {
                    let x0 = cx as f32 - r * 0.78;
                    let x1 = cx as f32 + r * 0.78;
                    for i in 0..3 {
                        let y = cy as f32 - r * 0.55 + i as f32 * (r * 0.55);
                        self.fill_circle(x0.round() as i32, y.round() as i32, (s * 0.14) as i32, color);
                        self.line(
                            (x0 + s * 0.22).round() as i32,
                            y.round() as i32,
                            x1.round() as i32,
                            y.round() as i32,
                            w,
                            color,
                        );
                    }
                }
                I_BARS => {
                    let heights = [0.36f32, 0.62, 0.92];
                    let bw = (s * 0.20).round().max(2.0);
                    let gap = (s * 0.17).round().max(2.0);
                    let total = bw * 3.0 + gap * 2.0;
                    let x0 = cx as f32 - total / 2.0;
                    for (i, hh) in heights.iter().enumerate() {
                        let h = (s * hh).round();
                        let x = (x0 + i as f32 * (bw + gap)).round() as i32;
                        self.round(R::new(x, cy + (s * 0.46) as i32 - h as i32, bw as i32, h as i32), 1.0, color);
                    }
                }
                I_LAYERS => {
                    let dw = (s * 0.52) as i32;
                    let dh = (s * 0.20) as i32;
                    for i in 0..3 {
                        let yy = cy - dh + i * (dh * 2 / 3);
                        let pts = vec![(cx, yy - dh / 2), (cx + dw, yy), (cx, yy + dh / 2), (cx - dw, yy)];
                        self.polygon(&pts, color);
                    }
                }
                I_RULER => {
                    let rw = (s * 0.86) as i32;
                    let rh = (s * 0.56) as i32;
                    self.stroke_round(R::new(cx - rw / 2, cy - rh / 2, rw, rh), 2.0, color, 1.3);
                    for i in 0..4 {
                        let x = cx - rw / 2 + (rw / 4) * (i + 1);
                        self.line(x, cy - rh / 2, x, cy - rh / 2 + (rh / 3), 1.2, color);
                    }
                }
                I_FOLDER => {
                    let fw = (s * 0.84) as i32;
                    let fh = (s * 0.62) as i32;
                    let x = cx - fw / 2;
                    let y = cy - fh / 2 + 2;
                    self.stroke_round(R::new(x, y, fw, fh), 2.5, color, 1.3);
                    self.line(x + 1, y + (fh / 4), x + fw / 3, y + (fh / 4), 1.3, color);
                }
                I_INFO => {
                    self.circle_stroke(cx, cy, (s * 0.86) as i32, 1.3, color);
                    self.fill_circle(cx, (cy as f32 - s * 0.22) as i32, (s * 0.15) as i32, color);
                    self.line(cx, (cy as f32 - s * 0.04) as i32, cx, (cy as f32 + s * 0.26) as i32, 1.7, color);
                }
                I_WARNING => {
                    let pts = vec![
                        (cx, (cy as f32 - r * 0.92) as i32),
                        ((cx as f32 + r * 0.92) as i32, (cy as f32 + r * 0.68) as i32),
                        ((cx as f32 - r * 0.92) as i32, (cy as f32 + r * 0.68) as i32),
                    ];
                    self.polygon(&pts, color);
                    let bg = if self.dark { self.p.panel } else { self.p.panel };
                    self.line(cx, (cy as f32 - r * 0.24) as i32, cx, (cy as f32 + r * 0.16) as i32, 1.6, bg);
                    self.fill_circle(cx, (cy as f32 + r * 0.44) as i32, 2, bg);
                }
                I_REFRESH => {
                    let d = (s * 0.78) as i32;
                    self.arc(cx, cy, d, w, 40.0, 265.0, color);
                    let a = 40.0f32.to_radians();
                    let tipx = cx as f32 + (d as f32 / 2.0) * a.cos();
                    let tipy = cy as f32 + (d as f32 / 2.0) * a.sin();
                    let arrow = (s * 0.26) as i32;
                    self.polygon(
                        &[
                            (tipx.round() as i32, tipy.round() as i32 - arrow),
                            (tipx.round() as i32 + arrow * 2 / 3, tipy.round() as i32 + arrow / 2),
                            (tipx.round() as i32 - arrow, tipy.round() as i32 + arrow / 3),
                        ],
                        color,
                    );
                }
                I_SLIDERS => {
                    let x0 = cx - (s * 0.38) as i32;
                    let x1 = cx + (s * 0.38) as i32;
                    let gaps = s * 0.46;
                    let knobs = [0.55f32, 0.2, 0.78];
                    for i in 0..3 {
                        let y = (cy as f32 - gaps + i as f32 * gaps).round() as i32;
                        self.line(x0, y, x1, y, 1.4, color);
                        let kx = (x0 as f32 + (x1 - x0) as f32 * knobs[i]).round() as i32;
                        self.fill_circle(kx, y, (s * 0.26) as i32, color);
                        self.fill_circle(kx, y, (s * 0.12) as i32, if self.dark { self.p.panel } else { self.p.panel });
                    }
                }
                I_CHEVRON_DOWN | I_CHEVRON_UP | I_CHEVRON_RIGHT => {
                    let q = (s * 0.24) as i32;
                    match id {
                        I_CHEVRON_RIGHT => {
                            self.line(cx - q / 2, cy - q, cx + q / 2, cy, 1.6, color);
                            self.line(cx + q / 2, cy, cx - q / 2, cy + q, 1.6, color);
                        }
                        _ => {
                            let dir = if id == I_CHEVRON_UP { -1 } else { 1 };
                            self.line(cx - q, cy - dir * q / 2, cx, cy + dir * q / 2, 1.6, color);
                            self.line(cx, cy + dir * q / 2, cx + q, cy - dir * q / 2, 1.6, color);
                        }
                    }
                }
                I_CLOSE => {
                    let q = (s * 0.28) as i32;
                    self.line(cx - q, cy - q, cx + q, cy + q, 1.5, color);
                    self.line(cx + q, cy - q, cx - q, cy + q, 1.5, color);
                }
                I_MINIMIZE => {
                    let q = (s * 0.30) as i32;
                    self.line(cx - q, cy, cx + q, cy, 1.6, color);
                }
                I_MAXIMIZE => {
                    let q = (s * 0.30) as i32;
                    self.stroke_round(R::new(cx - q, cy - q, q * 2, q * 2), 1.5, color, 1.4);
                }
                I_SEARCH => {
                    let d = (s * 0.62) as i32;
                    self.circle_stroke(cx - (s * 0.08) as i32, cy - (s * 0.08) as i32, d, 1.5, color);
                    let a = 0.72f32;
                    let rr = d as f32 / 2.0;
                    let x1 = cx as f32 - s * 0.08 + rr * a;
                    let y1 = cy as f32 - s * 0.08 + rr * a;
                    self.line(
                        x1.round() as i32,
                        y1.round() as i32,
                        (cx as f32 + s * 0.36) as i32,
                        (cy as f32 + s * 0.36) as i32,
                        1.6,
                        color,
                    );
                }
                I_SAVE => {
                    self.stroke_round(
                        R::new(cx - (s * 0.34) as i32, cy - (s * 0.34) as i32, (s * 0.68) as i32, (s * 0.68) as i32),
                        2.5,
                        color,
                        1.3,
                    );
                    let h = (s * 0.24) as i32;
                    self.line(cx, cy - h, cx, cy + h / 2, 1.5, color);
                    self.line(cx - h, cy, cx, cy + h, 1.5, color);
                    self.line(cx, cy + h, cx + h, cy, 1.5, color);
                }
                I_OPEN => {
                    let fw = (s * 0.76) as i32;
                    let fh = (s * 0.52) as i32;
                    let x = cx - fw / 2;
                    let y = cy - fh / 2;
                    self.line(x, y + 1, x, y + fh, 1.4, color);
                    self.line(x, y + fh, x + fw, y + fh, 1.4, color);
                    self.line(x, y + 1, x + fw / 2, y + 1, 1.4, color);
                    self.line(x + fw / 2, y + 1, x + fw / 2 + 2, y + (fh / 3), 1.4, color);
                    self.line(x + fw / 2 + 2, y + (fh / 3), x + fw, y + (fh / 3), 1.4, color);
                    self.line(x + fw, y + (fh / 3), x + fw, y + fh, 1.4, color);
                }
                I_BOLT => {
                    let w2 = (s * 0.30) as i32;
                    let h2 = (s * 0.46) as i32;
                    self.polygon(
                        &[
                            (cx + w2 / 2, cy - h2),
                            (cx - w2, cy + h2 / 6),
                            (cx - w2 / 6, cy + h2 / 6),
                            (cx - w2 / 2, cy + h2),
                            (cx + w2, cy - h2 / 6),
                            (cx + w2 / 6, cy - h2 / 6),
                        ],
                        color,
                    );
                }
                I_CHECK => {
                    let q = (s * 0.30) as i32;
                    self.line(cx - q, cy + 1, cx - q / 3, cy + q, 1.8, color);
                    self.line(cx - q / 3, cy + q, cx + q, cy - q, 1.8, color);
                }
                I_CLOCK => {
                    self.circle_stroke(cx, cy, (s * 0.84) as i32, 1.3, color);
                    self.line(cx, cy, cx, cy - (s * 0.24) as i32, 1.4, color);
                    self.line(cx, cy, cx + (s * 0.20) as i32, cy + (s * 0.10) as i32, 1.4, color);
                }
                I_DOTS => {
                    for i in 0..3 {
                        self.fill_circle(cx, (cy as f32 - s * 0.30 + i as f32 * s * 0.30) as i32, (s * 0.14) as i32, color);
                    }
                }
                _ => {}
            }
        }
    }
}

impl Drop for Draw {
    fn drop(&mut self) {
        unsafe {
            if !self.g.is_null() {
                GdipDeleteGraphics(self.g);
            }
        }
    }
}
