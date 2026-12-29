//! The night before the first day: a couch, a television, and three books that explain everything
//! between them. Nothing here is part of the working day, and nothing here changes it.
//!
//! The head turns as it does at work. A click means that the left hand does the obvious thing with
//! whatever is being looked at: opens a book, turns the page, puts it back, or pulls the cord of the
//! lamp, which ends the evening. The hand is already on its way there, so there is nothing to explain.

use crate::{
    body::{self, elbow},
    canvas::{Canvas, Painting, Stuff},
    clay::rgb,
    flat::{self, CORD, FLAT, SEAT_EYE, SPREAD, TABLE_TOP},
    input::Keys,
    layout,
    options::Options,
    psx::{Head, Lamps, Lens},
    shift::{Order, Shift},
    sound::Ears,
    stage::Look,
};
use bevy::prelude::*;
use wok_sound::Fx;

/// The way somebody sits who has nothing to do until tomorrow.
const SITTING: Vec2 = Vec2::new(0.0, -0.4);
/// From the couch to the hands, and back to the table.
const PICK_UP: f32 = 0.45;
const TURN_PAGE: f32 = 0.4;
/// Seconds from the lamp going out to the yard behind the restaurant.
const NIGHT: f32 = 4.2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Aim {
    Book(usize),
    /// The left page of the open book, and the right one.
    Back,
    On,
    Cord,
    Nothing,
}

#[derive(Clone, Copy, Debug)]
pub struct Open {
    pub book: usize,
    /// How far it has come up from the table, 0 to 1.
    pub up: f32,
    pub closing: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Turning {
    pub forward: bool,
    pub t: f32,
}

#[derive(Resource)]
pub struct Evening {
    pub on: bool,
    pub seconds: f32,
    pub open: Option<Open>,
    /// Where each book was left open.
    pub spread: Vec<usize>,
    pub turning: Option<Turning>,
    /// Since the cord was pulled.
    pub dark: Option<f32>,
    aim: Aim,
    /// Where the left palm is, and how far the shoulders lean after it.
    palm: Vec3,
    lean: Vec3,
    /// The head goes along when a book comes up: from, to, and how far.
    nod: Option<(Vec2, Vec2, f32)>,
}

pub fn is_on(evening: Res<Evening>) -> bool {
    evening.on
}

pub fn plugin(app: &mut App) {
    app.add_systems(PreStartup, begin)
        .add_systems(
            Update,
            live.in_set(Order::Rules)
                .after(crate::input::read)
                .run_if(is_on),
        )
        .add_systems(
            Update,
            (move_head, lamps, lens)
                .in_set(Order::Show)
                .before(Painting::Clear)
                .run_if(is_on),
        )
        .add_systems(Update, limbs.in_set(Painting::Paint).run_if(is_on));
}

fn begin(mut commands: Commands, options: Res<Options>, shift: Res<Shift>, mut keys: ResMut<Keys>) {
    let books = &shift.sim.content().books;
    let mut e = Evening {
        on: options.is_evening(),
        seconds: 0.0,
        open: None,
        spread: vec![0; books.len()],
        turning: None,
        dark: None,
        aim: Aim::Nothing,
        palm: FLAT + REST,
        lean: Vec3::ZERO,
        nod: None,
    };
    if let Some((id, spread)) = options.reading()
        && let Some(book) = books.iter().position(|b| b.id == id)
    {
        e.spread[book] = spread.min(books[book].pages.len() / 2 - 1);
        e.open = Some(Open {
            book,
            up: 1.0,
            closing: false,
        });
        set_gaze(&mut keys, READING);
    }
    if options.at.as_deref() == Some("lights_out") {
        e.dark = Some(0.0);
    }
    if e.on {
        info!("the evening before");
    }
    commands.insert_resource(e);
}

/// Straight at the middle of an open book.
const READING: Vec2 = Vec2::new(0.0, -0.09);
/// The left palm at rest, on the knee.
const REST: Vec3 = Vec3::new(-0.2, 0.66, -0.34);
const LEFT_SHOULDER: Vec3 = Vec3::new(-0.29, 0.78, 0.08);

fn gaze(keys: &Keys) -> Vec2 {
    SITTING + Vec2::new(keys.gaze.yaw, keys.gaze.pitch)
}

fn set_gaze(keys: &mut Keys, to: Vec2) {
    keys.gaze.yaw = to.x - SITTING.x;
    keys.gaze.pitch = to.y - SITTING.y;
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// What the head points at.
fn aim(e: &Evening, gaze: Vec2) -> Aim {
    let along = layout::look(gaze.x, gaze.y) * Vec3::NEG_Z;
    if let Some(open) = e.open.filter(|o| !o.closing) {
        let book = flat::held(open.book, 1.0);
        let back = book.rotation.inverse();
        let (from, along) = (back * (SEAT_EYE - book.translation), back * along);
        let at = from - along * (from.z / along.z);
        if along.z < 0.0 && at.x.abs() < SPREAD.x * 0.5 && at.y.abs() < SPREAD.y * 0.5 {
            // The middle counts as going on.
            return if at.x < -SPREAD.x * 0.12 {
                Aim::Back
            } else {
                Aim::On
            };
        }
    }
    if along.dot((flat::SHADE - SEAT_EYE).normalize()) > 0.965
        || along.dot((CORD - SEAT_EYE).normalize()) > 0.985
    {
        return Aim::Cord;
    }
    if along.y < -0.05 {
        let at = SEAT_EYE + along * ((TABLE_TOP + 0.02 - SEAT_EYE.y) / along.y);
        for i in 0..e.spread.len() {
            let to = (flat::lies(i).translation - at).abs();
            if to.x < 0.17 && to.z < 0.2 && e.open.is_none_or(|o| o.book != i) {
                return Aim::Book(i);
            }
        }
    }
    Aim::Nothing
}

impl Evening {
    fn pick_up(&mut self, book: usize, gaze: Vec2) {
        self.open = Some(Open {
            book,
            up: 0.0,
            closing: false,
        });
        self.turning = None;
        self.nod = Some((gaze, READING, 0.0));
    }

    /// Back to where it was, and the eyes with it.
    fn put_down(&mut self, gaze: Vec2) {
        if let Some(open) = &mut self.open {
            open.closing = true;
            let at = flat::lies(open.book).translation - SEAT_EYE;
            let down = Vec2::new(at.x.atan2(-at.z), (at.y / at.length()).asin());
            // Unless they are already somewhere else.
            if gaze.y > down.y + 0.15 {
                self.nod = Some((gaze, down, 0.0));
            }
        }
    }

    /// Returns what it sounds like.
    fn click(&mut self, pages: &[usize], gaze: Vec2) -> Option<(Fx, f32)> {
        let step = |forward| Some(Turning { forward, t: 0.0 });
        match self.aim {
            Aim::Cord => {
                self.dark = Some(0.0);
                info!("the lamp goes out");
                return Some((Fx::Switch, 1.0));
            }
            Aim::Book(i) => {
                info!("opened {i}");
                self.pick_up(i, gaze);
            }
            Aim::On | Aim::Back => {
                let book = self.open?.book;
                let forward = self.aim == Aim::On;
                let last = pages[book] / 2 - 1;
                let at = &mut self.spread[book];
                if forward && *at < last {
                    *at += 1;
                    self.turning = step(true);
                    info!("page {at}");
                } else if !forward && *at > 0 {
                    *at -= 1;
                    self.turning = step(false);
                    info!("page {at}");
                } else {
                    // Out of pages. Next time it opens at the beginning.
                    *at = 0;
                    self.put_down(gaze);
                    info!("closed {book}");
                }
            }
            Aim::Nothing => {
                self.open?;
                self.put_down(gaze);
                info!("put down");
            }
        }
        Some((Fx::Paper, 0.8))
    }

    fn goal(&self) -> Vec3 {
        let corner = |x: f32| {
            let open = self.open.map_or(0, |o| o.book);
            flat::held(open, 1.0).transform_point(Vec3::new(
                x * SPREAD.x * 0.57,
                -SPREAD.y * 0.42,
                0.01,
            ))
        };
        match self.aim {
            _ if self.dark.is_some_and(|t| t < 0.5) => CORD + Vec3::new(0.0, -0.05, 0.05),
            _ if self.dark.is_some() => REST,
            Aim::Cord => CORD + Vec3::new(0.02, 0.01, 0.06),
            Aim::Book(i) => flat::lies(i).translation + Vec3::new(-0.02, 0.08, 0.07),
            Aim::Back => corner(-1.0),
            Aim::On => corner(1.0),
            Aim::Nothing if self.open.is_some() => corner(-1.0),
            Aim::Nothing => REST,
        }
    }
}

fn live(
    mut e: ResMut<Evening>,
    mut keys: ResMut<Keys>,
    mut ears: Option<ResMut<Ears>>,
    shift: Res<Shift>,
    tempo: Res<crate::capture::Tempo>,
    options: Res<Options>,
    look: Res<Look>,
) {
    let dt = tempo.delta;
    e.seconds += dt;
    let mut sounds = Vec::new();
    let clicked = std::mem::take(&mut keys.click);
    // Pictures may be taken with the head turned.
    let looks = gaze(&keys)
        + if options.screenshot.is_some() {
            look.0
        } else {
            Vec2::ZERO
        };
    let now = aim(&e, looks);
    if now != e.aim {
        e.aim = now;
        info!("looking at {now:?}");
    }
    let ready = e.dark.is_none() && e.nod.is_none() && e.turning.is_none();
    if clicked && ready {
        let pages: Vec<usize> = shift
            .sim
            .content()
            .books
            .iter()
            .map(|b| b.pages.len())
            .collect();
        sounds.extend(e.click(&pages, looks));
    }

    if let Some((from, to, t)) = &mut e.nod {
        *t += dt / PICK_UP;
        set_gaze(&mut keys, from.lerp(*to, ease(*t)));
        if *t >= 1.0 {
            e.nod = None;
        }
    }
    if let Some(open) = &mut e.open {
        let way = if open.closing { -1.0 } else { 1.0 };
        open.up = (open.up + way * dt / PICK_UP).clamp(0.0, 1.0);
        if open.closing && open.up <= 0.0 {
            e.open = None;
        }
    }
    if let Some(turning) = &mut e.turning {
        turning.t += dt / TURN_PAGE;
        if turning.t >= 1.0 {
            e.turning = None;
        }
    }

    // The hand goes ahead, and the shoulders go along as far as they have to.
    let share = 1.0 - (-dt * 8.0).exp();
    let goal = e.goal();
    let far = goal - LEFT_SHOULDER;
    let lean = far.normalize_or_zero() * (far.length() - 0.63).max(0.0);
    e.lean = e.lean.lerp(lean, share);
    e.palm = e.palm.lerp(FLAT + goal, share);

    let mut tv = 1.0;
    if let Some(t) = &mut e.dark {
        let before = *t;
        *t += dt;
        // The set goes off a little later, and then it is quiet.
        tv = if *t < 1.8 { 1.0 } else { 0.0 };
        if before < 1.8 && *t >= 1.8 {
            sounds.push((Fx::Switch, 0.6));
        }
        if *t >= NIGHT {
            e.on = false;
            // Nothing pressed on the couch counts at work.
            *keys = Keys::default();
            info!("the evening is over");
        }
    }
    if let Some(ears) = &mut ears {
        ears.evening(tv, &sounds);
    }
}

fn move_head(
    e: Res<Evening>,
    keys: Res<Keys>,
    look: Res<Look>,
    mut camera: Single<&mut Transform, With<Head>>,
) {
    let gaze = gaze(&keys) + look.0;
    let breath = Vec3::Y * 0.004 * (e.seconds * 1.4).sin();
    // Tired, in the end.
    let sink = e.dark.map_or(0.0, |t| ease((t - 0.8) / 2.0));
    let at = FLAT + SEAT_EYE + breath + e.lean * 0.1 + Vec3::new(0.0, -0.06, 0.05) * sink;
    **camera =
        Transform::from_translation(at).with_rotation(layout::look(gaze.x, gaze.y + 0.12 * sink));
}

fn lamps(e: Res<Evening>, mut lamps: ResMut<Lamps>) {
    let lit = if e.dark.is_some() { 0.0 } else { 1.0 };
    let tv = if e.dark.is_some_and(|t| t > 1.8) {
        0.0
    } else {
        flat::shine(e.seconds)
    };
    let nothing = (Vec3::ZERO, 1.0, Vec3::ZERO, 0.0);
    lamps.ambient = Vec3::new(0.02, 0.022, 0.034);
    lamps.lamps = [
        (
            FLAT + flat::SHADE - Vec3::Y * 0.04,
            2.4,
            Vec3::new(3.4, 2.2, 1.05) * lit,
            0.8,
        ),
        (
            FLAT + flat::SCREEN + Vec3::new(0.0, 0.05, 0.3),
            1.3,
            Vec3::new(0.62, 0.95, 1.5) * tv,
            0.4,
        ),
        // The street, through the window.
        (
            FLAT + Vec3::new(1.2, 1.7, -2.1),
            1.6,
            Vec3::new(0.24, 0.2, 0.34),
            0.2,
        ),
        nothing,
        nothing,
        nothing,
    ];
}

fn lens(e: Res<Evening>, mut lens: ResMut<Lens>) {
    lens.bright = ease(e.seconds / 2.0) * e.dark.map_or(1.0, |t| 1.0 - ease((t - 1.6) / 2.0));
    lens.seconds = e.seconds;
    lens.craving = Vec4::ZERO;
}

fn limbs(e: Res<Evening>, mut canvas: ResMut<Canvas>, mut mess: ResMut<crate::stove::Mess>) {
    // The big arm has the evening off.
    let still = 0.002 * (e.seconds * 1.4).sin();
    let at = |x: f32, y: f32, z: f32| FLAT + Vec3::new(x, y + still, z);
    body::right_arm(
        &mut canvas,
        (at(0.54, 0.84, 0.14), at(0.56, 0.68, -0.5)),
        Vec3::new(1.0, -0.2, 0.2),
        Vec3::new(-0.9, 0.0, -0.2),
        0.0,
    );
    let shoulder = FLAT + LEFT_SHOULDER + e.lean;
    let bend = elbow(shoulder, e.palm, 0.33, 0.33, Vec3::new(-0.7, -0.8, 0.1));
    let holding = matches!(e.aim, Aim::Back | Aim::On) || e.dark.is_some_and(|t| t < 0.5);
    body::left_arm(&mut canvas, (shoulder, bend, e.palm), holding, holding);

    // Two knees in work trousers.
    let clay = canvas.of(Stuff::Grain);
    clay.home().paint(rgb(52, 58, 74));
    for (s, z) in [(-1.0f32, 0.0), (1.0, 0.03)] {
        let p = |x: f32, y: f32, d: f32| FLAT + Vec3::new(s * x, y, d + z);
        clay.limb(
            &[
                (p(0.1, 0.52, 0.12), 0.09, 0.085),
                (p(0.13, 0.54, -0.18), 0.082, 0.076),
                (p(0.15, 0.55, -0.36), 0.07, 0.068),
                (p(0.15, 0.5, -0.43), 0.066, 0.064),
                (p(0.15, 0.28, -0.42), 0.058, 0.062),
                (p(0.15, 0.06, -0.38), 0.056, 0.06),
            ],
            8,
        );
    }

    // The books that are up.
    flat::pages_between(&e, &mut canvas);

    // One left burning in the ashtray.
    let tip = FLAT + flat::ASHTRAY + Vec3::new(0.045, 0.05, 0.0);
    canvas.sprite(Stuff::Glow, tip, Vec2::splat(0.008), 0.0, [1.5, 0.5, 0.12]);
    if (e.seconds * 9.0).fract() < 0.3 {
        mess.puff(
            tip,
            Vec3::new(0.0, 0.16, 0.0),
            0.012,
            1.6,
            [0.55, 0.58, 0.66],
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn evening() -> Evening {
        Evening {
            on: true,
            seconds: 0.0,
            open: None,
            spread: vec![0; 3],
            turning: None,
            dark: None,
            aim: Aim::Nothing,
            palm: REST,
            lean: Vec3::ZERO,
            nod: None,
        }
    }

    fn toward(at: Vec3) -> Vec2 {
        let to = at - SEAT_EYE;
        Vec2::new(to.x.atan2(-to.z), (to.y / to.length()).asin())
    }

    #[test]
    fn whatever_matters_can_be_looked_at() {
        let mut e = evening();
        for i in 0..3 {
            assert_eq!(aim(&e, toward(flat::lies(i).translation)), Aim::Book(i));
        }
        assert_eq!(aim(&e, toward(CORD)), Aim::Cord);
        assert_eq!(aim(&e, toward(flat::SHADE)), Aim::Cord);
        assert_eq!(aim(&e, toward(flat::SCREEN)), Aim::Nothing);
        // With one book open, the others are still there to be swapped for it.
        e.pick_up(1, SITTING);
        assert_eq!(aim(&e, READING), Aim::On);
        assert_eq!(aim(&e, READING - Vec2::X * 0.4), Aim::Back);
        for i in [0, 2] {
            assert_eq!(aim(&e, toward(flat::lies(i).translation)), Aim::Book(i));
        }
    }

    #[test]
    fn a_book_is_read_from_end_to_end() {
        let mut e = evening();
        let pages = [8, 4, 4];
        e.aim = Aim::Book(0);
        e.click(&pages, SITTING);
        e.aim = Aim::On;
        for n in 1..4 {
            e.click(&pages, READING);
            assert_eq!(e.spread[0], n);
        }
        e.aim = Aim::Back;
        e.click(&pages, READING);
        assert_eq!(e.spread[0], 2);
        e.aim = Aim::On;
        e.click(&pages, READING);
        e.click(&pages, READING);
        assert!(e.open.is_some_and(|o| o.closing));
    }
}
