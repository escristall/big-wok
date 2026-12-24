//! The front-of-house worker. She has been here longer than the cook.

use crate::{
    canvas::{Canvas, Painting, Stuff},
    clay::{Clay, rgb, scale},
    ink::Pens,
    layout::HATCH_MIN,
    paint,
    psx::Psx,
    shift::Shift,
    stove::Mess,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI};
use wok_perception::Break;
use wok_sim::{
    COUNTING, LIGHTER_CATCHES, LIGHTER_ERRAND, Mood, PER_NOTE, Phase, change, note_falls,
};

const MOODS: [Mood; 5] = [
    Mood::Tired,
    Mood::Content,
    Mood::Puzzled,
    Mood::Disgusted,
    Mood::Alarmed,
];

#[derive(Resource)]
struct Faces(Vec<Handle<Psx>>);

#[derive(Component)]
struct Face;

/// Banknotes, by value in jiao, largest first.
#[derive(Resource)]
struct Notes(Vec<(u32, Handle<Psx>, Handle<Mesh>)>);

#[derive(Component)]
struct Cash {
    /// Second of the closing at which it is laid down.
    at: f32,
    place: Vec3,
    turn: f32,
}

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, setup)
        .add_systems(Update, (stand, pay_out).in_set(Painting::Paint));
}

fn setup(
    mut commands: Commands,
    shift: Res<Shift>,
    pens: Res<Pens>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<Psx>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let faces: Vec<_> = MOODS
        .iter()
        .map(|m| materials.add(Psx::new(images.add(paint::face(*m).image())).warp(0.2)))
        .collect();
    let mut c = Clay::new();
    // A long face, narrower at the jaw.
    let head = |y: f32| {
        let t = (y + 0.125) / 0.25;
        let wide = (1.0 - (t * 2.0 - 1.05).abs().powf(2.6)).max(0.0).sqrt();
        wide * (0.066 + 0.02 * (t * PI).sin() + 0.008 * t)
    };
    let rings: Vec<(Vec3, f32, f32)> = (0..=9)
        .map(|i| {
            // From the crown down, because that is how the face is painted.
            let y = 0.125 - 0.247 * i as f32 / 9.0;
            (
                Vec3::new(0.0, y, 0.0),
                head(y) * 1.12 + 0.001,
                head(y) + 0.001,
            )
        })
        .collect();
    c.limb(&rings, 14);
    commands.spawn((
        Face,
        Mesh3d(meshes.add(c.mesh())),
        MeshMaterial3d(faces[0].clone()),
        Visibility::Hidden,
        Transform::default(),
    ));
    commands.insert_resource(Faces(faces));

    let content = shift.sim.content();
    let notes = [100, 50, 20, 10, 5, 2, 1].map(|jiao| {
        let text = content.text(&format!("note_{jiao}"));
        let paper = paint::banknote(&pens, text, jiao);
        let size = 0.75 + 0.05 * (jiao as f32).log2();
        let mut c = Clay::new();
        c.at(Transform::from_rotation(Quat::from_rotation_x(-FRAC_PI_2)).compute_affine());
        c.picture(Vec3::ZERO, 0.21 * size, 0.0975 * size);
        let m = materials.add(Psx::new(images.add(paper.image())).warp(0.0));
        (jiao, m, meshes.add(c.mesh()))
    });
    commands.insert_resource(Notes(notes.into()));
}

/// Where she is and what she is doing with herself.
struct Stance {
    feet: Vec3,
    /// Which way she faces: 0 is toward +z, the way she looks through the hatch.
    yaw: f32,
    lean: f32,
    left: Option<Vec3>,
    right: Option<Vec3>,
    mood: Mood,
    /// Head turned down to look at something, and to the side.
    nod: f32,
    turn: f32,
}

fn along(points: &[(f32, Vec3)], t: f32) -> (Vec3, Vec3) {
    for pair in points.windows(2) {
        let ((t0, a), (t1, b)) = (pair[0], pair[1]);
        if t <= t1 {
            let s = ((t - t0) / (t1 - t0)).clamp(0.0, 1.0);
            return (a.lerp(b, s), b - a);
        }
    }
    (points.last().expect("a path").1, Vec3::ZERO)
}

fn stance(shift: &Shift, there: f32) -> Option<Stance> {
    let sim = &shift.sim;
    let t = sim.time();
    let breathing = 0.004 * (shift.seconds * 1.7).sin();
    if sim.phase == Phase::Closing && t > 3.0 {
        let count = sim.payslip.as_ref().map_or(0, |p| change(p.total).len());
        let end = COUNTING + PER_NOTE * count as f32;
        let mut right = Vec3::new(1.52, 1.05, 1.2);
        let mut left = Vec3::new(1.5, 1.06, 1.46);
        if t > 9.4 && t < COUNTING {
            // Into the box.
            right = Vec3::new(1.53, 1.14, 1.02);
        } else if (COUNTING..end).contains(&t) {
            let s = ((t - COUNTING) / PER_NOTE).fract();
            let lay = (s * PI).sin();
            right = Vec3::new(
                1.5 - 0.17 * lay,
                1.09 + 0.04 * (s * 2.0 * PI).sin(),
                1.4 - 0.1 * lay,
            );
            left = Vec3::new(1.52, 1.1, 1.45);
        }
        let poor = sim.payslip.as_ref().is_some_and(|p| p.total < 60);
        let looks = t > end + 0.4;
        return Some(Stance {
            feet: Vec3::new(1.86, breathing, 1.3),
            yaw: -FRAC_PI_2,
            lean: 0.12,
            left: Some(left),
            right: Some(right),
            mood: match sim.payslip.as_ref().map_or(0, |p| p.total) {
                p if looks && p > 180 => Mood::Content,
                _ if looks && poor => Mood::Disgusted,
                _ => Mood::Tired,
            },
            nod: if looks { -0.08 } else { 0.42 },
            turn: 0.0,
        });
    }
    if let Some(t) = sim.worker.lighter {
        let path = [
            (0.0, Vec3::new(1.1, 0.0, 1.9)),
            (1.8, Vec3::new(1.0, 0.0, 1.9)),
            (5.6, Vec3::new(0.72, 0.0, -0.06)),
            (12.6, Vec3::new(0.72, 0.0, -0.06)),
            (LIGHTER_ERRAND, Vec3::new(1.0, 0.0, 1.9)),
        ];
        let (feet, going) = along(&path, t);
        let there = ((t - 5.4) / 1.0).clamp(0.0, 1.0) * ((12.8 - t) / 0.8).clamp(0.0, 1.0);
        let step = if going.length() > 0.2 {
            (t * 9.0).sin().abs() * 0.02
        } else {
            0.0
        };
        let yaw = if there > 0.0 {
            PI + 0.5
        } else {
            going.x.atan2(going.z)
        };
        let hand = Vec3::new(0.34, 1.0, -0.42);
        let looks_over = there * ((t - LIGHTER_CATCHES + 1.6) / 0.6).clamp(0.0, 1.0);
        return Some(Stance {
            feet: feet + Vec3::Y * step,
            yaw,
            lean: 0.62 * there,
            left: None,
            right: (there > 0.1).then(|| Vec3::new(0.6, 1.05, -0.2).lerp(hand, there)),
            mood: Mood::Tired,
            nod: 0.15,
            turn: 1.25 * looks_over,
        });
    }
    if there < 0.02 {
        return None;
    }
    let calm = shift.mind.is(Break::SheSmokes);
    let sill = HATCH_MIN.y + 0.03;
    let smoking = Vec3::new(-0.7, 1.4 + 0.04 * (shift.seconds * 0.7).sin(), -1.2);
    Some(Stance {
        feet: Vec3::new(-0.7 - 1.7 * (1.0 - there), 0.07 + breathing, -1.36),
        yaw: 0.35 - 1.2 * (1.0 - there),
        lean: 0.1,
        left: Some(Vec3::new(-0.56 - 1.7 * (1.0 - there), sill, -1.04)),
        right: calm.then_some(smoking),
        mood: if calm { Mood::Tired } else { sim.worker.mood },
        nod: match sim.worker.mood {
            _ if calm => -0.1,
            Mood::Disgusted | Mood::Puzzled if sim.worker.mood_age < 1.3 => 0.4,
            _ => 0.05,
        },
        turn: 0.0,
    })
}

fn stand(
    mut canvas: ResMut<Canvas>,
    mut mess: ResMut<Mess>,
    shift: Res<Shift>,
    faces: Res<Faces>,
    face: Single<(&mut Transform, &mut Visibility, &mut MeshMaterial3d<Psx>), With<Face>>,
    mut there: Local<f32>,
    mut wisp: Local<f32>,
) {
    let calm = shift.mind.is(Break::SheSmokes);
    let called = shift.sim.phase == Phase::Work && (shift.sim.worker.at_hatch > 0.0 || calm);
    let want = f32::from(called);
    *there += (want - *there).clamp(-1.6 * shift.delta, 2.6 * shift.delta);
    let (mut at, mut seen, mut material) = face.into_inner();
    let Some(s) = stance(&shift, *there * *there * (3.0 - 2.0 * *there)) else {
        *seen = Visibility::Hidden;
        return;
    };
    let root = Transform::from_translation(s.feet).with_rotation(Quat::from_rotation_y(s.yaw));
    let hips = root.transform_point(Vec3::new(0.0, 0.86, 0.0));
    let spine = root.rotation * Quat::from_rotation_x(s.lean);
    let up = |x: f32, y: f32, z: f32| hips + spine * Vec3::new(x, y, z);

    let jacket = rgb(70, 92, 108);
    let apron = rgb(196, 190, 172);
    let trousers = rgb(40, 40, 50);
    let c = canvas.of(Stuff::Grain);
    c.home().paint(trousers);
    for side in [-1.0f32, 1.0] {
        c.limb(
            &[
                (
                    root.transform_point(Vec3::new(side * 0.08, 0.03, 0.02)),
                    0.05,
                    0.07,
                ),
                (
                    root.transform_point(Vec3::new(side * 0.085, 0.45, 0.0)),
                    0.06,
                    0.06,
                ),
                (
                    root.transform_point(Vec3::new(side * 0.075, 0.88, 0.0)),
                    0.085,
                    0.085,
                ),
            ],
            7,
        );
    }
    c.paint(jacket).limb(
        &[
            (up(0.0, -0.08, 0.0), 0.15, 0.105),
            (up(0.0, 0.1, 0.0), 0.135, 0.1),
            (up(0.0, 0.27, 0.005), 0.165, 0.11),
            (up(0.0, 0.39, 0.0), 0.165, 0.085),
            (up(0.0, 0.45, 0.0), 0.06, 0.05),
        ],
        10,
    );
    // Collar.
    c.paint(scale(jacket, 1.4)).limb(
        &[
            (up(0.0, 0.43, 0.0), 0.062, 0.055),
            (up(0.0, 0.475, 0.005), 0.05, 0.045),
        ],
        8,
    );
    // The apron, tied at the back.
    c.paint(apron);
    let front = |x: f32, y: f32, z: f32| up(x, y, z);
    c.limb(
        &[
            (front(0.0, -0.36, 0.05), 0.15, 0.075),
            (front(0.0, 0.0, 0.03), 0.14, 0.092),
            (front(0.0, 0.2, 0.035), 0.1, 0.092),
            (front(0.0, 0.31, 0.04), 0.085, 0.08),
        ],
        8,
    );

    // Neck and head.
    let neck = up(0.0, 0.47, 0.0);
    let turn = spine * Quat::from_rotation_y(s.turn) * Quat::from_rotation_x(s.nod - s.lean * 0.7);
    let skull = neck + turn * Vec3::new(0.0, 0.14, 0.02);
    canvas.of(Stuff::Skin).home().limb(
        &[
            (neck - Vec3::Y * 0.03, 0.043, 0.043),
            (skull - turn * Vec3::Y * 0.06, 0.042, 0.042),
        ],
        7,
    );
    let hair = rgb(30, 26, 28);
    let c = canvas.of(Stuff::Grain);
    c.at(Transform::from_translation(skull)
        .with_rotation(turn)
        .compute_affine())
        .paint(hair);
    // Pulled back, with some grey in it, and pinned up.
    c.ball(
        Vec3::new(0.0, 0.03, -0.03),
        Vec3::new(0.106, 0.118, 0.092),
        10,
    );
    c.ball(
        Vec3::new(0.0, -0.02, -0.045),
        Vec3::new(0.092, 0.09, 0.06),
        9,
    );
    c.ball(
        Vec3::new(0.0, 0.103, 0.018),
        Vec3::new(0.088, 0.038, 0.078),
        9,
    );
    c.paint(rgb(62, 56, 58)).ball(
        Vec3::new(0.0, 0.05, -0.115),
        Vec3::new(0.045, 0.045, 0.035),
        7,
    );
    // The middle of the face texture is at -x, which has to come to the front.
    *at = Transform::from_translation(skull).with_rotation(turn * Quat::from_rotation_y(FRAC_PI_2));
    *seen = Visibility::Inherited;
    let mood = MOODS.iter().position(|m| *m == s.mood).unwrap_or(0);
    if material.0 != faces.0[mood] {
        material.0 = faces.0[mood].clone();
    }

    // Arms, in checked sleeve covers.
    for (side, target) in [(-1.0f32, s.left), (1.0, s.right)] {
        // Facing the cook, her right is on the left of the picture.
        let side = -side;
        let shoulder = up(side * 0.17, 0.37, 0.0);
        let hand = target.unwrap_or(root.transform_point(Vec3::new(side * 0.22, 0.72, 0.06)));
        let hand = shoulder + (hand - shoulder).clamp_length_max(0.6);
        let out = root.rotation * Vec3::new(side * 0.5, -1.0, -0.2);
        let to = hand - shoulder;
        let mid = shoulder + to * 0.5;
        let bend = (0.31f32 * 0.31 - to.length_squared() * 0.25)
            .max(0.0)
            .sqrt();
        let elbow =
            mid + (out - to * out.dot(to) / to.length_squared()).normalize_or(Vec3::NEG_Y) * bend;
        let c = canvas.of(Stuff::Grain);
        c.home().paint(jacket);
        c.limb(
            &[
                (shoulder, 0.055, 0.055),
                (shoulder.lerp(elbow, 0.6), 0.047, 0.047),
                (elbow, 0.042, 0.042),
            ],
            7,
        );
        canvas.of(Stuff::Sleeve).home().limb(
            &[
                (elbow.lerp(shoulder, 0.1), 0.05, 0.05),
                (elbow.lerp(hand, 0.45), 0.046, 0.046),
                (elbow.lerp(hand, 0.8), 0.036, 0.036),
            ],
            7,
        );
        canvas.of(Stuff::Skin).home().limb(
            &[
                (elbow.lerp(hand, 0.78), 0.023, 0.02),
                (hand, 0.032, 0.017),
                (hand + to.normalize_or(Vec3::Z) * 0.06, 0.026, 0.012),
                (hand + to.normalize_or(Vec3::Z) * 0.085, 0.01, 0.006),
            ],
            6,
        );
    }

    // What she brought.
    if let (Some(t), Some(hand)) = (shift.sim.worker.lighter, s.right)
        && (5.8..12.0).contains(&t)
    {
        let tip = hand + Vec3::new(-0.07, 0.015, -0.03);
        let c = canvas.of(Stuff::Grain);
        c.home()
            .paint(rgb(200, 60, 50))
            .block(tip, Vec3::new(0.018, 0.05, 0.012), 1.0);
        if t > 7.2 && t < LIGHTER_CATCHES + 0.6 {
            canvas.sprite(
                Stuff::Fire,
                tip + Vec3::Y * 0.045,
                Vec2::new(0.018, 0.045),
                0.0,
                [2.0; 3],
            );
        }
    }
    if let (true, Some(hand)) = (calm, s.right) {
        // In no hurry at all.
        let c = canvas.of(Stuff::Grain);
        let tip = hand + Vec3::new(0.02, 0.1, 0.02);
        c.home().paint(rgb(238, 234, 222));
        c.limb(
            &[(hand + Vec3::Y * 0.02, 0.005, 0.005), (tip, 0.005, 0.005)],
            5,
        );
        canvas
            .of(Stuff::Glow)
            .home()
            .paint([2.6, 0.7, 0.2])
            .ball(tip, Vec3::splat(0.007), 5);
        *wisp += shift.delta * 8.0;
        while *wisp > 1.0 {
            *wisp -= 1.0;
            mess.puff(tip, Vec3::new(0.0, 0.13, 0.0), 0.014, 1.8, [0.6; 3]);
        }
    }
}

/// One note after another onto the counter.
fn pay_out(
    mut commands: Commands,
    shift: Res<Shift>,
    notes: Res<Notes>,
    mut cash: Query<(Entity, &Cash, &mut Transform, &mut Visibility)>,
) {
    let closing = matches!(shift.sim.phase, Phase::Closing | Phase::Over);
    if !closing {
        for (e, ..) in &cash {
            commands.entity(e).despawn();
        }
        return;
    }
    if cash.is_empty()
        && let Some(slip) = &shift.sim.payslip
    {
        for (i, jiao) in change(slip.total).into_iter().enumerate() {
            let Some((_, material, mesh)) = notes.0.iter().find(|n| n.0 == jiao) else {
                continue;
            };
            let n = i as f32;
            commands.spawn((
                Cash {
                    at: note_falls(i),
                    place: Vec3::new(
                        1.275 + 0.012 * (n * 2.3).sin(),
                        0.962 + 0.0012 * n,
                        1.06 + 0.085 * n,
                    ),
                    turn: 0.12 * (n * 1.9).sin(),
                },
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::default(),
                Visibility::Hidden,
            ));
        }
    }
    let t = shift.sim.time();
    for (_, c, mut at, mut seen) in &mut cash {
        let s = ((t - c.at) / 0.18 + 1.0).clamp(0.0, 1.0);
        *seen = if s > 0.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        let from = Vec3::new(1.46, 1.08, 1.3);
        // Facing the cook, who stands to the west of the counter.
        *at = Transform::from_translation(from.lerp(c.place, s))
            .with_rotation(Quat::from_rotation_y(-FRAC_PI_2 + c.turn));
    }
}
