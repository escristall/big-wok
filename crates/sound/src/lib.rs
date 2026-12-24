//! Everything the cook hears, made in code. No Bevy: the game plays what comes out of the
//! [`Mixer`], and the tests and the command line measure exactly the same thing.
//!
//! [`Score`] listens to the sim and writes on the [`Desk`]. The mixer reads the desk.

mod bank;
mod filter;
mod mixer;
mod score;

pub use bank::{Bank, Fx};
pub use mixer::{Cue, Desk, Levels, Mixer};
pub use score::Score;

/// Samples a second, for each of two channels.
pub const RATE: u32 = 44_100;
