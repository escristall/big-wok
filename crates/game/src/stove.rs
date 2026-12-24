//! Fire, iron and food. The sim knows how much there is and how done it is; where each piece
//! flies is made up here.

use crate::{
    canvas::{Canvas, Painting, Stuff},
    clay::{Clay, blend, rgb, scale},
    ink::hash,
    layout::{self, BURNER, PLATE, TOP, WOK_DEPTH, WOK_RADIUS},
    shift::Shift,
};
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};
use wok_content::{Content, Ingredient, Shape};
use wok_perception::Break;
use wok_sim::{Event, Food, Holding, Landing, Litter, Place, SMOKING};

/// Something that left a hand or the wok and will not come back.
struct Debris {
    at: Vec3,
    speed: Vec3,
    turn: Vec3,
    which: Bit,
    age: f32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Bit {
    Food {
        which: usize,
        done: f32,
        scorch: f32,
    },
    Butt,
    Paper,
    Shard,
    Ash,
}

/// Smoke, steam and sparks.
struct Puff {
    at: Vec3,
    speed: Vec3,
    age: f32,
    life: f32,
    size: f32,
    grow: f32,
    color: [f32; 3],
    spark: bool,
}

#[derive(Resource, Default)]
pub struct Mess {
    debris: Vec<Debris>,
    puffs: Vec<Puff>,
    /// Changes with every toss, so that the food lies differently after it.
    shuffle: u32,
    since: [f32; 4],
    luck: u32,
    day: u32,
}

impl Mess {
    fn luck(&mut self) -> f32 {
        self.luck = self.luck.wrapping_add(1);
        hash(self.luck, 7, 77)
    }

    pub fn puff(&mut self, at: Vec3, speed: Vec3, size: f32, life: f32, color: [f32; 3]) {
        let wander = Vec3::new(self.luck() - 0.5, 0.0, self.luck() - 0.5) * 0.06;
        if self.puffs.len() < 90 {
            self.puffs.push(Puff {
                at,
                speed: speed + wander,
                age: 0.0,
                life,
                size,
                grow: size * 1.5,
                color,
                spark: false,
            });
        }
    }

    fn sparks(&mut self, at: Vec3, count: u32, force: f32) {
        for _ in 0..count {
            let a = self.luck() * TAU;
            let speed =
                Vec3::new(a.cos(), 1.4 + self.luck(), a.sin()) * force * (0.4 + self.luck());
            let life = 0.3 + 0.4 * self.luck();
            self.puffs.push(Puff {
                at,
                speed,
                age: 0.0,
                life,
                size: 0.007,
                grow: 0.0,
                color: [3.0, 1.2, 0.3],
                spark: true,
            });
        }
    }

    pub fn throw(&mut self, at: Vec3, speed: Vec3, which: Bit) {
        let turn = Vec3::new(self.luck(), self.luck(), self.luck()) * 9.0;
        self.debris.push(Debris {
            at,
            speed,
            turn,
            which,
            age: 0.0,
        });
        // The oldest mess is swept up by nobody in particular.
        if self.debris.len() > 140 {
            self.debris.remove(0);
        }
    }

    fn scatter(&mut self, at: Vec3, count: u32, force: f32, bit: impl Fn(f32) -> Bit) {
        for _ in 0..count {
            let a = self.luck() * TAU;
            let speed =
                Vec3::new(a.cos(), 1.2 + self.luck(), a.sin()) * force * (0.5 + self.luck());
            let which = bit(self.luck());
            self.throw(at, speed, which);
        }
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Mess>().add_systems(
        Update,
        (react, iron, fire, food, drift)
            .chain()
            .in_set(Painting::Paint),
    );
}

/// The color of a piece of food, from raw through done to charcoal.
fn cooked(what: &Ingredient, done: f32, scorch: f32) -> [f32; 3] {
    let raw = rgb(what.raw.0, what.raw.1, what.raw.2);
    let ready = rgb(what.done.0, what.done.1, what.done.2);
    let black = rgb(34, 24, 18);
    let c = blend(raw, ready, done.min(1.0));
    let c = blend(c, scale(ready, 0.45), ((done - 1.2) / 0.8).clamp(0.0, 1.0));
    blend(c, black, (scorch * 1.25).min(0.95))
}

/// One piece, about the size of a thumb.
fn piece(clay: &mut Clay, shape: Shape, at: Transform, color: [f32; 3], salt: u32) {
    let vary = 0.8 + 0.4 * hash(salt, 1, 88);
    clay.at(at.compute_affine()).paint(scale(color, vary));
    match shape {
        Shape::Wedge => {
            clay.lathe(
                &[(0.0, -0.01), (0.021, -0.006), (0.017, 0.008), (0.0, 0.011)],
                4,
            );
        }
        Shape::Curd => {
            clay.ball(
                Vec3::ZERO,
                Vec3::new(0.026, 0.012, 0.019) * (0.7 + 0.5 * vary),
                5,
            );
        }
        Shape::Grain => {
            for i in 0..4 {
                let a = i as f32 * 1.7;
                let at = Vec3::new(a.sin() * 0.011, i as f32 * 0.0015, a.cos() * 0.011);
                clay.block(at, Vec3::new(0.015, 0.008, 0.009), 1.0);
            }
        }
        Shape::Ring => {
            clay.lathe(
                &[(0.006, 0.0), (0.012, 0.0), (0.012, 0.007), (0.006, 0.007)],
                5,
            );
        }
        Shape::Strip => {
            let bend = 0.009;
            clay.limb(
                &[
                    (Vec3::new(-0.033, 0.0, 0.0), 0.003, 0.003),
                    (Vec3::new(-0.014, bend, 0.0), 0.0065, 0.0065),
                    (Vec3::new(0.014, bend, 0.002), 0.0065, 0.0065),
                    (Vec3::new(0.033, 0.0, 0.004), 0.003, 0.003),
                ],
                4,
            );
        }
        Shape::Leaf => {
            let uv = Rect::new(0.0, 0.0, 0.5, 0.5);
            clay.sheet(
                Vec3::new(-0.026, 0.0, -0.017),
                Vec3::X * 0.027,
                Vec3::new(0.0, 0.007, 0.034),
                (1, 1),
                uv,
            );
            clay.sheet(
                Vec3::new(0.001, 0.0, -0.017),
                Vec3::new(0.026, 0.012, 0.0),
                Vec3::new(0.0, 0.005, 0.034),
                (1, 1),
                uv,
            );
        }
    }
}

/// A pile of raw pieces in a tub.
pub fn heap(clay: &mut Clay, what: &Ingredient, at: Vec3, radius: f32, count: u32, salt: u32) {
    for i in 0..count {
        let (a, r) = (hash(i, salt, 81) * TAU, hash(i, salt, 82).sqrt());
        let place = Vec3::new(
            a.cos() * r * radius,
            (1.0 - r * r) * 0.014,
            a.sin() * r * radius,
        );
        let turn = Quat::from_euler(EulerRot::YXZ, hash(i, salt, 83) * TAU, 0.4 * r, 0.3);
        let color = cooked(what, 0.0, 0.0);
        piece(
            clay,
            what.shape,
            Transform::from_translation(at + place).with_rotation(turn),
            color,
            i,
        );
    }
}

fn bit(clay: &mut Clay, content: &Content, which: Bit, at: Transform, salt: u32) {
    match which {
        Bit::Food {
            which,
            done,
            scorch,
        } => {
            let what = &content.ingredients[which];
            piece(clay, what.shape, at, cooked(what, done, scorch), salt);
        }
        Bit::Butt => {
            clay.at(at.compute_affine()).paint(rgb(216, 150, 80));
            clay.lathe(&[(0.0, -0.016), (0.0045, -0.016), (0.0045, 0.004)], 5);
            clay.paint(rgb(226, 222, 210))
                .lathe(&[(0.0045, 0.004), (0.0045, 0.015)], 5);
            clay.paint(rgb(40, 36, 34))
                .lathe(&[(0.0046, 0.015), (0.003, 0.02), (0.0, 0.02)], 5);
        }
        Bit::Paper => {
            clay.at(at.compute_affine()).paint(rgb(236, 226, 196));
            let uv = Rect::new(0.0, 0.0, 1.0, 1.0);
            clay.sheet(
                Vec3::new(-0.045, 0.0, -0.06),
                Vec3::X * 0.045,
                Vec3::Z * 0.12,
                (1, 1),
                uv,
            );
            clay.sheet(
                Vec3::new(0.0, 0.0, -0.06),
                Vec3::new(0.045, 0.014, 0.0),
                Vec3::Z * 0.12,
                (1, 1),
                uv,
            );
        }
        Bit::Shard => {
            clay.at(at.compute_affine()).paint(rgb(222, 222, 212));
            clay.block(Vec3::ZERO, Vec3::new(0.035, 0.005, 0.022), 2.0);
        }
        Bit::Ash => {
            clay.at(at.compute_affine()).paint(rgb(120, 116, 112));
            clay.ball(Vec3::ZERO, Vec3::new(0.007, 0.004, 0.006), 4);
        }
    }
}

/// What the events of this frame leave lying about.
fn react(mut mess: ResMut<Mess>, shift: Res<Shift>) {
    let mess = &mut *mess;
    if mess.day != shift.day {
        *mess = Mess {
            day: shift.day,
            ..default()
        };
    }
    let sim = &shift.sim;
    let wok = crate::stage::wok(&shift);
    let above = wok.translation + Vec3::Y * 0.08;
    let mouth = layout::EYE + Vec3::new(0.0, -0.12, -0.14);
    // A sample of what is in the wok, for spills.
    let parts: Vec<_> = sim
        .wok
        .food
        .parts
        .iter()
        .enumerate()
        .filter(|(_, p)| p.amount > 0.0)
        .map(|(i, p)| (i, *p))
        .collect();
    let sample = |luck: f32| {
        let (which, p) = parts
            .get((luck * parts.len() as f32) as usize)
            .copied()
            .unwrap_or((2, wok_sim::Part::default()));
        Bit::Food {
            which,
            done: p.done,
            scorch: p.scorch,
        }
    };
    for event in &shift.fresh {
        match event {
            Event::Tossed { power, .. } if *power > 0.2 => {
                mess.shuffle += 1;
                if sim.wok.heat > 0.7 {
                    mess.sparks(BURNER + Vec3::Y * 0.05, (power * 10.0) as u32, 0.6);
                }
            }
            Event::Spilled { amount } => {
                let count = (amount * 12.0).ceil().min(24.0) as u32;
                mess.scatter(above, count, 0.9, sample);
            }
            Event::PlateBroke => mess.scatter(PLATE + Vec3::Y * 0.1, 14, 0.9, |_| Bit::Shard),
            Event::Dropped { what, place } if *place != Landing::Wok => {
                let from = match place {
                    Landing::Counter => {
                        layout::hand(sim.hand.at(), &Transform::from_translation(layout::EYE))
                    }
                    _ => mouth,
                };
                match what {
                    Litter::Food => {
                        mess.scatter(from, 7, 0.4, |_| Bit::Food {
                            which: 6,
                            done: 0.0,
                            scorch: 0.0,
                        });
                    }
                    Litter::Cigarette => mess.throw(from, Vec3::new(0.0, 0.4, 0.2), Bit::Butt),
                    Litter::Ticket if *place == Landing::Floor => {
                        mess.throw(from, Vec3::new(0.0, 0.1, 0.2), Bit::Paper);
                    }
                    _ => {}
                }
            }
            Event::AshFell { amount, place } => {
                let from = if *place == Landing::Wok {
                    mouth
                } else {
                    mouth + Vec3::new(-0.15, 0.0, 0.1)
                };
                let count = (amount * 40.0).ceil().min(6.0) as u32;
                mess.scatter(from, count, 0.12, |_| Bit::Ash);
            }
            Event::Threw => {
                let from = layout::hand(Place::Rest, &Transform::IDENTITY);
                mess.throw(from, Vec3::new(-0.9, 1.0, 1.4), Bit::Butt);
            }
            Event::BurnerLit { .. } => mess.sparks(BURNER, 12, 0.9),
            Event::Coughed => {
                for _ in 0..8 {
                    let speed = Vec3::new(mess.luck() * 0.5 - 0.25, -0.1, -0.7 - 0.4 * mess.luck());
                    mess.puff(mouth, speed, 0.05, 1.2, [0.55; 3]);
                }
            }
            _ => {}
        }
    }
}

fn iron(mut canvas: ResMut<Canvas>, shift: Res<Shift>) {
    let place = crate::stage::wok(&shift);
    let clay = canvas.of(Stuff::Iron);
    clay.at(place.compute_affine());
    let hot = ((shift.sim.wok.heat - 1.0) / 0.8).clamp(0.0, 1.0);
    clay.paint(blend([1.0; 3], [2.6, 0.8, 0.4], hot * 0.8));
    // Inside from the bottom to the rim, then down the outside.
    let bowl: Vec<(f32, f32)> = (0..=5)
        .map(|i| {
            let r = i as f32 / 5.0;
            (r * WOK_RADIUS, WOK_DEPTH * r * r)
        })
        .collect();
    let mut profile = bowl.clone();
    profile.push((WOK_RADIUS + 0.006, WOK_DEPTH + 0.002));
    profile.extend(bowl.iter().rev().map(|(r, y)| (r * 1.01, y - 0.007)));
    clay.lathe(&profile, 18);
    // The handle, out toward the big hand.
    clay.paint([0.8; 3]);
    let grip = layout::GRIP;
    let rim = Vec3::new(grip.x, 0.0, grip.z).normalize() * WOK_RADIUS;
    let end = grip + (grip - rim).with_y(0.0).normalize() * 0.1 + Vec3::Y * 0.02;
    clay.limb(
        &[
            (rim + Vec3::Y * (WOK_DEPTH - 0.02), 0.03, 0.007),
            (
                rim.lerp(grip, 0.5) + Vec3::Y * WOK_DEPTH * 0.5,
                0.016,
                0.012,
            ),
            (grip, 0.016, 0.016),
            (end, 0.018, 0.018),
            (end + Vec3::Y * 0.001, 0.002, 0.002),
        ],
        6,
    );
}

fn fire(mut canvas: ResMut<Canvas>, mut mess: ResMut<Mess>, shift: Res<Shift>) {
    let sim = &shift.sim;
    let t = shift.seconds;
    // A good toss in a hot wok brings the fire up after it.
    let leap = sim.wok.toss.map_or(0.0, |s| {
        let hot = ((sim.wok.heat - 0.5) * 2.0).clamp(0.0, 1.0);
        hot * s.power.min(1.2) * (s.time / s.length * PI).sin()
    });
    let flame = sim.burner.flame() * (1.0 + 0.7 * leap) + crate::stage::surge(&shift);
    if flame > 0.02 {
        let covered = 1.0 - crate::stage::lift(&shift) * 0.8;
        for i in 0..26u32 {
            let own = hash(i, 4, 92);
            let a = i as f32 / 26.0 * TAU + 0.25 * (t * 3.0 + i as f32).sin();
            // Flames find their way out around the iron.
            let out = 0.07 + (0.05 + 0.09 * covered * flame) * (0.6 + 0.5 * own);
            let lick = 0.7 + 0.4 * (t * (11.0 + 9.0 * own) + i as f32 * 2.1).sin();
            let height = (0.045 + 0.17 * flame * flame) * lick * (0.7 + 0.6 * own);
            let at = BURNER + Vec3::new(a.cos() * out, height * 0.42 - 0.025, a.sin() * out);
            let wide = 0.05 + 0.05 * flame;
            canvas.sprite(
                Stuff::Fire,
                at,
                Vec2::new(wide, height),
                0.15 * a.cos(),
                [0.45 + 0.5 * flame; 3],
            );
        }
    }
    let wok = crate::stage::wok(&shift);
    if let Some(age) = sim.wok.flare {
        let force = (age * 3.0).min(1.0) * ((4.2 - age) * 1.5).clamp(0.0, 1.0);
        for i in 0..16u32 {
            let a = i as f32 * 2.4;
            let r = 0.03 + 0.15 * hash(i, 1, 91);
            let height = (0.45 + 0.4 * hash(i, 2, 91))
                * force
                * (0.8 + 0.25 * (t * 11.0 + i as f32 * 1.9).sin());
            let at = wok.translation + Vec3::new(a.cos() * r, height * 0.45 + 0.03, a.sin() * r);
            canvas.sprite(Stuff::Fire, at, Vec2::new(0.17, height), 0.0, [1.5; 3]);
        }
    }

    // Steam while it cooks, smoke when it burns, more smoke when it is empty and too hot.
    let amount = sim.wok.food.amount();
    let steam = (sim.wok.heat - 0.3).max(0.0) * amount.min(2.0) * 5.0;
    let smoke = if amount < 0.1 {
        (sim.wok.heat - SMOKING + 0.1).max(0.0) * 30.0
    } else {
        sim.wok.food.scorch() * sim.wok.heat * 14.0
    };
    for (slot, rate, color, size) in [
        (0, steam, [0.62, 0.64, 0.62], 0.07),
        (1, smoke, [0.16, 0.15, 0.14], 0.11),
    ] {
        mess.since[slot] += rate * shift.delta;
        while mess.since[slot] > 1.0 {
            mess.since[slot] -= 1.0;
            let (a, r) = (mess.luck() * TAU, mess.luck() * 0.12);
            let at = wok.translation + Vec3::new(a.cos() * r, 0.06, a.sin() * r);
            mess.puff(at, Vec3::new(0.0, 0.42, -0.05), size, 1.5, color);
        }
    }
}

/// Lays out the pieces of `food`: a function from each piece to where it goes.
fn serve(
    clay: &mut Clay,
    content: &Content,
    food: &Food,
    per_handful: f32,
    mut place: impl FnMut(u32, u32) -> Transform,
) {
    let mut n = 0;
    let total: u32 = food
        .parts
        .iter()
        .map(|p| (p.amount * per_handful).round() as u32)
        .sum();
    let mut lay = |clay: &mut Clay, which: Bit| {
        bit(clay, content, which, place(n, total), n);
        n += 1;
    };
    for (which, p) in food.parts.iter().enumerate() {
        for _ in 0..(p.amount * per_handful).round() as u32 {
            lay(
                clay,
                Bit::Food {
                    which,
                    done: p.done,
                    scorch: p.scorch,
                },
            );
        }
    }
    for _ in 0..food.butts.min(8) {
        lay(clay, Bit::Butt);
    }
    for _ in 0..food.paper.min(3) {
        lay(clay, Bit::Paper);
    }
    for _ in 0..(food.ash * 60.0).ceil().min(14.0) as u32 {
        lay(clay, Bit::Ash);
    }
}

fn food(mut canvas: ResMut<Canvas>, mess: Res<Mess>, shift: Res<Shift>) {
    let sim = &shift.sim;
    let content = sim.content().clone();
    let wok = crate::stage::wok(&shift);
    let shuffle = mess.shuffle;
    let lie = match shift.mind.breaking() {
        Some((Break::WokOfButts, hold)) => hold,
        _ => 0.0,
    };

    let flight = sim.wok.toss.map(|t| (t.time / t.length, t.power));
    let swirl = sim.wok.swirl * shift.seconds * 6.0;
    let amount = sim.wok.food.amount();
    let spread = (0.45 + 0.16 * amount).min(0.88);
    let bowl = |n: u32, salt: u32| {
        let a = hash(n, salt, 71) * TAU + swirl;
        let r = hash(n, salt, 72).sqrt() * spread;
        let layer = hash(n, salt, 73) * 0.012 * (1.0 + amount) * (1.0 - r * 0.6);
        Vec3::new(
            a.cos() * r * WOK_RADIUS,
            WOK_DEPTH * r * r + 0.008 + layer,
            a.sin() * r * WOK_RADIUS,
        )
    };
    let turn = |n: u32, salt: u32| {
        Quat::from_euler(
            EulerRot::YXZ,
            hash(n, salt, 74) * TAU,
            hash(n, salt, 75) - 0.5,
            hash(n, salt, 76) - 0.5,
        )
    };
    // Craving may insist that this is not food at all.
    let lying = Food {
        butts: 0,
        ..Food::default()
    };
    let shown = if lie > 0.5 { &lying } else { &sim.wok.food };
    let clay = canvas.of(Stuff::Grain);
    serve(clay, &content, shown, 17.0, |n, _| {
        let now = wok.transform_point(bowl(n, shuffle));
        let still = wok.rotation * turn(n, shuffle);
        let Some((t, power)) = flight else {
            return Transform::from_translation(now).with_rotation(still);
        };
        // Up the far side, over, and back down, each piece in its own time.
        let before = wok.transform_point(bowl(n, shuffle.wrapping_sub(1)));
        let own = hash(n, shuffle, 77);
        let s = ((t - 0.16 * own) / 0.84).clamp(0.0, 1.0);
        let high = (0.12 + 0.62 * power) * (0.55 + 0.6 * hash(n, shuffle, 78));
        let arc = 4.0 * s * (1.0 - s);
        let mut at = before.lerp(now, s * s * (3.0 - 2.0 * s));
        at.y += high * arc;
        at.z += -0.16 * power * (s * TAU).sin() * (1.0 - s) - 0.05 * power * arc;
        at.x += (own - 0.5) * 0.12 * power * arc;
        let tumble = Quat::from_rotation_x(s * TAU * (1.0 + (own * 2.0).round()));
        Transform::from_translation(at).with_rotation(tumble * still)
    });
    if lie > 0.0 {
        let count = (lie * 54.0) as u32;
        for n in 0..count {
            let at = Transform::from_translation(
                wok.transform_point(bowl(n, 5) * Vec3::new(1.2, 1.3, 1.2)),
            )
            .with_rotation(turn(n, 5) * Quat::from_rotation_x(1.4));
            bit(
                clay,
                &content,
                Bit::Butt,
                at.with_scale(Vec3::splat(1.5)),
                n,
            );
        }
    }
    // A film of oil or sauce at the bottom.
    if (sim.wok.food.oil > 0.1 || sim.wok.food.soy > 0.1) && lie < 0.5 {
        let dark = sim.wok.food.soy > 0.1;
        clay.at(wok.compute_affine());
        clay.paint(if dark {
            rgb(46, 24, 14)
        } else {
            rgb(96, 74, 34)
        });
        clay.lathe(&[(0.075, WOK_DEPTH * 0.12 + 0.002), (0.0, 0.004)], 10);
    }

    // The plate beside the wok, or in the hand, is drawn wherever it is.
    let hand = match &sim.hand.holding {
        Holding::Dish(food) => Some((Some(food), crate::body::palm(&shift))),
        Holding::CleanPlate => Some((None, crate::body::palm(&shift))),
        _ => None,
    };
    let spot = sim.plate.as_ref().map(|food| (Some(food), PLATE));
    for (food, at) in hand.into_iter().chain(spot) {
        plate(clay, &content, food, at);
    }
}

pub fn plate(clay: &mut Clay, content: &Content, food: Option<&Food>, at: Vec3) {
    clay.at(Transform::from_translation(at).compute_affine());
    clay.paint(rgb(224, 224, 214));
    clay.lathe(
        &[
            (0.0, 0.004),
            (0.06, 0.005),
            (0.1, 0.02),
            (0.112, 0.022),
            (0.11, 0.016),
            (0.06, -0.002),
        ],
        14,
    );
    clay.paint(rgb(60, 90, 150))
        .lathe(&[(0.1, 0.0212), (0.106, 0.0226)], 14);
    let Some(food) = food else { return };
    let amount = food.amount();
    serve(clay, content, food, 17.0, |n, _| {
        let a = hash(n, 3, 61) * TAU;
        let r = hash(n, 3, 62).sqrt() * (0.05 + 0.014 * amount).min(0.088);
        let peak = 0.02 * amount * (1.0 - (r / 0.1) * (r / 0.1));
        let y = 0.01 + peak * hash(n, 3, 63).sqrt();
        let turn = Quat::from_euler(EulerRot::YXZ, a * 3.0, 0.5 * hash(n, 3, 64), 0.4);
        Transform::from_translation(at + Vec3::new(a.cos() * r, y, a.sin() * r)).with_rotation(turn)
    });
}

/// Things in the air, and things on the floor.
fn drift(mut canvas: ResMut<Canvas>, mut mess: ResMut<Mess>, shift: Res<Shift>) {
    let dt = shift.delta;
    let content = shift.sim.content().clone();
    for (n, d) in mess.debris.iter_mut().enumerate() {
        let ground = rest_height(d.at);
        if d.at.y > ground || d.speed.y > 0.0 {
            d.speed.y -= 9.0 * dt;
            if d.which == Bit::Paper {
                d.speed *= 1.0 - 2.5 * dt;
            }
            d.at += d.speed * dt;
            d.at.z = d.at.z.max(layout::WALL_Z + 0.03);
            d.age += dt;
            let ground = rest_height(d.at);
            if d.at.y <= ground && d.speed.y < 0.0 {
                d.at.y = ground;
                d.speed = Vec3::ZERO;
            }
        }
        let flat = if d.at.y <= ground { 0.15 } else { 1.0 };
        let spin = d.turn * d.age * flat;
        let turn = Quat::from_euler(EulerRot::YXZ, d.turn.y, spin.x, spin.z);
        let at = Transform::from_translation(d.at).with_rotation(turn);
        bit(canvas.of(Stuff::Grain), &content, d.which, at, n as u32);
    }
    mess.puffs.retain_mut(|p| {
        p.age += dt;
        p.at += p.speed * dt;
        if p.spark {
            p.speed.y -= 3.0 * dt;
        } else {
            p.speed *= 1.0 - 0.9 * dt;
        }
        p.age < p.life
    });
    for (n, p) in mess.puffs.iter().enumerate() {
        let left = 1.0 - p.age / p.life;
        if p.spark {
            canvas.sprite(
                Stuff::Glow,
                p.at,
                Vec2::splat(p.size),
                0.0,
                scale(p.color, left),
            );
        } else {
            // It thins by breaking up, since every puff shares one material.
            let size = p.size + p.grow * p.age / p.life;
            let turn = n as f32 + p.age * 0.7;
            let thin = (left * 2.0).min(1.0);
            canvas.sprite(
                Stuff::Smoke,
                p.at,
                Vec2::splat(size * (0.35 + 0.65 * thin)),
                turn,
                p.color,
            );
        }
    }
}

/// The height of whatever is under a point.
fn rest_height(at: Vec3) -> f32 {
    let counter = at.z < -0.04 && at.z > layout::WALL_Z && at.x.abs() < layout::SIDE_X;
    let stove_front = if at.x > -0.14 && at.x < 0.44 {
        -0.2
    } else {
        -0.04
    };
    if counter && at.z < stove_front && at.y > TOP - 0.05 {
        TOP + 0.006
    } else {
        0.008
    }
}

/// Used by the hand when it holds a handful.
pub fn handful(clay: &mut Clay, content: &Content, which: usize, amount: f32, at: Vec3) {
    let what = &content.ingredients[which];
    let count = (amount * 14.0) as u32;
    for i in 0..count {
        let (a, b) = (hash(i, 9, 51) * TAU, hash(i, 9, 52) * PI);
        let r = 0.03 + 0.012 * hash(i, 9, 53);
        let off = Vec3::new(a.cos() * b.sin(), b.cos() * 0.6 + 0.25, a.sin() * b.sin()) * r;
        let turn = Quat::from_euler(EulerRot::YXZ, a, b, 0.0);
        let place = Transform::from_translation(at + off).with_rotation(turn);
        piece(clay, what.shape, place, cooked(what, 0.0, 0.0), i);
    }
}
