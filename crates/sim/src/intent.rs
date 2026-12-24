//! What a body wants to do. Hotkeys make these today; tracked hands could make them tomorrow.

use serde::{Deserialize, Serialize};

/// Everything the cook intends during one tick.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Intent {
    pub head: Gaze,
    /// How hard to pull on the cigarette between the lips, 0 to 1.
    pub drag: f32,
    pub wok: WokHand,
    /// The gas lever at the knee: 1 pushes it open, -1 closes it, 0 lets it spring back.
    pub knee: f32,
    /// A new errand for the left hand. Given once, when it begins.
    pub left: Option<Errand>,
    /// The left hand stays closed, or the ticket stays up, for as long as this is true.
    pub grip: bool,
}

/// In radians from the stove: right and up are positive.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Gaze {
    pub yaw: f32,
    pub pitch: f32,
}

/// Where the right hand wants the wok.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WokHand {
    /// -1 against the belly, 1 against the wall.
    pub reach: f32,
    /// 0 on the burner, 1 at the chest.
    pub lift: f32,
    /// 0 level, 1 upside down as far as food is concerned.
    pub tilt: f32,
    /// How hard it is being swirled, 0 to 1.
    pub swirl: f32,
    /// Above zero for the single tick in which the wrist flicks. 0.3 to 0.8 is sensible.
    pub flick: f32,
}

/// What the left hand can be sent to do, one at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Errand {
    /// A handful from the rack, by place: 0 to 7.
    Ingredient(u8),
    Oil,
    Salt,
    Soy,
    /// Take a ticket, or put down the one in hand.
    TakeTicket,
    RaiseTicket,
    SpikeTicket,
    TakePlate,
    PassPlate,
    TakeCigarette,
    ReturnCigarette,
    TapAsh,
    ThrowCigarette,
    NewCigarette,
    /// Hold the cigarette to the burner. Whichever of the two is lit lights the other.
    Light,
}
