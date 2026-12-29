//! One room, rented: where the cook sits the night before. Built far to the side of the kitchen, in
//! metres from the middle of the couch, looking toward -z.

use crate::{
    books,
    canvas::{Canvas, Stuff},
    clay::{Clay, rgb},
    evening::Evening,
    ink::{Paper, Pens, noise},
    paint,
    psx::Psx,
    room::{Builder, Palette, paint_palette, wall},
    shift::{Order, Shift},
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI};
use wok_content::Look;

pub const FLAT: Vec3 = Vec3::new(60.0, 0.0, 0.0);
/// From here on everything is seen from the couch.
pub const SEAT_EYE: Vec3 = Vec3::new(0.0, 1.12, 0.0);
pub const TABLE_TOP: f32 = 0.42;
pub const ASHTRAY: Vec3 = Vec3::new(0.2, TABLE_TOP, -0.99);
pub const SCREEN: Vec3 = Vec3::new(0.06, 0.92, -1.9);
/// The lamp, and the end of the cord that hangs from it.
pub const SHADE: Vec3 = Vec3::new(-0.8, 1.2, -0.86);
pub const CORD: Vec3 = Vec3::new(-0.7, 0.94, -0.78);
/// An open book, held up.
pub const SPREAD: Vec2 = Vec2::new(0.645, 0.43);

/// Where a book lies on the table, face up.
pub fn lies(book: usize) -> Transform {
    let x = 0.31 * (book as f32 - 1.0);
    let askew = [0.12, -0.05, -0.16][book % 3];
    Transform::from_xyz(
        x,
        TABLE_TOP + 0.022,
        -0.72 + 0.02 * (book as f32 * 2.0).sin(),
    )
    .with_rotation(Quat::from_rotation_y(askew) * Quat::from_rotation_x(-FRAC_PI_2))
}

/// The same book on its way to the hands.
pub fn held(book: usize, up: f32) -> Transform {
    let up = up * up * (3.0 - 2.0 * up);
    let turn = Quat::from_rotation_x(-0.09);
    let there = SEAT_EYE + turn * Vec3::new(0.0, 0.0, -0.375);
    let from = lies(book);
    Transform {
        translation: from.translation.lerp(there, up),
        rotation: from.rotation.slerp(turn, up),
        scale: Vec3::splat(0.4 + 0.6 * up),
    }
}

/// How brightly the set shines. It drifts and changes with the picture, but never flickers fast.
pub fn shine(t: f32) -> f32 {
    let scene = [0.75, 1.0, 0.62][scene(t).0];
    scene * (0.9 + 0.1 * (t * 2.3).sin() * (t * 0.9).cos())
}

/// Which scene is on, and how far into it.
fn scene(t: f32) -> (usize, f32) {
    let t = t.rem_euclid(19.0);
    if t < 8.0 {
        (0, t)
    } else if t < 13.0 {
        (1, t - 8.0)
    } else {
        (2, t - 13.0)
    }
}

#[derive(Component)]
struct Lying(usize);

/// The left and the right page of whatever is open.
#[derive(Component)]
struct Page(usize);

#[derive(Component)]
struct Television(Handle<Psx>);

#[derive(Component)]
struct Shade;

pub fn plugin(app: &mut App) {
    app.add_systems(PreStartup, build.after(paint_palette))
        .add_systems(
            Update,
            (books, television, shade)
                .in_set(Order::Show)
                .run_if(crate::evening::is_on),
        );
}

/// Boxes that stand in the light.
fn furniture() -> Vec<(Vec3, Vec3)> {
    let b = |a: [f32; 3], b: [f32; 3]| (Vec3::from(a), Vec3::from(b));
    vec![
        b([-0.55, 0.37, -1.08], [0.55, 0.41, -0.5]),
        b([-0.5, 0.0, -2.4], [0.7, 0.58, -1.95]),
        b([-0.2, 0.6, -2.35], [0.34, 1.12, -1.96]),
        b([0.42, 0.0, -0.47], [0.74, 0.59, 0.5]),
        b([-0.95, 0.0, -0.3], [0.7, 0.4, 0.5]),
    ]
}

#[allow(clippy::too_many_arguments)]
fn build(
    commands: Commands,
    shift: Res<Shift>,
    pens: Res<Pens>,
    palette: Res<Palette>,
    options: Res<crate::options::Options>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<Psx>>,
    mut images: ResMut<Assets<Image>>,
) {
    if !options.is_evening() {
        return;
    }
    let content = shift.sim.content().clone();
    let mut b = Builder {
        commands,
        meshes: &mut meshes,
        materials: &mut materials,
        images: &mut images,
        blocks: furniture(),
        lamps: vec![SHADE, SHADE + Vec3::Y * 0.1, SHADE + Vec3::X * 0.1],
    };
    let here = Transform::from_translation(FLAT);
    let plaster = b.material(paint::plaster());
    let wood = b.material(paint::wood());
    let put = |b: &mut Builder, clay: Clay, material: &Handle<Psx>| {
        let e = b.fix(clay, material);
        b.commands.entity(e).insert(here);
        e
    };

    // --- The room: painted green as high as a brush reaches, like every other one ---
    let (x0, x1, z0, z1, top) = (-1.75, 1.75, -2.4, 0.9, 2.5);
    let green = 1.05;
    let mut c = Clay::new();
    for (corner, u) in [
        (Vec3::new(x0, 0.0, z0), Vec3::X * (x1 - x0)),
        (Vec3::new(x0, 0.0, z1), Vec3::NEG_Z * (z1 - z0)),
        (Vec3::new(x1, 0.0, z0), Vec3::Z * (z1 - z0)),
        (Vec3::new(x1, 0.0, z1), Vec3::NEG_X * (x1 - x0)),
    ] {
        c.paint(rgb(112, 168, 142));
        wall(&mut c, corner, u, Vec3::Y * green, 1.0);
        c.paint(rgb(250, 246, 226));
        wall(
            &mut c,
            corner + Vec3::Y * green,
            u,
            Vec3::Y * (top - green),
            1.0,
        );
    }
    let whole = Rect::new(0.0, 0.0, 3.0, 3.0);
    c.paint(rgb(130, 124, 118));
    c.sheet(
        Vec3::new(x0, 0.0, z1),
        Vec3::X * (x1 - x0),
        Vec3::NEG_Z * (z1 - z0),
        (16, 16),
        whole,
    );
    c.paint(rgb(200, 196, 180));
    c.sheet(
        Vec3::new(x0, top, z0),
        Vec3::X * (x1 - x0),
        Vec3::Z * (z1 - z0),
        (12, 12),
        whole,
    );
    put(&mut b, c, &plaster);

    // --- Wood: the table, the cabinet, the set itself, the door ---
    let mut c = Clay::new();
    let slab = |c: &mut Clay, lo: [f32; 3], hi: [f32; 3]| {
        let (lo, hi) = (Vec3::from(lo), Vec3::from(hi));
        c.block((lo + hi) * 0.5, hi - lo, 1.4);
    };
    slab(&mut c, [-0.55, 0.38, -1.08], [0.55, TABLE_TOP, -0.5]);
    for (x, z) in [(-0.5, -1.03), (0.46, -1.03), (-0.5, -0.59), (0.46, -0.59)] {
        slab(&mut c, [x, 0.0, z], [x + 0.04, 0.38, z + 0.04]);
    }
    slab(&mut c, [-0.55, 0.0, -2.39], [0.75, 0.58, -1.93]);
    c.paint([0.45; 3]);
    slab(&mut c, [0.095, 0.06, -1.928], [0.105, 0.52, -1.925]);
    c.paint([0.8, 0.62, 0.5]);
    slab(&mut c, [-0.24, 0.6, -2.36], [0.44, 1.14, -1.93]);
    c.paint([0.7; 3]);
    slab(&mut c, [1.7, 0.0, -1.3], [1.745, 2.0, -0.45]);
    put(&mut b, c, &wood);

    // --- Everything else, painted at the corners ---
    let mut c = Clay::new();
    let couch = rgb(120, 62, 48);
    c.paint(couch);
    slab(&mut c, [-0.95, 0.0, -0.28], [0.72, 0.4, 0.5]);
    slab(&mut c, [-0.95, 0.4, 0.28], [0.72, 0.95, 0.55]);
    slab(&mut c, [0.4, 0.0, -0.49], [0.76, 0.6, 0.5]);
    slab(&mut c, [-1.12, 0.0, -0.36], [-0.92, 0.58, 0.5]);
    // The front of the set, its knobs, its feet and its rabbit's ears.
    c.paint(rgb(40, 38, 38));
    slab(&mut c, [-0.2, 0.65, -1.928], [0.32, 1.1, -1.918]);
    c.paint(rgb(170, 166, 150));
    for y in [1.02, 0.93] {
        c.ball(
            Vec3::new(0.385, y, -1.92),
            Vec3::new(0.022, 0.022, 0.014),
            7,
        );
    }
    for i in 0..5 {
        let y = 0.7 + 0.025 * i as f32;
        slab(&mut c, [0.35, y, -1.928], [0.42, y + 0.01, -1.922]);
    }
    for s in [-1.0f32, 1.0] {
        let foot = Vec3::new(0.1, 1.17, -2.15);
        let tip = foot + Vec3::new(0.24 * s, 0.42, 0.0);
        c.limb(&[(foot, 0.005, 0.005), (tip, 0.003, 0.003)], 4);
    }
    // A cloth on top, crocheted by somebody's mother.
    c.paint(rgb(226, 220, 204));
    slab(&mut c, [-0.17, 1.14, -2.34], [0.37, 1.147, -1.925]);
    for i in 0..6 {
        let x = -0.17 + 0.09 * i as f32;
        let a = c.vertex(Vec3::new(x, 1.145, -1.922), Vec3::Z, Vec2::ZERO);
        let d = c.vertex(Vec3::new(x + 0.09, 1.145, -1.922), Vec3::Z, Vec2::X);
        let e = c.vertex(Vec3::new(x + 0.045, 1.095, -1.916), Vec3::Z, Vec2::Y);
        c.triangle(a, d, e);
    }
    // A thermos, an enamel mug, an ashtray.
    let stand = |c: &mut Clay, at: Vec3| {
        c.at(Transform::from_translation(at).compute_affine());
    };
    stand(&mut c, Vec3::new(0.58, 0.58, -2.12));
    c.paint(rgb(190, 44, 52)).lathe(
        &[(0.07, 0.0), (0.075, 0.03), (0.075, 0.24), (0.045, 0.31)],
        10,
    );
    c.paint(rgb(196, 192, 180))
        .lathe(&[(0.045, 0.31), (0.04, 0.37), (0.0, 0.38)], 10);
    stand(&mut c, Vec3::new(-0.28, TABLE_TOP, -0.99));
    c.paint(rgb(226, 226, 216)).lathe(
        &[
            (0.0, 0.004),
            (0.042, 0.004),
            (0.045, 0.085),
            (0.04, 0.085),
            (0.038, 0.06),
        ],
        10,
    );
    c.paint(rgb(96, 60, 24))
        .lathe(&[(0.039, 0.066), (0.0, 0.066)], 10);
    stand(&mut c, ASHTRAY);
    c.paint(rgb(70, 90, 96)).lathe(
        &[
            (0.0, 0.006),
            (0.05, 0.006),
            (0.062, 0.034),
            (0.055, 0.034),
            (0.045, 0.012),
        ],
        10,
    );
    for i in 0..8 {
        let a = i as f32 * 0.93;
        let at = ASHTRAY + Vec3::new(a.sin() * 0.026, 0.02, a.cos() * 0.026);
        let lean = Quat::from_euler(EulerRot::YXZ, a * 2.0, 1.2, 0.0);
        c.at(Transform::from_translation(at)
            .with_rotation(lean)
            .compute_affine());
        c.paint(rgb(206, 140, 70))
            .lathe(&[(0.0045, -0.012), (0.0045, 0.008), (0.0, 0.008)], 5);
    }
    c.home().paint(rgb(236, 232, 220));
    let lit = ASHTRAY + Vec3::new(0.045, 0.05, 0.0);
    c.limb(
        &[
            (lit, 0.0042, 0.0042),
            (lit + Vec3::new(-0.05, -0.028, 0.01), 0.0042, 0.0042),
        ],
        6,
    );
    // The stem of the lamp, and its cord.
    c.paint(rgb(120, 96, 54));
    stand(&mut c, Vec3::new(SHADE.x, 0.0, SHADE.z));
    c.lathe(
        &[(0.13, 0.0), (0.12, 0.025), (0.012, 0.04), (0.012, 1.12)],
        9,
    );
    c.home().paint(rgb(214, 206, 180));
    c.limb(
        &[(CORD + Vec3::Y * 0.2, 0.002, 0.002), (CORD, 0.002, 0.002)],
        4,
    );
    c.ball(CORD, Vec3::new(0.011, 0.016, 0.011), 6);
    put(&mut b, c, &palette.grain);

    // The shade lets some of it through.
    let mut c = Clay::new();
    c.at(Transform::from_translation(SHADE).compute_affine())
        .paint(rgb(232, 186, 112));
    c.lathe(&[(0.17, -0.1), (0.1, 0.12)], 12);
    let mesh = b.meshes.add(c.mesh());
    b.commands.spawn((
        Shade,
        Mesh3d(mesh),
        MeshMaterial3d(palette.glow.clone()),
        here,
    ));

    // --- On the wall ---
    let front = |x: f32, y: f32| Transform::from_xyz(x, y, z0 + 0.012);
    let (e, _) = b.hang(paint::night(), 0.72, front(1.18, 1.55));
    b.commands.entity(e).insert(here);
    let days = paint::calendar(
        &pens,
        content.text("wall_month"),
        content.text("wall_date"),
        content.text("news_day"),
    );
    let (e, _) = b.hang(days, 0.34, front(-0.62, 1.62));
    b.commands.entity(e).insert(here);

    // --- The set is on ---
    let screen = Psx::new(b.images.add(drama(0.0).image())).glowing(1.0);
    let screen = b.materials.add(screen);
    let mut c = Clay::new();
    c.picture(SCREEN + Vec3::new(0.0, -0.045, -0.012), 0.48, 0.39);
    let mesh = b.meshes.add(c.mesh());
    b.commands.spawn((
        Television(screen.clone()),
        Mesh3d(mesh),
        MeshMaterial3d(screen),
        here,
    ));

    // --- The books ---
    for (i, book) in content.books.iter().enumerate() {
        let (w, h, thick, edge) = match book.look {
            Look::Primer => (0.19, 0.253, 0.022, [38, 104, 112]),
            Look::Cookbook => (0.19, 0.253, 0.03, [178, 52, 36]),
            Look::Newspaper => (0.225, 0.3, 0.008, [190, 186, 172]),
        };
        let place = here * lies(i);
        let mut c = Clay::new();
        c.paint(rgb(222, 214, 190)).block(
            Vec3::new(0.0, 0.0, -thick * 0.5),
            Vec3::new(w * 0.94, h * 0.94, thick * 0.8),
            4.0,
        );
        c.paint(rgb(edge[0], edge[1], edge[2])).block(
            Vec3::new(-w * 0.49, 0.0, -thick * 0.5),
            Vec3::new(w * 0.03, h, thick),
            4.0,
        );
        let mesh = b.meshes.add(c.mesh());
        b.commands.spawn((
            Lying(i),
            Mesh3d(mesh),
            MeshMaterial3d(palette.grain.clone()),
            place,
        ));
        let picture = b.images.add(books::cover(&pens, &content, book).image());
        let m = b.materials.add(Psx::new(picture).glowing(0.1).steady());
        let mut c = Clay::new();
        c.picture(Vec3::Z * 0.004, w, h);
        let mesh = b.meshes.add(c.mesh());
        b.commands
            .spawn((Lying(i), Mesh3d(mesh), MeshMaterial3d(m), place));
    }
    for side in 0..2 {
        let mut c = Clay::new();
        let s = side as f32 * 2.0 - 1.0;
        c.picture(Vec3::X * s * SPREAD.x * 0.25, SPREAD.x * 0.5, SPREAD.y);
        let mesh = b.meshes.add(c.mesh());
        let blank = b.images.add(paint::grain().image());
        let m = b.materials.add(Psx::new(blank).glowing(0.55).steady());
        b.commands.spawn((
            Page(side),
            Mesh3d(mesh),
            MeshMaterial3d(m),
            here,
            Visibility::Hidden,
        ));
    }
}

/// The pages lie a little open, like a very shallow roof.
fn leaf(side: usize) -> Quat {
    Quat::from_rotation_y(if side == 0 { 0.06 } else { -0.06 })
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn books(
    e: Res<Evening>,
    shift: Res<Shift>,
    pens: Res<Pens>,
    mut lying: Query<(&Lying, &mut Visibility), Without<Page>>,
    mut pages: Query<(&Page, &mut Transform, &mut Visibility, &MeshMaterial3d<Psx>)>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<Psx>>,
    mut shown: Local<[Option<(usize, usize)>; 2]>,
) {
    let open = e.open;
    for (book, mut seen) in &mut lying {
        *seen = if open.is_some_and(|o| o.book == book.0) {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }
    for (page, mut at, mut seen, material) in &mut pages {
        let Some(open) = open else {
            *seen = Visibility::Hidden;
            continue;
        };
        *seen = Visibility::Inherited;
        let book = Transform::from_translation(FLAT) * held(open.book, open.up);
        *at = book * Transform::from_rotation(leaf(page.0));
        // Whatever the turning leaf still covers keeps its old face until the leaf has passed.
        let covered = e.turning.is_some_and(|t| {
            let lands = usize::from(!t.forward);
            page.0 == lands && t.t < 0.8
        });
        let now = (open.book, e.spread[open.book] * 2 + page.0);
        let changed_book = shown[page.0].is_none_or(|(b, _)| b != open.book);
        if shown[page.0] != Some(now) && (!covered || changed_book) {
            shown[page.0] = Some(now);
            let content = shift.sim.content();
            let (paper, _) = books::page(&pens, content, &content.books[now.0], now.1);
            if let Some(mut m) = materials.get_mut(&material.0) {
                let old = std::mem::replace(&mut m.picture, images.add(paper.image()));
                images.remove(&old);
            }
        }
    }
}

/// The leaf that is being turned, and the cover behind the pages.
pub fn pages_between(e: &Evening, canvas: &mut Canvas) {
    let Some(open) = e.open else { return };
    let book = Transform::from_translation(FLAT) * held(open.book, open.up);
    let clay = canvas.of(Stuff::Grain);
    clay.at(book.compute_affine()).paint(rgb(120, 104, 84));
    clay.block(
        Vec3::new(0.0, 0.0, -0.032),
        Vec3::new(SPREAD.x + 0.012, SPREAD.y + 0.012, 0.006),
        1.0,
    );
    if let Some(turning) = e.turning {
        let t = turning.t.clamp(0.0, 1.0);
        let t = if turning.forward { t } else { 1.0 - t };
        let place = book * Transform::from_rotation(Quat::from_rotation_y(-0.05 - t * (PI - 0.1)));
        clay.at(place.compute_affine()).paint(rgb(222, 214, 192));
        clay.sheet(
            Vec3::new(0.0, -SPREAD.y * 0.5, 0.004),
            Vec3::X * SPREAD.x * 0.5,
            Vec3::Y * SPREAD.y,
            (4, 4),
            Rect::new(0.0, 0.0, 1.0, 1.0),
        );
    }
    clay.home();
}

fn shade(
    e: Res<Evening>,
    mut shades: Query<&mut MeshMaterial3d<Psx>, With<Shade>>,
    palette: Res<Palette>,
) {
    if e.dark.is_some() {
        for mut m in &mut shades {
            if m.0 != palette.grain {
                m.0 = palette.grain.clone();
            }
        }
    }
}

/// Eight pictures a second are plenty for this set.
fn television(
    e: Res<Evening>,
    set: Query<&Television>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<Psx>>,
    mut last: Local<i32>,
) {
    let now = (e.seconds * 8.0) as i32;
    if now == *last {
        return;
    }
    *last = now;
    for tv in &set {
        let Some(mut m) = materials.get_mut(&tv.0) else {
            continue;
        };
        let paper = if e.dark.is_some_and(|t| t > 1.8) {
            Paper::new(64, 48, [8, 10, 10])
        } else {
            drama(e.seconds)
        };
        let old = std::mem::replace(&mut m.picture, images.add(paper.image()));
        images.remove(&old);
    }
}

/// Tonight's serial: rain, an alley, somebody with an umbrella, a door that opens.
fn drama(t: f32) -> Paper {
    let (which, s) = scene(t);
    let mut p = Paper::new(64, 48, [38, 52, 74]);
    let dark = [14, 18, 28];
    let person = |p: &mut Paper, x: f32, foot: f32, size: f32| {
        p.disc(x, foot - size * 0.45, size * 0.17, size * 0.45, dark, 1.0);
        p.disc(x, foot - size * 0.95, size * 0.12, size * 0.13, dark, 1.0);
        p.disc(
            x,
            foot - size * 1.12,
            size * 0.5,
            size * 0.2,
            [96, 34, 40],
            1.0,
        );
        p.rect(
            (x - size * 0.5) as i32,
            (foot - size * 1.1) as i32,
            size as i32,
            (size * 0.16) as i32,
            [38, 52, 74],
        );
        p.line(
            Vec2::new(x, foot - size * 1.25),
            Vec2::new(x, foot - size * 0.6),
            1.0,
            dark,
        );
    };
    match which {
        0 => {
            // Down the alley, away from the lamp.
            for (x, w) in [(0, 18), (46, 18)] {
                p.rect(x, 0, w, 40, [22, 30, 44]);
            }
            p.rect(0, 38, 64, 10, [54, 66, 84]);
            p.disc(20.0, 12.0, 6.0, 6.0, [170, 160, 110], 0.5);
            p.disc(20.0, 12.0, 2.5, 2.5, [250, 236, 180], 1.0);
            person(&mut p, 30.0 + 1.3 * s, 42.0, 13.0 + 1.6 * s);
        }
        1 => {
            // A face at a lit window.
            p.rect(10, 6, 44, 34, [206, 170, 96]);
            p.rect(31, 6, 2, 34, [60, 40, 26]);
            p.rect(10, 22, 44, 2, [60, 40, 26]);
            p.disc(24.0 + s * 0.4, 27.0, 5.5, 7.0, [60, 40, 34], 1.0);
            p.disc(24.0 + s * 0.4, 43.0, 11.0, 10.0, [60, 40, 34], 1.0);
            p.rect(0, 40, 64, 8, [30, 40, 58]);
        }
        _ => {
            // At the door. Nobody says anything for a long time.
            p.rect(0, 40, 64, 8, [26, 34, 48]);
            p.rect(38, 8, 16, 32, [150, 116, 62]);
            person(&mut p, 22.0, 45.0, 27.0);
        }
    }
    // Rain, and the lines of the tube.
    let step = (t * 8.0).floor();
    for i in 0..26u32 {
        let x = crate::ink::hash(i, 3, 401) * 64.0;
        let y = (crate::ink::hash(i, 4, 401) * 48.0 + step * 11.0) % 48.0;
        p.line(
            Vec2::new(x, y),
            Vec2::new(x - 1.0, y + 4.0),
            0.7,
            [150, 170, 196],
        );
    }
    for y in 0..48i32 {
        let snow = noise(y as f32 / 3.0, step * 0.37, 402, 40.0);
        for x in 0..64i32 {
            if y % 2 == 0 {
                p.dab(x, y, [0, 0, 0], 0.22);
            }
            if snow > 0.86 {
                p.dab(x, y, [200, 210, 220], 0.25);
            }
        }
    }
    p
}
