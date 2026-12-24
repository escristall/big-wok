//! Meshes made of numbers. Everything in the kitchen is built from these few shapes.

use bevy::{
    asset::RenderAssetUsages,
    math::Affine3A,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use std::f32::consts::TAU;

/// A mesh being built. Colors are painted on corners; `open` says how much of the ceiling
/// light arrives, and is worked out at the end for things that never move.
#[derive(Default, Clone)]
pub struct Clay {
    at: Vec<[f32; 3]>,
    normal: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    color: Vec<[f32; 4]>,
    index: Vec<u32>,
    place: Affine3A,
    paint: [f32; 3],
}

/// A color as painters name it, for the renderer.
pub fn rgb(r: u8, g: u8, b: u8) -> [f32; 3] {
    let c = Color::srgb_u8(r, g, b).to_linear();
    [c.red, c.green, c.blue]
}

pub fn scale(c: [f32; 3], by: f32) -> [f32; 3] {
    c.map(|v| v * by)
}

pub fn blend(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

impl Clay {
    pub fn new() -> Self {
        Self {
            place: Affine3A::IDENTITY,
            paint: [1.0; 3],
            ..default()
        }
    }

    /// Everything after this is put here.
    pub fn at(&mut self, place: impl Into<Affine3A>) -> &mut Self {
        self.place = place.into();
        self
    }

    pub fn home(&mut self) -> &mut Self {
        self.place = Affine3A::IDENTITY;
        self
    }

    /// Everything after this has this color.
    pub fn paint(&mut self, color: [f32; 3]) -> &mut Self {
        self.paint = color;
        self
    }

    pub fn vertex(&mut self, at: Vec3, normal: Vec3, uv: Vec2) -> u32 {
        let world = self.place.transform_point3(at);
        let normal = self.place.transform_vector3(normal).normalize_or_zero();
        let [r, g, b] = self.paint;
        self.at.push(world.into());
        self.normal.push(normal.into());
        self.uv.push(uv.into());
        self.color.push([r, g, b, 1.0]);
        self.at.len() as u32 - 1
    }

    pub fn triangle(&mut self, a: u32, b: u32, c: u32) {
        self.index.extend([a, b, c]);
    }

    /// A flat sheet from `corner` along `u` and `v`, in `cells` pieces, so that light can pool
    /// on it and its texture does not slide too far. `uv` is the texture at the far corner.
    pub fn sheet(
        &mut self,
        corner: Vec3,
        u: Vec3,
        v: Vec3,
        cells: (u32, u32),
        uv: Rect,
    ) -> &mut Self {
        let normal = u.cross(v).normalize_or_zero();
        let first = self.at.len() as u32;
        let (nu, nv) = (cells.0.max(1), cells.1.max(1));
        for j in 0..=nv {
            for i in 0..=nu {
                let (s, t) = (i as f32 / nu as f32, j as f32 / nv as f32);
                let tex = Vec2::new(uv.min.x.lerp(uv.max.x, s), uv.max.y.lerp(uv.min.y, t));
                self.vertex(corner + u * s + v * t, normal, tex);
            }
        }
        for j in 0..nv {
            for i in 0..nu {
                let a = first + j * (nu + 1) + i;
                let (b, c, d) = (a + 1, a + nu + 1, a + nu + 2);
                self.index.extend([a, b, d, a, d, c]);
            }
        }
        self
    }

    /// A picture, upright, facing +z, centered.
    pub fn picture(&mut self, center: Vec3, width: f32, height: f32) -> &mut Self {
        let corner = center - Vec3::new(width, height, 0.0) * 0.5;
        let whole = Rect::new(0.0, 0.0, 1.0, 1.0);
        self.sheet(corner, Vec3::X * width, Vec3::Y * height, (3, 3), whole)
    }

    /// A box. The texture repeats `tex` times per metre.
    pub fn block(&mut self, center: Vec3, size: Vec3, tex: f32) -> &mut Self {
        let h = size * 0.5;
        let cell = |l: f32| ((l / 0.22).ceil() as u32).clamp(1, 12);
        for (n, u, v) in [
            (Vec3::Z, Vec3::X, Vec3::Y),
            (Vec3::NEG_Z, Vec3::NEG_X, Vec3::Y),
            (Vec3::X, Vec3::NEG_Z, Vec3::Y),
            (Vec3::NEG_X, Vec3::Z, Vec3::Y),
            (Vec3::Y, Vec3::X, Vec3::NEG_Z),
            (Vec3::NEG_Y, Vec3::X, Vec3::Z),
        ] {
            let (lu, lv) = ((u * size).length(), (v * size).length());
            let corner = center + n * h - u * lu * 0.5 - v * lv * 0.5;
            let uv = Rect::new(0.0, 0.0, lu * tex, lv * tex);
            self.sheet(corner, u * lu, v * lv, (cell(lu), cell(lv)), uv);
        }
        self
    }

    /// Something turned on a lathe around y: a list of radius and height, from one end to the
    /// other. Going up, the outside faces out.
    pub fn lathe(&mut self, profile: &[(f32, f32)], sides: u32) -> &mut Self {
        let first = self.at.len() as u32;
        for (k, &(r, y)) in profile.iter().enumerate() {
            let before = profile[k.saturating_sub(1)];
            let after = profile[(k + 1).min(profile.len() - 1)];
            let slope = Vec2::new(after.1 - before.1, before.0 - after.0).normalize_or_zero();
            for i in 0..=sides {
                let a = i as f32 / sides as f32 * TAU;
                let (s, c) = a.sin_cos();
                let normal = Vec3::new(c * slope.x, slope.y, s * slope.x);
                let uv = Vec2::new(
                    i as f32 / sides as f32 * 2.0,
                    k as f32 / profile.len() as f32,
                );
                self.vertex(Vec3::new(c * r, y, s * r), normal, uv);
            }
        }
        self.stitch(first, profile.len() as u32, sides);
        self
    }

    /// Joins rings of `sides + 1` corners.
    fn stitch(&mut self, first: u32, rings: u32, sides: u32) {
        for k in 0..rings - 1 {
            for i in 0..sides {
                let a = first + k * (sides + 1) + i;
                let (b, c, d) = (a + 1, a + sides + 1, a + sides + 2);
                self.index.extend([a, c, d, a, d, b]);
            }
        }
    }

    /// A limb: rings around a line, each with a center, a width and a depth. Rounded off by
    /// making the first and last rings small.
    pub fn limb(&mut self, rings: &[(Vec3, f32, f32)], sides: u32) -> &mut Self {
        let first = self.at.len() as u32;
        let mut side = Vec3::X;
        for (k, &(c, w, d)) in rings.iter().enumerate() {
            let before = rings[k.saturating_sub(1)].0;
            let after = rings[(k + 1).min(rings.len() - 1)].0;
            let along = (after - before).normalize_or(Vec3::Y);
            side = (side - along * side.dot(along)).normalize_or(along.any_orthonormal_vector());
            let up = side.cross(along);
            for i in 0..=sides {
                let a = i as f32 / sides as f32 * TAU;
                let out = side * a.cos() * w + up * a.sin() * d;
                let uv = Vec2::new(i as f32 / sides as f32, k as f32 / (rings.len() - 1) as f32);
                self.vertex(c + out, out.normalize_or(along), uv);
            }
        }
        self.stitch(first, rings.len() as u32, sides);
        self
    }

    pub fn ball(&mut self, center: Vec3, size: Vec3, sides: u32) -> &mut Self {
        let rings = (sides / 2).max(3);
        let first = self.at.len() as u32;
        for k in 0..=rings {
            let (r, y) = (k as f32 / rings as f32 * TAU * 0.5).sin_cos();
            for i in 0..=sides {
                let (s, c) = (i as f32 / sides as f32 * TAU).sin_cos();
                let n = Vec3::new(c * r, -y, s * r);
                let uv = Vec2::new(i as f32 / sides as f32, k as f32 / rings as f32);
                self.vertex(center + n * size, (n / size).normalize_or_zero(), uv);
            }
        }
        self.stitch(first, rings + 1, sides);
        self
    }

    /// Works out which corners the light at `lamps` reaches past `blocks`.
    pub fn shade(&mut self, lamps: &[Vec3], blocks: &[(Vec3, Vec3)]) {
        for (i, at) in self.at.iter().enumerate() {
            let normal = Vec3::from(self.normal[i]);
            let from = Vec3::from(*at) + normal * 0.012;
            let clear = lamps.iter().filter(|lamp| {
                let to = **lamp - from;
                !blocks.iter().any(|(lo, hi)| crosses(from, to, *lo, *hi))
            });
            self.color[i][3] = 0.12 + 0.88 * clear.count() as f32 / lamps.len() as f32;
        }
    }

    pub fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.at)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normal)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uv)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.color)
        .with_inserted_indices(Indices::U32(self.index))
    }

    pub fn is_empty(&self) -> bool {
        self.index.is_empty()
    }
}

/// Does a line from `from`, as far as `to` goes, pass through this box?
fn crosses(from: Vec3, to: Vec3, lo: Vec3, hi: Vec3) -> bool {
    let (mut near, mut far) = (0.0f32, 1.0f32);
    for k in 0..3 {
        if to[k].abs() < 1e-6 {
            if from[k] < lo[k] || from[k] > hi[k] {
                return false;
            }
        } else {
            let (a, b) = ((lo[k] - from[k]) / to[k], (hi[k] - from[k]) / to[k]);
            near = near.max(a.min(b));
            far = far.min(a.max(b));
        }
    }
    near < far
}

/// An empty mesh of the kind this renderer draws, to be filled in later.
pub fn nothing() -> Mesh {
    let mut clay = Clay::new();
    // One triangle of no size: an empty buffer is an error on some platforms.
    let v = clay.vertex(Vec3::ZERO, Vec3::Y, Vec2::ZERO);
    clay.triangle(v, v, v);
    clay.mesh()
}
