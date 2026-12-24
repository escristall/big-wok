//! The tickets: written once, unless the cook's eyes say otherwise.

use crate::{
    body::Hands,
    canvas::Painting,
    clay::Clay,
    ink::Pens,
    layout::{self, SPIKE},
    paint::{self, TicketText},
    psx::{Head, Psx},
    shift::Shift,
};
use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;
use wok_sim::{Place, TicketPlace};

const WIDTH: f32 = 0.105;

#[derive(Component)]
struct Slip(usize);

#[derive(Resource)]
struct Sheet(Handle<Mesh>);

pub fn plugin(app: &mut App) {
    app.add_systems(
        Startup,
        |mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>| {
            let mut c = Clay::new();
            let height = WIDTH * paint::TICKET.1 as f32 / paint::TICKET.0 as f32;
            c.picture(Vec3::ZERO, WIDTH, height);
            commands.insert_resource(Sheet(meshes.add(c.mesh())));
        },
    )
    .add_systems(Update, (write, lay).chain().in_set(Painting::Hang));
}

/// Makes a slip for each new ticket, and rewrites them all while the characters will not stay put.
#[allow(clippy::too_many_arguments)]
fn write(
    mut commands: Commands,
    shift: Res<Shift>,
    pens: Res<Pens>,
    sheet: Res<Sheet>,
    slips: Query<(Entity, &Slip, &MeshMaterial3d<Psx>)>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<Psx>>,
    mut state: Local<(u32, u32)>,
) {
    let reading = shift.mind.reading();
    if state.0 != shift.day {
        for (e, ..) in &slips {
            commands.entity(e).despawn();
        }
        *state = (shift.day, reading);
        return;
    }
    let content = shift.sim.content();
    let pool: Vec<char> = content
        .ingredients
        .iter()
        .flat_map(|i| content.text(&i.label).chars())
        .collect();
    let page = |n: usize| {
        let t = &shift.sim.tickets[n];
        let salt = n as u64;
        let see = |text: &str, salt: u64| shift.mind.read(text, &pool, salt);
        let dish = see(content.text(&content.dishes[t.dish].name), salt);
        let table = content.text(&format!("table_{}", t.table));
        let text = TicketText {
            head: content.text("ticket_head"),
            table,
            dish: &dish,
            plates: t.plates,
            note: t.note.map(|n| content.text(paint::note_string(n))),
        };
        paint::ticket(&pens, &text, n as u32).image()
    };
    for n in slips.iter().len()..shift.sim.tickets.len() {
        let m = Psx::new(images.add(page(n)))
            .glowing(0.12)
            .blended(AlphaMode::Mask(0.5))
            .steady();
        commands.spawn((
            Slip(n),
            Mesh3d(sheet.0.clone()),
            MeshMaterial3d(materials.add(m)),
            Transform::default(),
            Visibility::Hidden,
        ));
    }
    if state.1 != reading {
        state.1 = reading;
        for (_, slip, material) in &slips {
            if let Some(mut m) = materials.get_mut(&material.0) {
                m.picture = images.add(page(slip.0));
            }
        }
    }
}

fn lay(
    shift: Res<Shift>,
    hands: Res<Hands>,
    head: Single<&Transform, (With<Head>, Without<Slip>)>,
    mut slips: Query<(&Slip, &mut Transform, &mut Visibility)>,
) {
    let sim = &shift.sim;
    let place = |p: TicketPlace| {
        let mut all: Vec<usize> = (0..sim.tickets.len())
            .filter(|n| sim.tickets[*n].place == p)
            .collect();
        all.sort_by_key(|n| sim.tickets[*n].laid);
        all
    };
    let (hatch, counter, spiked) = (
        place(TicketPlace::Hatch),
        place(TicketPlace::Counter),
        place(TicketPlace::Spiked),
    );
    let nth = |list: &[usize], n: usize| list.iter().position(|x| *x == n).unwrap_or(0);
    for (slip, mut at, mut seen) in &mut slips {
        let Some(ticket) = sim.tickets.get(slip.0) else {
            continue;
        };
        let n = slip.0;
        let askew = 0.16 * (n as f32 * 2.7).sin();
        *seen = Visibility::Inherited;
        *at = match ticket.place {
            TicketPlace::Hatch => {
                // Propped up against the frame, so that it can be seen from the stove.
                Transform::from_translation(layout::on_hatch(nth(&hatch, n)))
                    .with_rotation(Quat::from_rotation_z(askew) * Quat::from_rotation_x(-0.35))
            }
            TicketPlace::Counter => Transform::from_translation(layout::laid(nth(&counter, n)))
                .with_rotation(
                    Quat::from_rotation_y(askew) * Quat::from_rotation_x(-FRAC_PI_2 + 0.12),
                ),
            TicketPlace::Spiked => {
                let up = 0.03 + 0.006 * nth(&spiked, n) as f32;
                Transform::from_translation(SPIKE + Vec3::Y * up.min(0.14)).with_rotation(
                    Quat::from_rotation_y(n as f32 * 1.3) * Quat::from_rotation_x(-FRAC_PI_2 + 0.1),
                )
            }
            TicketPlace::Hand => {
                // Up to the face, or loosely at the side.
                let hand = &sim.hand;
                let raised = match (hand.from == Place::Face, hand.to == Place::Face) {
                    (true, true) => 1.0,
                    (false, true) => hand.travel,
                    (true, false) => 1.0 - hand.travel,
                    _ => 0.0,
                };
                let low = Transform::from_translation(hands.left + Vec3::new(0.02, 0.05, -0.05))
                    .with_rotation(Quat::from_rotation_x(-0.7) * Quat::from_rotation_z(0.1));
                let sway = 0.01 * (shift.seconds * 1.3).sin();
                let high = hands.left + head.rotation * Vec3::new(0.062, 0.075, 0.004);
                let facing = head.rotation * Quat::from_rotation_z(0.03 + sway);
                Transform::from_translation(low.translation.lerp(high, raised))
                    .with_rotation(low.rotation.slerp(facing, raised))
            }
            TicketPlace::Lost => {
                *seen = Visibility::Hidden;
                *at
            }
        };
    }
}
