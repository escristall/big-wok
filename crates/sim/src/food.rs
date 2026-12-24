//! What is in a wok or on a plate, and what a person who ordered it would say.

use wok_content::{Content, Dish, INGREDIENTS, Seasoning};

/// Amounts in handfuls. `done`: 0 raw, 1 just right, 2 ruined. `scorch`: 0 to 1, from lying still.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Part {
    pub amount: f32,
    pub done: f32,
    pub scorch: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Food {
    pub parts: [Part; INGREDIENTS],
    pub oil: f32,
    pub salt: f32,
    pub soy: f32,
    pub ash: f32,
    pub butts: u32,
    pub paper: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Good,
    Fine,
    Raw,
    Burnt,
    Filthy,
    /// Nobody ordered this, or nobody can tell what it is.
    Wrong,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Judgement {
    pub verdict: Verdict,
    /// 0 to 1.
    pub quality: f32,
}

impl Food {
    pub fn amount(&self) -> f32 {
        self.parts.iter().map(|p| p.amount).sum()
    }

    pub fn is_dirty(&self) -> bool {
        self.ash > 0.015 || self.butts > 0 || self.paper > 0
    }

    pub fn is_clean_and_empty(&self) -> bool {
        self.amount() <= 0.0 && !self.is_dirty()
    }

    fn mean(&self, of: impl Fn(&Part) -> f32) -> f32 {
        let total = self.amount();
        if total <= 0.0 {
            return 0.0;
        }
        self.parts.iter().map(|p| of(p) * p.amount).sum::<f32>() / total
    }

    pub fn done(&self) -> f32 {
        self.mean(|p| p.done)
    }

    pub fn scorch(&self) -> f32 {
        self.mean(|p| p.scorch)
    }

    /// The least cooked thing in it.
    pub fn rawest(&self) -> f32 {
        let there = self.parts.iter().filter(|p| p.amount > 0.05);
        there.map(|p| p.done).fold(f32::INFINITY, f32::min)
    }

    pub fn add(&mut self, which: usize, amount: f32) {
        self.mix(
            which,
            Part {
                amount,
                ..Part::default()
            },
        );
    }

    fn mix(&mut self, which: usize, new: Part) {
        let old = &mut self.parts[which];
        let total = old.amount + new.amount;
        if total > 0.0 {
            let share = new.amount / total;
            old.done += (new.done - old.done) * share;
            old.scorch += (new.scorch - old.scorch) * share;
            old.amount = total;
        }
    }

    /// Takes away this share of everything that flows. Things that do not flow stay behind,
    /// unless `solids` is true.
    pub fn split(&mut self, share: f32, solids: bool) -> Self {
        let share = share.clamp(0.0, 1.0);
        let mut out = Self::default();
        for (mine, theirs) in self.parts.iter_mut().zip(&mut out.parts) {
            *theirs = Part {
                amount: mine.amount * share,
                ..*mine
            };
            mine.amount -= theirs.amount;
            if mine.amount < 0.02 {
                theirs.amount += mine.amount;
                *mine = Part::default();
            }
        }
        for (mine, theirs) in [
            (&mut self.oil, &mut out.oil),
            (&mut self.salt, &mut out.salt),
            (&mut self.soy, &mut out.soy),
            (&mut self.ash, &mut out.ash),
        ] {
            *theirs = *mine * share;
            *mine -= *theirs;
        }
        if solids {
            out.butts = std::mem::take(&mut self.butts);
            out.paper = std::mem::take(&mut self.paper);
        }
        out
    }

    pub fn pour_in(&mut self, other: Self) {
        for (i, p) in other.parts.into_iter().enumerate() {
            if p.amount > 0.0 {
                self.mix(i, p);
            }
        }
        self.oil += other.oil;
        self.salt += other.salt;
        self.soy += other.soy;
        self.ash += other.ash;
        self.butts += other.butts;
        self.paper += other.paper;
    }

    /// How much of what is on the plate would have to be something else for it to be this
    /// dish: 0 is exact. Only the proportions count.
    fn distance(&self, content: &Content, dish: &Dish, without_scallion: bool) -> f32 {
        let mut want = [0.0; INGREDIENTS];
        for (id, amount) in &dish.parts {
            if !(without_scallion && id == "scallion") {
                want[content.ingredient(id)] = *amount;
            }
        }
        let (have_total, want_total) = (self.amount(), want.iter().sum::<f32>());
        if have_total < 0.3 {
            return 1.0;
        }
        let mut off = 0.0;
        for (w, p) in want.iter().zip(&self.parts) {
            let (w, h) = (w / want_total, p.amount / have_total);
            // A main ingredient that is hardly there makes it another dish altogether.
            if w > 0.3 && h < w * 0.3 {
                return 1.0;
            }
            off += (w - h).abs();
        }
        off * 0.5
    }

    /// Would whoever ordered `dish` accept that this is it?
    pub fn resembles(&self, content: &Content, dish: &Dish) -> bool {
        self.distance(content, dish, false)
            .min(self.distance(content, dish, true))
            < 0.3
    }

    /// What the person who ordered `dish` thinks of this.
    pub fn judge(&self, content: &Content, dish: &Dish, no_scallion: bool) -> Judgement {
        let off = self.distance(content, dish, no_scallion);
        let want: f32 = dish.parts.iter().map(|(_, a)| a).sum();
        let size = self.amount() / want;
        let (done, scorch) = (self.done(), self.scorch());
        let rawest = self.rawest();

        let mut quality = 1.0 - off * 1.3;
        quality -= (0.7 - size).max(0.0) * 0.9 + (size - 1.8).max(0.0) * 0.1;
        quality -= (0.8 - rawest).max(0.0) * 1.0 + (done - 1.45).max(0.0) * 0.9;
        quality -= scorch * 0.9;
        let (right, other) = match dish.seasoning {
            Seasoning::Salt => (self.salt, self.soy),
            Seasoning::Soy => (self.soy, self.salt),
        };
        quality -= if right < 0.25 { 0.12 } else { 0.0 };
        quality -= if other > 0.4 { 0.1 } else { 0.0 };
        quality -= ((right - 2.2) * 0.12).clamp(0.0, 0.4);
        quality -= if self.oil < 0.2 { 0.08 } else { 0.0 };
        if no_scallion && self.parts[content.ingredient("scallion")].amount > 0.08 {
            quality -= 0.45;
        }
        let filthy = self.is_dirty();
        if filthy {
            quality -= 0.3 + 0.2 * (self.butts + self.paper) as f32;
        }
        let quality = quality.clamp(0.0, 1.0);
        let verdict = if filthy {
            Verdict::Filthy
        } else if rawest < 0.55 {
            Verdict::Raw
        } else if scorch > 0.45 || done > 1.8 {
            Verdict::Burnt
        } else if quality > 0.7 {
            Verdict::Good
        } else {
            Verdict::Fine
        };
        Judgement { verdict, quality }
    }
}
