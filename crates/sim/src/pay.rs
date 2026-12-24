//! What the day was worth. The player is never shown any of this.

use crate::{COUNTING, PER_NOTE, Sim, TicketPlace, Verdict};
use wok_content::Note;

/// In jiao.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Payslip {
    pub dishes: f32,
    pub steady: f32,
    pub deductions: f32,
    pub total: u32,
}

/// The fewest notes that make up an amount, in jiao, largest first.
pub fn change(mut jiao: u32) -> Vec<u32> {
    let mut out = Vec::new();
    for value in [100, 50, 20, 10, 5, 2, 1] {
        while jiao >= value {
            jiao -= value;
            out.push(value);
        }
    }
    out
}

/// Second of the closing at which a note touches the counter.
pub fn note_falls(n: usize) -> f32 {
    COUNTING + PER_NOTE * (n as f32 + 0.5)
}

impl Payslip {
    /// Whether she thinks the cook has earned a kind word.
    pub fn is_good(&self) -> bool {
        self.total >= 200
    }

    pub(crate) fn work_out(sim: &Sim) -> Self {
        let rules = &sim.content().day.pay;
        let mut slip = Self::default();
        let mut decent = false;
        for t in &sim.tickets {
            let dish = &sim.content().dishes[t.dish];
            for s in &t.served {
                let hurry = if t.note == Some(Note::Hurry) {
                    1.6
                } else {
                    1.0
                };
                let late = (s.waited * hurry / rules.patience - 1.0).clamp(0.0, 2.0);
                slip.dishes += dish.price as f32 * rules.share * s.quality * (1.0 - 0.3 * late);
                decent |= s.quality > 0.4;
                if s.verdict == Verdict::Filthy {
                    slip.deductions += rules.filth as f32;
                }
            }
            if !t.is_complete() {
                slip.deductions += rules.unserved as f32;
            } else if t.place != TicketPlace::Spiked {
                // Somebody has to sort these out afterward.
                slip.deductions += rules.unserved as f32 * 0.25;
            }
        }
        let count = &sim.mishaps;
        slip.deductions += (count.wrong * rules.wrong
            + count.plates * rules.broken_plate
            + count.lighter * rules.lighter) as f32;
        if decent {
            slip.steady = rules.steady as f32;
        }
        let sum = (slip.dishes + slip.steady - slip.deductions).round();
        slip.total = (sum.max(0.0) as u32).max(rules.least);
        slip
    }
}
