//! Recorded intents, so that any moment can be reached again.

use crate::{Intent, Sim};
use serde::{Deserialize, Serialize};

/// A day somebody played. Only changes are written down.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tape {
    pub seed: u64,
    /// Tick since the cook walked in, and what was intended from then on.
    pub changes: Vec<(u32, Intent)>,
}

impl Tape {
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            changes: Vec::new(),
        }
    }

    pub fn record(&mut self, tick: u32, intent: &Intent) {
        if self.changes.last().is_none_or(|(_, last)| last != intent) {
            self.changes.push((tick, *intent));
        }
    }

    pub fn player(&self) -> Player {
        Player {
            changes: self.changes.clone(),
            next: 0,
            tick: 0,
            now: Intent::default(),
        }
    }
}

pub struct Player {
    changes: Vec<(u32, Intent)>,
    next: usize,
    tick: u32,
    now: Intent,
}

impl Player {
    pub fn think(&mut self, _: &Sim) -> Intent {
        while let Some((at, intent)) = self.changes.get(self.next)
            && *at <= self.tick
        {
            self.now = *intent;
            self.next += 1;
        }
        self.tick += 1;
        self.now
    }
}
