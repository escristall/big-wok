//! The burner and the wok.

use crate::{Event, Food, Rng, TICK, WokHand};
use wok_content::Content;

/// Where the gas lever rests when no knee is against it.
pub const IDLE: f32 = 0.4;
/// Hot enough to smoke, and to catch fire.
pub const SMOKING: f32 = 1.25;
pub const FLARING: f32 = 1.75;
/// Longer than this without moving and food begins to catch.
const STILL: f32 = 2.4;
/// A flick harder than this throws food out.
pub const TOO_HARD: f32 = 0.85;
/// Tilted further than this, things slide out.
pub const POURING: f32 = 0.45;
/// Lower than this, what slides out goes into the fire.
pub const CLEAR_OF_STOVE: f32 = 0.3;

#[derive(Clone, Debug, PartialEq)]
pub struct Burner {
    pub lit: bool,
    /// How far the lever is open, 0 to 1.
    pub gas: f32,
}

impl Burner {
    pub fn flame(&self) -> f32 {
        if self.lit { self.gas } else { 0.0 }
    }

    pub(crate) fn step(&mut self, knee: f32, events: &mut Vec<Event>) {
        let target = if knee > 0.0 {
            IDLE + (1.0 - IDLE) * knee.min(1.0)
        } else {
            IDLE * (1.0 + knee.max(-1.0))
        };
        let speed = 1.6 * TICK;
        self.gas += (target - self.gas).clamp(-speed, speed);
        if self.lit && self.gas < 0.05 {
            self.put_out(events);
        }
    }

    pub(crate) fn put_out(&mut self, events: &mut Vec<Event>) {
        if self.lit {
            self.lit = false;
            events.push(Event::BurnerOut);
        }
    }
}

/// Food in the air.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Toss {
    pub power: f32,
    pub time: f32,
    pub length: f32,
    /// Where the wok was when the food left it.
    from: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Wok {
    /// Where it is, as in [`WokHand`].
    pub reach: f32,
    pub lift: f32,
    pub tilt: f32,
    pub swirl: f32,
    /// 0 cold, 1 a good heat.
    pub heat: f32,
    pub food: Food,
    /// Seconds since the food last moved.
    pub still: f32,
    pub toss: Option<Toss>,
    /// Seconds for which it has been on fire.
    pub flare: Option<f32>,
    speed: f32,
    swirling: f32,
    raised: bool,
}

/// Food that left the wok without being tossed.
pub(crate) enum Poured {
    Nothing,
    /// Over the side, onto the counter, or onto a plate if one is there.
    Beside(Food),
    IntoFire(Food),
}

impl Wok {
    pub(crate) fn new() -> Self {
        Self {
            reach: 0.0,
            lift: 0.0,
            tilt: 0.0,
            swirl: 0.0,
            heat: 0.0,
            food: Food::default(),
            still: 0.0,
            toss: None,
            flare: None,
            speed: 0.0,
            swirling: 0.0,
            raised: false,
        }
    }

    /// Handfuls that lose their way go here.
    fn lose(&mut self, share: f32, burner: &mut Burner, rng: &mut Rng, events: &mut Vec<Event>) {
        let lost = self.food.split(share, false);
        let amount = lost.amount();
        if amount > 0.01 {
            events.push(Event::Spilled { amount });
            if rng.chance(amount * 0.3) {
                burner.put_out(events);
            }
        }
    }

    pub(crate) fn step(
        &mut self,
        content: &Content,
        hand: &WokHand,
        burner: &mut Burner,
        rng: &mut Rng,
        events: &mut Vec<Event>,
    ) -> Poured {
        let near =
            |now: f32, want: f32, speed: f32| now + (want - now).clamp(-speed * TICK, speed * TICK);
        let before = self.reach;
        self.reach = near(self.reach, hand.reach.clamp(-1.0, 1.0), 6.0);
        self.lift = near(self.lift, hand.lift.clamp(0.0, 1.0), 4.0);
        self.tilt = near(self.tilt, hand.tilt.clamp(0.0, 1.0), 2.5);
        self.swirl = near(self.swirl, hand.swirl.clamp(0.0, 1.0), 4.0);
        self.speed = (self.reach - before) / TICK;
        self.raised |= self.lift > 0.3;
        if self.raised && self.lift <= 0.02 {
            self.raised = false;
            events.push(Event::WokDown);
        }

        self.warm(content, burner, events);
        self.fly(hand.flick, burner, rng, events);

        // Swirling keeps food moving, and after a while over the rim.
        if self.swirl > 0.3 && self.toss.is_none() {
            self.still = (self.still - 4.0 * self.swirl * TICK).max(0.0);
            self.swirling += TICK;
            if self.swirling > 2.5 && self.food.amount() > 0.3 {
                self.lose(0.15 * TICK, burner, rng, events);
            }
        } else {
            self.swirling = 0.0;
        }

        if self.tilt > POURING && self.toss.is_none() && !self.food.is_clean_and_empty() {
            let total = self.food.amount();
            let share = if total < 0.08 {
                1.0
            } else {
                (self.tilt - POURING + 0.15) * 3.2 * TICK / total
            };
            // Something that does not belong slides out sooner or later.
            let solids = share >= 1.0 || rng.chance(share * 2.0);
            let out = self.food.split(share, solids);
            self.still = 0.0;
            if self.food.amount() < 0.02 {
                let mut rest = std::mem::take(&mut self.food);
                rest.pour_in(out);
                return self.where_to(rest);
            }
            return self.where_to(out);
        }
        Poured::Nothing
    }

    fn where_to(&self, food: Food) -> Poured {
        if self.lift < CLEAR_OF_STOVE {
            Poured::IntoFire(food)
        } else {
            Poured::Beside(food)
        }
    }

    fn warm(&mut self, content: &Content, burner: &Burner, events: &mut Vec<Event>) {
        let over = (1.0 - 0.9 * self.lift) * (1.0 - 0.5 * (self.reach.abs() - 0.4).max(0.0));
        let amount = self.food.amount();
        self.heat += TICK * (0.24 * burner.flame() * over - self.heat * (0.1 + 0.045 * amount));
        self.heat = self.heat.max(0.0);

        self.still += TICK;
        let in_air = self.toss.is_some();
        let grease = if self.food.oil > 0.2 { 1.0 } else { 1.9 };
        for (part, what) in self.food.parts.iter_mut().zip(&content.ingredients) {
            if part.amount <= 0.0 {
                continue;
            }
            part.done += TICK * self.heat / what.seconds * if in_air { 0.4 } else { 1.0 };
            if self.still > STILL && self.heat > 0.45 {
                let still = (self.still - STILL).min(4.0);
                part.scorch += TICK * (self.heat - 0.4) * still * 0.09 * grease;
            }
            if self.flare.is_some() {
                part.scorch += TICK * 0.12;
            }
            part.done = part.done.min(3.0);
            part.scorch = part.scorch.min(1.0);
        }

        let flash = if self.food.oil > 0.2 && amount < 0.2 {
            FLARING - 0.2
        } else {
            FLARING
        };
        match &mut self.flare {
            None if self.heat > flash => {
                self.flare = Some(0.0);
                events.push(Event::Flare);
            }
            Some(t) => {
                *t += TICK;
                if *t > 4.0 || self.heat < 1.0 {
                    self.flare = None;
                    self.heat = self.heat.min(1.1);
                    self.food.oil = 0.0;
                }
            }
            None => {}
        }
    }

    fn fly(&mut self, flick: f32, burner: &mut Burner, rng: &mut Rng, events: &mut Vec<Event>) {
        if let Some(toss) = &mut self.toss {
            toss.time += TICK;
            if toss.time >= toss.length {
                let missed = (self.reach - toss.from).abs() > 0.9;
                let power = toss.power;
                self.toss = None;
                if missed {
                    self.lose(0.4, burner, rng, events);
                }
                events.push(Event::Landed { power, missed });
            }
            return;
        }
        if flick <= 0.0 {
            return;
        }
        // Coming back toward the belly gives the wrist something to work with.
        let pull = if self.speed < -1.5 { 1.2 } else { 1.0 };
        let power = (flick * pull).clamp(0.05, 1.5);
        let amount = self.food.amount();
        events.push(Event::Tossed { power, amount });
        if power < 0.2 {
            self.still *= 0.5;
            return;
        }
        self.still = 0.0;
        self.heat *= 1.0 - 0.09 * power;
        if self.tilt > 0.3 {
            self.lose(0.5, burner, rng, events);
        }
        if power > TOO_HARD {
            let share = ((power - TOO_HARD) * 1.1 * rng.range(0.6, 1.2)).min(0.7);
            self.lose(share, burner, rng, events);
        }
        self.toss = Some(Toss {
            power,
            time: 0.0,
            length: 0.38 + 0.38 * power,
            from: self.reach,
        });
    }
}
