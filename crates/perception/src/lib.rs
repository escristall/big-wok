//! What the cook sees and hears, which is not always what is there.
//!
//! This reads the sim and never writes to it: it is only ever given `&Sim`. Everything that
//! draws or makes a sound asks here first. Each effect can be switched off by itself.

use wok_sim::{Phase, Rng, Sim, TICK};

/// Where the stages of a craving begin.
pub const TREMOR: f32 = 0.35;
pub const SWIMMING: f32 = 0.6;
pub const BREAKING: f32 = 0.82;

/// Seconds for a break to come over the cook, and to pass. Slow enough never to be a flash.
pub const FADE: f32 = 0.7;

/// Ways for the kitchen to stop making sense.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Break {
    /// The characters on the tickets change places.
    Scramble,
    /// The clock runs backwards.
    Backwards,
    /// The wok is full of cigarette ends.
    WokOfButts,
    /// The hatch is a brick wall.
    BrickHatch,
    /// Every label in the kitchen says the same thing.
    AllLabels,
    /// She is at the hatch, smoking, in no hurry.
    SheSmokes,
    /// The cook is walking in. Has the day not begun yet?
    WalkInAgain,
}

impl Break {
    pub const ALL: [Self; 7] = [
        Self::Scramble,
        Self::Backwards,
        Self::WokOfButts,
        Self::BrickHatch,
        Self::AllLabels,
        Self::SheSmokes,
        Self::WalkInAgain,
    ];

    pub fn seconds(self) -> f32 {
        match self {
            Self::Scramble | Self::Backwards | Self::AllLabels => 11.0,
            Self::WokOfButts | Self::BrickHatch | Self::SheSmokes => 8.0,
            Self::WalkInAgain => 6.5,
        }
    }

    pub fn named(name: &str) -> Option<Self> {
        let plain = |s: &str| s.replace('_', "").to_lowercase();
        Self::ALL
            .into_iter()
            .find(|b| plain(&format!("{b:?}")) == plain(name))
    }
}

/// Which effects are allowed. For players whom one of them makes ill.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Allowed {
    pub tremor: bool,
    pub dulling: bool,
    pub swimming: bool,
    pub colors: bool,
    pub doubling: bool,
    pub breaks: bool,
}

impl Default for Allowed {
    fn default() -> Self {
        Self {
            tremor: true,
            dulling: true,
            swimming: true,
            colors: true,
            doubling: true,
            breaks: true,
        }
    }
}

/// How things seem. All from 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Senses {
    pub tremor: f32,
    /// How much of the sound has gone dull.
    pub dull: f32,
    pub breathing: f32,
    pub swim: f32,
    pub colors: f32,
    pub double: f32,
    /// Darkness closing in from the edges.
    pub edges: f32,
}

#[derive(Clone, Debug)]
pub struct Perception {
    rng: Rng,
    pub allowed: Allowed,
    /// Follows the craving with a little delay.
    level: f32,
    now: Option<(Break, f32)>,
    last: Option<Break>,
    calm: f32,
    /// Progress of the day when the clock began to run backwards.
    clock_from: f32,
}

impl Perception {
    pub fn new(seed: u64) -> Self {
        Self {
            rng: Rng::new(seed ^ 0x00C1_6A2E),
            allowed: Allowed::default(),
            level: 0.0,
            now: None,
            last: None,
            calm: 1.5,
            clock_from: 0.0,
        }
    }

    /// Once for each tick of the sim.
    pub fn step(&mut self, sim: &Sim) {
        let craving = if sim.phase == Phase::Work {
            sim.craving
        } else {
            0.0
        };
        // Smoke works faster than its absence.
        let speed = if craving < self.level { 1.2 } else { 0.5 };
        self.level += (craving - self.level).clamp(-speed * TICK, speed * TICK);

        if let Some((which, t)) = &mut self.now {
            *t += TICK;
            // The first good drag ends it, but it still takes its time to go.
            if self.level < BREAKING - 0.12 {
                let hold = t.min(FADE);
                *t = t.max(which.seconds() - hold);
            }
            if *t >= which.seconds() {
                self.last = Some(*which);
                self.now = None;
                self.calm = self.rng.range(1.5, 4.0);
            }
            return;
        }
        if self.level > BREAKING && self.allowed.breaks {
            self.calm -= TICK;
            if self.calm <= 0.0 {
                let mut which = self.pick();
                while Some(which) == self.last {
                    which = self.pick();
                }
                self.start(which, sim);
            }
        }
    }

    fn pick(&mut self) -> Break {
        Break::ALL[self.rng.below(Break::ALL.len() as u32) as usize]
    }

    /// For pictures and tests, as well as for bad luck.
    pub fn start(&mut self, which: Break, sim: &Sim) {
        self.clock_from = sim.progress();
        self.now = Some((which, 0.0));
    }

    /// The break going on, and how far it has taken hold, 0 to 1.
    pub fn breaking(&self) -> Option<(Break, f32)> {
        self.now.map(|(which, t)| {
            let hold = (t / FADE).min((which.seconds() - t) / FADE);
            (which, hold.clamp(0.0, 1.0))
        })
    }

    pub fn is(&self, which: Break) -> bool {
        self.breaking().is_some_and(|(b, _)| b == which)
    }

    /// Seconds since this break began, if it is the one going on.
    pub fn since(&self, which: Break) -> Option<f32> {
        self.now.and_then(|(b, t)| (b == which).then_some(t))
    }

    pub fn senses(&self) -> Senses {
        let past = |from: f32, to: f32| ((self.level - from) / (to - from)).clamp(0.0, 1.0);
        let a = &self.allowed;
        let on = |allowed: bool, v: f32| if allowed { v } else { 0.0 };
        Senses {
            tremor: on(
                a.tremor,
                0.25 * past(TREMOR, SWIMMING) + 0.75 * past(SWIMMING, 1.0),
            ),
            dull: on(
                a.dulling,
                0.4 * past(TREMOR, SWIMMING) + 0.6 * past(SWIMMING, 1.0),
            ),
            breathing: past(SWIMMING - 0.1, 0.9),
            swim: on(a.swimming, past(SWIMMING, 1.0)),
            colors: on(a.colors, past(SWIMMING, 1.0)),
            double: on(a.doubling, past(SWIMMING + 0.1, 1.0)),
            edges: past(TREMOR, 1.0),
        }
    }

    /// The progress of the day according to the clock on the wall.
    pub fn clock(&self, sim: &Sim) -> f32 {
        match self.now {
            // An hour of the shift or so, at a speed that can be seen.
            Some((Break::Backwards, t)) => {
                let whole = Break::Backwards.seconds();
                let there = self.clock_from - 0.045 * t;
                let back = ((t - (whole - FADE)) / FADE).clamp(0.0, 1.0);
                there + (sim.progress() - there) * back
            }
            _ => sim.progress(),
        }
    }

    /// What a ticket seems to say. `pool` is the characters it may borrow.
    pub fn read(&self, text: &str, pool: &[char], salt: u64) -> String {
        let Some((Break::Scramble, t)) = self.now else {
            return text.to_owned();
        };
        // They stay put just long enough to be nearly read.
        let mut rng = Rng::new((t / 0.9) as u64 * 7919 + salt);
        let mut letters: Vec<char> = text.chars().collect();
        for i in (1..letters.len()).rev() {
            letters.swap(i, rng.below(i as u32 + 1) as usize);
        }
        if !pool.is_empty() && !letters.is_empty() {
            let at = rng.below(letters.len() as u32) as usize;
            letters[at] = pool[rng.below(pool.len() as u32) as usize];
        }
        letters.into_iter().collect()
    }

    /// Changes whenever [`read`](Self::read) would answer differently.
    pub fn reading(&self) -> u32 {
        match self.now {
            Some((Break::Scramble, t)) => 1 + (t / 0.9) as u32,
            _ => 0,
        }
    }
}
