//! The kitchen itself: everything that never moves, and the writing on it.

use crate::{
    clay::{Clay, rgb, scale},
    ink::{Paper, Pens},
    layout::*,
    paint,
    psx::Psx,
    shift::{Order, Shift},
};
use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;
use wok_perception::Break;

/// Materials that more than one part of the game uses.
#[derive(Resource)]
pub struct Palette {
    pub grain: Handle<Psx>,
    pub glow: Handle<Psx>,
    pub smoke: Handle<Psx>,
    pub fire: Handle<Psx>,
    pub arm: Handle<Psx>,
    pub skin: Handle<Psx>,
    pub sleeve: Handle<Psx>,
    pub iron: Handle<Psx>,
}

#[derive(Component)]
struct Bricks(Handle<Psx>);

#[derive(Component)]
struct ClockHand {
    /// Turns in twelve hours.
    turns: f32,
}

#[derive(Component)]
pub struct Door;

/// Ends of the fluorescent tube, for shade.
const TUBE: [Vec3; 3] = [
    Vec3::new(-0.45, 2.32, 0.0),
    Vec3::new(0.05, 2.32, 0.0),
    Vec3::new(0.55, 2.32, 0.0),
];
pub const TUBE_MIDDLE: Vec3 = TUBE[1];

pub fn plugin(app: &mut App) {
    app.add_systems(PreStartup, (paint_palette, build).chain())
        .add_systems(Update, (tell_time, misread, wall_up).in_set(Order::Show));
}

pub fn paint_palette(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<Psx>>,
) {
    commands.insert_resource(Pens::new());
    let grain = images.add(paint::grain().image());
    let puff = images.add(paint::puff().image());
    let flame = images.add(paint::flame().image());
    let mut of = |paper: Paper| Psx::new(images.add(paper.image()));
    let arm = of(paint::arm());
    let skin = of(paint::skin());
    let iron = of(paint::iron());
    let sleeve = of(paint::sleeve([70, 86, 120], [34, 40, 66]));
    commands.insert_resource(Palette {
        grain: materials.add(Psx::new(grain.clone())),
        glow: materials.add(Psx::new(grain).glowing(1.0)),
        smoke: materials.add(Psx::new(puff).glowing(0.45).blended(AlphaMode::Blend)),
        fire: materials.add(Psx::new(flame).glowing(1.0).blended(AlphaMode::Add)),
        arm: materials.add(arm),
        skin: materials.add(skin),
        sleeve: materials.add(sleeve),
        iron: materials.add(iron),
    });
}

/// Boxes that stand in the light.
fn furniture() -> Vec<(Vec3, Vec3)> {
    let b = |a: [f32; 3], b: [f32; 3]| (Vec3::from(a), Vec3::from(b));
    vec![
        b([-1.45, 0.0, -0.98], [-0.14, 0.855, -0.05]),
        b([-0.12, 0.0, -0.98], [0.42, 0.855, -0.2]),
        b([0.44, 0.0, -0.98], [1.45, 0.855, -0.32]),
        b([-1.16, 0.86, -0.97], [-0.34, 1.0, -0.74]),
        b([-0.26, 2.08, -0.97], [0.62, 2.3, -0.42]),
        b([1.02, 0.0, -0.1], [1.4, 1.1, 0.28]),
        b([1.2, 0.0, 0.8], [1.6, 0.98, 1.8]),
        b([-1.44, 0.0, 0.7], [-1.0, 1.7, 1.6]),
    ]
}

pub struct Builder<'w, 's, 'a> {
    pub commands: Commands<'w, 's>,
    pub meshes: &'a mut Assets<Mesh>,
    pub materials: &'a mut Assets<Psx>,
    pub images: &'a mut Assets<Image>,
    /// What stands in the light, and where the light comes from.
    pub blocks: Vec<(Vec3, Vec3)>,
    pub lamps: Vec<Vec3>,
}

impl Builder<'_, '_, '_> {
    pub fn material(&mut self, paper: Paper) -> Handle<Psx> {
        self.materials.add(Psx::new(self.images.add(paper.image())))
    }

    /// Something fixed: shaded once, for good.
    pub fn fix(&mut self, mut clay: Clay, material: &Handle<Psx>) -> Entity {
        clay.shade(&self.lamps, &self.blocks);
        self.commands
            .spawn((
                Mesh3d(self.meshes.add(clay.mesh())),
                MeshMaterial3d(material.clone()),
            ))
            .id()
    }

    /// A sheet with writing on it, facing +z before it is placed.
    pub fn hang(&mut self, paper: Paper, width: f32, place: Transform) -> (Entity, Handle<Psx>) {
        let height = width * paper.h as f32 / paper.w as f32;
        let picture = self.images.add(paper.image());
        // Slides less than other things, so that it can be read.
        let mut m = Psx::new(picture).blended(AlphaMode::Mask(0.5));
        m.look.style.y = 0.0;
        let m = self.materials.add(m);
        let mut clay = Clay::new();
        clay.at(place.compute_affine())
            .picture(Vec3::ZERO, width, height);
        (self.fix(clay, &m), m)
    }
}

/// A wall as a sheet, with its texture running on in metres.
pub fn wall(clay: &mut Clay, corner: Vec3, u: Vec3, v: Vec3, per_metre: f32) {
    let (lu, lv) = (u.length(), v.length());
    let cells = ((lu / 0.16).ceil() as u32, (lv / 0.16).ceil() as u32);
    // From the floor and the corner of the room, so that neighbours meet.
    let start = Vec2::new(corner.dot(u.normalize()), corner.y) * per_metre;
    let uv = Rect {
        min: start,
        max: start + Vec2::new(lu, lv) * per_metre,
    };
    clay.sheet(corner, u, v, cells, uv);
}

fn build(
    commands: Commands,
    shift: Res<Shift>,
    pens: Res<Pens>,
    palette: Res<Palette>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<Psx>>,
    mut images: ResMut<Assets<Image>>,
) {
    let content = shift.sim.content().clone();
    let mut b = Builder {
        commands,
        meshes: &mut meshes,
        materials: &mut materials,
        images: &mut images,
        blocks: furniture(),
        lamps: TUBE.to_vec(),
    };
    let tiles = b.material(paint::tiles());
    let floor = b.material(paint::floor());
    let plaster = b.material(paint::plaster());
    let steel = b.material(paint::steel());
    let wood = b.material(paint::wood());

    // --- The box ---
    let per = 1.25;
    let (x0, x1) = (-SIDE_X, SIDE_X);
    let (lo, hi) = (HATCH_MIN, HATCH_MAX);
    let up = |h: f32| Vec3::Y * h;
    let mut c = Clay::new();
    let front = |c: &mut Clay, x: f32, y: f32, w: f32, h: f32| {
        wall(c, Vec3::new(x, y, WALL_Z), Vec3::X * w, up(h), per);
    };
    front(&mut c, x0, 0.0, lo.x - x0, CEILING);
    front(&mut c, lo.x, 0.0, hi.x - lo.x, lo.y);
    front(&mut c, lo.x, hi.y, hi.x - lo.x, CEILING - hi.y);
    front(&mut c, hi.x, 0.0, x1 - hi.x, CEILING);
    let depth = BACK_Z - WALL_Z;
    wall(
        &mut c,
        Vec3::new(x0, 0.0, BACK_Z),
        Vec3::NEG_Z * depth,
        up(1.6),
        per,
    );
    // The right wall has an opening onto the till.
    let right = |c: &mut Clay, z0: f32, z1: f32, y: f32, h: f32| {
        wall(c, Vec3::new(x1, y, z0), Vec3::Z * (z1 - z0), up(h), per);
    };
    right(&mut c, WALL_Z, 0.85, 0.0, CEILING);
    right(&mut c, 0.85, 1.75, 0.0, 0.96);
    right(&mut c, 0.85, 1.75, 2.05, CEILING - 2.05);
    right(&mut c, 1.75, BACK_Z, 0.0, CEILING);
    b.fix(c, &tiles);

    let mut c = Clay::new();
    wall(
        &mut c,
        Vec3::new(x0, 1.6, BACK_Z),
        Vec3::NEG_Z * depth,
        up(CEILING - 1.6),
        1.0,
    );
    // The back wall, with a doorway.
    let back = |c: &mut Clay, a: f32, z: f32, y: f32, h: f32| {
        wall(c, Vec3::new(a, y, BACK_Z), Vec3::X * (z - a), up(h), 1.0);
    };
    back(&mut c, x0, -0.9, 0.0, CEILING);
    back(&mut c, -0.9, -0.05, 2.0, CEILING - 2.0);
    back(&mut c, -0.05, x1, 0.0, CEILING);
    c.paint(scale([1.0; 3], 0.6));
    wall(
        &mut c,
        Vec3::new(x0, CEILING, WALL_Z),
        Vec3::Z * depth,
        Vec3::X * (x1 - x0),
        1.0,
    );
    b.fix(c, &plaster);

    let mut c = Clay::new();
    let uv = Rect::new(0.0, 0.0, 5.0, 5.4);
    c.sheet(
        Vec3::new(x0, 0.0, BACK_Z),
        Vec3::X * (x1 - x0),
        Vec3::NEG_Z * depth,
        (14, 16),
        uv,
    );
    b.fix(c, &floor);

    // Beyond: the yard, the dining room behind the hatch, and the same room beside the till.
    let mut c = Clay::new();
    c.paint(rgb(120, 112, 96));
    wall(
        &mut c,
        Vec3::new(-2.6, 0.0, 5.2),
        Vec3::X * 4.4,
        up(3.0),
        1.0,
    );
    c.sheet(
        Vec3::new(-2.6, 0.0, 5.2),
        Vec3::X * 4.4,
        Vec3::NEG_Z * 3.1,
        (8, 6),
        uv,
    );
    wall(
        &mut c,
        Vec3::new(-1.9, 0.0, 5.2),
        Vec3::NEG_Z * 3.1,
        up(3.0),
        1.0,
    );
    wall(
        &mut c,
        Vec3::new(1.0, 0.0, 2.1),
        Vec3::Z * 3.1,
        up(3.0),
        1.0,
    );
    c.paint(rgb(214, 150, 104));
    wall(
        &mut c,
        Vec3::new(-2.6, 0.0, -3.2),
        Vec3::X * 7.2,
        up(2.6),
        1.0,
    );
    wall(
        &mut c,
        Vec3::new(4.6, 0.0, -3.2),
        Vec3::Z * 6.0,
        up(2.6),
        1.0,
    );
    c.sheet(
        Vec3::new(-2.6, 0.0, -1.0),
        Vec3::X * 7.2,
        Vec3::NEG_Z * 2.2,
        (10, 4),
        uv,
    );
    c.sheet(
        Vec3::new(1.5, 0.0, 2.8),
        Vec3::X * 3.1,
        Vec3::NEG_Z * 6.0,
        (6, 10),
        uv,
    );
    b.fix(c, &plaster);
    let mut c = Clay::new();
    // Round tables with stools, waiting.
    for (x, z) in [
        (-0.9, -2.5),
        (0.6, -2.6),
        (3.0, -1.6),
        (3.2, 0.7),
        (3.0, 2.0),
    ] {
        c.at(Transform::from_xyz(x, 0.0, z).compute_affine());
        c.paint(rgb(150, 70, 50))
            .lathe(&[(0.0, 0.76), (0.42, 0.76), (0.42, 0.72), (0.05, 0.7)], 9);
        c.lathe(&[(0.05, 0.0), (0.05, 0.7)], 5);
        for a in [0.4f32, 2.0, 3.6, 5.2] {
            let (s, co) = a.sin_cos();
            c.at(Transform::from_xyz(x + s * 0.6, 0.0, z + co * 0.6).compute_affine());
            c.lathe(
                &[
                    (0.1, 0.0),
                    (0.05, 0.4),
                    (0.13, 0.42),
                    (0.13, 0.45),
                    (0.0, 0.45),
                ],
                7,
            );
        }
    }
    b.fix(c, &wood);

    // --- Steel ---
    let mut c = Clay::new();
    let tex = 1.6;
    let mut slab = |lo: [f32; 3], hi: [f32; 3]| {
        let (lo, hi) = (Vec3::from(lo), Vec3::from(hi));
        c.block((lo + hi) * 0.5, hi - lo, tex);
    };
    slab([-1.45, 0.82, -0.97], [-0.14, TOP, -0.03]);
    slab([0.44, 0.82, -0.97], [1.45, TOP, -0.3]);
    slab([-1.42, 0.0, -0.97], [-0.17, 0.82, -0.08]);
    slab([0.47, 0.0, -0.97], [1.42, 0.82, -0.36]);
    // The step under the back row of the rack.
    slab([-1.16, TOP, -0.97], [-0.34, TOP + 0.15, -0.74]);
    // The sill and frame of the hatch.
    slab(
        [lo.x - 0.04, lo.y - 0.03, WALL_Z - 0.3],
        [hi.x + 0.04, lo.y, WALL_Z + 0.13],
    );
    slab(
        [lo.x - 0.04, lo.y, WALL_Z - 0.1],
        [lo.x, hi.y, WALL_Z + 0.02],
    );
    slab(
        [hi.x, lo.y, WALL_Z - 0.1],
        [hi.x + 0.04, hi.y, WALL_Z + 0.02],
    );
    slab(
        [lo.x - 0.04, hi.y, WALL_Z - 0.1],
        [hi.x + 0.04, hi.y + 0.04, WALL_Z + 0.02],
    );
    // The hood, and its pipe.
    slab([-0.26, 2.08, -0.97], [0.62, 2.14, -0.42]);
    slab([-0.12, 2.14, -0.97], [0.48, 2.3, -0.56]);
    slab([0.05, 2.3, -0.9], [0.3, 2.45, -0.65]);
    for i in 0..8 {
        let base = rack(i);
        c.home();
        // An open tub: four sides.
        let (w, h, d) = (TUB.x * 0.47, TUB.y, TUB.z * 0.48);
        for (x, z, sx, sz) in [
            (0.0, d, w * 2.0, 0.006),
            (0.0, -d, w * 2.0, 0.006),
            (w, 0.0, 0.006, d * 2.0),
            (-w, 0.0, 0.006, d * 2.0),
        ] {
            c.block(base + Vec3::new(x, h * 0.5, z), Vec3::new(sx, h, sz), tex);
        }
    }
    // The lamp: a dented steel gutter with a tube under it.
    c.block(Vec3::new(0.05, 2.38, 0.0), Vec3::new(1.3, 0.05, 0.12), tex);
    b.fix(c, &steel);
    let mut c = Clay::new();
    c.paint([1.3, 1.5, 1.25]).block(
        Vec3::new(0.05, 2.34, 0.0),
        Vec3::new(1.2, 0.028, 0.028),
        1.0,
    );
    b.commands.spawn((
        Mesh3d(b.meshes.add(c.mesh())),
        MeshMaterial3d(palette.glow.clone()),
        Tube,
    ));

    // --- The stove ---
    let mut c = Clay::new();
    c.block(Vec3::new(0.15, 0.4, -0.59), Vec3::new(0.54, 0.8, 0.76), 1.5);
    // Its top is four strips around a hole, and the hole is a pot of fire.
    let hole = 0.17;
    for (lo, hi) in [
        ([-0.13, -0.98], [0.43, BURNER.z - hole]),
        ([-0.13, BURNER.z + hole], [0.43, -0.2]),
        ([-0.13, BURNER.z - hole], [BURNER.x - hole, BURNER.z + hole]),
        ([BURNER.x + hole, BURNER.z - hole], [0.43, BURNER.z + hole]),
    ] {
        let (lo, hi) = (Vec2::from(lo), Vec2::from(hi));
        let (mid, size) = ((lo + hi) * 0.5, hi - lo);
        c.block(
            Vec3::new(mid.x, TOP - 0.03, mid.y),
            Vec3::new(size.x, 0.06, size.y),
            1.5,
        );
    }
    c.at(Transform::from_xyz(BURNER.x, 0.0, BURNER.z).compute_affine());
    c.lathe(
        &[
            (0.185, TOP + 0.03),
            (0.17, TOP + 0.03),
            (0.13, TOP - 0.06),
            (0.0, TOP - 0.07),
        ],
        14,
    );
    c.lathe(&[(0.2, TOP), (0.185, TOP + 0.03)], 14);
    // The ring the gas comes out of.
    c.lathe(
        &[
            (0.09, TOP - 0.05),
            (0.09, TOP - 0.01),
            (0.05, TOP - 0.01),
            (0.05, TOP - 0.05),
        ],
        12,
    );
    c.home();
    // Lever at the knee.
    c.block(Vec3::new(0.3, 0.62, -0.17), Vec3::new(0.03, 0.2, 0.03), 1.0);
    c.block(
        Vec3::new(0.3, 0.52, -0.14),
        Vec3::new(0.09, 0.09, 0.02),
        1.0,
    );
    b.fix(c, &palette.iron);

    // --- Things, painted at the corners ---
    let mut c = Clay::new();
    for (i, what) in content.ingredients.iter().enumerate() {
        let base = rack(i as u8);
        let (r, g, bl) = what.raw;
        c.home().paint(scale(rgb(r, g, bl), 0.75));
        c.ball(
            base + Vec3::new(0.0, 0.075, 0.0),
            Vec3::new(0.09, 0.042, 0.092),
            8,
        );
        crate::stove::heap(
            &mut c,
            what,
            base + Vec3::new(0.0, 0.1, 0.0),
            0.075,
            26,
            i as u32,
        );
    }
    // Pots: oil, salt, soy sauce.
    let pots = [
        ([60, 44, 26], [206, 150, 40]),
        ([222, 220, 210], [240, 240, 236]),
        ([40, 24, 20], [34, 16, 10]),
    ];
    for (i, (body, inside)) in pots.into_iter().enumerate() {
        let at = pot(i as u8) - Vec3::Y * 0.06;
        c.at(Transform::from_translation(at).compute_affine());
        c.paint(rgb(body[0], body[1], body[2]));
        if i == 2 {
            c.lathe(
                &[
                    (0.045, 0.0),
                    (0.05, 0.02),
                    (0.05, 0.14),
                    (0.018, 0.19),
                    (0.018, 0.24),
                    (0.0, 0.24),
                ],
                8,
            );
        } else {
            c.lathe(
                &[
                    (0.05, 0.0),
                    (0.062, 0.05),
                    (0.06, 0.12),
                    (0.052, 0.12),
                    (0.05, 0.1),
                ],
                9,
            );
            c.paint(rgb(inside[0], inside[1], inside[2]))
                .lathe(&[(0.052, 0.1), (0.0, 0.105)], 9);
        }
    }
    // Clean plates.
    c.paint(rgb(214, 214, 204));
    for i in 0..9 {
        let lean = (i as f32 * 2.4).sin() * 0.004;
        c.at(
            Transform::from_translation(PLATES + Vec3::new(lean, 0.012 * i as f32, lean))
                .compute_affine(),
        );
        c.lathe(
            &[
                (0.05, 0.0),
                (0.095, 0.012),
                (0.1, 0.018),
                (0.09, 0.016),
                (0.0, 0.008),
            ],
            12,
        );
    }
    // The spike.
    c.at(Transform::from_translation(SPIKE).compute_affine())
        .paint(rgb(70, 60, 50));
    c.lathe(&[(0.04, 0.0), (0.035, 0.016), (0.0, 0.018)], 9);
    c.paint(rgb(190, 190, 196))
        .lathe(&[(0.0035, 0.016), (0.0035, 0.14), (0.0, 0.16)], 4);
    // An ashtray that was once a tin.
    c.at(Transform::from_translation(ASHTRAY).compute_affine())
        .paint(rgb(150, 60, 40));
    c.lathe(
        &[(0.04, 0.0), (0.045, 0.035), (0.041, 0.035), (0.038, 0.012)],
        10,
    );
    c.paint(rgb(110, 106, 100))
        .lathe(&[(0.038, 0.014), (0.0, 0.02)], 8);
    for i in 0..7 {
        let a = i as f32 * 0.93;
        let at = ASHTRAY + Vec3::new(a.sin() * 0.022, 0.024, a.cos() * 0.022);
        let lean = Quat::from_euler(EulerRot::YXZ, a * 2.0, 1.2, 0.0);
        c.at(Transform::from_translation(at)
            .with_rotation(lean)
            .compute_affine());
        c.paint(rgb(206, 140, 70))
            .lathe(&[(0.0045, -0.012), (0.0045, 0.008), (0.0, 0.008)], 5);
    }
    // The gas cylinder.
    c.at(Transform::from_xyz(1.2, 0.0, 0.08).compute_affine())
        .paint(rgb(112, 118, 116));
    c.lathe(
        &[
            (0.0, 0.02),
            (0.15, 0.04),
            (0.165, 0.1),
            (0.165, 0.78),
            (0.13, 0.9),
            (0.05, 0.95),
            (0.05, 1.0),
            (0.0, 1.02),
        ],
        11,
    );
    c.paint(rgb(150, 50, 40))
        .lathe(&[(0.02, 1.0), (0.05, 1.04), (0.02, 1.07), (0.0, 1.07)], 7);
    c.home().paint(rgb(60, 30, 26));
    c.limb(
        &[
            (Vec3::new(1.2, 1.03, 0.04), 0.012, 0.012),
            (Vec3::new(1.05, 0.9, -0.05), 0.012, 0.012),
            (Vec3::new(0.85, 0.35, -0.2), 0.012, 0.012),
            (Vec3::new(0.5, 0.2, -0.28), 0.012, 0.012),
            (Vec3::new(0.3, 0.4, -0.2), 0.012, 0.012),
        ],
        5,
    );
    // Sacks and crates along the left wall.
    c.paint(rgb(172, 156, 120));
    c.ball(Vec3::new(-1.2, 0.26, 0.98), Vec3::new(0.24, 0.3, 0.26), 9);
    c.ball(Vec3::new(-1.16, 0.22, 1.42), Vec3::new(0.24, 0.26, 0.24), 9);
    c.ball(Vec3::new(-1.22, 0.72, 1.16), Vec3::new(0.22, 0.22, 0.3), 9);
    // The mop, resting.
    c.paint(rgb(120, 90, 56));
    c.limb(
        &[
            (Vec3::new(-1.3, 0.1, 0.45), 0.013, 0.013),
            (Vec3::new(-1.42, 1.5, 0.4), 0.013, 0.013),
        ],
        5,
    );
    c.paint(rgb(110, 104, 96))
        .ball(Vec3::new(-1.29, 0.08, 0.45), Vec3::new(0.12, 0.09, 0.12), 7);
    // Cooked-on drips down the wall behind the stove, and a cloth that gave up.
    c.paint(rgb(148, 142, 128));
    c.block(
        Vec3::new(0.37, TOP + 0.012, -0.27),
        Vec3::new(0.1, 0.02, 0.09),
        3.0,
    );
    b.fix(c, &palette.grain);

    // --- The till ---
    let mut c = Clay::new();
    c.block(Vec3::new(1.4, 0.93, 1.3), Vec3::new(0.5, 0.06, 1.0), 1.0);
    c.block(Vec3::new(1.46, 0.45, 1.3), Vec3::new(0.3, 0.9, 0.96), 1.0);
    c.block(Vec3::new(1.52, 1.04, 0.98), Vec3::new(0.2, 0.16, 0.24), 2.0);
    b.fix(c, &wood);

    // --- Writing ---
    let text = |id: &str| content.text(id).to_owned();
    let lie = Psx::new(b.images.add(paint::label(&pens, &text("smoke")).image()));
    let lie = b.materials.add(lie);
    let labels = content.ingredients.iter().enumerate().map(|(i, what)| {
        let at = rack(i as u8) + Vec3::new(0.0, 0.05, TUB.z * 0.48 + 0.006);
        let place = Transform::from_translation(at).with_rotation(Quat::from_rotation_x(-0.18));
        (what.label.clone(), 0.172, place)
    });
    let pots = ["oil", "salt", "soy"]
        .into_iter()
        .enumerate()
        .map(|(i, id)| {
            let at = pot(i as u8) + Vec3::new(0.0, 0.0, 0.068);
            (
                id.to_owned(),
                if i == 2 { 0.1 } else { 0.11 },
                Transform::from_translation(at),
            )
        });
    for (id, width, place) in labels.chain(pots).collect::<Vec<_>>() {
        let (e, truth) = b.hang(paint::label(&pens, &text(&id)), width, place);
        let lie = lie.clone();
        b.commands.entity(e).insert(Label { truth, lie });
    }
    let front = |x: f32, y: f32| Transform::from_xyz(x, y, WALL_Z + 0.008);
    b.hang(paint::recipes(&pens, &content), 0.7, front(0.16, 1.4));
    b.hang(paint::menu(&pens, &content), 0.56, front(1.0, 1.42));
    let red = [178, 40, 34];
    let cream = [226, 220, 200];
    let white = [214, 214, 204];
    b.hang(
        paint::sign(&pens, &[&text("sign_hatch")], cream, red),
        0.32,
        front(-0.73, 1.94),
    );
    b.hang(
        paint::sign(&pens, &[&text("sign_no_smoking")], white, red),
        0.42,
        front(1.0, 1.93),
    );
    let right = |y: f32, z: f32| {
        Transform::from_xyz(SIDE_X - 0.01, y, z).with_rotation(Quat::from_rotation_y(-FRAC_PI_2))
    };
    b.hang(
        paint::sign(&pens, &[&text("sign_till")], cream, red),
        0.4,
        right(2.2, 1.3),
    );
    b.hang(
        paint::sign(
            &pens,
            &[&text("sign_no_credit")],
            [236, 226, 180],
            [30, 30, 40],
        ),
        0.42,
        Transform::from_xyz(1.14, 0.7, 1.3).with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
    );
    let gas = Transform::from_xyz(1.2, 0.0, 0.08)
        * Transform::from_rotation(Quat::from_rotation_y(-1.1))
        * Transform::from_xyz(0.0, 0.55, 0.168);
    b.hang(
        paint::sign(&pens, &[&text("sign_gas")], [112, 118, 116], red),
        0.2,
        gas,
    );

    // The pack: never empty, whatever the cook believes.
    let lying = Transform::from_translation(PACK + Vec3::Y * 0.012)
        .with_rotation(Quat::from_rotation_y(0.35) * Quat::from_rotation_x(-FRAC_PI_2));
    b.hang(
        paint::packet(&pens, &text("brand"), &text("smoke")),
        0.058,
        lying,
    );
    let mut c = Clay::new();
    c.at(lying.compute_affine()).paint(rgb(32, 58, 96));
    c.block(
        Vec3::new(0.0, 0.0, -0.0115),
        Vec3::new(0.057, 0.086, 0.021),
        4.0,
    );
    b.fix(c, &palette.grain);

    // The clock.
    let clock = Vec3::new(0.16, 1.9, WALL_Z + 0.02);
    b.hang(paint::clock(), 0.27, Transform::from_translation(clock));
    for (turns, length, width) in [(1.0, 0.055, 0.013), (12.0, 0.085, 0.008)] {
        let mut c = Clay::new();
        c.paint(rgb(24, 20, 20));
        c.block(
            Vec3::new(0.0, length * 0.42, 0.004),
            Vec3::new(width, length * 1.2, 0.004),
            1.0,
        );
        b.commands.spawn((
            ClockHand { turns },
            Mesh3d(b.meshes.add(c.mesh())),
            MeshMaterial3d(palette.grain.clone()),
            Transform::from_translation(clock + Vec3::Z * (0.004 + 0.0004 * turns)),
        ));
    }

    // The door to the yard. It opens inward.
    let mut c = Clay::new();
    c.block(Vec3::new(0.425, 1.0, 0.0), Vec3::new(0.85, 2.0, 0.04), 1.0);
    let door = b
        .commands
        .spawn((
            Door,
            Mesh3d(b.meshes.add(c.mesh())),
            MeshMaterial3d(wood),
            Transform::from_xyz(-0.9, 0.0, BACK_Z),
        ))
        .id();
    let notice = paint::sign(
        &pens,
        &[&text("sign_kitchen"), &text("sign_keep_out")],
        white,
        red,
    );
    let red_paper = paint::fortune(&pens, &text("sign_fortune"));
    for (paper, width, y) in [(notice, 0.5, 1.28), (red_paper, 0.42, 1.68)] {
        let (e, _) = b.hang(paper, width, Transform::from_xyz(0.425, y, 0.028));
        b.commands.entity(e).insert(ChildOf(door));
    }

    // Bricks, for when there is no hatch.
    let m = Psx::new(b.images.add(paint::bricks().image())).blended(AlphaMode::Blend);
    let m = b.materials.add(m);
    let mut c = Clay::new();
    let size = hi - lo + Vec2::splat(0.1);
    let corner = (lo - Vec2::splat(0.05)).extend(WALL_Z + 0.1);
    c.sheet(
        corner,
        Vec3::X * size.x,
        up(size.y),
        (6, 4),
        Rect::new(0.0, 0.0, 1.3, 1.2),
    );
    b.commands.spawn((
        Bricks(m.clone()),
        Mesh3d(b.meshes.add(c.mesh())),
        MeshMaterial3d(m),
        Visibility::Hidden,
    ));
}

/// A label that craving can make say something else.
#[derive(Component)]
struct Label {
    truth: Handle<Psx>,
    lie: Handle<Psx>,
}

/// The glass of the lamp, so that it can go dark.
#[derive(Component)]
pub struct Tube;

fn tell_time(shift: Res<Shift>, mut hands: Query<(&ClockHand, &mut Transform)>) {
    let (from, to) = shift.sim.content().day.clock;
    let hours = from + (to - from) * shift.mind.clock(&shift.sim);
    for (hand, mut t) in &mut hands {
        t.rotation = Quat::from_rotation_z(-hours / 12.0 * hand.turns * std::f32::consts::TAU);
    }
}

fn misread(
    shift: Res<Shift>,
    mut labels: Query<(&Label, &mut MeshMaterial3d<Psx>)>,
    mut was: Local<bool>,
) {
    let now = matches!(shift.mind.breaking(), Some((Break::AllLabels, h)) if h > 0.5);
    if now != *was {
        *was = now;
        for (label, mut m) in &mut labels {
            m.0 = if now {
                label.lie.clone()
            } else {
                label.truth.clone()
            };
        }
    }
}

fn wall_up(
    shift: Res<Shift>,
    mut bricks: Single<(&Bricks, &mut Visibility)>,
    mut materials: ResMut<Assets<Psx>>,
) {
    let hold = match shift.mind.breaking() {
        Some((Break::BrickHatch, h)) => h,
        _ => 0.0,
    };
    *bricks.1 = if hold > 0.0 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    if let Some(mut m) = materials.get_mut(&bricks.0.0) {
        m.look.tint.w = hold;
    }
}
