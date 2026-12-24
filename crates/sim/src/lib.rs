//! Every rule of the kitchen. No Bevy, no clocks, and no luck that was not seeded: the same
//! content, seed and intents always give the same events.

pub mod bot;
mod food;
mod intent;
mod pay;
mod rng;
mod sim;
mod stove;
mod tape;

pub use food::{Food, Judgement, Part, Verdict};
pub use intent::{Errand, Gaze, Intent, WokHand};
pub use pay::{Payslip, change, note_falls};
pub use rng::Rng;
pub use sim::*;
pub use stove::{Burner, CLEAR_OF_STOVE, FLARING, IDLE, SMOKING, TOO_HARD, Toss, Wok};
pub use tape::{Player, Tape};
