//! The cook, as far as the cook can see: one enormous arm, one ordinary one, and a cigarette.

use crate::{
    canvas::{Canvas, Painting, Stuff},
    clay::{Clay, blend, rgb},
    evening, layout,
    psx::Head,
    shift::Shift,
    stove::{self, Mess},
};
use bevy::prelude::*;
use wok_sim::{Cigarette, Errand, Event, Holding, Phase, Place};

const RIGHT_SHOULDER: Vec3 = Vec3::new(0.52, 1.3, 0.12);
const LEFT_SHOULDER: Vec3 = Vec3::new(-0.27, 1.27, 0.12);

/// Between the lips, seen from the head.
const LIPS: Vec3 = Vec3::new(0.012, -0.082, -0.115);

/// Which way it points from there, and how far along it fingers close.
const FROM_LIPS: Vec3 = Vec3::new(0.05, -0.05, -1.0);
const HELD_AT: f32 = 0.027;

/// Where the hands really are this frame. Other things are held in them.
#[derive(Resource, Default)]
pub struct Hands {
    pub left: Vec3,
    pub right: Vec3,
    /// Between finger and thumb of the left.
    pub pinch: Vec3,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Hands>().add_systems(
        Update,
        (arms, smoking)
            .chain()
            .in_set(Painting::Paint)
            .run_if(not(evening::is_on)),
    );
}

/// The head without its tremor, for hands that go to the face.
fn head(shift: &Shift) -> Transform {
    crate::stage::head(shift)
}

/// Where the palm has to be for the hand to be at a place.
pub fn goes_to(shift: &Shift, place: Place) -> Vec3 {
    let head = head(shift);
    let near = layout::hand(place, &head);
    if place != Place::Lips {
        return near;
    }
    // Finger and thumb close exactly where the cigarette is. The arm's angle depends on where
    // the palm is and the other way around, so feel for it.
    let there = head.transform_point(LIPS) + head.rotation * FROM_LIPS.normalize() * HELD_AT;
    (0..4).fold(near, |palm, _| {
        there - (pinch(palm, forearm(shift, palm).1) - palm)
    })
}

/// The left elbow, and which way the forearm points.
fn forearm(shift: &Shift, palm: Vec3) -> (Vec3, Vec3) {
    let away = crate::stage::body(shift);
    let shoulder = away.transform_point(LEFT_SHOULDER);
    let toward = away.rotation * Vec3::new(-0.7, -0.8, 0.1);
    let bend = elbow(shoulder, palm, 0.33, 0.33, toward);
    (bend, (palm - bend).normalize_or(Vec3::NEG_Z))
}

/// Toward the thumb, and out of the palm.
fn across(reach: Vec3) -> (Vec3, Vec3) {
    let side = reach.cross(Vec3::Y).normalize_or(Vec3::X);
    (side, reach.cross(side).normalize_or(Vec3::NEG_Y))
}

/// Where the tips of finger and thumb meet.
fn pinch(palm: Vec3, reach: Vec3) -> Vec3 {
    let (side, down) = across(reach);
    palm + reach * 0.07 + side * 0.022 + down * 0.018
}

/// Whether finger and thumb are ready for a cigarette, or have one.
fn is_pinching(shift: &Shift) -> bool {
    let hand = &shift.sim.hand;
    crate::stage::scripted_pinch(shift)
        || matches!(hand.holding, Holding::Cigarette(_))
        || (hand.holding == Holding::Nothing && hand.to == Place::Lips)
}

/// Which way a held cigarette points on the way from place to place.
fn points(shift: &Shift, at: Vec3, lips: Vec3) -> Vec3 {
    let toward = |place| match place {
        Place::Lips => lips,
        Place::Flame => (layout::BURNER + Vec3::Y * 0.02 - at).normalize_or(Vec3::X),
        _ => Vec3::new(0.35, 0.15, -1.0).normalize(),
    };
    let (from, to, t) = match crate::stage::scripted_cigarette(shift) {
        Some(out) => (Place::Lips, Place::Flame, out),
        None => (
            shift.sim.hand.from,
            shift.sim.hand.to,
            shift.sim.hand.travel,
        ),
    };
    let t = t * t * (3.0 - 2.0 * t);
    toward(from).lerp(toward(to), t).normalize_or(lips)
}

/// The left palm, on its way from one place to the next.
pub fn palm(shift: &Shift) -> Vec3 {
    if let Some(at) = crate::stage::scripted_hand(shift) {
        return at;
    }
    let hand = &shift.sim.hand;
    let (a, b) = (goes_to(shift, hand.from), goes_to(shift, hand.to));
    let t = hand.travel;
    let t = t * t * (3.0 - 2.0 * t);
    let mut at = a.lerp(b, t);
    // Hands go over things rather than through them.
    let far = a.distance(b);
    at.y += far * 0.28 * (t * std::f32::consts::PI).sin();
    at.z += far * 0.12 * (t * std::f32::consts::PI).sin();
    // Digging for more.
    if let (Place::Rack(_), Holding::Ingredient { amount, .. }) = (hand.at(), &hand.holding) {
        at.y -= 0.05 + 0.02 * (amount * 30.0).sin();
    }
    // Swimming hands are the cook's problem and nobody else's.
    at + tremble(shift, 1.0)
}

fn tremble(shift: &Shift, which: f32) -> Vec3 {
    let t = shift.seconds * 47.0;
    let force = shift.senses.tremor;
    Vec3::new(
        (t + which).sin() + 0.6 * (t * 1.7).sin(),
        (t * 1.27 + which * 3.0).sin(),
        (t * 0.83).cos(),
    ) * 0.0055
        * force
}

/// Where the elbow goes, for an upper and a lower arm of these lengths.
pub fn elbow(shoulder: Vec3, hand: Vec3, upper: f32, lower: f32, toward: Vec3) -> Vec3 {
    let to = hand - shoulder;
    let d = to.length().clamp(0.05, (upper + lower) * 0.995);
    let along = to.normalize_or(Vec3::NEG_Z);
    let x = (d * d + upper * upper - lower * lower) / (2.0 * d);
    let out = (upper * upper - x * x).max(0.0).sqrt();
    let side = (toward - along * toward.dot(along)).normalize_or(Vec3::Y);
    shoulder + along * x + side * out
}

fn arms(mut canvas: ResMut<Canvas>, mut hands: ResMut<Hands>, shift: Res<Shift>) {
    let sim = &shift.sim;
    let away = crate::stage::body(&shift);

    // The right arm belongs to the wok. It is this big because it has to be.
    let wok = crate::stage::wok(&shift);
    let grip = if crate::stage::at_stove(&shift) {
        wok.transform_point(layout::GRIP)
    } else {
        away.transform_point(Vec3::new(0.42, 0.78, -0.08))
    } + tremble(&shift, 0.0) * 0.5;
    let shoulder = away.transform_point(RIGHT_SHOULDER);
    let strain = sim
        .wok
        .toss
        .map_or(0.0, |t| (1.0 - t.time / t.length) * t.power.min(1.0))
        + 0.25 * crate::stage::lift(&shift)
        + 0.3 * sim.wok.swirl;
    let handle = if crate::stage::at_stove(&shift) {
        wok.rotation * Vec3::new(0.96, 0.1, 0.26).normalize()
    } else {
        away.rotation * Vec3::NEG_Z
    };
    let toward = away.rotation * Vec3::new(1.0, 0.1, 0.35);
    right_arm(&mut canvas, (shoulder, grip), toward, handle, strain);

    // The left arm does everything else.
    let palm = palm(&shift);
    let shoulder = away.transform_point(LEFT_SHOULDER);
    let (bend, reach) = forearm(&shift, palm);
    let closed = !matches!(sim.hand.holding, Holding::Nothing) || sim.hand.errand.is_some();
    let pinching = is_pinching(&shift);
    left_arm(&mut canvas, (shoulder, bend, palm), closed, pinching);
    hands.pinch = pinch(palm, reach);
    hands.left = palm;
    hands.right = grip;
}

/// The big one, from shoulder to grip. `toward` is where the elbow goes, `handle` what the fist
/// is around.
pub fn right_arm(
    canvas: &mut Canvas,
    (shoulder, grip): (Vec3, Vec3),
    toward: Vec3,
    handle: Vec3,
    strain: f32,
) {
    let bend = elbow(shoulder, grip, 0.36, 0.36, toward);
    let big = 1.0 + 0.13 * strain;
    let (up, low) = (|t: f32| shoulder.lerp(bend, t), |t: f32| bend.lerp(grip, t));
    let belly = (grip - shoulder)
        .cross(bend - shoulder)
        .cross(grip - shoulder)
        .normalize_or(Vec3::Y);
    canvas.of(Stuff::Arm).limb(
        &[
            (up(-0.12), 0.07, 0.07),
            (up(0.0), 0.15, 0.15),
            (up(0.22) - belly * 0.01, 0.15, 0.145),
            (up(0.5) - belly * 0.022 * big, 0.145 * big, 0.15 * big),
            (up(0.8), 0.112, 0.112),
            (low(0.0), 0.1, 0.1),
            (low(0.14) + belly * 0.012, 0.142 * big, 0.13 * big),
            (low(0.32) + belly * 0.014, 0.15 * big, 0.136 * big),
            (low(0.55), 0.118, 0.106),
            (low(0.76), 0.08, 0.072),
            (low(0.9), 0.066, 0.056),
            (low(0.97), 0.07, 0.06),
        ],
        12,
    );
    fist(
        canvas.of(Stuff::Skin),
        grip,
        (grip - bend).normalize_or(Vec3::NEG_Z),
        handle,
        1.75,
    );
}

/// The ordinary one: shoulder, elbow and palm.
pub fn left_arm(
    canvas: &mut Canvas,
    (shoulder, bend, palm): (Vec3, Vec3, Vec3),
    closed: bool,
    pinching: bool,
) {
    let reach = (palm - bend).normalize_or(Vec3::NEG_Z);
    let wrist = palm - reach * 0.055;
    canvas.of(Stuff::Skin).limb(
        &[
            (bend.lerp(wrist, 0.62), 0.03, 0.028),
            (wrist, 0.025, 0.02),
            (palm - reach * 0.03, 0.03, 0.02),
        ],
        7,
    );
    canvas.of(Stuff::Sleeve).limb(
        &[
            (shoulder, 0.062, 0.062),
            (shoulder.lerp(bend, 0.5), 0.054, 0.054),
            (bend, 0.05, 0.05),
            (bend.lerp(wrist, 0.4), 0.05, 0.048),
            (bend.lerp(wrist, 0.68), 0.043, 0.04),
            (bend.lerp(wrist, 0.7), 0.028, 0.026),
        ],
        8,
    );
    fingers(canvas.of(Stuff::Skin), palm, reach, closed, pinching);
}

/// Four fingers and a thumb around a handle.
fn fist(clay: &mut Clay, at: Vec3, reach: Vec3, handle: Vec3, big: f32) {
    let handle = (handle - reach * handle.dot(reach) * 0.4).normalize_or(Vec3::X);
    let over = handle.cross(reach).normalize_or(Vec3::Y);
    let over = if over.y < 0.0 { -over } else { over };
    let out = handle.cross(over);
    let r = 0.024 * big;
    clay.home();
    clay.limb(
        &[
            (
                at - reach * 0.05 * big + over * 0.01,
                0.03 * big,
                0.03 * big,
            ),
            (
                at - reach * 0.02 * big + over * 0.012,
                0.04 * big,
                0.032 * big,
            ),
            (
                at + reach * 0.012 * big + over * 0.012,
                0.042 * big,
                0.026 * big,
            ),
            (at + reach * 0.03 * big, 0.02 * big, 0.012 * big),
        ],
        9,
    );
    for i in 0..4 {
        let along = handle * (i as f32 - 1.5) * 0.0215 * big;
        let ring = |a: f32| at + along + (over * a.cos() + out * a.sin()) * r * 1.15;
        let w = 0.0115 * big * if i == 3 { 0.88 } else { 1.0 };
        clay.limb(
            &[
                (ring(-0.4), w, w),
                (ring(0.7), w * 1.12, w * 1.05),
                (ring(1.7), w, w),
                (ring(2.7), w * 0.95, w * 0.9),
                (ring(3.3), w * 0.4, w * 0.4),
            ],
            6,
        );
    }
    let w = 0.013 * big;
    clay.limb(
        &[
            (
                at - reach * 0.03 * big - handle * 0.035 * big,
                w * 1.2,
                w * 1.2,
            ),
            (at - handle * 0.05 * big + over * 0.02 * big, w * 1.1, w),
            (
                at - handle * 0.03 * big + over * 0.034 * big + out * 0.012,
                w,
                w * 0.9,
            ),
            (
                at - handle * 0.008 * big + over * 0.034 * big + out * 0.02,
                w * 0.4,
                w * 0.4,
            ),
        ],
        6,
    );
}

fn fingers(clay: &mut Clay, palm: Vec3, reach: Vec3, closed: bool, pinching: bool) {
    let (side, down) = across(reach);
    let tip = pinch(palm, reach);
    clay.home();
    clay.limb(
        &[
            (palm - reach * 0.035, 0.026, 0.018),
            (palm, 0.034, 0.017),
            (palm + reach * 0.024, 0.031, 0.013),
        ],
        7,
    );
    let curl = if closed || pinching { 0.75 } else { 0.25 };
    for i in 0..4 {
        let root = palm + reach * 0.022 + side * (i as f32 - 1.5) * 0.0155;
        if pinching && i == 3 {
            // The forefinger comes down on the cigarette, and the thumb comes up under it.
            let end = tip - down * 0.009;
            let knuckle = root.lerp(end, 0.55) - down * 0.012;
            clay.limb(
                &[
                    (root, 0.0088, 0.0088),
                    (knuckle, 0.0084, 0.0082),
                    (end, 0.0068, 0.006),
                    (end + reach * 0.005, 0.003, 0.003),
                ],
                5,
            );
            continue;
        }
        let long = [0.9, 1.0, 1.05, 0.88][i];
        let a = root + (reach * (1.0 - curl * 0.35) + down * curl * 0.5) * 0.03 * long;
        let b = a + (reach * (1.0 - curl) + down * curl) * 0.026 * long;
        clay.limb(
            &[
                (root, 0.0085, 0.0085),
                (a, 0.0082, 0.008),
                (b, 0.007, 0.007),
                (b + down * 0.003, 0.003, 0.003),
            ],
            5,
        );
    }
    let root = palm + side * 0.03 - reach * 0.012;
    let tip = if pinching {
        tip + down * 0.01
    } else {
        palm + side * (0.034 - 0.02 * curl) + reach * 0.03 + down * 0.026 * curl
    };
    clay.limb(
        &[
            (root, 0.0105, 0.0105),
            (root.lerp(tip, 0.55) + side * 0.008, 0.0095, 0.009),
            (tip, 0.005, 0.005),
        ],
        5,
    );
}

/// A cigarette, with its filter at `at`, pointing along `along`.
fn cigarette(
    canvas: &mut Canvas,
    c: &Cigarette,
    at: Vec3,
    along: Vec3,
    drag: f32,
    size: f32,
) -> Vec3 {
    let r = 0.0042 * size;
    let clay = canvas.of(Stuff::Grain);
    clay.home();
    let filter = at + along * 0.021 * size;
    let tip = filter + along * 0.06 * size * c.length;
    clay.paint(rgb(222, 150, 74));
    clay.limb(&[(at, r * 0.9, r * 0.9), (filter, r, r)], 6);
    clay.paint(rgb(238, 234, 222));
    clay.limb(&[(filter, r, r), (tip, r, r)], 6);
    if !c.lit {
        clay.paint(if c.is_spent() {
            rgb(50, 44, 40)
        } else {
            rgb(190, 150, 90)
        });
        clay.limb(&[(tip, r, r), (tip + along * 0.002, r * 0.5, r * 0.5)], 6);
        return tip;
    }
    // Ash bends under its own weight.
    let ash = 0.06 * size * c.ash.min(0.6) + 0.003;
    let end = tip + (along + Vec3::NEG_Y * 0.35 * c.ash.min(0.5)) * ash;
    clay.paint(rgb(134, 130, 126));
    clay.limb(
        &[
            (tip, r * 1.02, r * 1.02),
            (tip.lerp(end, 0.5), r * 0.95, r),
            (end, r * 0.6, r * 0.7),
        ],
        6,
    );
    let hot = 0.55 + 2.4 * drag;
    let glow = canvas.of(Stuff::Glow);
    glow.home().paint([1.6 * hot, 0.42 * hot, 0.08 * hot]);
    glow.limb(
        &[
            (tip - along * 0.0035 * size, r * 1.06, r * 1.06),
            (tip + along * 0.002 * size, r * 1.1, r * 1.1),
        ],
        6,
    );
    end
}

fn smoking(
    mut canvas: ResMut<Canvas>,
    mut mess: ResMut<Mess>,
    hands: Res<Hands>,
    shift: Res<Shift>,
    real: Single<&Transform, With<Head>>,
    mut wisp: Local<f32>,
    mut held_breath: Local<f32>,
) {
    let sim = &shift.sim;
    let content = sim.content().clone();
    let mut tips = Vec::new();
    let scripted = crate::stage::scripted_cigarette(&shift).is_some();
    if let Some(c) = &sim.lips
        && !scripted
    {
        let at = real.transform_point(LIPS) + tremble(&shift, 2.0) * 0.2;
        let along = real.rotation * (FROM_LIPS + Vec3::Y * 0.1 * sim.drag).normalize();
        let tip = cigarette(&mut canvas, c, at, along, sim.drag, 1.0);
        if c.lit {
            tips.push(tip);
        }
    }

    // What the hand holds.
    let palm = hands.left;
    let along = points(&shift, hands.pinch, real.rotation * FROM_LIPS.normalize());
    let at = hands.pinch - along * HELD_AT;
    match &sim.hand.holding {
        _ if scripted => {
            if let Some(c) = &sim.lips {
                tips.push(cigarette(&mut canvas, c, at, along, 0.4, 1.0));
            }
        }
        Holding::Cigarette(c) => {
            let tip = cigarette(&mut canvas, c, at, along, 0.0, 1.0);
            if c.lit {
                tips.push(tip);
            }
        }
        Holding::Ingredient { which, amount } => {
            let clay = canvas.of(Stuff::Grain);
            stove::handful(
                clay,
                &content,
                *which as usize,
                *amount,
                palm + Vec3::new(0.0, -0.025, -0.02),
            );
        }
        Holding::Dose(which) => {
            // A ladle, a pinch, a glug.
            let clay = canvas.of(Stuff::Grain);
            clay.at(
                Transform::from_translation(palm + Vec3::new(0.0, -0.035, -0.03)).compute_affine(),
            );
            match which {
                1 => {
                    clay.paint(rgb(240, 240, 236))
                        .ball(Vec3::ZERO, Vec3::splat(0.012), 5);
                }
                _ => {
                    clay.paint(rgb(170, 172, 176));
                    clay.lathe(
                        &[
                            (0.0, -0.014),
                            (0.024, -0.008),
                            (0.03, 0.008),
                            (0.026, 0.008),
                            (0.0, -0.002),
                        ],
                        8,
                    );
                    let sauce = if *which == 0 {
                        rgb(206, 150, 40)
                    } else {
                        rgb(40, 18, 10)
                    };
                    clay.paint(sauce).lathe(&[(0.025, 0.004), (0.0, 0.005)], 8);
                }
            }
        }
        _ => {}
    }
    // A stream from the hand to the wok as the dose goes in.
    if let (Some(Errand::Oil | Errand::Soy | Errand::Salt), Place::Wok) =
        (sim.hand.errand, sim.hand.to)
        && sim.hand.travel > 0.8
    {
        let color = match sim.hand.errand {
            Some(Errand::Oil) => rgb(206, 150, 40),
            Some(Errand::Soy) => rgb(40, 18, 10),
            _ => rgb(236, 236, 232),
        };
        let clay = canvas.of(Stuff::Grain);
        clay.home().paint(color);
        clay.limb(
            &[
                (palm + Vec3::NEG_Y * 0.03, 0.005, 0.005),
                (layout::WOK + Vec3::new(-0.05, 0.02, 0.0), 0.003, 0.003),
            ],
            4,
        );
    }

    // Smoke: a thread from the tip, and a cloud after each drag.
    *wisp += shift.delta * 14.0;
    while *wisp > 1.0 {
        *wisp -= 1.0;
        for tip in &tips {
            mess.puff(
                *tip,
                Vec3::new(0.0, 0.17, 0.01),
                0.014,
                1.4,
                [0.75, 0.78, 0.82],
            );
        }
    }
    if sim.drag > 0.0 {
        *held_breath += sim.drag * shift.delta;
    } else if *held_breath > 0.05 {
        let mouth = real.transform_point(LIPS + Vec3::new(0.0, -0.01, -0.03));
        let count = (*held_breath * 9.0).clamp(2.0, 12.0) as u32;
        for i in 0..count {
            let speed = real.rotation * Vec3::new(0.0, -0.12, -0.38 - 0.04 * i as f32);
            mess.puff(
                mouth + speed * 0.03 * i as f32,
                speed,
                0.035,
                1.9,
                blend([0.4; 3], [0.62, 0.62, 0.66], 0.5),
            );
        }
        *held_breath = 0.0;
    }
    if sim.phase != Phase::Work || shift.fresh.contains(&Event::Coughed) {
        *held_breath = 0.0;
    }
}
