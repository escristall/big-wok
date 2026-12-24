//! The few building blocks everything here is made of.

use crate::RATE;
use std::f32::consts::TAU;

/// White noise, and luck for crackling.
#[derive(Clone)]
pub struct Noise(u32);

impl Noise {
    pub fn new(seed: u32) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9) | 1)
    }

    /// From -1 to 1.
    pub fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32 * 2.0 - 1.0
    }

    /// From 0 to 1.
    pub fn unit(&mut self) -> f32 {
        self.next() * 0.5 + 0.5
    }
}

/// Lets through what is slower than a frequency.
#[derive(Clone, Copy, Default)]
pub struct Low {
    y: f32,
}

impl Low {
    pub fn next(&mut self, x: f32, hz: f32) -> f32 {
        // No exponentials: this runs for every sample, in browsers too.
        let w = TAU * hz / RATE as f32;
        self.y += (x - self.y) * w / (1.0 + w);
        self.y
    }
}

/// A state variable filter: all three outputs at once. Stable up to about 14 kHz.
#[derive(Clone, Copy, Default)]
pub struct Band {
    a: f32,
    b: f32,
}

pub struct Bands {
    pub low: f32,
    pub band: f32,
    pub high: f32,
}

impl Band {
    pub fn next(&mut self, x: f32, hz: f32, q: f32) -> Bands {
        // As good as a tangent for what is left after the limit.
        let w = std::f32::consts::PI * hz.min(14_000.0) / RATE as f32;
        let g = w * (15.0 - w * w) / (15.0 - 6.0 * w * w);
        let k = 1.0 / q;
        let high = (x - (k + g) * self.a - self.b) / (1.0 + g * (g + k));
        let band = g * high + self.a;
        let low = g * band + self.b;
        self.a = g * high + band;
        self.b = g * band + low;
        Bands {
            low,
            band: band * k,
            high,
        }
    }
}

/// A small tiled room: four echoes chasing each other.
pub struct Room {
    lines: [Vec<f32>; 4],
    at: [usize; 4],
    soft: [Low; 4],
}

impl Room {
    pub fn new() -> Self {
        Self {
            lines: [887, 1103, 1361, 1597].map(|n| vec![0.0; n]),
            at: [0; 4],
            soft: [Low::default(); 4],
        }
    }

    pub fn next(&mut self, x: f32) -> (f32, f32) {
        let mut out = [0.0; 4];
        for i in 0..4 {
            let echo = self.lines[i][self.at[i]];
            out[i] = echo;
            self.lines[i][self.at[i]] = x + self.soft[i].next(echo, 4200.0) * 0.72;
            self.at[i] = (self.at[i] + 1) % self.lines[i].len();
        }
        (out[0] - out[2], out[1] - out[3])
    }
}
