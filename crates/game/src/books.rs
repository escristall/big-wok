//! Sets the pages of the three books. What they say is in `content/books.ron`.

use crate::ink::{Paper, Pens, Rgb};
use bevy::prelude::*;
use wok_content::{Book, Content, Item, Look};

pub const PAGE: (u32, u32) = (384, 512);
const MARGIN: f32 = 26.0;
const WIDE: f32 = PAGE.0 as f32 - 2.0 * MARGIN;

const INK: Rgb = [30, 28, 34];
const RED: Rgb = [168, 34, 28];
const BLUE: Rgb = [28, 50, 116];

/// Punctuation that may not begin a line. The first is the comma.
const CLINGS: &str = "\u{ff0c}\u{3002}\u{3001}\u{ff1a}\u{ff1b}\u{ff1f}\u{ff01}\u{300b}";

struct Setting<'a> {
    pens: &'a Pens,
    content: &'a Content,
    p: Paper,
    /// Down to where the page is full.
    y: f32,
    /// Where advice about a key begins: under the words, not under the key.
    indent: f32,
}

/// A page, and how far down it is printed.
pub fn page(pens: &Pens, content: &Content, book: &Book, n: usize) -> (Paper, f32) {
    let salt = 300 + n as u32;
    let mut p = match book.look {
        Look::Primer => Paper::new(PAGE.0, PAGE.1, [234, 230, 212]),
        Look::Cookbook => Paper::new(PAGE.0, PAGE.1, [230, 216, 180]),
        Look::Newspaper => Paper::new(PAGE.0, PAGE.1, [208, 204, 192]),
    };
    let dirt = if book.look == Look::Cookbook {
        0.2
    } else {
        0.1
    };
    p.grime(salt, [120, 90, 40], dirt);
    // It gets darker toward the spine.
    let spine = if n.is_multiple_of(2) {
        PAGE.0 as i32
    } else {
        0
    };
    for x in 0..PAGE.0 as i32 {
        let near = 1.0 - (x - spine).abs() as f32 / 26.0;
        if near > 0.0 {
            for y in 0..PAGE.1 as i32 {
                p.dab(x, y, [50, 40, 30], near * 0.4);
            }
        }
    }
    let mut s = Setting {
        pens,
        content,
        p,
        y: 20.0,
        indent: MARGIN,
    };
    for item in &book.pages[n] {
        s.item(item);
    }
    (s.p, s.y)
}

impl Setting<'_> {
    fn text(&self, id: &str) -> String {
        self.content.text(id).to_owned()
    }

    fn item(&mut self, item: &Item) {
        let print = &self.pens.print;
        match item {
            Item::Lesson(id, english) => {
                let text = self.text(id);
                let end = self.p.set(print, &text, MARGIN, self.y + 18.0, 32.0, RED);
                self.p
                    .set(print, english, end + 16.0, self.y + 19.0, 28.0, INK);
                self.y += 42.0;
                self.rule(RED, 2);
            }
            Item::Heading(id) => {
                let text = self.text(id);
                self.p.set(print, &text, MARGIN, self.y + 17.0, 27.0, RED);
                self.y += 36.0;
                self.rule(RED, 2);
            }
            Item::Word(english, id) => {
                let text = self.text(id);
                let y = self.y + 17.0;
                let end = self.p.set(print, english, MARGIN, y, 25.0, INK);
                let from = MARGIN + WIDE - Paper::width(print, &text, 27.0);
                self.p.set(print, &text, from, y, 27.0, BLUE);
                let mut x = end + 10.0;
                while x < from - 8.0 {
                    self.p.rect(x as i32, y as i32 + 8, 2, 2, [150, 140, 124]);
                    x += 9.0;
                }
                self.y += 35.5;
            }
            Item::Sentence(english, id) => {
                self.words(english, 22.0, 26.0);
                let text = self.text(id);
                self.flow(&text, MARGIN, 25.0, 31.0, BLUE);
                self.y += 6.0;
            }
            Item::Key(keys, id, _) => {
                let mut x = MARGIN;
                let y = self.y + 18.0;
                for (i, key) in keys.iter().enumerate() {
                    if i > 0 {
                        self.p.rect(x as i32 + 5, y as i32 - 1, 13, 3, INK);
                        self.p.rect(x as i32 + 10, y as i32 - 6, 3, 13, INK);
                        x += 23.0;
                    }
                    x = self.cap(key, x, y);
                }
                self.indent = x + 14.0;
                let text = self.text(id);
                self.p.set(print, &text, self.indent, y, 27.0, INK);
                self.y += 37.0;
            }
            Item::Grid(all) => {
                let rows = all.len().div_ceil(2);
                for (i, (key, id, _)) in all.iter().enumerate() {
                    let x = MARGIN + if i < rows { 0.0 } else { WIDE * 0.5 + 6.0 };
                    let y = self.y + 18.0 + 38.0 * (i % rows) as f32;
                    let x = self.cap(key, x, y) + 12.0;
                    let text = self.text(id);
                    self.p.set(print, &text, x, y, 27.0, INK);
                }
                self.y += 38.0 * rows as f32 + 4.0;
                self.indent = MARGIN;
            }
            Item::Rule(id) => {
                let text = self.text(id);
                let x = self.indent;
                // Alone on a line it is as large as anything, under a key it is an aside.
                if x > MARGIN {
                    self.flow(&text, x, 23.0, 29.0, BLUE);
                    self.y += 3.0;
                } else {
                    self.flow(&text, x, 26.0, 33.0, INK);
                    self.y += 7.0;
                }
            }
            Item::Masthead(id, more) => {
                let text = self.text(id);
                self.p.set_centered(print, &text, self.y + 34.0, 68.0, RED);
                self.y += 78.0;
                self.rule(INK, 2);
                let line: Vec<String> = more.iter().map(|id| self.text(id)).collect();
                let ends = Paper::width(print, &line[line.len() - 1], 21.0);
                self.p
                    .set(print, &line[0], MARGIN, self.y + 10.0, 21.0, INK);
                self.p.set(
                    print,
                    &line[line.len() - 1],
                    MARGIN + WIDE - ends,
                    self.y + 10.0,
                    21.0,
                    INK,
                );
                self.y += 24.0;
                self.rule(INK, 2);
                self.y += 6.0;
            }
            Item::Headline(id) => {
                let text = self.text(id);
                self.p.set(print, &text, MARGIN, self.y + 19.0, 32.0, INK);
                self.y += 40.0;
            }
            Item::Text(id) => {
                let text = self.text(id);
                self.flow(&text, MARGIN, 23.5, 29.0, INK);
                self.y += 5.0;
            }
            Item::Packet(id) => {
                let packet = crate::paint::packet(
                    self.pens,
                    self.content.text("brand"),
                    self.content.text("smoke"),
                );
                self.p.paste(&packet, MARGIN as i32 + 4, self.y as i32, 2);
                let text = self.text(id);
                // Four characters and a comma to a line, large.
                let mut y = self.y + 48.0;
                for half in text.split_inclusive('\u{ff0c}') {
                    self.p.set(print, half, MARGIN + 122.0, y, 44.0, RED);
                    y += 54.0;
                }
                self.y += 146.0;
                self.rule(RED, 2);
                self.indent = MARGIN;
            }
        }
    }

    fn rule(&mut self, color: Rgb, thick: i32) {
        self.p
            .rect(MARGIN as i32, self.y as i32, WIDE as i32, thick, color);
        self.y += 6.0;
    }

    /// A key as it looks from above. Returns where it ends.
    fn cap(&mut self, key: &str, x: f32, y: f32) -> f32 {
        // The one with nothing on it is long.
        let wide = if key == " " { 118 } else { 34 };
        let (x0, y0) = (x as i32, y as i32 - 16);
        self.p.rect(x0 + 2, y0, wide - 4, 33, INK);
        self.p.rect(x0, y0 + 2, wide, 29, INK);
        self.p.rect(x0 + 2, y0 + 2, wide - 4, 27, [246, 244, 236]);
        let print = &self.pens.print;
        let across = Paper::width(print, key, 25.0);
        self.p.set(
            print,
            key,
            x + (wide as f32 - across) * 0.5,
            y - 1.0,
            25.0,
            INK,
        );
        x + wide as f32
    }

    /// Chinese, broken wherever the line is full.
    fn flow(&mut self, text: &str, x: f32, em: f32, line: f32, color: Rgb) {
        let print = &self.pens.print;
        let room = MARGIN + WIDE - x + 4.0;
        let mut lines = vec![String::new()];
        for c in text.chars() {
            let last = lines.last_mut().expect("there is always one");
            last.push(c);
            if Paper::width(print, last, em) > room && !CLINGS.contains(c) {
                last.pop();
                lines.push(c.to_string());
            }
        }
        for l in lines {
            self.p.set(print, &l, x, self.y + line * 0.5, em, color);
            self.y += line;
        }
    }

    /// English, broken between words.
    fn words(&mut self, text: &str, em: f32, line: f32) {
        let print = &self.pens.print;
        let mut now = String::new();
        let mut lines = Vec::new();
        for word in text.split(' ') {
            let longer = if now.is_empty() {
                word.to_owned()
            } else {
                format!("{now} {word}")
            };
            if Paper::width(print, &longer, em) > WIDE {
                lines.push(std::mem::replace(&mut now, word.to_owned()));
            } else {
                now = longer;
            }
        }
        lines.push(now);
        for l in lines {
            self.p.set(print, &l, MARGIN, self.y + line * 0.5, em, INK);
            self.y += line;
        }
    }
}

/// What is seen of a book on the table.
pub fn cover(pens: &Pens, content: &Content, book: &Book) -> Paper {
    let (w, h) = (192, 256);
    let title = content.text(&book.title);
    let print = &pens.print;
    match book.look {
        Look::Primer => {
            let mut p = Paper::new(w, h, [38, 104, 112]);
            p.rect(0, 0, 14, h as i32, [24, 70, 80]);
            p.set_centered(print, title, 54.0, 48.0, [244, 238, 214]);
            if let Some(english) = &book.english {
                p.set_centered(print, english, 102.0, 25.0, [240, 200, 96]);
            }
            // A sun over an open book.
            p.disc(100.0, 168.0, 24.0, 24.0, [226, 96, 58], 1.0);
            p.rect(56, 168, 88, 30, [38, 104, 112]);
            for s in [-1.0f32, 1.0] {
                p.line(
                    Vec2::new(100.0, 184.0),
                    Vec2::new(100.0 + s * 40.0, 172.0),
                    5.0,
                    [244, 238, 214],
                );
            }
            if let Some(under) = &book.under {
                p.set_centered(print, content.text(under), 226.0, 24.0, [244, 238, 214]);
            }
            p.grime(311, [30, 24, 16], 0.3);
            p
        }
        Look::Cookbook => {
            let mut p = Paper::new(w, h, [178, 52, 36]);
            p.rect(0, 0, 14, h as i32, [120, 32, 26]);
            p.rect(26, 20, 154, 64, [240, 224, 180]);
            p.set_centered(print, title, 52.0, 34.0, [120, 28, 22]);
            // A wok, and what rises from it.
            p.disc(100.0, 160.0, 58.0, 42.0, [34, 30, 32], 1.0);
            p.rect(40, 112, 122, 48, [178, 52, 36]);
            p.rect(38, 158, 124, 6, [70, 64, 66]);
            p.line(
                Vec2::new(160.0, 160.0),
                Vec2::new(184.0, 146.0),
                7.0,
                [90, 58, 32],
            );
            for (x, c) in [
                (70.0, [240, 190, 70]),
                (92.0, [96, 164, 66]),
                (114.0, [220, 84, 50]),
                (134.0, [240, 190, 70]),
            ] {
                p.disc(x, 155.0, 13.0, 8.0, c, 1.0);
            }
            for x in [78.0, 100.0, 122.0] {
                for i in 0..6 {
                    let at = |i: i32| {
                        Vec2::new(x + (i as f32 * 1.1).sin() * 4.0, 140.0 - 6.0 * i as f32)
                    };
                    p.line(at(i), at(i + 1), 2.5, [240, 224, 180]);
                }
            }
            p.grime(312, [40, 24, 10], 0.55);
            p
        }
        Look::Newspaper => page(pens, content, book, 0).0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_fits_on_its_page() {
        let (pens, content) = (Pens::new(), Content::bundled());
        for book in &content.books {
            for n in 0..book.pages.len() {
                let (_, end) = page(&pens, &content, book, n);
                assert!(end <= 504.0, "{} page {n} ends at {end}", book.id);
            }
            for item in book.pages.iter().flatten() {
                if let Item::Word(english, id) = item {
                    let wide = Paper::width(&pens.print, english, 25.0)
                        + Paper::width(&pens.print, content.text(id), 27.0);
                    assert!(wide + 20.0 < WIDE, "{english} runs into its meaning");
                }
            }
        }
    }
}
