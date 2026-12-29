//! Puts everything together, one sample after the other.

use crate::{
    Bank, Fx, RATE,
    bank::between,
    filter::{Band, Low, Noise, Room},
};
use std::{
    collections::VecDeque,
    f32::consts::{PI, TAU},
    sync::{Arc, Mutex},
};

/// Sounds that go on. All from 0 to 1 unless it says otherwise.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Levels {
    /// The flame.
    pub roar: f32,
    /// Gas that nobody has lit.
    pub gas: f32,
    /// Oil on fire.
    pub blaze: f32,
    /// Food against hot iron.
    pub sizzle: f32,
    /// How far the water has gone out of it. Wet food hisses low and thick, dry food is high
    /// and thin.
    pub dry: f32,
    /// Burning. Slow, hard spitting.
    pub spit: f32,
    /// An empty wok that is much too hot.
    pub ping: f32,
    pub hum: f32,
    /// The cigarette, pulled on.
    pub drag: f32,
    pub breath: f32,
    /// People who are waiting for their food.
    pub murmur: f32,
    /// The television, the night before.
    pub tv: f32,
    pub dull: f32,
    /// How far everything is away.
    pub away: f32,
    /// Left to right, -1 to 1.
    pub stove: f32,
    pub hatch: f32,
}

impl Levels {
    fn toward(&mut self, to: &Self, share: f32) {
        let go = |a: &mut f32, b: f32| *a += (b - *a) * share;
        go(&mut self.roar, to.roar);
        go(&mut self.gas, to.gas);
        go(&mut self.blaze, to.blaze);
        go(&mut self.sizzle, to.sizzle);
        go(&mut self.dry, to.dry);
        go(&mut self.spit, to.spit);
        go(&mut self.ping, to.ping);
        go(&mut self.hum, to.hum);
        go(&mut self.drag, to.drag);
        go(&mut self.breath, to.breath);
        go(&mut self.murmur, to.murmur);
        go(&mut self.tv, to.tv);
        go(&mut self.dull, to.dull);
        go(&mut self.away, to.away);
        go(&mut self.stove, to.stove);
        go(&mut self.hatch, to.hatch);
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Cue {
    /// Something happens once: how loud, how fast, and from where.
    Fx {
        fx: Fx,
        gain: f32,
        speed: f32,
        pan: f32,
        /// The cook's own body, which no craving can muffle.
        own: bool,
    },
    /// Said after whatever is still being said.
    Say(String),
}

/// What the score asks for.
#[derive(Default)]
pub struct Desk {
    pub levels: Levels,
    pub cues: Vec<Cue>,
    /// Lines waiting to be said. The mixer writes this.
    pub waiting: usize,
}

struct Playing {
    fx: Fx,
    at: f32,
    gain: f32,
    speed: f32,
    pan: f32,
    own: bool,
}

/// How often the desk is looked at, in samples.
const LOOK: u32 = 256;

pub struct Mixer {
    bank: Arc<Bank>,
    desk: Arc<Mutex<Desk>>,
    want: Levels,
    now: Levels,
    playing: Vec<Playing>,
    lines: VecDeque<String>,
    said: usize,
    until_look: u32,
    noise: Noise,
    time: f64,
    fire: [Low; 3],
    lick: Low,
    gas: Band,
    fat: Band,
    pops: [Band; 2],
    pop: [f32; 2],
    blaze: Band,
    ember: Band,
    glow: f32,
    lungs: Band,
    people: [Band; 2],
    chatter: Low,
    /// How far into the tune, in samples.
    tune: usize,
    dulled: [[Low; 2]; 2],
    room: Room,
    /// How hard the limiter is holding on.
    held: f32,
    right: Option<f32>,
}

fn pan(x: f32, to: f32) -> (f32, f32) {
    let right = (to.clamp(-1.0, 1.0) + 1.0) * 0.5;
    (x * (1.0 - right).sqrt(), x * right.sqrt())
}

impl Mixer {
    pub fn new(bank: Arc<Bank>, desk: Arc<Mutex<Desk>>) -> Self {
        Self {
            bank,
            desk,
            want: Levels::default(),
            now: Levels::default(),
            playing: Vec::new(),
            lines: VecDeque::new(),
            said: 0,
            until_look: 0,
            noise: Noise::new(20),
            time: 0.0,
            fire: Default::default(),
            lick: Low::default(),
            gas: Band::default(),
            fat: Band::default(),
            pops: Default::default(),
            pop: [0.0; 2],
            blaze: Band::default(),
            ember: Band::default(),
            glow: 0.0,
            lungs: Band::default(),
            people: Default::default(),
            chatter: Low::default(),
            tune: 0,
            dulled: Default::default(),
            room: Room::new(),
            held: 1.0,
            right: None,
        }
    }

    fn look(&mut self) {
        // Never wait for the game. There will be another chance in a few milliseconds.
        let Ok(mut desk) = self.desk.try_lock() else {
            return;
        };
        self.want = desk.levels;
        for cue in desk.cues.drain(..) {
            match cue {
                Cue::Fx {
                    fx,
                    gain,
                    speed,
                    pan,
                    own,
                } => self.playing.push(Playing {
                    fx,
                    at: 0.0,
                    gain,
                    speed,
                    pan,
                    own,
                }),
                Cue::Say(id) => self.lines.push_back(id),
            }
        }
        desk.waiting = self.lines.len();
        // Nobody can tell more than this many apart.
        let extra = self.playing.len().saturating_sub(24);
        self.playing.drain(..extra);
    }

    /// The flame: a low rush that flutters.
    fn stove(&mut self) -> f32 {
        let now = self.now;
        let n = self.noise.next();
        let mut out = 0.0;
        if now.roar > 0.001 {
            let deep = self.fire[0].next(n, 130.0 + 160.0 * now.roar);
            let deep = self.fire[1].next(deep, 420.0);
            let lick = self.lick.next(self.noise.next(), 9.0) * 26.0;
            let edge = n - self.fire[2].next(n, 1500.0);
            out += now.roar * (deep * (2.1 + lick) + edge * 0.012);
        }
        if now.gas > 0.001 {
            out += self.gas.next(n, 7600.0, 0.9).band * 0.075 * now.gas;
        }
        if now.blaze > 0.001 {
            let flap = 0.75 + 0.25 * (self.time as f32 * 71.0).sin();
            out += self.blaze.next(n, 520.0, 0.5).band * 0.5 * now.blaze * flap;
        }
        out + self.food()
    }

    fn food(&mut self) -> f32 {
        let now = self.now;
        let mut out = 0.0;
        if now.sizzle > 0.001 {
            // Steam...
            let hz = 2300.0 + 4300.0 * now.dry;
            let steam = self.fat.next(self.noise.next(), hz, 0.8).band;
            out += steam * now.sizzle * (0.2 - 0.11 * now.dry);
        }
        // ...and bubbles bursting.
        let busy = now.sizzle * (90.0 + 420.0 * now.dry);
        if self.noise.unit() < busy / RATE as f32 {
            self.pop[0] = 0.25 + self.noise.unit();
        }
        if self.noise.unit() < (now.spit * 14.0 + now.ping * 5.0) / RATE as f32 {
            self.pop[1] = 0.5 + self.noise.unit();
        }
        self.pop[0] *= 0.982;
        self.pop[1] *= 0.995;
        let small = self.noise.next() * self.pop[0];
        let large = self.noise.next() * self.pop[1];
        out += self.pops[0]
            .next(small, 2800.0 + 3600.0 * now.dry, 1.4)
            .band
            * 0.42;
        out + self.pops[1].next(large, 1300.0, 2.2).band * 0.62 * (now.spit + now.ping).min(1.0)
    }

    /// The tube overhead. Mains, twice over, and a loose cover.
    fn tube(&mut self) -> f32 {
        let (s, c) = ((self.time * 100.0).fract() as f32 * TAU).sin_cos();
        let s2 = s * s;
        // The sines of two, three and seven times the angle.
        let two = 2.0 * s * c;
        let three = s * (3.0 - 4.0 * s2);
        let seven = s * (7.0 - s2 * (56.0 - s2 * (112.0 - 64.0 * s2)));
        let hum = s + 0.5 * two + 0.35 * three + 0.3 * seven;
        hum * 0.009 * self.now.hum
    }

    fn people(&mut self) -> f32 {
        let n = self.noise.next();
        let talk = 0.4 + (self.chatter.next(self.noise.next(), 3.0) * 60.0).abs();
        let low = self.people[0].next(n, 380.0, 2.0).band;
        let high = self.people[1].next(n, 1150.0, 2.5).band * 0.4;
        (low + high) * talk * 0.05 * self.now.murmur
    }

    /// Two metres away and turned down, over and over.
    fn television(&mut self) -> f32 {
        if self.now.tv < 0.001 {
            self.tune = 0;
            return 0.0;
        }
        let tune = self.bank.fx(Fx::Television);
        self.tune = (self.tune + 1) % tune.len();
        tune[self.tune] * self.now.tv
    }

    /// The cigarette and the lungs, which nothing can muffle.
    fn own(&mut self) -> f32 {
        let now = self.now;
        let mut out = 0.0;
        if now.drag > 0.001 {
            if self.noise.unit() < (30.0 + 130.0 * now.drag) / RATE as f32 {
                self.glow = 0.4 + self.noise.unit();
            }
            self.glow *= 0.975;
            let n = self.noise.next();
            let x = n * (self.glow + 0.05);
            out += self.ember.next(x, 4800.0, 1.0).band * 0.6 * now.drag.sqrt();
        }
        if now.breath > 0.001 {
            // In, out, and a wait. Faster when it is worse.
            let period = 3.4 - 1.5 * now.breath;
            let s = (self.time as f32 / period).fract();
            let (loud, hz) = if s < 0.36 {
                ((s / 0.36 * PI).sin(), 1500.0)
            } else if s < 0.84 {
                (((s - 0.36) / 0.48 * PI).sin() * 0.8, 820.0)
            } else {
                (0.0, 820.0)
            };
            let air = self.lungs.next(self.noise.next(), hz, 1.1).band;
            out += air * loud * 0.13 * now.breath;
        }
        out
    }

    fn frame(&mut self) -> (f32, f32) {
        if self.until_look == 0 {
            self.until_look = LOOK;
            self.look();
        }
        self.until_look -= 1;
        self.time += 1.0 / f64::from(RATE);
        self.now.toward(&self.want, 0.0009);

        let mut sum = pan(self.stove(), self.now.stove);
        let add = |sum: &mut (f32, f32), x: (f32, f32)| {
            sum.0 += x.0;
            sum.1 += x.1;
        };
        let tube = self.tube();
        add(&mut sum, (tube, tube));
        add(&mut sum, pan(self.people(), self.now.hatch));
        let tv = self.television();
        add(&mut sum, (tv, tv));

        let mut own = (0.0, 0.0);
        let mut wet = 0.0;
        let bank = &self.bank;
        self.playing.retain_mut(|p| {
            let samples = bank.fx(p.fx);
            let s = between(samples, p.at) * p.gain;
            p.at += p.speed;
            if p.own {
                add(&mut own, pan(s, p.pan));
            } else {
                add(&mut sum, pan(s, p.pan));
                wet += s;
            }
            (p.at as usize) < samples.len()
        });
        if let Some(id) = self.lines.front() {
            let clip = bank.speech(id);
            let s = clip.get(self.said).copied().unwrap_or(0.0);
            self.said += 1;
            add(&mut sum, pan(s, self.now.hatch));
            wet += s;
            if self.said > clip.len() + RATE as usize / 12 {
                self.said = 0;
                self.lines.pop_front();
            }
        }
        let echo = self.room.next(wet);
        add(&mut sum, (echo.0 * 0.09, echo.1 * 0.09));

        // Cotton wool.
        let near = 1.0 - 0.8 * self.now.away;
        let wool = self.now.dull.max(self.now.away);
        let hz = if wool > 0.01 {
            17_000.0 * (0.036f32).powf(wool)
        } else {
            0.0
        };
        for (side, s) in [&mut sum.0, &mut sum.1].into_iter().enumerate() {
            if wool > 0.01 {
                let once = self.dulled[side][0].next(*s, hz);
                *s = self.dulled[side][1].next(once, hz);
            }
            *s *= near * (1.0 + 0.5 * self.now.dull);
        }
        let body = self.own();
        add(&mut sum, (body + own.0, body + own.1));
        self.limit(sum)
    }

    /// Turns down quickly when it gets too loud, and up again slowly. Never beyond 0.95.
    fn limit(&mut self, (l, r): (f32, f32)) -> (f32, f32) {
        let top = l.abs().max(r.abs()) * self.held;
        if top > 0.8 {
            self.held *= 0.8 / top;
        } else {
            self.held += (1.0 - self.held) * 0.00012;
        }
        (l * self.held, r * self.held)
    }

    /// How far the limiter has turned things down, 1 for not at all.
    pub fn held(&self) -> f32 {
        self.held
    }
}

/// Left, right, left, right.
impl Iterator for Mixer {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if let Some(right) = self.right.take() {
            return Some(right);
        }
        let (left, right) = self.frame();
        self.right = Some(right);
        Some(left)
    }
}
