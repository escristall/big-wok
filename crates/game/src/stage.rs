//! Where the cook's head and body are, and what lights them. During the walk in and the walk
//! to the till this follows a script. The rest of the time the neck belongs to the player.

use crate::{
    canvas::Painting,
    layout::{self, EYE},
    options::Options,
    psx::{Head, Lamps, Lens},
    room::{Door, TUBE_MIDDLE, Tube},
    shift::{Order, Shift},
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI};
use wok_perception::{Break, FADE};
use wok_sim::{CATCHES, CLOSING, DOOR_OPENS, Phase, Place, SWITCH, WALK_IN};

/// The way a cook faces at the stove: down, and a little to the left where the tickets are.
const STANCE: Vec2 = Vec2::new(-0.1, -0.55);
/// The cigarette goes from the lips to the burner.
const REACHES: f32 = 6.6;
/// Finger and thumb have closed on it.
const TAKES: f32 = REACHES + 0.15;
const HOLDS: f32 = 8.0;
/// And back, once the burner has caught.
const GOES_BACK: f32 = CATCHES + 0.2;
const GIVES: f32 = WALK_IN - 0.08;

/// How far the head goes down to the burner.
const STOOP: Vec3 = Vec3::new(0.02, -0.3, -0.06);

/// Extra turn of the head, for pictures.
#[derive(Resource, Default)]
pub struct Look(pub Vec2);

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, |mut commands: Commands, options: Res<Options>| {
        commands.insert_resource(Look(options.look.unwrap_or_default()));
    })
    .add_systems(
        Update,
        (move_head, swing_door, lamps, lens)
            .in_set(Order::Show)
            .run_if(not(crate::evening::is_on))
            .before(Painting::Clear),
    );
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn between(t: f32, from: f32, to: f32) -> f32 {
    ease((t - from) / (to - from))
}

/// Feet, and yaw and pitch of the head.
struct Pose {
    feet: Vec3,
    look: Vec2,
    /// How much of the head's turn is up to the player.
    free: f32,
    bob: f32,
    /// Down toward the burner, to see to it.
    stoop: f32,
}

fn walk_in(t: f32) -> Pose {
    let go = between(t, 1.5, 6.2);
    let z = 3.35 * (1.0 - go);
    let x = -0.47 * (1.0 - between(t, 3.4, 6.2));
    let down = between(t, 5.4, 6.8);
    let glance = 0.2 * between(t, 3.6, 4.4) * (1.0 - between(t, 4.6, 5.6));
    Pose {
        feet: Vec3::new(x, 0.0, z),
        look: Vec2::new(STANCE.x * down - glance, -0.06 + (STANCE.y + 0.02) * down),
        free: 0.4 + 0.6 * between(t, WALK_IN - 1.5, WALK_IN),
        bob: (go * 21.0).sin() * (go * PI).sin(),
        stoop: between(t, REACHES, HOLDS) * (1.0 - between(t, GOES_BACK, WALK_IN)),
    }
}

fn to_the_till(t: f32) -> Pose {
    let turn = between(t, 0.8, 2.6);
    let go = between(t, 1.6, 5.4);
    let settle = between(t, 4.2, 5.8);
    let up = between(t, 17.4, 18.4);
    let yaw = STANCE.x + (2.5 - STANCE.x) * turn + (FRAC_PI_2 + 0.02 - 2.5) * settle;
    let walking = STANCE.y + (-0.12 - STANCE.y) * turn;
    Pose {
        feet: Vec3::new(0.74 * go, 0.0, 1.3 * go),
        look: Vec2::new(yaw, walking + (-0.55 - walking) * settle + 0.45 * up),
        free: 1.0 - 0.7 * between(t, 0.0, 1.0),
        bob: (go * 14.0).sin() * (go * PI).sin(),
        stoop: 0.0,
    }
}

/// While the day seems to begin again: how far into the walk in it seems to be.
fn again(shift: &Shift) -> Option<f32> {
    let t = shift.mind.since(Break::WalkInAgain)?;
    let whole = Break::WalkInAgain.seconds();
    // Black, then the yard. Black again, then the stove, where all this time things went on.
    (t > FADE * 0.5 && t < whole - FADE * 0.5).then_some(0.8 + (t - FADE * 0.5) * 1.05)
}

fn pose(shift: &Shift) -> Pose {
    let t = shift.sim.time();
    if let Some(t) = again(shift) {
        return Pose {
            free: 0.4,
            ..walk_in(t)
        };
    }
    match shift.sim.phase {
        Phase::WalkIn => walk_in(t),
        Phase::Work => Pose {
            feet: Vec3::ZERO,
            look: STANCE,
            free: 1.0,
            bob: 0.0,
            stoop: 0.0,
        },
        Phase::Closing => to_the_till(t),
        Phase::Over => to_the_till(CLOSING),
    }
}

pub fn at_stove(shift: &Shift) -> bool {
    if again(shift).is_some() {
        return false;
    }
    match shift.sim.phase {
        Phase::WalkIn => shift.sim.time() > 6.2,
        Phase::Work => true,
        _ => shift.sim.time() < 1.0,
    }
}

pub fn head(shift: &Shift) -> Transform {
    let p = pose(shift);
    let gaze = Vec2::new(shift.intent.head.yaw, shift.intent.head.pitch) * p.free;
    let look = p.look + gaze;
    // Leaning a little toward whatever is looked at.
    let lean = Vec3::new(look.x.sin() * 0.05, -0.02 * p.bob.abs(), 0.0);
    Transform::from_translation(EYE + p.feet + lean + Vec3::Y * 0.02 * p.bob + STOOP * p.stoop)
        .with_rotation(layout::look(look.x, look.y))
}

/// How high the wok is held. The cook gets it out of the way to light the burner.
pub fn lift(shift: &Shift) -> f32 {
    let t = shift.sim.time();
    if shift.sim.phase == Phase::WalkIn {
        0.75 * between(t, REACHES - 0.2, REACHES + 0.7) * (1.0 - between(t, CATCHES + 0.4, WALK_IN))
    } else {
        shift.sim.wok.lift
    }
}

pub fn wok(shift: &Shift) -> Transform {
    let mut wok = shift.sim.wok.clone();
    wok.lift = lift(shift);
    layout::wok(&wok, shift.seconds)
}

/// The burst with which gas catches.
pub fn surge(shift: &Shift) -> f32 {
    if shift.sim.burner.lit && shift.caught < 1.5 {
        1.1 * (shift.caught * 14.0).min(1.0) * (-shift.caught * 3.2).exp()
    } else {
        0.0
    }
}

/// Shoulders follow the feet, not the eyes.
pub fn body(shift: &Shift) -> Transform {
    let p = pose(shift);
    let yaw = match shift.sim.phase {
        _ if again(shift).is_some() => 0.0,
        Phase::Closing | Phase::Over => {
            p.look.x - STANCE.x * (1.0 - between(shift.sim.time(), 0.8, 2.6))
        }
        _ => 0.0,
    };
    Transform::from_translation(p.feet + Vec3::Y * 0.01 * p.bob)
        .with_rotation(Quat::from_rotation_y(-yaw))
}

/// The left hand, when it is not the player's to move.
pub fn scripted_hand(shift: &Shift) -> Option<Vec3> {
    let t = shift.sim.time();
    let head = head(shift);
    let body = body(shift);
    let side = body.transform_point(Vec3::new(-0.3, 0.72, -0.1));
    let lips = crate::body::goes_to(shift, Place::Lips);
    let flame = layout::hand(Place::Flame, &head);
    if again(shift).is_some() {
        return Some(side);
    }
    match shift.sim.phase {
        Phase::WalkIn => {
            let to_lips = between(t, REACHES - 0.7, REACHES);
            let out = ease(carried(t));
            let shake = 0.002 * (t * 9.0).sin() * out;
            Some(side.lerp(lips, to_lips).lerp(flame, out) + Vec3::X * shake)
        }
        Phase::Work if t < 0.4 && shift.sim.hand.is_idle() => {
            Some(lips.lerp(layout::hand(Place::Rest, &head), ease(t / 0.4)))
        }
        Phase::Closing | Phase::Over => {
            // Out to take the money, at the end.
            let out = between(t, 18.6, 19.6);
            let rest = layout::hand(Place::Rest, &head).lerp(side, between(t, 0.0, 1.2));
            Some(rest.lerp(Vec3::new(1.2, 1.03, 1.2), out))
        }
        _ => None,
    }
}

/// How far that hand has carried the cigarette: 0 at the lips, 1 at the burner.
fn carried(t: f32) -> f32 {
    let out = ((t - TAKES) / (HOLDS - TAKES)).clamp(0.0, 1.0);
    let back = ((t - GOES_BACK) / (GIVES - GOES_BACK)).clamp(0.0, 1.0);
    out - back
}

/// The same, while that hand holds the cigarette that the sim still has between the lips.
pub fn scripted_cigarette(shift: &Shift) -> Option<f32> {
    let t = shift.sim.time();
    (shift.sim.phase == Phase::WalkIn && t > TAKES && t < GIVES).then(|| carried(t))
}

/// Finger and thumb are together a little longer than that.
pub fn scripted_pinch(shift: &Shift) -> bool {
    let t = shift.sim.time();
    match shift.sim.phase {
        Phase::WalkIn => t > REACHES - 0.35,
        Phase::Work => t < 0.12 && shift.sim.hand.is_idle(),
        _ => false,
    }
}

fn move_head(shift: Res<Shift>, look: Res<Look>, mut camera: Single<&mut Transform, With<Head>>) {
    let mut now = head(&shift);
    let (yaw, pitch, _) = now.rotation.to_euler(EulerRot::YXZ);
    now.rotation = Quat::from_rotation_y(yaw - look.0.x) * Quat::from_rotation_x(pitch + look.0.y);
    **camera = now;
}

fn swing_door(shift: Res<Shift>, mut door: Single<&mut Transform, (With<Door>, Without<Head>)>) {
    let t = again(&shift).unwrap_or(match shift.sim.phase {
        Phase::WalkIn => shift.sim.time(),
        _ => 100.0,
    });
    let open = between(t, DOOR_OPENS, DOOR_OPENS + 1.1) * (1.0 - between(t, 3.9, 4.9));
    door.rotation = Quat::from_rotation_y(open * 1.75);
}

/// How bright the tube is. It takes three tries, slowly.
fn tube(shift: &Shift) -> f32 {
    let on = |t: f32| {
        let t = t - SWITCH;
        if t < 0.0 {
            0.0
        } else if t < 0.14 {
            0.5
        } else if t < 0.55 {
            0.04
        } else if t < 0.8 {
            0.65
        } else if t < 1.25 {
            0.1
        } else {
            0.8 + 0.2 * ((t - 1.25) * 2.0).min(1.0)
        }
    };
    if let Some(t) = again(shift) {
        return on(t);
    }
    if shift.sim.phase == Phase::WalkIn {
        return on(shift.sim.time());
    }
    let t = shift.seconds;
    // Mains hum, and a slow sag now and then.
    0.97 + 0.015 * (t * 31.0).sin()
        - 0.14
            * ((t * 0.31).sin() * (t * 0.17).cos())
                .max(0.6)
                .mul_add(2.5, -1.5)
}

fn lamps(
    shift: Res<Shift>,
    mut lamps: ResMut<Lamps>,
    mut glass: Single<&mut Visibility, With<Tube>>,
) {
    let sim = &shift.sim;
    let t = shift.seconds;
    let bright = tube(&shift);
    **glass = if bright > 0.3 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    let flame = sim.burner.flame() + surge(&shift);
    let lick = 0.85 + 0.1 * (t * 23.0).sin() + 0.08 * (t * 37.0).sin();
    let flare = sim.wok.flare.map_or(0.0, |a| {
        (a * 3.0).min(1.0) * ((4.2 - a) * 1.5).clamp(0.0, 1.0)
    });
    let fire = Vec3::new(1.0, 0.5, 0.2) * (2.2 * flame * lick + 9.0 * flare * lick);
    let lifted = 0.22 * lift(&shift) + 0.1;
    let ember = sim.lips.as_ref().is_some_and(|c| c.lit);
    let mouth = head(&shift).transform_point(Vec3::new(0.0, -0.09, -0.2));
    let ember = Vec3::new(1.0, 0.35, 0.1) * if ember { 0.12 + 0.6 * sim.drag } else { 0.0 };
    lamps.ambient = Vec3::new(0.014, 0.018, 0.022) * (0.4 + 0.6 * bright);
    lamps.lamps = [
        (TUBE_MIDDLE, 3.4, Vec3::new(4.0, 4.8, 3.6) * bright, 1.0),
        (
            layout::BURNER + Vec3::new(0.0, lifted, 0.16),
            7.0,
            fire,
            0.0,
        ),
        (mouth, 40.0, ember, 0.0),
        // The dining room, seen through the hatch and over the till.
        (
            Vec3::new(-0.75, 2.2, -1.75),
            1.6,
            Vec3::new(2.4, 1.45, 0.7),
            0.25,
        ),
        (
            Vec3::new(1.95, 2.15, 1.45),
            1.7,
            Vec3::new(2.4, 1.5, 0.8),
            0.25,
        ),
        // One bulb in the yard.
        (
            Vec3::new(0.35, 2.4, 2.75),
            1.2,
            Vec3::new(0.9, 0.75, 0.5),
            0.3,
        ),
    ];
}

fn lens(shift: Res<Shift>, mut lens: ResMut<Lens>) {
    let s = &shift.senses;
    let t = shift.sim.time();
    let mut bright = match shift.sim.phase {
        Phase::WalkIn => between(t, 0.0, 1.0),
        Phase::Work => 1.0,
        Phase::Closing => 1.0 - between(t, CLOSING - 1.8, CLOSING - 0.2),
        Phase::Over => 0.0,
    };
    if let Some(t) = shift.mind.since(Break::WalkInAgain) {
        // Two slow blinks, one into it and one out.
        let whole = Break::WalkInAgain.seconds();
        let blink = |at: f32| ((t - at).abs() / (FADE * 0.5)).min(1.0);
        bright *= ease(blink(FADE * 0.5)) * ease(blink(whole - FADE * 0.5));
    }
    lens.bright = bright;
    lens.seconds = shift.seconds;
    lens.craving = Vec4::new(s.swim, s.colors, s.double, s.edges);
}
