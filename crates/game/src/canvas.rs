//! Everything that moves is modelled afresh each frame, into a handful of meshes. At this
//! level of detail that costs less than keeping hundreds of parts in step.

use crate::{
    clay::{Clay, nothing},
    psx::Head,
    room::Palette,
    shift::Order,
};
use bevy::{camera::visibility::NoFrustumCulling, prelude::*};

/// One mesh for each material.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Stuff {
    /// Colored by its corners.
    Grain,
    Glow,
    Smoke,
    Fire,
    Arm,
    Skin,
    Sleeve,
    Iron,
}

const ALL: [Stuff; 8] = [
    Stuff::Grain,
    Stuff::Glow,
    Stuff::Smoke,
    Stuff::Fire,
    Stuff::Arm,
    Stuff::Skin,
    Stuff::Sleeve,
    Stuff::Iron,
];

#[derive(Resource)]
pub struct Canvas {
    clay: [Clay; 8],
    /// Sideways and up as the head sees it, for things that always face it.
    pub side: Vec3,
    pub up: Vec3,
}

impl Canvas {
    pub fn of(&mut self, stuff: Stuff) -> &mut Clay {
        &mut self.clay[stuff as usize]
    }

    /// A sprite facing the head.
    pub fn sprite(&mut self, stuff: Stuff, at: Vec3, size: Vec2, turn: f32, color: [f32; 3]) {
        let (s, c) = turn.sin_cos();
        let u = (self.side * c + self.up * s) * size.x;
        let v = (self.up * c - self.side * s) * size.y;
        let clay = self.of(stuff);
        clay.home().paint(color);
        let whole = Rect::new(0.0, 0.0, 1.0, 1.0);
        clay.sheet(at - (u + v) * 0.5, u, v, (1, 1), whole);
    }
}

#[derive(Component)]
struct Layer(Stuff);

/// The canvas is cleared, painted on by everybody, and shown.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Painting {
    Clear,
    Paint,
    Hang,
}

pub fn plugin(app: &mut App) {
    app.insert_resource(Canvas {
        clay: std::array::from_fn(|_| Clay::new()),
        side: Vec3::X,
        up: Vec3::Y,
    })
    .configure_sets(
        Update,
        (Painting::Clear, Painting::Paint, Painting::Hang)
            .chain()
            .in_set(Order::Show),
    )
    .add_systems(Startup, setup)
    .add_systems(
        Update,
        (clear.in_set(Painting::Clear), hang.in_set(Painting::Hang)),
    );
}

fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, palette: Res<Palette>) {
    for stuff in ALL {
        let material = match stuff {
            Stuff::Grain => &palette.grain,
            Stuff::Glow => &palette.glow,
            Stuff::Smoke => &palette.smoke,
            Stuff::Fire => &palette.fire,
            Stuff::Arm => &palette.arm,
            Stuff::Skin => &palette.skin,
            Stuff::Sleeve => &palette.sleeve,
            Stuff::Iron => &palette.iron,
        };
        commands.spawn((
            Layer(stuff),
            Mesh3d(meshes.add(nothing())),
            MeshMaterial3d(material.clone()),
            NoFrustumCulling,
        ));
    }
}

fn clear(mut canvas: ResMut<Canvas>, head: Single<&Transform, With<Head>>) {
    for clay in &mut canvas.clay {
        *clay = Clay::new();
    }
    canvas.side = head.rotation * Vec3::X;
    canvas.up = head.rotation * Vec3::Y;
}

fn hang(
    mut canvas: ResMut<Canvas>,
    layers: Query<(&Layer, &Mesh3d)>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    for (layer, mesh) in &layers {
        let clay = std::mem::take(canvas.of(layer.0));
        let new = if clay.is_empty() {
            nothing()
        } else {
            clay.mesh()
        };
        if let Some(mut mesh) = meshes.get_mut(&mesh.0) {
            *mesh = new;
        }
    }
}
