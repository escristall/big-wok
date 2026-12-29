//! Sounds that happen once. Each is made when the game starts, from noise and from things that
//! ring.

use crate::{
    RATE,
    filter::{Band, Noise},
};
use std::{collections::BTreeMap, f32::consts::TAU};

const SPEECH: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/speech.rs"));

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Fx {
    /// Gas finds a flame.
    Catch,
    BurnerOut,
    Flare,
    /// The wok comes down on the iron.
    WokDown,
    /// The wok scrapes forward and up.
    Scrape,
    /// Food comes back down.
    Landing,
    /// Something wet meets hot iron.
    Tss,
    /// Food hits the floor.
    Splat,
    Pour,
    Salt,
    Thud,
    LighterClick,
    Lit,
    Snuffed,
    Tap,
    Cough,
    Exhale,
    Swish,
    Rustle,
    Singe,
    /// On the sill of the hatch. A ticket has come.
    Bell,
    Paper,
    Spike,
    PlateSet,
    PlateBreak,
    PlateSlide,
    Knock,
    Step,
    Door,
    Switch,
    Banknote,
    Tick,
    Tock,
    /// Rain, and a slow tune on two strings. It goes round and round.
    Television,
}

impl Fx {
    pub const ALL: [Self; 34] = [
        Self::Catch,
        Self::BurnerOut,
        Self::Flare,
        Self::WokDown,
        Self::Scrape,
        Self::Landing,
        Self::Tss,
        Self::Splat,
        Self::Pour,
        Self::Salt,
        Self::Thud,
        Self::LighterClick,
        Self::Lit,
        Self::Snuffed,
        Self::Tap,
        Self::Cough,
        Self::Exhale,
        Self::Swish,
        Self::Rustle,
        Self::Singe,
        Self::Bell,
        Self::Paper,
        Self::Spike,
        Self::PlateSet,
        Self::PlateBreak,
        Self::PlateSlide,
        Self::Knock,
        Self::Step,
        Self::Door,
        Self::Switch,
        Self::Banknote,
        Self::Tick,
        Self::Tock,
        Self::Television,
    ];

    /// How loud its loudest moment is.
    fn peak(self) -> f32 {
        match self {
            Self::Flare | Self::PlateBreak | Self::Bell => 0.8,
            Self::Landing | Self::WokDown | Self::Catch | Self::Spike => 0.6,
            Self::Cough | Self::Knock | Self::Singe | Self::Tss => 0.5,
            Self::Scrape | Self::Splat | Self::PlateSet | Self::PlateSlide | Self::Door => 0.4,
            Self::BurnerOut | Self::LighterClick | Self::Switch | Self::Step => 0.35,
            Self::Banknote | Self::Lit | Self::Snuffed | Self::Paper | Self::Thud => 0.3,
            Self::Pour | Self::Salt | Self::Swish | Self::Rustle | Self::Exhale => 0.22,
            Self::Tap => 0.2,
            Self::Tick | Self::Tock => 0.1,
            Self::Television => 0.12,
        }
    }

    fn make(self) -> Vec<f32> {
        let mut p = Pot::new(self as u32 + 1);
        match self {
            Self::Catch => {
                p.wind(
                    0.0,
                    0.05,
                    0.35,
                    |t| 180.0 + 900.0 * (-t * 9.0).exp(),
                    0.7,
                    1.0,
                );
                p.wind(0.0, 0.01, 0.06, |_| 2600.0, 0.8, 0.35);
                p.ring(0.02, &[(62.0, 0.5, 0.22)]);
            }
            Self::BurnerOut => {
                p.wind(
                    0.0,
                    0.01,
                    0.16,
                    |t| 900.0 * (-t * 12.0).exp() + 90.0,
                    0.8,
                    1.0,
                );
                p.ring(0.0, &[(75.0, 0.5, 0.1)]);
            }
            Self::Flare => {
                p.wind(
                    0.0,
                    0.12,
                    0.8,
                    |t| 240.0 + 1300.0 * (-t * 2.4).exp(),
                    0.6,
                    1.0,
                );
                p.wind(0.05, 0.2, 0.6, |_| 4200.0, 0.7, 0.25);
                p.ring(0.03, &[(48.0, 0.7, 0.5)]);
            }
            Self::WokDown => {
                p.ring(0.0, &IRON.map(|(f, a, d)| (f, a, d * 0.5)));
                p.wind(0.0, 0.001, 0.02, |_| 1800.0, 0.6, 0.8);
                p.ring(0.045, &IRON.map(|(f, a, d)| (f * 1.02, a * 0.4, d * 0.4)));
            }
            Self::Scrape => {
                p.wind(0.0, 0.07, 0.07, |t| 1500.0 + 9000.0 * t, 2.2, 1.0);
                p.ring(0.02, &IRON.map(|(f, a, d)| (f, a * 0.25, d * 0.3)));
            }
            Self::Landing => {
                // Iron, then everything in it at once.
                p.ring(0.0, &IRON.map(|(f, a, d)| (f * 0.9, a * 0.5, d * 0.35)));
                p.wind(0.0, 0.002, 0.05, |_| 420.0, 0.7, 1.2);
                p.wind(0.01, 0.01, 0.3, |t| 3200.0 + 2500.0 * t, 0.6, 0.8);
            }
            Self::Tss => p.wind(0.0, 0.004, 0.45, |t| 5200.0 - 2000.0 * t, 0.6, 1.0),
            Self::Splat => {
                p.wind(0.0, 0.002, 0.05, |t| 700.0 - 3000.0 * t, 0.8, 1.0);
                p.wind(0.05, 0.004, 0.04, |_| 1200.0, 1.0, 0.4);
                p.wind(0.11, 0.004, 0.03, |_| 900.0, 1.0, 0.25);
            }
            Self::Pour => {
                for i in 0..14 {
                    let f = 380.0 + 260.0 * p.noise.unit();
                    p.ring(0.02 * i as f32, &[(f, 0.4, 0.02)]);
                }
                p.wind(0.0, 0.08, 0.15, |_| 1400.0, 1.0, 0.3);
            }
            Self::Salt => {
                for i in 0..3 {
                    p.wind(0.05 * i as f32, 0.008, 0.03, |_| 6500.0, 1.2, 1.0);
                }
            }
            Self::Thud => {
                p.ring(0.0, &[(120.0, 1.0, 0.05), (210.0, 0.4, 0.03)]);
                p.wind(0.0, 0.001, 0.015, |_| 900.0, 0.7, 0.4);
            }
            Self::LighterClick => {
                p.wind(0.0, 0.002, 0.03, |_| 5200.0, 1.5, 1.0);
                p.ring(0.035, &[(3100.0, 0.5, 0.01), (4700.0, 0.4, 0.008)]);
            }
            Self::Lit => {
                p.wind(0.0, 0.03, 0.12, |_| 1600.0, 0.6, 0.7);
                p.crackle(0.02, 0.4, 60.0, 4200.0, 0.8);
            }
            Self::Snuffed => p.wind(0.0, 0.004, 0.14, |t| 6000.0 - 9000.0 * t, 1.0, 1.0),
            Self::Tap => {
                p.ring(0.0, &[(1900.0, 0.5, 0.006), (820.0, 0.5, 0.012)]);
                p.ring(0.11, &[(1900.0, 0.4, 0.006), (800.0, 0.4, 0.012)]);
            }
            Self::Cough => {
                for (at, much) in [(0.0, 1.0), (0.26, 0.8), (0.46, 1.0), (0.95, 0.5)] {
                    p.throat(at, 0.16, 150.0, much);
                }
            }
            Self::Exhale => p.wind(0.0, 0.18, 0.4, |t| 900.0 - 350.0 * t, 1.0, 1.0),
            Self::Swish => p.wind(0.0, 0.05, 0.06, |t| 900.0 + 6000.0 * t, 1.6, 1.0),
            Self::Rustle => p.crackle(0.0, 0.35, 90.0, 3400.0, 1.0),
            Self::Singe => {
                p.wind(0.0, 0.003, 0.2, |_| 5600.0, 0.8, 1.0);
                p.throat(0.12, 0.2, 190.0, 0.7);
            }
            Self::Bell => {
                // A desk bell, the kind that is slapped.
                let bell = [
                    (2093.0, 1.0, 0.75),
                    (2101.0, 0.3, 0.7),
                    (4210.0, 0.45, 0.35),
                    (5640.0, 0.3, 0.2),
                    (8450.0, 0.15, 0.08),
                ];
                p.ring(0.0, &bell);
                p.wind(0.0, 0.001, 0.008, |_| 3000.0, 0.7, 0.6);
            }
            Self::Paper => {
                p.wind(0.0, 0.03, 0.05, |t| 3800.0 + 9000.0 * t, 1.0, 0.7);
                p.crackle(0.02, 0.16, 120.0, 5200.0, 1.0);
            }
            Self::Spike => {
                p.wind(0.0, 0.002, 0.012, |_| 4200.0, 0.9, 1.0);
                p.ring(
                    0.012,
                    &[
                        (150.0, 1.0, 0.045),
                        (1330.0, 0.25, 0.09),
                        (2750.0, 0.1, 0.06),
                    ],
                );
            }
            Self::PlateSet => p.ring(0.0, &CHINA),
            Self::PlateBreak => {
                p.ring(0.0, &CHINA.map(|(f, a, d)| (f, a, d * 0.4)));
                p.wind(0.0, 0.001, 0.09, |_| 5000.0, 0.5, 0.9);
                for i in 0..16 {
                    let at = 0.02 + 0.045 * i as f32 * p.noise.unit();
                    let f = 2200.0 + 5200.0 * p.noise.unit();
                    let loud = 0.5 * p.noise.unit();
                    p.ring(at, &[(f, loud, 0.03), (f * 1.62, loud * 0.5, 0.02)]);
                }
            }
            Self::PlateSlide => {
                p.wind(0.0, 0.06, 0.09, |_| 1900.0, 1.8, 0.8);
                p.ring(0.17, &CHINA.map(|(f, a, d)| (f * 0.93, a * 0.6, d * 0.6)));
            }
            Self::Knock => {
                for at in [0.0, 0.16] {
                    p.ring(
                        at,
                        &[(260.0, 1.0, 0.04), (510.0, 0.6, 0.03), (1150.0, 0.2, 0.015)],
                    );
                }
            }
            Self::Step => {
                p.ring(0.0, &[(88.0, 1.0, 0.04)]);
                p.wind(0.0, 0.004, 0.03, |_| 700.0, 0.8, 0.6);
                p.wind(0.07, 0.02, 0.04, |_| 2400.0, 0.9, 0.18);
            }
            Self::Door => {
                p.creak(0.0, 0.9);
                p.ring(1.05, &[(110.0, 0.8, 0.07), (330.0, 0.3, 0.04)]);
            }
            Self::Switch => {
                p.ring(0.0, &[(1450.0, 0.7, 0.008), (640.0, 0.8, 0.014)]);
                p.wind(0.0, 0.001, 0.005, |_| 4000.0, 0.7, 0.6);
            }
            Self::Banknote => {
                p.wind(0.0, 0.02, 0.03, |t| 2600.0 + 20_000.0 * t, 1.2, 0.8);
                p.wind(0.07, 0.002, 0.02, |_| 1500.0, 0.8, 1.0);
                p.ring(0.07, &[(180.0, 0.5, 0.025)]);
            }
            Self::Tick => p.ring(0.0, &[(2600.0, 1.0, 0.006), (1240.0, 0.5, 0.01)]),
            Self::Tock => p.ring(0.0, &[(2050.0, 1.0, 0.007), (980.0, 0.6, 0.012)]),
            Self::Television => p.serial(),
        }
        p.finish(self.peak())
    }
}

/// Partials of a wok: frequency, loudness, seconds.
const IRON: [(f32, f32, f32); 6] = [
    (196.0, 1.0, 0.3),
    (433.0, 0.8, 0.35),
    (771.0, 0.6, 0.3),
    (1213.0, 0.4, 0.22),
    (1987.0, 0.3, 0.14),
    (3120.0, 0.2, 0.08),
];

const CHINA: [(f32, f32, f32); 4] = [
    (1720.0, 1.0, 0.06),
    (3390.0, 0.6, 0.05),
    (4870.0, 0.4, 0.035),
    (410.0, 0.7, 0.03),
];

/// A sound being cooked.
struct Pot {
    out: Vec<f32>,
    noise: Noise,
}

impl Pot {
    fn new(seed: u32) -> Self {
        Self {
            out: Vec::new(),
            noise: Noise::new(seed),
        }
    }

    fn stir(&mut self, at: f32, seconds: f32, mut f: impl FnMut(f32, &mut Noise) -> f32) {
        let from = (at * RATE as f32) as usize;
        let count = (seconds * RATE as f32) as usize;
        if self.out.len() < from + count {
            self.out.resize(from + count, 0.0);
        }
        for i in 0..count {
            self.out[from + i] += f(i as f32 / RATE as f32, &mut self.noise);
        }
    }

    /// Noise around a moving frequency, that swells and dies away.
    fn wind(&mut self, at: f32, rise: f32, fall: f32, hz: impl Fn(f32) -> f32, q: f32, much: f32) {
        let mut filter = Band::default();
        self.stir(at, rise + fall * 6.0, |t, noise| {
            let loud = if t < rise {
                t / rise
            } else {
                (-(t - rise) / fall).exp()
            };
            filter.next(noise.next(), hz(t).max(40.0), q).band * loud * much
        });
    }

    /// Struck things: frequency, loudness, and seconds to die down.
    fn ring(&mut self, at: f32, partials: &[(f32, f32, f32)]) {
        for &(hz, much, fall) in partials {
            self.stir(at, fall * 7.0, |t, _| {
                (TAU * hz * t).sin() * (-t / fall).exp() * much * (t * 2500.0).min(1.0)
            });
        }
    }

    /// The tune of a television serial, through a small speaker.
    fn serial(&mut self) {
        // Steps above the A below middle C, and beats.
        const TUNE: [(i32, f32); 25] = [
            (12, 1.5),
            (15, 0.5),
            (17, 2.0),
            (19, 1.0),
            (17, 0.5),
            (15, 0.5),
            (12, 2.0),
            (10, 1.0),
            (12, 1.0),
            (15, 1.0),
            (10, 1.0),
            (7, 3.0),
            (0, 0.0),
            (7, 1.0),
            (10, 1.0),
            (12, 1.5),
            (15, 0.5),
            (19, 1.5),
            (22, 0.5),
            (19, 1.0),
            (17, 1.0),
            (15, 1.0),
            (10, 1.0),
            (12, 3.5),
            (0, 0.0),
        ];
        const BEAT: f32 = 0.62;
        let mut at = 0.4;
        for (step, beats) in TUNE {
            let hz = 220.0 * 2f32.powf(step as f32 / 12.0);
            let seconds = beats * BEAT;
            let (mut body, mut phase) = (Band::default(), 0.0f32);
            self.stir(at, seconds, |t, noise| {
                // A bow takes a moment to bite, and the finger is never quite still.
                let shake = 1.0 + 0.007 * (TAU * 5.4 * t).sin() * (t * 2.0).min(1.0);
                phase = (phase + hz * shake / RATE as f32).fract();
                let bow = phase * 2.0 - 1.0 + 0.12 * noise.next();
                let loud = (t * 9.0).min(1.0) * ((seconds - t) * 14.0).clamp(0.0, 1.0);
                body.next(bow, 1150.0, 0.9).band * loud
            });
            at += seconds;
        }
        let mut rain = Band::default();
        self.stir(0.0, at + 0.8, |t, noise| {
            rain.next(noise.next(), 2300.0, 0.5).band * 0.1 * (t * 4.0).min(1.0)
        });
    }

    fn crackle(&mut self, at: f32, seconds: f32, rate: f32, hz: f32, much: f32) {
        let mut filter = Band::default();
        let mut left = 0.0;
        self.stir(at, seconds + 0.02, |t, noise| {
            if t < seconds && noise.unit() < rate / RATE as f32 {
                left = 0.3 + noise.unit();
            }
            left *= 0.985;
            filter.next(noise.next() * left, hz, 1.2).band * much
        });
    }

    /// Something between a voice and a bark.
    fn throat(&mut self, at: f32, seconds: f32, hz: f32, much: f32) {
        let (mut chest, mut mouth) = (Band::default(), Band::default());
        self.stir(at, seconds * 2.0, |t, noise| {
            let loud = (t * 120.0).min(1.0) * (-t / seconds * 3.0).exp();
            let pitch = hz * (1.15 - 0.5 * t / seconds);
            let buzz = ((t * pitch).fract() * 2.0 - 1.0) * 0.5;
            let x = (noise.next() * 0.9 + buzz) * loud;
            (chest.next(x, 520.0, 2.5).band + 0.7 * mouth.next(x, 1450.0, 2.0).band) * much
        });
    }

    fn creak(&mut self, at: f32, seconds: f32) {
        let mut body = Band::default();
        let mut phase = 0.0f32;
        self.stir(at, seconds, |t, noise| {
            let s = t / seconds;
            phase += (28.0 + 55.0 * (s * 3.0).sin().abs() + 8.0 * noise.next()) / RATE as f32;
            let click = if phase > 1.0 {
                phase -= 1.0;
                1.0
            } else {
                0.0
            };
            body.next(click * 14.0, 640.0 + 500.0 * s, 6.0).band * (s * 12.0).min(1.0) * (1.0 - s)
        });
    }

    /// Loud enough, and silent at both ends.
    fn finish(mut self, peak: f32) -> Vec<f32> {
        let top = self.out.iter().fold(1e-9f32, |m, s| m.max(s.abs()));
        let count = self.out.len();
        let fade = 200.min(count / 2);
        for (i, s) in self.out.iter_mut().enumerate() {
            let edge = ((count - 1 - i) as f32 / fade as f32).min(1.0);
            *s *= peak / top * edge;
        }
        self.out
    }
}

/// Every sound that is not made on the spot.
pub struct Bank {
    fx: BTreeMap<Fx, Vec<f32>>,
    speech: BTreeMap<&'static str, Vec<f32>>,
}

impl Default for Bank {
    fn default() -> Self {
        Self::new()
    }
}

impl Bank {
    pub fn new() -> Self {
        Self {
            fx: Fx::ALL.into_iter().map(|fx| (fx, fx.make())).collect(),
            speech: SPEECH
                .iter()
                .map(|(id, bytes)| (*id, through_the_hatch(&decode(id, bytes))))
                .collect(),
        }
    }

    pub fn fx(&self, fx: Fx) -> &[f32] {
        &self.fx[&fx]
    }

    /// Nothing at all for a line without a clip.
    pub fn speech(&self, id: &str) -> &[f32] {
        self.speech.get(id).map_or(&[], Vec::as_slice)
    }

    pub fn spoken(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.speech.keys().copied()
    }
}

/// One channel, at our rate.
fn decode(id: &str, bytes: &[u8]) -> Vec<f32> {
    let mut reader = lewton::inside_ogg::OggStreamReader::new(std::io::Cursor::new(bytes))
        .unwrap_or_else(|e| panic!("{id}.ogg: {e}"));
    let rate = reader.ident_hdr.audio_sample_rate as f32;
    let mut there = Vec::new();
    while let Some(packet) = reader
        .read_dec_packet()
        .unwrap_or_else(|e| panic!("{id}.ogg: {e}"))
    {
        let first = packet.first().map(Vec::as_slice).unwrap_or_default();
        there.extend(first.iter().map(|s| f32::from(*s) / 32768.0));
    }
    let step = rate / RATE as f32;
    let count = (there.len() as f32 / step) as usize;
    (0..count)
        .map(|i| between(&there, i as f32 * step))
        .collect()
}

/// The value between two samples.
pub fn between(samples: &[f32], at: f32) -> f32 {
    let i = at as usize;
    let a = samples.get(i).copied().unwrap_or(0.0);
    let b = samples.get(i + 1).copied().unwrap_or(0.0);
    a + (b - a) * at.fract()
}

/// Somebody calling across a noisy room: no bass, no treble, and rather loud.
fn through_the_hatch(clip: &[f32]) -> Vec<f32> {
    let (mut high, mut low) = (Band::default(), Band::default());
    let voice: Vec<f32> = clip
        .iter()
        .map(|&s| {
            let s = high.next(s, 280.0, 0.7).high;
            low.next(s, 4600.0, 0.8).low
        })
        .collect();
    // As loud as each other, whatever the clips were.
    let loud: Vec<f32> = voice.iter().copied().filter(|s| s.abs() > 0.01).collect();
    let mean = (loud.iter().map(|s| s * s).sum::<f32>() / loud.len().max(1) as f32).sqrt();
    voice
        .iter()
        .map(|s| (s * 0.2 / mean.max(1e-4)).tanh() * 0.62)
        .collect()
}
