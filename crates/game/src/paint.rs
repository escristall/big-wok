//! Every texture in the kitchen, painted by numbers when the game starts.

use crate::ink::{Paper, Pens, Rgb, hash, noise};
use bevy::prelude::*;
use wok_content::{Content, Note, Seasoning};
use wok_sim::Mood;

const GREASE: Rgb = [74, 54, 20];
const SOOT: Rgb = [22, 18, 14];

fn shaded(w: u32, h: u32, base: Rgb, salt: u32, rough: f32) -> Paper {
    let mut p = Paper::new(w, h, base);
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let n = noise(x as f32 / 8.0, y as f32 / 8.0, salt, w as f32 / 8.0);
            let n = n * 0.6 + hash(x as u32, y as u32, salt) * 0.4 - 0.5;
            let shade = if n < 0.0 { [0; 3] } else { [255; 3] };
            p.dab(x, y, shade, n.abs() * rough);
        }
    }
    p
}

/// White tiles, eight by eight, that have seen a lot of frying.
pub fn tiles() -> Paper {
    let mut p = Paper::new(128, 128, [196, 202, 190]);
    for y in 0..128i32 {
        for x in 0..128i32 {
            let (tx, ty) = (x / 16, y / 16);
            let own = hash(tx as u32, ty as u32, 5);
            p.dab(x, y, [150, 160, 140], own * 0.5);
            let (ix, iy) = (x % 16, y % 16);
            if ix == 0 || iy == 0 {
                p.dab(x, y, [66, 58, 42], 0.9);
            } else if ix == 1 || iy == 1 {
                p.dab(x, y, [232, 236, 226], 0.5);
            } else if ix == 15 || iy == 15 {
                p.dab(x, y, [110, 110, 96], 0.5);
            }
        }
    }
    // Two are cracked, and one is gone.
    p.line(
        Vec2::new(35.0, 50.0),
        Vec2::new(46.0, 62.0),
        1.0,
        [70, 64, 50],
    );
    p.line(
        Vec2::new(98.0, 97.0),
        Vec2::new(110.0, 104.0),
        1.0,
        [70, 64, 50],
    );
    p.disc(88.0, 24.0, 6.0, 6.0, [120, 108, 88], 0.6);
    p.grime(11, GREASE, 0.55);
    p
}

pub fn floor() -> Paper {
    let mut p = Paper::new(64, 64, [104, 52, 38]);
    for y in 0..64i32 {
        for x in 0..64i32 {
            p.dab(
                x,
                y,
                [140, 80, 58],
                hash((x / 16) as u32, (y / 16) as u32, 3) * 0.6,
            );
            if x % 16 == 0 || y % 16 == 0 {
                p.dab(x, y, [34, 26, 22], 0.9);
            }
        }
    }
    p.grime(4, SOOT, 0.8);
    p
}

pub fn plaster() -> Paper {
    let mut p = shaded(64, 64, [150, 150, 128], 21, 0.18);
    p.grime(22, GREASE, 0.7);
    p
}

pub fn steel() -> Paper {
    let mut p = Paper::new(64, 64, [140, 142, 140]);
    for y in 0..64i32 {
        for x in 0..64i32 {
            let n = hash(y as u32, (x / 13) as u32, 31);
            p.dab(
                x,
                y,
                if n > 0.5 { [200; 3] } else { [70; 3] },
                (n - 0.5).abs() * 0.4,
            );
        }
    }
    p.grime(32, GREASE, 0.6);
    p
}

pub fn iron() -> Paper {
    let mut p = shaded(64, 64, [58, 56, 58], 41, 0.35);
    p.grime(42, [96, 60, 30], 0.25);
    p
}

pub fn wood() -> Paper {
    let mut p = Paper::new(64, 64, [122, 84, 48]);
    for y in 0..64i32 {
        for x in 0..64i32 {
            let n = noise(x as f32 / 3.0, y as f32 / 24.0, 51, 21.0);
            p.dab(x, y, [60, 36, 18], n * 0.7);
        }
    }
    p.grime(52, SOOT, 0.4);
    p
}

/// Skin over a great deal of muscle: pores, hair, veins, one old burn.
pub fn arm() -> Paper {
    let mut p = shaded(256, 256, [202, 142, 104], 61, 0.13);
    let vein = |p: &mut Paper, points: &[(f32, f32)]| {
        for pair in points.windows(2) {
            let (a, b) = (Vec2::from(pair[0]) * 2.0, Vec2::from(pair[1]) * 2.0);
            p.line(a + 2.0, b + 2.0, 3.0, [172, 112, 84]);
            p.line(a, b, 2.4, [186, 138, 116]);
        }
    };
    vein(
        &mut p,
        &[
            (30.0, 128.0),
            (36.0, 104.0),
            (27.0, 86.0),
            (39.0, 66.0),
            (31.0, 44.0),
            (38.0, 20.0),
            (34.0, 0.0),
        ],
    );
    vein(
        &mut p,
        &[(27.0, 86.0), (15.0, 70.0), (19.0, 50.0), (9.0, 30.0)],
    );
    vein(
        &mut p,
        &[(39.0, 66.0), (52.0, 54.0), (50.0, 34.0), (60.0, 12.0)],
    );
    vein(
        &mut p,
        &[
            (84.0, 128.0),
            (92.0, 100.0),
            (83.0, 76.0),
            (94.0, 50.0),
            (88.0, 26.0),
        ],
    );
    for i in 0..1500u32 {
        let at = Vec2::new(hash(i, 1, 62) * 256.0, hash(i, 2, 62) * 250.0);
        let lean = hash(i, 3, 62) * 5.0 - 2.5;
        let steps = 5;
        for k in 0..steps {
            let q = at + Vec2::new(lean, -4.5) * (k as f32 / steps as f32);
            p.dab(q.x as i32, q.y as i32, [84, 52, 36], 0.42);
        }
    }
    p.disc(140.0, 176.0, 13.0, 6.0, [176, 98, 84], 0.6);
    p.disc(140.0, 176.0, 9.0, 3.5, [222, 168, 144], 0.6);
    p
}

pub fn skin() -> Paper {
    shaded(32, 32, [214, 162, 124], 71, 0.12)
}

/// A checked cotton sleeve cover, of the kind that saves the shirt.
pub fn sleeve(a: Rgb, b: Rgb) -> Paper {
    let mut p = Paper::new(32, 32, a);
    for y in 0..32i32 {
        for x in 0..32i32 {
            if (x / 4) % 2 == 0 {
                p.dab(x, y, b, 0.45);
            }
            if (y / 4) % 2 == 0 {
                p.dab(x, y, b, 0.45);
            }
        }
    }
    p.grime(81, GREASE, 0.3);
    p
}

/// Slightly uneven white, for whatever is colored by its corners.
pub fn grain() -> Paper {
    shaded(32, 32, [232, 232, 232], 91, 0.22)
}

/// A soft blot, in steps.
pub fn puff() -> Paper {
    let mut p = Paper::clear(32, 32);
    for y in 0..32i32 {
        for x in 0..32i32 {
            let d = Vec2::new(x as f32 - 15.5, y as f32 - 15.5).length() / 15.5;
            let n = noise(x as f32 / 9.0, y as f32 / 9.0, 95, 4.0);
            let a = ((1.0 - d) * (0.7 + 0.6 * n)).clamp(0.0, 1.0);
            p.dab(x, y, [255; 3], a * a * 0.42);
        }
    }
    p
}

/// A tongue of flame: broad and blue below, thin and yellow above.
pub fn flame() -> Paper {
    let mut p = Paper::clear(16, 32);
    for y in 0..32i32 {
        for x in 0..16i32 {
            let t = 1.0 - (y as f32 + 0.5) / 32.0;
            let width = (1.0 - t).powf(0.8) * (0.5 + 0.5 * (t * 6.0).min(1.0));
            let d = (x as f32 - 7.5).abs() / 7.5;
            let a = ((width - d) * 2.2).clamp(0.0, 1.0);
            // Blue where the gas comes out, then nearly nothing, then yellow.
            let blue = (1.0 - t * 3.0).clamp(0.0, 1.0);
            let warm = ((t - 0.12) * 3.0).clamp(0.0, 1.0);
            let c = [
                (255.0 * warm + 20.0 * blue) as u8,
                (150.0 * warm * (1.3 - d) + 70.0 * blue).min(255.0) as u8,
                (60.0 * warm * (1.0 - d) + 210.0 * blue).min(255.0) as u8,
            ];
            p.dab(x, y, c, a * (0.35 + 0.65 * warm.max(blue)));
        }
    }
    p
}

// --- Things with writing on them --------------------------------------------------------------

fn paper(w: u32, h: u32, base: Rgb, salt: u32) -> Paper {
    let mut p = shaded(w, h, base, salt, 0.08);
    p.grime(salt + 1, GREASE, 0.22);
    p
}

/// A strip of paper glued to a tub, written with a broad marker.
pub fn label(pens: &Pens, text: &str) -> Paper {
    let mut p = paper(96, 40, [226, 218, 190], 101);
    let n = text.chars().count() as f32;
    let size = (92.0 / n).min(38.0);
    p.write_centered(&pens.print, text, (40.0 - size) * 0.5, size, [28, 22, 26]);
    p
}

/// What a ticket says, as far as the cook can make out.
pub struct TicketText<'a> {
    pub head: &'a str,
    pub table: &'a str,
    pub dish: &'a str,
    pub plates: u32,
    pub note: Option<&'a str>,
}

pub const TICKET: (u32, u32) = (144, 192);

pub fn ticket(pens: &Pens, t: &TicketText, salt: u32) -> Paper {
    let (w, h) = TICKET;
    let mut p = shaded(w, h, [236, 228, 200], 111 + salt, 0.05);
    let red = [186, 62, 48];
    let ink = [24, 34, 104];
    p.write_centered(&pens.print, t.head, 5.0, 22.0, red);
    for y in [31, 62, 118, 150] {
        p.rect(6, y, w as i32 - 12, 1, red);
    }
    p.rect(6, 31, 1, 119, red);
    p.rect(w as i32 - 7, 31, 1, 119, red);
    p.write(&pens.hand, t.table, 12.0, 32.0, 30.0, ink);
    let n = t.dish.chars().count() as f32;
    let size = (128.0 / n).min(38.0);
    p.write(
        &pens.hand,
        t.dish,
        9.0,
        66.0 + (50.0 - size) * 0.5,
        size,
        ink,
    );
    tally(
        &mut p,
        t.plates,
        Vec2::new(w as f32 - 44.0, 122.0),
        24.0,
        ink,
    );
    if let Some(note) = t.note {
        p.write(&pens.hand, note, 12.0, 152.0, 34.0, [168, 30, 30]);
    }
    // Torn from a pad.
    for x in 0..w as i32 {
        if hash(x as u32, 0, salt) > 0.5 {
            for y in 0..2 {
                let i = ((y * w as i32 + x) * 4 + 3) as usize;
                p.rgba[i] = 0;
            }
        }
    }
    p
}

/// Counting as it is done on paper: one stroke for each, five to a character.
fn tally(p: &mut Paper, count: u32, at: Vec2, size: f32, ink: Rgb) {
    let strokes = [
        ((0.08, 0.1), (0.92, 0.07)),
        ((0.5, 0.1), (0.5, 0.92)),
        ((0.5, 0.5), (0.86, 0.48)),
        ((0.2, 0.42), (0.2, 0.92)),
        ((0.02, 0.93), (0.98, 0.91)),
    ];
    for (from, to) in strokes.iter().take(count as usize) {
        p.line(
            at + Vec2::from(*from) * size,
            at + Vec2::from(*to) * size,
            2.6,
            ink,
        );
    }
}

/// The wall menu: dishes and prices, printed once and hung for years.
pub fn menu(pens: &Pens, content: &Content) -> Paper {
    let mut p = paper(176, 232, [196, 40, 34], 131);
    let gold = [246, 214, 120];
    p.rect(5, 5, 166, 2, gold);
    p.rect(5, 225, 166, 2, gold);
    p.rect(5, 5, 2, 222, gold);
    p.rect(169, 5, 2, 222, gold);
    p.write_centered(&pens.print, content.text("sign_menu"), 12.0, 36.0, gold);
    let digits: Vec<char> = content.text("sign_digits").chars().collect();
    let digit = |yuan: u32| digits[[3, 4, 5, 7, 8].iter().position(|d| *d == yuan).unwrap_or(0)];
    for (i, d) in content.dishes.iter().enumerate() {
        let y = 56.0 + 34.0 * i as f32;
        p.write(
            &pens.print,
            content.text(&d.name),
            12.0,
            y,
            22.0,
            [250, 240, 214],
        );
        let price = format!("{}{}", digit(d.price / 10), content.text("sign_yuan"));
        p.write(&pens.print, &price, 122.0, y, 22.0, gold);
    }
    p.grime(133, SOOT, 0.35);
    p
}

/// The cook's own notes: what goes into what, in the words on the tubs.
pub fn recipes(pens: &Pens, content: &Content) -> Paper {
    let mut p = paper(288, 176, [222, 212, 176], 141);
    let ink = [36, 30, 34];
    p.write(
        &pens.print,
        content.text("sign_recipes"),
        112.0,
        4.0,
        30.0,
        [150, 34, 30],
    );
    let size = 22.0;
    for (i, d) in content.dishes.iter().enumerate() {
        let y = 38.0 + 27.0 * i as f32;
        p.write(&pens.print, content.text(&d.name), 6.0, y, size, ink);
        p.rect(4, y as i32 + 25, 280, 1, [150, 130, 100]);
        let mut x = 124.0;
        let seasoning = match d.seasoning {
            Seasoning::Salt => "salt",
            Seasoning::Soy => "soy",
        };
        let parts = d.parts.iter().map(|(id, _)| {
            let i = content.ingredient(id);
            content.ingredients[i].label.as_str()
        });
        for label in parts.chain([seasoning]) {
            let text = content.text(label);
            let color = if label == seasoning {
                [150, 34, 30]
            } else {
                [30, 50, 110]
            };
            p.write(&pens.print, text, x, y, 19.0, color);
            x += 19.0 * text.chars().count() as f32 + 6.0;
        }
    }
    // Tape.
    p.rect(0, 0, 26, 10, [206, 196, 140]);
    p.rect(262, 0, 26, 10, [206, 196, 140]);
    p
}

/// A painted board, one or two lines.
pub fn sign(pens: &Pens, lines: &[&str], base: Rgb, ink: Rgb) -> Paper {
    let size = 32.0;
    let longest = lines.iter().map(|l| l.chars().count()).max().unwrap_or(1);
    let (w, h) = (longest as u32 * 34 + 14, lines.len() as u32 * 38 + 10);
    let mut p = paper(w, h, base, 151 + longest as u32);
    p.rect(2, 2, w as i32 - 4, 1, ink);
    p.rect(2, h as i32 - 3, w as i32 - 4, 1, ink);
    p.rect(2, 2, 1, h as i32 - 4, ink);
    p.rect(w as i32 - 3, 2, 1, h as i32 - 4, ink);
    for (i, line) in lines.iter().enumerate() {
        p.write_centered(&pens.print, line, 7.0 + 38.0 * i as f32, size, ink);
    }
    p
}

/// Red paper for the door, standing on one corner.
pub fn fortune(pens: &Pens, text: &str) -> Paper {
    let mut p = Paper::clear(64, 64);
    for y in 0..64i32 {
        for x in 0..64i32 {
            if (x - 32).abs() + (y - 32).abs() < 31 {
                p.dab(x, y, [190, 30, 28], 1.0);
            }
        }
    }
    p.write_centered(&pens.print, text, 15.0, 34.0, [240, 206, 110]);
    p.grime(161, SOOT, 0.3);
    p
}

/// The front of the packet. An invented brand.
pub fn packet(pens: &Pens, brand: &str, what: &str) -> Paper {
    let mut p = Paper::new(48, 72, [32, 58, 96]);
    p.disc(24.0, 26.0, 15.0, 15.0, [232, 214, 160], 1.0);
    p.disc(30.0, 22.0, 13.0, 13.0, [32, 58, 96], 1.0);
    p.rect(0, 46, 48, 2, [206, 170, 90]);
    p.write_centered(&pens.print, brand, 47.0, 17.0, [240, 230, 200]);
    p.write_centered(&pens.print, what, 62.0, 9.0, [206, 170, 90]);
    p.rect(0, 0, 48, 5, [210, 206, 190]);
    p.grime(171, SOOT, 0.2);
    p
}

/// An invented banknote: a wok where others have a head.
pub fn banknote(pens: &Pens, text: &str, jiao: u32) -> Paper {
    let base = match jiao {
        100 => [120, 134, 160],
        50 => [160, 128, 92],
        20 => [112, 150, 108],
        10 => [170, 90, 84],
        5 => [150, 110, 150],
        2 => [96, 140, 142],
        _ => [160, 146, 90],
    };
    let mut p = shaded(112, 52, [222, 214, 190], 181 + jiao, 0.1);
    let dark = base.map(|c| (f32::from(c) * 0.5) as u8);
    for i in 0..26 {
        let a = i as f32 * 0.5;
        let mid = Vec2::new(80.0, 26.0);
        let r = Vec2::from_angle(a) * (9.0 + 9.0 * (a * 2.5).sin().abs());
        p.line(mid - r, mid + r, 0.8, base);
    }
    p.disc(80.0, 30.0, 13.0, 7.0, dark, 1.0);
    p.rect(66, 22, 29, 7, [222, 214, 190]);
    p.line(Vec2::new(92.0, 27.0), Vec2::new(104.0, 20.0), 2.0, dark);
    for (x, y, w, h) in [
        (2, 2, 108, 2),
        (2, 48, 108, 2),
        (2, 2, 2, 48),
        (108, 2, 2, 48),
    ] {
        p.rect(x, y, w, h, base);
    }
    p.write(&pens.print, text, 8.0, 12.0, 27.0, dark);
    p.grime(190 + jiao, GREASE, 0.35);
    p
}

/// Bricks where there should be a hatch.
pub fn bricks() -> Paper {
    let mut p = Paper::new(96, 64, [112, 56, 42]);
    for y in 0..64i32 {
        for x in 0..96i32 {
            let row = y / 8;
            let sx = x + if row % 2 == 0 { 0 } else { 8 };
            p.dab(
                x,
                y,
                [150, 84, 62],
                hash((sx / 16) as u32, row as u32, 7) * 0.7,
            );
            if y % 8 == 0 || sx % 16 == 0 {
                p.dab(x, y, [126, 120, 108], 0.85);
            }
        }
    }
    p.grime(201, SOOT, 0.7);
    p
}

pub fn clock() -> Paper {
    let mut p = Paper::clear(96, 96);
    p.disc(48.0, 48.0, 47.0, 47.0, [120, 30, 26], 1.0);
    p.disc(48.0, 48.0, 41.0, 41.0, [226, 220, 196], 1.0);
    for i in 0..60 {
        let d = Vec2::from_angle(i as f32 / 60.0 * std::f32::consts::TAU);
        let mid = Vec2::splat(48.0);
        if i % 5 == 0 {
            let long = if i % 15 == 0 { 29.0 } else { 32.0 };
            p.line(mid + d * long, mid + d * 38.0, 2.4, [30, 26, 24]);
        } else {
            p.line(mid + d * 37.0, mid + d * 38.5, 0.9, [70, 64, 56]);
        }
    }
    p.grime(211, GREASE, 0.35);
    p
}

/// Other people's windows, across the street.
pub fn night() -> Paper {
    let mut p = Paper::new(96, 112, [20, 24, 44]);
    p.rect(0, 40, 40, 72, [12, 13, 22]);
    p.rect(46, 26, 50, 86, [15, 15, 26]);
    for i in 0..10u32 {
        for j in 0..9u32 {
            let (x, y) = (4 + i as i32 * 9, 32 + j as i32 * 9);
            let open = (x < 36 && y > 44) || x > 48;
            if open && hash(i, j, 412) > 0.72 {
                let warm = if hash(i, j, 413) > 0.4 {
                    [226, 174, 88]
                } else {
                    [140, 176, 190]
                };
                p.rect(x, y, 4, 5, warm);
            }
        }
    }
    // The frame, and the bars.
    let frame = [92, 80, 62];
    for (x, y, w, h) in [
        (0, 0, 96, 5),
        (0, 107, 96, 5),
        (0, 0, 5, 112),
        (91, 0, 5, 112),
        (46, 0, 4, 112),
    ] {
        p.rect(x, y, w, h, frame);
    }
    p.grime(414, SOOT, 0.3);
    p
}

/// One leaf for each day. Sundays are red.
pub fn calendar(pens: &Pens, month: &str, date: &str, day: &str) -> Paper {
    let mut p = paper(128, 176, [236, 230, 212], 421);
    let red = [186, 40, 34];
    p.rect(0, 0, 128, 14, [120, 30, 28]);
    p.set_centered(&pens.print, month, 34.0, 26.0, red);
    p.set_centered(&pens.print, date, 92.0, 78.0, red);
    p.set_centered(&pens.print, day, 154.0, 26.0, red);
    p
}

/// Her face, unrolled around the head: the middle of the picture is the front.
/// Forty-odd, tired, and nobody's fool.
pub fn face(mood: Mood) -> Paper {
    let mut p = shaded(128, 96, [208, 158, 124], 221, 0.06);
    let (cx, dark, line) = (64.0f32, [58, 38, 34], [140, 92, 72]);
    // The shape of cheeks, nose and brow.
    p.disc(cx, 74.0, 13.0, 9.0, [196, 142, 110], 0.5);
    for s in [-1.0f32, 1.0] {
        p.disc(cx + s * 13.0, 58.0, 5.0, 6.0, [216, 144, 114], 0.45);
        // Shadow under the eye: years of late shifts.
        p.disc(cx + s * 9.0, 48.5, 5.5, 3.6, [158, 108, 92], 0.65);
        // From the nose to the corner of the mouth.
        let from = Vec2::new(cx + s * 4.5, 58.0);
        p.line(from, Vec2::new(cx + s * 9.0, 67.0), 1.0, line);
    }
    p.line(
        Vec2::new(cx - 1.5, 45.0),
        Vec2::new(cx - 3.0, 57.0),
        1.0,
        line,
    );
    p.line(
        Vec2::new(cx - 3.0, 58.0),
        Vec2::new(cx + 3.0, 58.0),
        1.6,
        [150, 98, 78],
    );

    let (open, brow_in, brow_out, look) = match mood {
        Mood::Tired => (2.0, 0.0, 0.5, 0.6),
        Mood::Content => (2.2, -0.5, 0.5, 0.0),
        Mood::Puzzled => (2.8, 1.5, -1.5, 0.0),
        Mood::Disgusted => (1.5, 2.6, -0.5, 1.0),
        Mood::Alarmed => (4.0, -3.0, -2.0, 0.0),
    };
    for s in [-1.0f32, 1.0] {
        let (x, y) = (cx + s * 9.0, 44.0);
        p.disc(x, y, 4.6, open, [236, 230, 218], 1.0);
        p.disc(x, y + look * 0.6, 2.0, open.min(2.4), [34, 22, 20], 1.0);
        p.line(
            Vec2::new(x - 4.8, y - open + 0.3),
            Vec2::new(x + 4.8, y - open + 0.3),
            1.5,
            dark,
        );
        let one = if mood == Mood::Puzzled && s > 0.0 {
            -3.0
        } else {
            0.0
        };
        p.line(
            Vec2::new(cx + s * 4.5, 36.5 + brow_in + one),
            Vec2::new(cx + s * 14.5, 36.5 + brow_out + one),
            1.9,
            dark,
        );
    }
    let lip = [152, 78, 70];
    let y = 70.0;
    match mood {
        Mood::Tired => p.line(
            Vec2::new(cx - 6.0, y),
            Vec2::new(cx + 6.0, y + 0.4),
            1.9,
            lip,
        ),
        Mood::Content => {
            p.line(
                Vec2::new(cx - 6.5, y - 1.4),
                Vec2::new(cx, y + 0.6),
                1.9,
                lip,
            );
            p.line(
                Vec2::new(cx, y + 0.6),
                Vec2::new(cx + 6.5, y - 1.4),
                1.9,
                lip,
            );
        }
        Mood::Puzzled => p.line(
            Vec2::new(cx - 4.0, y + 1.0),
            Vec2::new(cx + 6.0, y - 1.0),
            1.9,
            lip,
        ),
        Mood::Disgusted => {
            p.line(
                Vec2::new(cx - 7.0, y + 2.4),
                Vec2::new(cx, y - 1.4),
                2.1,
                lip,
            );
            p.line(
                Vec2::new(cx, y - 1.4),
                Vec2::new(cx + 7.0, y + 2.0),
                2.1,
                lip,
            );
            p.line(
                Vec2::new(cx - 3.0, 53.0),
                Vec2::new(cx + 3.0, 52.0),
                1.0,
                line,
            );
        }
        Mood::Alarmed => {
            p.disc(cx, y + 1.0, 4.4, 4.8, lip, 1.0);
            p.disc(cx, y + 1.4, 3.0, 3.4, [54, 20, 22], 1.0);
        }
    }
    p
}

pub fn note_string(note: Note) -> &'static str {
    match note {
        Note::NoScallion => "note_no_scallion",
        Note::Hurry => "note_hurry",
    }
}

/// The restaurant before anybody has come in: a closed shutter at night, with light under it.
/// The browser demo shows it until it is clicked. `--shutter FILE` writes it down.
#[cfg(not(target_arch = "wasm32"))]
pub fn shutter() -> Paper {
    const W: i32 = 480;
    const H: i32 = 270;
    let (left, right, top, foot) = (70, 410, 26, 236);
    let mut p = tiled_street(W, H);
    for y in top..foot {
        for x in left..right {
            // Slats, each round, each with its own history.
            let slat = (y - top) / 7;
            let round = ((y - top) % 7) as f32 / 6.0;
            let steel = 52.0 + 62.0 * (round * std::f32::consts::PI).sin();
            let bent = noise(x as f32 / 40.0, slat as f32 * 0.7, 91, 20.0) * 22.0;
            // One lamp over the street, up on the left.
            let (dx, dy) = ((x - 150) as f32 / 210.0, (y - 40) as f32 / 190.0);
            let lamp = 1.0 / (1.0 + 2.2 * (dx * dx + dy * dy));
            let v = (steel + bent) * (0.16 + 0.95 * lamp);
            let rgb = [v * 0.92, v * 1.0, v * 0.93].map(|c| c as u8);
            p.dab(x, y, rgb, 1.0);
        }
    }
    // Rust runs down from the box the shutter rolls into.
    for y in top..foot {
        for x in left..right {
            let run = noise(x as f32 / 5.0, y as f32 / 60.0, 92, 100.0);
            let low = (y - top) as f32 / (foot - top) as f32;
            p.dab(x, y, [70, 38, 16], (run - 0.55).max(0.0) * (1.6 - low));
        }
    }
    for y in top - 12..top {
        for x in left - 8..right + 8 {
            let v = 46 + (y - top + 12) as u8 * 2;
            p.dab(x, y, [v, v, v - 6], 1.0);
        }
    }
    // A hasp and a padlock that is open.
    p.rect(226, foot - 26, 28, 9, [38, 38, 36]);
    p.line(
        Vec2::new(235.0, 226.0),
        Vec2::new(235.0, 218.0),
        2.5,
        [120, 120, 112],
    );
    p.line(
        Vec2::new(235.0, 218.0),
        Vec2::new(244.0, 217.0),
        2.5,
        [120, 120, 112],
    );
    p.rect(231, 224, 15, 11, [132, 104, 40]);
    p.rect(237, 228, 3, 4, [30, 22, 10]);
    // It does not quite reach the ground.
    p.rect(left, foot, right - left, 4, [255, 214, 130]);
    for y in foot + 4..H {
        for x in 0..W {
            let across = ((x - W / 2) as f32 / 190.0).abs();
            let away = (y - foot - 4) as f32 / 30.0;
            let glow = (1.0 - away).max(0.0) * (1.15 - across * across).clamp(0.0, 1.0);
            p.dab(x, y, [236, 160, 70], glow * 0.62);
        }
    }
    p.grime(93, SOOT, 0.5);
    dither(&mut p);
    p
}

#[cfg(not(target_arch = "wasm32"))]
fn tiled_street(w: i32, h: i32) -> Paper {
    let mut p = Paper::new(w as u32, h as u32, [16, 18, 20]);
    for y in 0..h {
        for x in 0..w {
            let ground = y > 240;
            let (tw, th) = if ground { (60, 12) } else { (12, 24) };
            let joint = x % tw == 0 || y % th == 0;
            let own = hash((x / tw) as u32, (y / th) as u32, 94);
            let (dx, dy) = ((x - 60) as f32 / 170.0, (y - 30) as f32 / 170.0);
            let lamp = 1.0 / (1.0 + 3.0 * (dx * dx + dy * dy));
            let v = if joint { 22.0 } else { 74.0 + 26.0 * own } * (0.12 + lamp);
            p.dab(x, y, [v * 0.86, v * 0.98, v * 0.84].map(|c| c as u8), 1.0);
        }
    }
    p
}

/// Fewer colors, as in the kitchen.
#[cfg(not(target_arch = "wasm32"))]
fn dither(p: &mut Paper) {
    const BAYER: [[f32; 4]; 4] = [
        [0.0, 8.0, 2.0, 10.0],
        [12.0, 4.0, 14.0, 6.0],
        [3.0, 11.0, 1.0, 9.0],
        [15.0, 7.0, 13.0, 5.0],
    ];
    for (i, px) in p.rgba.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let (x, y) = (i % p.w as usize, i / p.w as usize);
        let nudge = (BAYER[y % 4][x % 4] / 16.0 - 0.47) * 8.0;
        for c in &mut px[..3] {
            *c = (((f32::from(*c) + nudge) / 8.0).round() * 8.0).clamp(0.0, 255.0) as u8;
        }
    }
}
