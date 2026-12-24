//! Where things are, in metres. The cook stands at the origin and faces -z, toward the stove.

use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;
use wok_sim::{Place, Wok};

pub const EYE: Vec3 = Vec3::new(0.0, 1.58, 0.04);
/// The stove top and the counters.
pub const TOP: f32 = 0.86;
/// The front wall, the walls beside it, the back wall, the ceiling.
pub const WALL_Z: f32 = -0.98;
pub const SIDE_X: f32 = 1.45;
pub const BACK_Z: f32 = 2.1;
pub const CEILING: f32 = 2.45;

pub const BURNER: Vec3 = Vec3::new(0.11, TOP + 0.04, -0.55);
pub const WOK: Vec3 = Vec3::new(0.11, TOP + 0.075, -0.55);
pub const WOK_RADIUS: f32 = 0.215;
pub const WOK_DEPTH: f32 = 0.085;
pub const PLATE: Vec3 = Vec3::new(-0.3, TOP + 0.012, -0.3);
pub const HATCH_MIN: Vec2 = Vec2::new(-1.12, 1.27);
pub const HATCH_MAX: Vec2 = Vec2::new(-0.34, 1.78);
pub const SPIKE: Vec3 = Vec3::new(-0.2, TOP, -0.8);
pub const PACK: Vec3 = Vec3::new(-0.44, TOP + 0.012, -0.13);
pub const ASHTRAY: Vec3 = Vec3::new(-0.24, TOP, -0.1);
pub const PLATES: Vec3 = Vec3::new(-0.68, TOP, -0.26);
/// The front of a container on the rack.
pub fn rack(i: u8) -> Vec3 {
    let (row, column) = (i / 4, i % 4);
    let x = -1.05 + 0.2 * f32::from(column);
    if row == 0 {
        Vec3::new(x, TOP + 0.15, -0.84)
    } else {
        Vec3::new(x, TOP, -0.6)
    }
}

pub const TUB: Vec3 = Vec3::new(0.19, 0.115, 0.2);

/// Oil, salt, soy sauce.
pub fn pot(i: u8) -> Vec3 {
    Vec3::new(0.5 + 0.15 * f32::from(i), TOP + 0.06, -0.84)
}

/// A ticket lying on the counter.
pub fn laid(n: usize) -> Vec3 {
    let (row, column) = (n / 4, n % 4);
    Vec3::new(
        -1.0 + 0.105 * column as f32,
        TOP + 0.004 + 0.002 * row as f32,
        -0.36 + 0.06 * row as f32,
    )
}

/// A ticket on the sill of the hatch.
pub fn on_hatch(n: usize) -> Vec3 {
    Vec3::new(-0.46 - 0.115 * n as f32, HATCH_MIN.y + 0.075, WALL_Z + 0.05)
}

/// Where the left hand's palm goes. Places at the face move with the head.
pub fn hand(place: Place, head: &Transform) -> Vec3 {
    let up = |by: f32| Vec3::Y * by;
    match place {
        Place::Rest => Vec3::new(-0.45, 1.0, -0.14),
        Place::Rack(i) => rack(i) + Vec3::new(0.0, 0.17, 0.0),
        Place::Pot(i) => pot(i) + up(0.12),
        Place::Wok => WOK + Vec3::new(-0.08, 0.2, 0.02),
        Place::Flame => BURNER + Vec3::new(-0.24, 0.06, 0.13),
        Place::Hatch => Vec3::new(-0.6, HATCH_MIN.y + 0.08, WALL_Z + 0.08),
        Place::Counter => laid(1) + up(0.07),
        Place::Face => head.transform_point(Vec3::new(-0.065, -0.085, -0.24)),
        Place::Spike => SPIKE + up(0.17),
        Place::PlateStack => PLATES + up(0.14),
        Place::PlateSpot => PLATE + Vec3::new(-0.1, 0.05, 0.02),
        Place::Lips => head.transform_point(Vec3::new(-0.03, -0.095, -0.19)),
        Place::Pack => PACK + up(0.05),
        Place::Ashtray => ASHTRAY + up(0.1),
    }
}

/// The wok in the hand: pushed, lifted, tilted, swirled and flicked.
pub fn wok(w: &Wok, seconds: f32) -> Transform {
    let swirl = Vec2::from_angle(seconds * 9.0) * 0.035 * w.swirl;
    // The wrist rolls it toward the belly, and it goes to the plate by itself.
    let over = ((w.tilt - 0.15) / 0.5).clamp(0.0, 1.0) * ((w.lift - 0.2) / 0.3).clamp(0.0, 1.0);
    let mut at =
        WOK + Vec3::new(
            swirl.x,
            0.3 * w.lift,
            -0.14 * w.reach + 0.05 * w.lift + swirl.y,
        ) + Vec3::new(-0.36, 0.0, 0.0) * over;
    let mut nod = -0.1 * w.reach;
    if let Some(toss) = w.toss {
        // Forward and up at the wrist, then under the food again.
        let t = toss.time / toss.length;
        let kick = (1.0 - t * 3.2).max(0.0);
        let give = ((t - 0.8) / 0.2).clamp(0.0, 1.0);
        let force = toss.power.min(1.3);
        nod += 0.75 * force * kick * (t * 14.0).min(1.0);
        at.y += 0.1 * force * (t * 8.0).min(1.0) * (1.0 - t) - 0.025 * give * (1.0 - give) * 4.0;
        at.z += 0.07 * force * kick;
    }
    let turn = Quat::from_rotation_x(nod + w.tilt * 1.2);
    Transform::from_translation(at).with_rotation(turn)
}

/// Where the big hand holds it, seen from the wok.
pub const GRIP: Vec3 = Vec3::new(0.315, 0.09, 0.085);

pub fn look(yaw: f32, pitch: f32) -> Quat {
    Quat::from_rotation_y(-yaw) * Quat::from_rotation_x(pitch.clamp(-FRAC_PI_2, FRAC_PI_2))
}
