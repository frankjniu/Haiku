//! xboxglyphs: the button pictures drawn at run time, for whatever button
//! the player's layout and bindings put each of the console's buttons on.
//!
//! This is `dev/glyphs/make_glyphs.py`'s drawing done in Haiku.exe,
//! operation for operation, so that it gives the same pixels: the game's
//! art at 4x (Pillow's premultiplied BICUBIC, as `builder/src/pil.rs`
//! reproduces it), a letter erased by interpolating the art around it, and
//! a label drawn in the same style (a light gradient fill with a dark
//! outline, letters from the game's own System_L font, the PlayStation
//! shapes and the arrows from `data/glyph-shapes.png`, which make_glyphs.py
//! draws). The slots (where each button's picture is in the game's UI
//! atlas and in the message boxes' coin) are make_glyphs.py's
//! `ATLAS_SLOTS` and `COIN_FRAMES`.
//!
//! The unit tests draw every set's own buttons from the game's art and
//! compare with the sets make_glyphs.py made, pixel for pixel.

use std::collections::HashMap;
use std::path::Path;

use winit::keyboard::KeyCode;

use crate::controls::{Family, GlyphLabel, PadButton};

/// the scale the sets are drawn at.
pub const K: usize = 4;

/// RGBA8 rows from the top.
#[derive(Clone, PartialEq)]
pub struct Rgba {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u8>,
}

impl std::fmt::Debug for Rgba {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Rgba {}x{}", self.w, self.h)
    }
}

impl Rgba {
    pub fn new(w: usize, h: usize) -> Rgba {
        Rgba { w, h, px: vec![0; w * h * 4] }
    }

    pub fn decode(bytes: &[u8]) -> Option<Rgba> {
        let image = image::load_from_memory(bytes).ok()?.to_rgba8();
        Some(Rgba { w: image.width() as usize, h: image.height() as usize, px: image.into_raw() })
    }

    pub fn open(path: &Path) -> Option<Rgba> {
        Rgba::decode(&std::fs::read(path).ok()?)
    }

    fn at(&self, x: usize, y: usize) -> [u8; 4] {
        let i = (y * self.w + x) * 4;
        [self.px[i], self.px[i + 1], self.px[i + 2], self.px[i + 3]]
    }

    fn put(&mut self, x: usize, y: usize, p: [u8; 4]) {
        let i = (y * self.w + x) * 4;
        self.px[i..i + 4].copy_from_slice(&p);
    }

    /// the pixels of `from` in `rect` copied over these, where they are.
    fn copy_rect(&mut self, from: &Rgba, rect: Rect) {
        self.copy_rect_to(from, rect, rect.0, rect.1);
    }

    /// the pixels of `from` in `rect` copied here with their top left at x, y.
    fn copy_rect_to(&mut self, from: &Rgba, rect: Rect, x: usize, y: usize) {
        let (x0, y0, x1, y1) = rect;
        let row = (x1 - x0) * 4;
        for j in 0..y1 - y0 {
            let s = ((y0 + j) * from.w + x0) * 4;
            let d = ((y + j) * self.w + x) * 4;
            self.px[d..d + row].copy_from_slice(&from.px[s..s + row]);
        }
    }

    fn crop(&self, rect: Rect) -> Rgba {
        let mut out = Rgba::new(rect.2 - rect.0, rect.3 - rect.1);
        out.copy_rect_to(self, rect, 0, 0);
        out
    }
}

/// one channel, rows from the top (Pillow's "L").
#[derive(Clone)]
struct Gray {
    w: usize,
    h: usize,
    px: Vec<u8>,
}

impl Gray {
    fn new(w: usize, h: usize) -> Gray {
        Gray { w, h, px: vec![0; w * h] }
    }

    /// pasted with its top left at x, y, clipped.
    fn paste(&mut self, from: &Gray, x: i64, y: i64) {
        for j in 0..from.h {
            for i in 0..from.w {
                let (tx, ty) = (x + i as i64, y + j as i64);
                if tx >= 0 && ty >= 0 && (tx as usize) < self.w && (ty as usize) < self.h {
                    self.px[ty as usize * self.w + tx as usize] = from.px[j * from.w + i];
                }
            }
        }
    }

    /// Pillow's MaxFilter(2 * r + 1): the largest value in the square
    /// around each pixel, the square clipped at the edges (Pillow pads by
    /// repeating the edge, which gives the same for a maximum).
    fn max_filter(&self, r: usize) -> Gray {
        let mut rows = Gray::new(self.w, self.h);
        for y in 0..self.h {
            for x in 0..self.w {
                let (a, b) = (x.saturating_sub(r), (x + r).min(self.w - 1));
                rows.px[y * self.w + x] = self.px[y * self.w + a..=y * self.w + b].iter().copied().max().unwrap_or(0);
            }
        }
        let mut out = Gray::new(self.w, self.h);
        for y in 0..self.h {
            let (a, b) = (y.saturating_sub(r), (y + r).min(self.h - 1));
            for x in 0..self.w {
                out.px[y * self.w + x] = (a..=b).map(|yy| rows.px[yy * self.w + x]).max().unwrap_or(0);
            }
        }
        out
    }

    /// Image.getbbox: the box of the pixels that aren't 0.
    fn bbox(&self) -> Option<Rect> {
        let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
        for y in 0..self.h {
            for x in 0..self.w {
                if self.px[y * self.w + x] != 0 {
                    x0 = x0.min(x);
                    y0 = y0.min(y);
                    x1 = x1.max(x + 1);
                    y1 = y1.max(y + 1);
                }
            }
        }
        (x1 > 0).then_some((x0, y0, x1, y1))
    }

    fn crop(&self, (x0, y0, x1, y1): Rect) -> Gray {
        let mut out = Gray::new(x1 - x0, y1 - y0);
        for y in y0..y1 {
            out.px[(y - y0) * out.w..(y - y0 + 1) * out.w].copy_from_slice(&self.px[y * self.w + x0..y * self.w + x1]);
        }
        out
    }

    fn resize_lanczos(&self, w: usize, h: usize) -> Gray {
        Gray { w, h, px: resample::<1>(&self.px, self.w, self.h, w, h, Filter::Lanczos) }
    }
}

/// x0, y0, x1, y1, the right and bottom ones out.
pub type Rect = (usize, usize, usize, usize);

fn s(r: Rect) -> Rect {
    (r.0 * K, r.1 * K, r.2 * K, r.3 * K)
}

/// Python's round(): halves to even.
fn round(v: f64) -> i64 {
    v.round_ties_even() as i64
}

// ---- Pillow's resampling (libImaging/Resample.c), as builder/src/pil.rs ----

const PRECISION_BITS: i32 = 32 - 8 - 2;

#[derive(Clone, Copy)]
enum Filter {
    Bicubic,
    Lanczos,
}

fn bicubic(x: f64) -> f64 {
    let a = -0.5;
    let x = x.abs();
    if x < 1.0 {
        ((a + 2.0) * x - (a + 3.0)) * x * x + 1.0
    } else if x < 2.0 {
        (((x - 5.0) * x + 8.0) * x - 4.0) * a
    } else {
        0.0
    }
}

fn sinc(x: f64) -> f64 {
    if x == 0.0 {
        return 1.0;
    }
    let x = x * std::f64::consts::PI;
    x.sin() / x
}

fn lanczos(x: f64) -> f64 {
    if (-3.0..3.0).contains(&x) {
        sinc(x) * sinc(x / 3.0)
    } else {
        0.0
    }
}

/// per output pixel: the first input pixel, how many, and their weights.
fn coefficients(in_size: usize, out_size: usize, filter: Filter) -> (usize, Vec<(usize, usize)>, Vec<i32>) {
    let (support, f): (f64, fn(f64) -> f64) = match filter {
        Filter::Bicubic => (2.0, bicubic),
        Filter::Lanczos => (3.0, lanczos),
    };
    let scale = in_size as f64 / out_size as f64;
    let filterscale = scale.max(1.0);
    let support = support * filterscale;
    let ksize = support.ceil() as usize * 2 + 1;
    let mut bounds = Vec::with_capacity(out_size);
    let mut kk = vec![0f64; out_size * ksize];
    for xx in 0..out_size {
        let center = (xx as f64 + 0.5) * scale;
        let ss = 1.0 / filterscale;
        let xmin = ((center - support + 0.5) as i64).max(0) as usize;
        let xmax = ((center + support + 0.5) as i64).min(in_size as i64) as usize;
        let count = xmax - xmin;
        let k = &mut kk[xx * ksize..(xx + 1) * ksize];
        let mut ww = 0.0;
        for x in 0..count {
            let w = f((x as f64 + xmin as f64 - center + 0.5) * ss);
            k[x] = w;
            ww += w;
        }
        if ww != 0.0 {
            for x in 0..count {
                k[x] /= ww;
            }
        }
        bounds.push((xmin, count));
    }
    let fixed = kk
        .iter()
        .map(|&k| if k < 0.0 { (-0.5 + k * (1 << PRECISION_BITS) as f64) as i32 } else { (0.5 + k * (1 << PRECISION_BITS) as f64) as i32 })
        .collect();
    (ksize, bounds, fixed)
}

fn clip8(v: i32) -> u8 {
    (v >> PRECISION_BITS).clamp(0, 255) as u8
}

/// Pillow's resample of C-channel 8-bit pixels, horizontally then
/// vertically.
fn resample<const C: usize>(px: &[u8], w: usize, h: usize, ow: usize, oh: usize, filter: Filter) -> Vec<u8> {
    let mut cur = px.to_vec();
    let mut cw = w;
    if ow != w {
        let (ksize, bounds, kk) = coefficients(w, ow, filter);
        let mut out = vec![0u8; ow * h * C];
        for y in 0..h {
            for xx in 0..ow {
                let (xmin, count) = bounds[xx];
                let k = &kk[xx * ksize..];
                let mut ss = [1i32 << (PRECISION_BITS - 1); C];
                for x in 0..count {
                    let at = (y * cw + x + xmin) * C;
                    for c in 0..C {
                        ss[c] += cur[at + c] as i32 * k[x];
                    }
                }
                for c in 0..C {
                    out[(y * ow + xx) * C + c] = clip8(ss[c]);
                }
            }
        }
        cur = out;
        cw = ow;
    }
    if oh != h {
        let (ksize, bounds, kk) = coefficients(h, oh, filter);
        let mut out = vec![0u8; cw * oh * C];
        for yy in 0..oh {
            let (ymin, count) = bounds[yy];
            let k = &kk[yy * ksize..];
            for x in 0..cw {
                let mut ss = [1i32 << (PRECISION_BITS - 1); C];
                for y in 0..count {
                    let at = ((y + ymin) * cw + x) * C;
                    for c in 0..C {
                        ss[c] += cur[at + c] as i32 * k[y];
                    }
                }
                for c in 0..C {
                    out[(yy * cw + x) * C + c] = clip8(ss[c]);
                }
            }
        }
        cur = out;
    }
    cur
}

fn muldiv255(a: u32, b: u32) -> u8 {
    let t = a * b + 128;
    (((t >> 8) + t) >> 8) as u8
}

/// make_glyphs.py's up(): the game's art at 4x, premultiplied by
/// ImageChops.multiply, resized with BICUBIC (which premultiplies once more:
/// Convert.c's rgbA2rgba and back), divided by its alpha again.
pub fn up(art: &Rgba) -> Rgba {
    let pm: Vec<u8> = art.px.chunks_exact(4).flat_map(|p| [(p[0] as u32 * p[3] as u32 / 255) as u8, (p[1] as u32 * p[3] as u32 / 255) as u8, (p[2] as u32 * p[3] as u32 / 255) as u8, p[3]]).collect();
    // Image.resize of RGBA: Convert.c's rgbA2rgba, resampled, rgba2rgbA
    let premultiplied: Vec<u8> = pm.chunks_exact(4).flat_map(|p| [muldiv255(p[0] as u32, p[3] as u32), muldiv255(p[1] as u32, p[3] as u32), muldiv255(p[2] as u32, p[3] as u32), p[3]]).collect();
    let (w, h) = (art.w * K, art.h * K);
    let mut px = resample::<4>(&premultiplied, art.w, art.h, w, h, Filter::Bicubic);
    for p in px.chunks_exact_mut(4) {
        let a = p[3] as u32;
        if a != 0 && a != 255 {
            for c in &mut p[..3] {
                *c = ((255 * *c as u32) / a).min(255) as u8;
            }
        }
        // make_glyphs.py's own division by alpha
        if a == 0 {
            p.copy_from_slice(&[0, 0, 0, 0]);
        } else {
            for c in &mut p[..3] {
                *c = (*c as u32 * 255 / a).min(255) as u8;
            }
        }
    }
    Rgba { w, h, px }
}

// ---- the font and the shapes ----

#[derive(serde::Deserialize)]
struct Metric {
    codepoint: u32,
    x: i64,
    y: i64,
    width: i64,
    height: i64,
    bearing_x: i64,
    bearing_y: i64,
    advance: i64,
}

/// the game's System_L font: its sheets as coverage, its glyph metrics.
pub struct Font {
    sheets: Vec<Gray>,
    metrics: HashMap<char, Metric>,
}

impl Font {
    /// assets/font's System_L sheets and metrics.
    pub fn open(assets: &Path) -> Option<Font> {
        let text = std::fs::read_to_string(assets.join("font/System_L-metrics.json")).ok()?;
        let list: Vec<Metric> = serde_json::from_str(&text).ok()?;
        let mut sheets = Vec::new();
        while let Some(sheet) = Rgba::open(&assets.join(format!("font/System_L_{}.png", sheets.len()))) {
            sheets.push(coverage(&sheet));
        }
        if sheets.is_empty() {
            return None;
        }
        // a glyph's sheet is its codepoint's high half (the Japanese font's
        // two sheets), as the fates_ui kit reads it
        let metrics = list.into_iter().filter_map(|m| Some((char::from_u32(m.codepoint & 0xFFFF)?, m))).collect();
        Some(Font { sheets, metrics })
    }

    /// make_glyphs.py's Font.text: the glyphs on a shared baseline as one
    /// mask, cropped to what shows. None for a letter the font hasn't.
    fn text(&self, text: &str) -> Option<Gray> {
        let glyphs: Vec<&Metric> = text.chars().map(|c| self.metrics.get(&c)).collect::<Option<_>>()?;
        let last = glyphs.last()?;
        let top = glyphs.iter().map(|g| g.bearing_y).max()?;
        let bottom = glyphs.iter().map(|g| g.height - g.bearing_y).max()?;
        let width = glyphs[..glyphs.len() - 1].iter().map(|g| g.advance).sum::<i64>() + last.bearing_x + last.width;
        if width <= 0 || top + bottom <= 0 {
            return None;
        }
        let mut mask = Gray::new(width as usize, (top + bottom) as usize);
        let mut x = 0;
        for g in glyphs {
            let sheet = self.sheets.get((g.codepoint >> 16) as usize)?;
            for j in 0..g.height {
                for i in 0..g.width {
                    let (sx, sy) = (g.x + i, g.y + j);
                    let v = if sx >= 0 && sy >= 0 && (sx as usize) < sheet.w && (sy as usize) < sheet.h { sheet.px[sy as usize * sheet.w + sx as usize] } else { 0 };
                    let (tx, ty) = (x + g.bearing_x + i, top - g.bearing_y + j);
                    if tx >= 0 && ty >= 0 && (tx as usize) < mask.w && (ty as usize) < mask.h {
                        let at = ty as usize * mask.w + tx as usize;
                        mask.px[at] = mask.px[at].max(v);
                    }
                }
            }
            x += g.advance;
        }
        let bbox = mask.bbox()?;
        Some(mask.crop(bbox))
    }
}

/// a font sheet's coverage as make_glyphs.py reads it: its alpha, unless
/// that is all 0 or all 255, then its luminance (Pillow's convert("L")).
fn coverage(sheet: &Rgba) -> Gray {
    let (mut lo, mut hi) = (255u8, 0u8);
    for p in sheet.px.chunks_exact(4) {
        lo = lo.min(p[3]);
        hi = hi.max(p[3]);
    }
    let alpha = hi > 0 && (lo, hi) != (255, 255);
    let px = sheet
        .px
        .chunks_exact(4)
        .map(|p| if alpha { p[3] } else { ((p[0] as u32 * 19595 + p[1] as u32 * 38470 + p[2] as u32 * 7471 + 0x8000) >> 16) as u8 })
        .collect();
    Gray { w: sheet.w, h: sheet.h, px }
}

/// a shape make_glyphs.py draws (its SHAPE_ORDER).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Shape {
    Cross,
    Circle,
    Square,
    Triangle,
    Up,
    Down,
    Left,
    Right,
}

/// make_glyphs.py's shape_sides(), and the sheet's rows of that height.
const SHAPE_SIDES: [usize; 4] = [40, 32, 28, 24];

fn shape_mask(shape: Shape, side: usize) -> Gray {
    use std::sync::OnceLock;
    static SHEET: OnceLock<Option<Gray>> = OnceLock::new();
    let sheet = SHEET.get_or_init(|| {
        let image = image::load_from_memory(include_bytes!("../data/glyph-shapes.png")).ok()?.to_luma8();
        Some(Gray { w: image.width() as usize, h: image.height() as usize, px: image.into_raw() })
    });
    let Some(sheet) = sheet else { return Gray::new(side, side) };
    // the nearest side drawn, scaled if it isn't one (no slot asks that)
    let (index, drawn) = SHAPE_SIDES.iter().enumerate().min_by_key(|(_, s)| s.abs_diff(side)).map(|(i, s)| (i, *s)).unwrap();
    let x0: usize = SHAPE_SIDES[..index].iter().sum();
    let y0 = shape as usize * SHAPE_SIDES[0];
    let mask = sheet.crop((x0, y0, x0 + drawn, y0 + drawn));
    if drawn == side { mask } else { mask.resize_lanczos(side, side) }
}

/// what a picture shows: letters or a shape.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Spec {
    Text(String),
    Shape(Shape),
}

type Colour = [u8; 3];
/// a fill's top and bottom colours.
pub type Fill = (Colour, Colour);

const OUTLINE: Colour = [0x43, 0x11, 0x00];
const CREAM: Fill = ([0xFF, 0xE6, 0xB3], [0xCE, 0xAD, 0x84]);
const DARK_FILL: Fill = ([0x5A, 0x22, 0x08], [0x3A, 0x10, 0x00]);
const DARK_OUTLINE: Colour = [0xF8, 0xE0, 0xB0];
const DARK_ALPHA: f64 = 0.95;
const LEGIBLE_SQUEEZE: f64 = 0.6;
const LEGIBLE_HEIGHT: f64 = 0.55;

/// make_glyphs.py's glyph_mask: the label's coverage fitted into w x h.
fn glyph_mask(spec: &Spec, w: usize, h: usize, legible: bool, font: &Font) -> Gray {
    let mut mask = Gray::new(w, h);
    match spec {
        Spec::Shape(shape) => {
            let side = w.min(h);
            mask.paste(&shape_mask(*shape, side), ((w - side) / 2) as i64, ((h - side) / 2) as i64);
        }
        Spec::Text(text) => {
            let Some(text) = font.text(text) else { return mask };
            let scale = h as f64 / text.h as f64;
            let mut tw = round(text.w as f64 * scale).max(1) as usize;
            let mut th = h;
            if legible && tw as f64 * LEGIBLE_SQUEEZE > w as f64 {
                let fit = round(w as f64 / LEGIBLE_SQUEEZE * text.h as f64 / text.w as f64).min(h as i64);
                th = round(h as f64 * LEGIBLE_HEIGHT).max(fit) as usize;
                tw = round(text.w as f64 * th as f64 / text.h as f64).max(1) as usize;
            }
            // bolder, as the game's button letters are
            let text = text.resize_lanczos(tw.min(w), th).max_filter(1);
            mask.paste(&text, ((w - text.w) / 2) as i64, ((h - th) / 2) as i64);
        }
    }
    mask
}

/// Image.composite(fill, out, mask) of one channel: Paste.c's BLEND.
fn blend(mask: u8, out: u8, fill: u8) -> u8 {
    let t = out as u32 * (255 - mask as u32) + fill as u32 * mask as u32 + 128;
    (((t >> 8) + t) >> 8) as u8
}

/// how a label is painted.
struct Style {
    fill: Fill,
    outline: Colour,
    outline_px: usize,
    alpha: f64,
    legible: bool,
}

/// make_glyphs.py's paint: the label in `rect` (4x) of img, a gradient
/// fill with a dark outline.
fn paint(img: &mut Rgba, rect: Rect, spec: &Spec, style: &Style, font: &Font) {
    let (x0, y0, x1, y1) = rect;
    let (w, h) = (x1 - x0, y1 - y0);
    let o = style.outline_px;
    let inner = glyph_mask(spec, w - 2 * o, h - 2 * o, style.legible, font);
    let mut mask = Gray::new(w, h);
    mask.paste(&inner, o as i64, o as i64);
    let edge = mask.max_filter(o);
    let scale = |v: u8| if style.alpha == 1.0 { v } else { (v as f64 * style.alpha) as u8 };
    let (top, bottom) = style.fill;
    for y in 0..h {
        let t = y as f64 / (h - 1).max(1) as f64;
        let fill: [u8; 3] = std::array::from_fn(|i| round(top[i] as f64 * (1.0 - t) + bottom[i] as f64 * t) as u8);
        for x in 0..w {
            let mut p = img.at(x0 + x, y0 + y);
            let e = scale(edge.px[y * w + x]);
            for c in 0..4 {
                p[c] = blend(e, p[c], if c < 3 { style.outline[c] } else { 255 });
            }
            let m = scale(mask.px[y * w + x]);
            for c in 0..4 {
                p[c] = blend(m, p[c], if c < 3 { fill[c] } else { 255 });
            }
            img.put(x0 + x, y0 + y, p);
        }
    }
}

/// how a box is filled from the pixels around it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Erase {
    /// across the rows
    H,
    /// both ways averaged
    C,
}

/// make_glyphs.py's erase, its float arithmetic as Python does it.
fn erase(img: &mut Rgba, rect: Rect, mode: Erase) {
    let (x0, y0, x1, y1) = rect;
    let (w, h) = (x1 - x0, y1 - y0);
    let left: Vec<[u8; 4]> = (y0..y1).map(|y| img.at(x0 - 1, y)).collect();
    let right: Vec<[u8; 4]> = (y0..y1).map(|y| img.at(x1, y)).collect();
    let above: Vec<[u8; 4]> = (x0..x1).map(|x| img.at(x, y0 - 1)).collect();
    let below: Vec<[u8; 4]> = (x0..x1).map(|x| img.at(x, y1)).collect();
    for j in 0..h {
        for i in 0..w {
            let (u, v) = ((i + 1) as f64 / (w + 1) as f64, (j + 1) as f64 / (h + 1) as f64);
            let p: [u8; 4] = std::array::from_fn(|c| {
                let hz = left[j][c] as f64 * (1.0 - u) + right[j][c] as f64 * u;
                let mix = match mode {
                    Erase::H => hz,
                    Erase::C => (hz + (above[i][c] as f64 * (1.0 - v) + below[i][c] as f64 * v)) / 2.0,
                };
                round(mix) as u8
            });
            img.put(x0 + i, y0 + j, p);
        }
    }
}

// ---- where the pictures are ----

/// what a slot draws in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// the round A/B/X/Y (a keycap for keys)
    Face,
    /// light letters in the label's colours
    Plain,
    /// dark letters, on the page tabs and START Close buttons
    Dark,
}

/// one place a button's picture is in the UI atlas (1x).
#[derive(Clone, Copy, Debug)]
pub struct Slot {
    /// GLYPH_BUTTONS' index of the console button it shows
    pub button: usize,
    pub kind: Kind,
    pub erase: Rect,
    pub mode: Erase,
    pub rect: Rect,
    /// slots of a group are the same picture in different places
    group: u8,
}

const A: usize = 0;
const B: usize = 1;
const X: usize = 2;
const Y: usize = 3;
const L: usize = 4;
const R: usize = 5;
const START: usize = 6;

/// make_glyphs.py's ATLAS_SLOTS.
pub fn atlas_slots() -> Vec<Slot> {
    let mut slots = Vec::new();
    for (i, button) in [A, B, X, Y].into_iter().enumerate() {
        let x = 16 * i;
        slots.push(Slot { button, kind: Kind::Face, erase: (x + 3, 43, x + 13, 54), mode: Erase::H, rect: (x + 3, 42, x + 13, 54), group: 0 });
    }
    for (button, x0, x1) in [(L, 64, 80), (R, 80, 96)] {
        slots.push(Slot { button, kind: Kind::Plain, erase: (x0 + 3, 42, x1 - 3, 54), mode: Erase::H, rect: (x0 + 1, 43, x1 - 1, 53), group: 1 });
    }
    slots.push(Slot { button: START, kind: Kind::Plain, erase: (101, 42, 122, 54), mode: Erase::H, rect: (100, 43, 123, 53), group: 2 });
    for (button, x0, x1) in [(L, 303, 318), (R, 319, 333)] {
        slots.push(Slot { button, kind: Kind::Plain, erase: (x0 + 2, 42, x1 - 2, 54), mode: Erase::H, rect: (x0 + 1, 43, x1 - 1, 53), group: 3 });
    }
    for (group, dx) in [(4, 0), (5, 65)] {
        for (button, x) in [(L, 335), (R, 360)] {
            slots.push(Slot { button, kind: Kind::Dark, erase: (x + dx - 1, 86, x + dx + 9, 97), mode: Erase::C, rect: (x + dx - 3, 86, x + dx + 11, 97), group });
        }
    }
    for (group, dx) in [(6, 0), (7, 80)] {
        slots.push(Slot { button: START, kind: Kind::Dark, erase: (177 + dx, 139, 223 + dx, 152), mode: Erase::C, rect: (178 + dx, 139, 221 + dx, 150), group });
    }
    slots
}

impl Slot {
    /// the pixels drawing it changes, 1x: the round button's whole square
    /// for a face slot (a keycap takes its place), else the erased and
    /// drawn boxes together.
    fn touched(&self) -> Rect {
        if self.kind == Kind::Face {
            let x = self.rect.0 - 3;
            return (x, 40, x + 16, 56);
        }
        let (a, b) = (self.erase, self.rect);
        (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))
    }
}

/// make_glyphs.py's KEYCAP and KEYCAP_ERASE.
const KEYCAP: Rect = (64, 40, 80, 56);
const KEYCAP_ERASE: Rect = (5, 3, 12, 13);

/// the keycap the keyboard's face slots get, from the art at 4x.
fn keycap(pristine: &Rgba) -> Rgba {
    let mut keycap = pristine.crop(s(KEYCAP));
    erase(&mut keycap, s(KEYCAP_ERASE), Erase::H);
    keycap
}

/// make_glyphs.py's draw_slot: the label in one slot of img, which holds
/// the art at 4x there.
fn draw_slot(img: &mut Rgba, slot: &Slot, spec: &Spec, fill: Fill, keycap: Option<&Rgba>, legible: bool, font: &Font) {
    let plain = Style { fill, outline: OUTLINE, outline_px: K, alpha: 1.0, legible };
    if let (Kind::Face, Some(keycap)) = (slot.kind, keycap) {
        let x = slot.rect.0 - 3;
        img.copy_rect_to(keycap, (0, 0, keycap.w, keycap.h), x * K, 40 * K);
        paint(img, s(slot.rect), spec, &plain, font);
        return;
    }
    erase(img, s(slot.erase), slot.mode);
    match slot.kind {
        Kind::Face => {
            // a shape a pixel wider each side (FACE_SHAPE_GROW)
            let r = slot.rect;
            let rect = if matches!(spec, Spec::Shape(_)) { (r.0 - 1, r.1, r.2 + 1, r.3) } else { r };
            paint(img, s(rect), spec, &plain, font);
        }
        Kind::Plain => paint(img, s(slot.rect), spec, &plain, font),
        Kind::Dark => {
            let dark = Style { fill: DARK_FILL, outline: DARK_OUTLINE, outline_px: K / 2, alpha: DARK_ALPHA, legible };
            paint(img, s(slot.rect), spec, &dark, font);
        }
    }
}

/// make_glyphs.py's COIN_FRAMES: erased, drawn in, the light.
const COIN_FRAMES: [(Rect, Rect, f64); 4] = [
    ((3, 2, 12, 11), (4, 2, 12, 11), 1.0),
    ((20, 3, 28, 12), (20, 3, 27, 12), 0.8),
    ((3, 20, 12, 29), (4, 20, 12, 29), 0.75),
    ((20, 19, 28, 28), (20, 19, 27, 28), 0.8),
];

fn draw_coin_frame(img: &mut Rgba, frame: usize, spec: &Spec, fill: Fill, legible: bool, font: &Font) {
    let (erase_rect, rect, light) = COIN_FRAMES[frame];
    erase(img, s(erase_rect), Erase::C);
    let dim = |c: Colour| c.map(|v| round(v as f64 * light).min(255) as u8);
    let style = Style { fill: (dim(fill.0), dim(fill.1)), outline: OUTLINE, outline_px: K / 2, alpha: 1.0, legible };
    paint(img, s(rect), spec, &style, font);
}

// ---- labels ----

const GREEN: Fill = ([0xB4, 0xEE, 0x84], [0x5C, 0xB0, 0x3A]);
const RED: Fill = ([0xFF, 0xA0, 0x86], [0xDA, 0x54, 0x3A]);
const BLUE: Fill = ([0x9C, 0xCC, 0xFF], [0x3E, 0x86, 0xDA]);
const YELLOW: Fill = ([0xFF, 0xE8, 0x86], [0xDE, 0xAE, 0x2E]);
const PS_CROSS: Fill = ([0xB0, 0xCC, 0xFF], [0x6C, 0x94, 0xE0]);
const PS_CIRCLE: Fill = ([0xFF, 0xA8, 0xAC], [0xE0, 0x5E, 0x68]);
const PS_SQUARE: Fill = ([0xF8, 0xB8, 0xEA], [0xD0, 0x6C, 0xC0]);
const PS_TRIANGLE: Fill = ([0x9A, 0xF2, 0xCE], [0x3E, 0xC0, 0x90]);

fn text(t: &str) -> Spec {
    Spec::Text(t.to_owned())
}

/// what a label is drawn as, and its fill: make_glyphs.py's SETS for the
/// buttons the sets show, the same style for the rest.
pub fn label_art(label: GlyphLabel) -> (Spec, Fill) {
    use PadButton::*;
    let arrow = |b| match b {
        DPadUp => Some(Shape::Up),
        DPadDown => Some(Shape::Down),
        DPadLeft => Some(Shape::Left),
        DPadRight => Some(Shape::Right),
        _ => None,
    };
    match label {
        GlyphLabel::Unbound => (text("-"), CREAM),
        GlyphLabel::Key(key) => (key_spec(key), CREAM),
        GlyphLabel::Pad(family, button) => {
            if let Some(shape) = arrow(button) {
                return (Spec::Shape(shape), CREAM);
            }
            if button == Touchpad {
                return (text("TOUCH"), CREAM);
            }
            match (family, button) {
                (Family::PlayStation, South) => (Spec::Shape(Shape::Cross), PS_CROSS),
                (Family::PlayStation, East) => (Spec::Shape(Shape::Circle), PS_CIRCLE),
                (Family::PlayStation, West) => (Spec::Shape(Shape::Square), PS_SQUARE),
                (Family::PlayStation, North) => (Spec::Shape(Shape::Triangle), PS_TRIANGLE),
                (Family::Nintendo, _) => (text(&button.name(family).to_ascii_uppercase()), CREAM),
                (_, South) => (text("A"), GREEN),
                (_, East) => (text("B"), RED),
                (_, West) => (text("X"), BLUE),
                (_, North) => (text("Y"), YELLOW),
                _ => (text(&button.name(family).to_ascii_uppercase()), CREAM),
            }
        }
    }
}

/// a key's keycap: its letter, digit or a short name, the arrows drawn.
fn key_spec(key: KeyCode) -> Spec {
    use KeyCode::*;
    let fixed = match key {
        ArrowUp => return Spec::Shape(Shape::Up),
        ArrowDown => return Spec::Shape(Shape::Down),
        ArrowLeft => return Spec::Shape(Shape::Left),
        ArrowRight => return Spec::Shape(Shape::Right),
        Enter | NumpadEnter => "ENTER",
        Space => "SPACE",
        Backspace => "BKSP",
        Tab => "TAB",
        Escape => "ESC",
        ShiftLeft | ShiftRight => "SHIFT",
        ControlLeft | ControlRight => "CTRL",
        AltLeft | AltRight => "ALT",
        SuperLeft | SuperRight => "WIN",
        CapsLock => "CAPS",
        Insert => "INS",
        Delete => "DEL",
        Home => "HOME",
        End => "END",
        PageUp => "PGUP",
        PageDown => "PGDN",
        NumpadAdd => "+",
        NumpadSubtract => "-",
        NumpadMultiply => "*",
        NumpadDivide => "/",
        NumpadDecimal | NumpadComma => ".",
        Backquote => "`",
        Minus => "-",
        Equal => "=",
        BracketLeft => "[",
        BracketRight => "]",
        Backslash | IntlBackslash => "\\",
        Semicolon => ";",
        Quote => "'",
        Comma => ",",
        Period => ".",
        Slash => "/",
        _ => "",
    };
    if !fixed.is_empty() {
        return text(fixed);
    }
    let name = format!("{key:?}");
    for prefix in ["Key", "Digit", "Numpad"] {
        if let Some(rest) = name.strip_prefix(prefix) {
            return text(&rest.to_ascii_uppercase());
        }
    }
    // F1..F35 and the rest: their name, up to 5 letters
    text(&name.to_ascii_uppercase().chars().take(5).collect::<String>())
}

// ---- composing ----

/// the labels the pictures show, GLYPH_BUTTONS' order, and those the set's
/// own pictures show.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Labels {
    pub now: [GlyphLabel; 7],
    pub home: [GlyphLabel; 7],
}

impl Labels {
    /// whether the set's own pictures show it all.
    pub fn is_home(&self) -> bool {
        (0..7).all(|i| self.shows_home(i))
    }

    /// a button's picture is the set's own: its label, or nothing bound.
    fn shows_home(&self, i: usize) -> bool {
        self.now[i] == self.home[i] || self.now[i] == GlyphLabel::Unbound
    }
}

/// the UI atlas with each button's picture showing `labels.now`:
/// `set` (the set's own atlas, none for the game's own pictures) where a
/// button shows its home label, the rest drawn on `pristine` (the game's
/// atlas at 4x, `up`).
pub fn compose_atlas(pristine: &Rgba, set: Option<&Rgba>, labels: &Labels, font: &Font) -> Rgba {
    let mut img = set.filter(|set| set.w == pristine.w && set.h == pristine.h).unwrap_or(pristine).clone();
    let keys = labels.now.iter().any(|label| matches!(label, GlyphLabel::Key(_)));
    let keycap = keys.then(|| keycap(pristine));
    let slots = atlas_slots();
    for slot in &slots {
        if labels.shows_home(slot.button) {
            continue;
        }
        let label = labels.now[slot.button];
        let touched = s(slot.touched());
        // the game's own pictures: another button's own picture where the
        // same kind of slot shows it (an L square for L), drawn otherwise
        if let GlyphLabel::Pad(Family::Nintendo, _) = label {
            if let Some(from) = labels.home.iter().position(|home| *home == label).and_then(|b| slots.iter().find(|o| o.button == b && o.group == slot.group)) {
                let source = s(from.touched());
                if source.2 - source.0 == touched.2 - touched.0 && source.3 - source.1 == touched.3 - touched.1 {
                    img.copy_rect_to(pristine, source, touched.0, touched.1);
                    continue;
                }
            }
        }
        img.copy_rect(pristine, touched);
        let (spec, fill) = label_art(label);
        draw_slot(&mut img, slot, &spec, fill, keycap.as_ref(), true, font);
    }
    img
}

/// the message boxes' coin showing the 3DS A's label.
pub fn compose_coin(pristine: &Rgba, set: Option<&Rgba>, labels: &Labels, font: &Font) -> Rgba {
    let mut img = set.filter(|set| set.w == pristine.w && set.h == pristine.h).unwrap_or(pristine).clone();
    if labels.shows_home(A) {
        return img;
    }
    let (spec, fill) = label_art(labels.now[A]);
    for frame in 0..COIN_FRAMES.len() {
        let (e, r, _) = COIN_FRAMES[frame];
        img.copy_rect(pristine, s((e.0.min(r.0), e.1.min(r.1), e.2.max(r.2), e.3.max(r.3))));
        draw_coin_frame(&mut img, frame, &spec, fill, true, font);
    }
    img
}

/// the set's own pictures drawn from the art at 4x, as make_glyphs.py's
/// atlas_set and coin_set draw them (for the tests: they must be the files).
#[cfg(test)]
fn draw_home(pristine: &Rgba, home: &[GlyphLabel; 7], coin: bool, font: &Font) -> Rgba {
    let mut img = pristine.clone();
    if coin {
        let (spec, fill) = label_art(home[A]);
        for frame in 0..COIN_FRAMES.len() {
            draw_coin_frame(&mut img, frame, &spec, fill, false, font);
        }
        return img;
    }
    let keys = home.iter().any(|label| matches!(label, GlyphLabel::Key(_)));
    let keycap = keys.then(|| keycap(pristine));
    for slot in atlas_slots() {
        let (spec, fill) = label_art(home[slot.button]);
        draw_slot(&mut img, &slot, &spec, fill, keycap.as_ref(), false, font);
    }
    img
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::controls::{glyph_label, GlyphSet, Keys, PadButtons, GLYPH_BUTTONS};
    use crate::settings::ButtonLayout;
    use std::path::PathBuf;

    const ATLAS: &str = "tex1_512x256_E6F746B2E422F774_13_mip0.png";
    const COIN: &str = "tex1_32x32_23BEB09BA45C9299_4_mip0.png";

    fn assets() -> Option<PathBuf> {
        let assets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../assets");
        assets.join("glyphs/source").join(ATLAS).is_file().then_some(assets)
    }

    fn differ(a: &Rgba, b: &Rgba) -> usize {
        a.px.chunks_exact(4).zip(b.px.chunks_exact(4)).filter(|(p, q)| p != q).count()
    }

    #[test]
    fn the_sets_drawn_here_are_make_glyphs_sets_pixel_for_pixel() {
        let Some(assets) = assets() else {
            eprintln!("no assets/glyphs: skipped");
            return;
        };
        let font = Font::open(&assets).expect("the System_L font in assets/font");
        for (name, file) in [("atlas", ATLAS), ("coin", COIN)] {
            let source = Rgba::open(&assets.join("glyphs/source").join(file)).unwrap();
            let pristine = up(&source);
            for set in [GlyphSet::Xbox, GlyphSet::PlayStation, GlyphSet::Keyboard] {
                let wanted = Rgba::open(&assets.join("glyphs").join(crate::glyphs::folder_name(set)).join(file)).unwrap();
                let drawn = draw_home(&pristine, &set.home(), name == "coin", &font);
                assert_eq!((drawn.w, drawn.h), (wanted.w, wanted.h));
                assert_eq!(differ(&drawn, &wanted), 0, "{set:?} {name}: pixels unlike make_glyphs.py's");
            }
        }
    }

    #[test]
    fn composing_over_the_set_is_drawing_from_the_art() {
        let Some(assets) = assets() else { return };
        let font = Font::open(&assets).unwrap();
        let source = Rgba::open(&assets.join("glyphs/source").join(ATLAS)).unwrap();
        let pristine = up(&source);
        let set = Rgba::open(&assets.join("glyphs/xbox").join(ATLAS)).unwrap();
        let (keys, pad) = (Keys::default(), PadButtons::default());
        let now = GLYPH_BUTTONS.map(|b| glyph_label(b, GlyphSet::Xbox, &keys, &pad, ButtonLayout::Positional));
        let labels = Labels { now, home: GlyphSet::Xbox.home() };
        assert!(!labels.is_home());
        let over_set = compose_atlas(&pristine, Some(&set), &labels, &font);
        let from_art = compose_atlas(&pristine, None, &Labels { now, home: [GlyphLabel::Key(KeyCode::F24); 7] }, &font);
        // L, R and START are the set's own in both (from_art drew them)
        assert_eq!(differ(&over_set, &from_art), 0);
        // and it is make_glyphs.py's drawing with A/B and X/Y swapped (the
        // letters are short, so the legible rule changes nothing): the A
        // slot shows the B button on the A slot's own art
        assert_eq!(differ(&over_set, &draw_home(&pristine, &now, false, &font)), 0);
        for i in 0..4 {
            let slot = s(atlas_slots()[i].touched());
            assert_ne!(over_set.crop(slot), set.crop(slot), "face slot {i} drawn again");
        }
    }

    #[test]
    fn labels_have_pictures() {
        assert_eq!(label_art(GlyphLabel::Pad(Family::Xbox, PadButton::East)), (text("B"), RED));
        assert_eq!(label_art(GlyphLabel::Pad(Family::Generic, PadButton::South)).0, text("A"));
        assert_eq!(label_art(GlyphLabel::Pad(Family::Xbox, PadButton::LeftTrigger)).0, text("LT"));
        assert_eq!(label_art(GlyphLabel::Pad(Family::Xbox, PadButton::Back)).0, text("VIEW"));
        assert_eq!(label_art(GlyphLabel::Pad(Family::PlayStation, PadButton::East)), (Spec::Shape(Shape::Circle), PS_CIRCLE));
        assert_eq!(label_art(GlyphLabel::Pad(Family::PlayStation, PadButton::Start)).0, text("OPTIONS"));
        assert_eq!(label_art(GlyphLabel::Pad(Family::Nintendo, PadButton::South)).0, text("B"));
        assert_eq!(label_art(GlyphLabel::Pad(Family::Xbox, PadButton::DPadLeft)).0, Spec::Shape(Shape::Left));
        assert_eq!(label_art(GlyphLabel::Key(KeyCode::KeyJ)).0, text("J"));
        assert_eq!(label_art(GlyphLabel::Key(KeyCode::Digit1)).0, text("1"));
        assert_eq!(label_art(GlyphLabel::Key(KeyCode::Enter)).0, text("ENTER"));
        assert_eq!(label_art(GlyphLabel::Key(KeyCode::F12)).0, text("F12"));
        assert_eq!(label_art(GlyphLabel::Key(KeyCode::ArrowUp)).0, Spec::Shape(Shape::Up));
    }
}
