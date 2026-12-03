// Design tokens for the RAMMap RS shell. All geometry is expressed in 96-dpi
// design pixels and scaled once per frame through Draw::px.

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: u32,
    pub panel: u32,
    pub panel_hi: u32,
    pub panel_soft: u32,
    pub sidebar: u32,
    pub line: u32,
    pub line_soft: u32,
    pub text: u32,
    pub text_dim: u32,
    pub text_muted: u32,
    pub accent: u32,
    pub accent_soft: u32,
    pub on_accent: u32,
    pub amber: u32,
    pub blue: u32,
    pub coral: u32,
    pub green: u32,
    pub danger: u32,
    pub shadow: u32,
}

pub const DARK: Palette = Palette {
    bg: 0xFF0E1116,
    panel: 0xFF161B22,
    panel_hi: 0xFF1E2530,
    panel_soft: 0xFF12171D,
    sidebar: 0xFF101419,
    line: 0xFF242C37,
    line_soft: 0xFF1A212A,
    text: 0xFFE7EBF1,
    text_dim: 0xFF9CA6B4,
    text_muted: 0xFF6C7686,
    accent: 0xFFF1B55C,
    accent_soft: 0xFF2E2718,
    on_accent: 0xFF15181D,
    amber: 0xFFF1B55C,
    blue: 0xFF71A0E9,
    coral: 0xFFE3715D,
    green: 0xFF57BF8B,
    danger: 0xFFE3715D,
    shadow: 0x66000000,
};

pub const LIGHT: Palette = Palette {
    bg: 0xFFF3F4F6,
    panel: 0xFFFFFFFF,
    panel_hi: 0xFFF6F7F9,
    panel_soft: 0xFFFAFBFC,
    sidebar: 0xFFEDEFF3,
    line: 0xFFDDE1E8,
    line_soft: 0xFFE9ECF1,
    text: 0xFF161B22,
    text_dim: 0xFF5A6473,
    text_muted: 0xFF8A93A2,
    accent: 0xFFA05E13,
    accent_soft: 0xFFF7E9D5,
    on_accent: 0xFFFFFFFF,
    amber: 0xFFC07C22,
    blue: 0xFF2F6FC4,
    coral: 0xFFBF5340,
    green: 0xFF2C8A5E,
    danger: 0xFFC0463A,
    shadow: 0x22000000,
};

pub fn rgb(color: u32) -> u32 {
    let r = (color >> 16) & 0xFF;
    let g = (color >> 8) & 0xFF;
    let b = color & 0xFF;
    (b << 16) | (g << 8) | r
}

pub fn alpha(color: u32) -> u8 {
    ((color >> 24) & 0xFF) as u8
}

/// Opaque blend of fg over bg, used for hover washes and hairlines on tinted fills.
pub fn mix(fg: u32, bg: u32, t: f32) -> u32 {
    let t = t.clamp(0.0, 1.0);
    let ch = |shift: u32| -> u32 {
        let a = ((fg >> shift) & 0xFF) as f32;
        let b = ((bg >> shift) & 0xFF) as f32;
        (a * t + b * (1.0 - t)).round() as u32
    };
    let a = ((fg >> 24) & 0xFF) as f32 * t + ((bg >> 24) & 0xFF) as f32 * (1.0 - t);
    0xFF000000 | ((a.round() as u32 & 0xFF) << 24) | (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

// Layout constants (design px).
pub const TITLE_H: i32 = 46;
pub const SIDEBAR_W: i32 = 226;
pub const STATUS_H: i32 = 31;
pub const PAD: i32 = 26;
pub const CARD_R: f32 = 12.0;
pub const ROW_H: i32 = 28;
pub const SUMMARY_H: i32 = 104;
pub const DRAWER_W: i32 = 372;

pub const SECTION_NAMES: [&str; 7] = [
    "Overview",
    "Processes",
    "Priority summary",
    "Physical pages",
    "Physical ranges",
    "File summary",
    "Details",
];

pub const SECTION_SUBS: [&str; 7] = [
    "Live physical memory and the largest working sets.",
    "Working set and private bytes for every visible process.",
    "Working set grouped by the priority class Windows reports.",
    "Page-frame inventory computed from the system counters.",
    "Physical address span of the installed memory.",
    "Per-file cached pages, available when the FileInfo driver is loaded.",
    "Build, runtime, and the registry values this app owns.",
];

#[link(name = "gdi32")]
extern "system" {
    fn CreateFontW(
        cHeight: i32,
        cWidth: i32,
        cEscapement: i32,
        cOrientation: i32,
        cWeight: i32,
        bItalic: i32,
        bUnderline: i32,
        bStrikeOut: i32,
        iCharSet: u32,
        iOutPrecision: u32,
        iClipPrecision: u32,
        iQuality: u32,
        iPitchAndFamily: u32,
        pszFaceName: *const u16,
    ) -> isize;
    fn DeleteObject(hObject: isize) -> i32;
}

fn face(name: &str) -> Vec<u16> {
    let mut v: Vec<u16> = name.encode_utf16().collect();
    v.push(0);
    v
}

const CLEARTYPE: u32 = 5;
const DEFAULT_CHARSET: u32 = 1;

pub fn make_font(px: f32, weight: i32, name: &str, scale: f32) -> isize {
    let height = -((px * scale).round() as i32).max(8);
    let f = face(name);
    unsafe {
        CreateFontW(
            height, 0, 0, 0, weight, 0, 0, 0, DEFAULT_CHARSET, 0, 0, CLEARTYPE, 0, f.as_ptr(),
        )
    }
}

#[derive(Clone, Copy)]
pub struct Fonts {
    pub brand: isize,
    pub h1: isize,
    pub h2: isize,
    pub h3: isize,
    pub body: isize,
    pub body_bold: isize,
    pub small: isize,
    pub small_bold: isize,
    pub caption: isize,
    pub num: isize,
    pub mono: isize,
}

const UI: &str = "Segoe UI Variable Text";
const UI_FALLBACK: &str = "Segoe UI";

impl Fonts {
    pub fn build(scale: f32) -> Fonts {
        let f = |px: f32, w: i32, name: &str| make_font(px, w, name, scale);
        Fonts {
            brand: f(13.5, 600, UI),
            h1: f(21.0, 700, UI),
            h2: f(15.0, 600, UI),
            h3: f(13.0, 600, UI),
            body: f(12.8, 400, UI),
            body_bold: f(12.8, 600, UI),
            small: f(11.8, 400, UI),
            small_bold: f(11.8, 600, UI),
            caption: f(10.8, 600, UI_FALLBACK),
            num: f(25.0, 600, UI),
            mono: f(11.6, 400, "Consolas"),
        }
    }

    pub fn destroy(&self) {
        for h in [
            self.brand, self.h1, self.h2, self.h3, self.body, self.body_bold, self.small,
            self.small_bold, self.caption, self.num, self.mono,
        ] {
            unsafe {
                DeleteObject(h);
            }
        }
    }
}
