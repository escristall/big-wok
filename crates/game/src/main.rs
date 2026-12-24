mod capture;
mod ink;
mod options;
mod psx;
use bevy::prelude::*;
fn main() -> AppExit {
    let options = options::Options::read();
    let mut app = App::new();
    capture::add_default_plugins(&mut app, &options);
    app.insert_resource(options)
        .add_plugins((psx::plugin, capture::plugin))
        .add_systems(Startup, proof.after(psx::setup))
        .run()
}
fn proof(
    mut c: Commands,
    mut m: ResMut<Assets<Mesh>>,
    mut mt: ResMut<Assets<psx::Psx>>,
    mut im: ResMut<Assets<Image>>,
    mut l: ResMut<psx::Lamps>,
    mut h: Single<&mut Transform, With<psx::Head>>,
) {
    let pens = ink::Pens::new();
    let mut p = ink::Paper::new(256, 64, [230, 225, 200]);
    p.write(&pens.hand, "番茄炒蛋", 8.0, 2.0, 60.0, [20, 30, 120]);
    let i = im.add(p.image());
    let mut cube: Mesh = Cuboid::new(1.0, 0.25, 1.0).into();
    let n = cube.count_vertices();
    cube.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0f32; 4]; n]);
    c.spawn((
        Mesh3d(m.add(cube)),
        MeshMaterial3d(mt.add(psx::Psx::new(i))),
        Transform::from_rotation(Quat::from_rotation_y(0.4)),
    ));
    l.ambient = Vec3::splat(0.1);
    l.lamps[0] = (Vec3::new(1.0, 1.5, 1.5), 0.5, Vec3::new(2.0, 1.7, 1.2), 0.0);
    **h = Transform::from_xyz(0.0, 0.5, 1.4).looking_at(Vec3::ZERO, Vec3::Y);
}
