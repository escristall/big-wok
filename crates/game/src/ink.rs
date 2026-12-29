//! Pictures made of texels, and Chinese written on them.

use ab_glyph::{Font, FontRef, PxScale, ScaleFont, point};
use bevy::prelude::*;

pub type Rgb = [u8; 3];

/// A picture being painted. Everything flat in the kitchen starts as one of these.
#[derive(Clone)]
pub struct Paper {
    pub w: u32,
    pub h: u32,
    pub rgba: Vec<u8>,
}

/// Handwriting for tickets, print for everything else.
#[derive(Resource)]
pub struct Pens {
    pub hand: FontRef<'static>,
    pub print: FontRef<'static>,
}

impl Pens {
    pub fn new() -> Self {
        let font = |bytes| FontRef::try_from_slice(bytes).expect("the bundled fonts are checked");
        Self {
            hand: font(include_bytes!("../../../assets/fonts/hand.ttf")),
            print: font(include_bytes!("../../../assets/fonts/print.ttf")),
        }
    }
}

impl Paper {
    pub fn new(w: u32, h: u32, color: Rgb) -> Self {
        let px = [color[0], color[1], color[2], 255];
        Self {
            w,
            h,
            rgba: px.repeat((w * h) as usize),
        }
    }

    pub fn clear(w: u32, h: u32) -> Self {
        Self {
            w,
            h,
            rgba: vec![0; (w * h * 4) as usize],
        }
    }

    pub fn image(self) -> Image {
        crate::psx::texture(self.w, self.h, self.rgba)
    }

    fn at(&self, x: i32, y: i32) -> Option<usize> {
        (x >= 0 && y >= 0 && x < self.w as i32 && y < self.h as i32)
            .then(|| ((y as u32 * self.w + x as u32) * 4) as usize)
    }

    /// Lays a color over a texel. `cover` runs from 0 to 1.
    pub fn dab(&mut self, x: i32, y: i32, color: Rgb, cover: f32) {
        if let Some(i) = self.at(x, y) {
            let c = cover.clamp(0.0, 1.0);
            for (k, &v) in color.iter().enumerate() {
                let old = f32::from(self.rgba[i + k]);
                self.rgba[i + k] = (old + (f32::from(v) - old) * c).round() as u8;
            }
            let a = f32::from(self.rgba[i + 3]) / 255.0;
            self.rgba[i + 3] = ((a + (1.0 - a) * c) * 255.0).round() as u8;
        }
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Rgb) {
        for j in y..y + h {
            for i in x..x + w {
                self.dab(i, j, color, 1.0);
            }
        }
    }

    pub fn disc(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, color: Rgb, cover: f32) {
        for j in (cy - ry).floor() as i32..=(cy + ry).ceil() as i32 {
            for i in (cx - rx).floor() as i32..=(cx + rx).ceil() as i32 {
                let dx = (i as f32 + 0.5 - cx) / rx;
                let dy = (j as f32 + 0.5 - cy) / ry;
                if dx * dx + dy * dy <= 1.0 {
                    self.dab(i, j, color, cover);
                }
            }
        }
    }

    /// Another picture on top, `times` as large.
    pub fn paste(&mut self, other: &Self, x: i32, y: i32, times: i32) {
        for j in 0..other.h as i32 {
            for i in 0..other.w as i32 {
                let k = ((j * other.w as i32 + i) * 4) as usize;
                let c = [other.rgba[k], other.rgba[k + 1], other.rgba[k + 2]];
                if other.rgba[k + 3] > 0 {
                    self.rect(x + i * times, y + j * times, times, times, c);
                }
            }
        }
    }

    /// A stroke of a pen of the given width.
    pub fn line(&mut self, from: Vec2, to: Vec2, width: f32, color: Rgb) {
        let r = width * 0.5;
        let lo = from.min(to) - r - 1.0;
        let hi = from.max(to) + r + 1.0;
        let along = to - from;
        for j in lo.y as i32..=hi.y as i32 {
            for i in lo.x as i32..=hi.x as i32 {
                let p = Vec2::new(i as f32 + 0.5, j as f32 + 0.5);
                let t = ((p - from).dot(along) / along.length_squared().max(0.001)).clamp(0.0, 1.0);
                let d = p.distance(from + along * t);
                self.dab(i, j, color, r - d + 0.5);
            }
        }
    }

    /// Writes one character in a square with its top left corner at `x, y`.
    pub fn glyph(&mut self, font: &FontRef, c: char, x: f32, y: f32, size: f32, color: Rgb) {
        let scaled = font.as_scaled(PxScale::from(size));
        let id = scaled.glyph_id(c);
        // Chinese characters fill their square; anything narrower is centered in it.
        let side = (size - scaled.h_advance(id)) * 0.5;
        let glyph = id.with_scale_and_position(
            PxScale::from(size),
            point(
                x + side,
                y + scaled.ascent() - (scaled.height() - size) * 0.5,
            ),
        );
        if let Some(outline) = font.outline_glyph(glyph) {
            let b = outline.px_bounds();
            outline.draw(|gx, gy, cover| {
                let (px, py) = (b.min.x as i32 + gx as i32, b.min.y as i32 + gy as i32);
                // A little heavier than the outline says, so that thin strokes survive.
                self.dab(px, py, color, (cover * 1.6).min(1.0));
            });
        }
    }

    pub fn write(&mut self, font: &FontRef, text: &str, x: f32, y: f32, size: f32, color: Rgb) {
        debug_assert!(
            !text.chars().any(|c| c.is_ascii_alphabetic()),
            "everything in the kitchen is in Chinese"
        );
        for (i, c) in text.chars().enumerate() {
            self.glyph(font, c, x + i as f32 * size, y, size, color);
        }
    }

    pub fn write_centered(&mut self, font: &FontRef, text: &str, y: f32, size: f32, color: Rgb) {
        let width = text.chars().count() as f32 * size;
        self.write(font, text, (self.w as f32 - width) * 0.5, y, size, color);
    }

    /// How far a line of type runs. `em` is the height of a character, not of the line.
    pub fn width(font: &FontRef, text: &str, em: f32) -> f32 {
        let scaled = font.as_scaled(PxScale::from(line(font, em)));
        text.chars()
            .map(|c| scaled.h_advance(scaled.glyph_id(c)))
            .sum()
    }

    /// Type as a printer sets it, each character as wide as it is, with the middle of the line at
    /// `y`. For books, which are the only place for letters. Returns where it ends.
    pub fn set(&mut self, font: &FontRef, text: &str, x: f32, y: f32, em: f32, color: Rgb) -> f32 {
        let size = line(font, em);
        let scaled = font.as_scaled(PxScale::from(size));
        let mut x = x;
        for c in text.chars() {
            let wide = scaled.h_advance(scaled.glyph_id(c));
            self.glyph(
                font,
                c,
                x - (size - wide) * 0.5,
                y - size * 0.5,
                size,
                color,
            );
            x += wide;
        }
        x
    }

    pub fn set_centered(&mut self, font: &FontRef, text: &str, y: f32, em: f32, color: Rgb) {
        let x = (self.w as f32 - Self::width(font, text, em)) * 0.5;
        self.set(font, text, x, y, em, color);
    }

    /// Uneven dirt. Always the same for the same salt.
    pub fn grime(&mut self, salt: u32, color: Rgb, strength: f32) {
        for y in 0..self.h as i32 {
            for x in 0..self.w as i32 {
                let n = noise(x as f32 / 9.0, y as f32 / 9.0, salt, self.w as f32 / 9.0);
                let fine = hash(x as u32, y as u32, salt);
                let cover = strength * ((n * 1.6 - 0.5).max(0.0) + fine * 0.25);
                if self.at(x, y).is_some_and(|i| self.rgba[i + 3] > 0) {
                    self.dab(x, y, color, cover);
                }
            }
        }
    }
}

/// How high a line is whose characters are `em` high.
fn line(font: &FontRef, em: f32) -> f32 {
    em * font.height_unscaled() / font.units_per_em().unwrap_or(1000.0)
}

pub fn hash(x: u32, y: u32, salt: u32) -> f32 {
    let mut h = x
        .wrapping_mul(0x9E37_79B9)
        .wrapping_add(y.wrapping_mul(0x85EB_CA6B))
        .wrapping_add(salt.wrapping_mul(0xC2B2_AE35));
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    ((h ^ (h >> 15)) & 0xFFFF) as f32 / 65535.0
}

/// Smooth noise from 0 to 1, repeating every `wrap` units.
pub fn noise(x: f32, y: f32, salt: u32, wrap: f32) -> f32 {
    let wrap = (wrap.round() as u32).max(1);
    let (ix, iy) = (x.floor(), y.floor());
    let (fx, fy) = (x - ix, y - iy);
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let at = |a: f32, b: f32| hash(a as u32 % wrap, b as u32 % wrap, salt);
    let top = at(ix, iy).lerp(at(ix + 1.0, iy), s(fx));
    let low = at(ix, iy + 1.0).lerp(at(ix + 1.0, iy + 1.0), s(fx));
    top.lerp(low, s(fy))
}
