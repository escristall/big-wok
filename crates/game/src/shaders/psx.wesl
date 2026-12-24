// The look of the kitchen: vertices snap to a coarse grid, textures slide a little, and light
// is worked out at the corners of triangles only.
import bevy_pbr::render::mesh_functions::{get_world_from_local, mesh_position_local_to_world, mesh_normal_local_to_world};
import bevy_pbr::render::view_transformations::position_world_to_clip;

const LAMPS: u32 = 6;

struct Look {
    tint: vec4<f32>,
    // Unlit share, texture warp (0..1), grid width, grid height.
    style: vec4<f32>,
    // Texture offset, seconds, darkness of the far distance.
    motion: vec4<f32>,
    ambient: vec4<f32>,
    // Position, and how fast it falls off.
    lamp_at: array<vec4<f32>, LAMPS>,
    // Color, and how much of it the painted shade blocks.
    lamp_color: array<vec4<f32>, LAMPS>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> look: Look;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var picture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var picture_sampler: sampler;

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    // Paint, and in alpha how much of the ceiling light arrives.
    @location(3) color: vec4<f32>,
};

struct Corner {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    // The same times w, and w. Dividing them again undoes the perspective correction.
    @location(1) warped: vec3<f32>,
    @location(2) color: vec3<f32>,
};

@vertex
fn vertex(v: Vertex) -> Corner {
    let world = mesh_position_local_to_world(get_world_from_local(v.instance_index), vec4<f32>(v.position, 1.0));
    let normal = mesh_normal_local_to_world(v.normal, v.instance_index);
    var light = look.ambient.rgb * (0.75 + 0.25 * normal.y);
    for (var i = 0u; i < LAMPS; i++) {
        let to = look.lamp_at[i].xyz - world.xyz;
        let d2 = dot(to, to);
        let facing = 0.2 + 0.8 * max(dot(normal, to) / sqrt(d2 + 0.0001), 0.0);
        let open = mix(1.0, v.color.a, look.lamp_color[i].a);
        light += look.lamp_color[i].rgb * facing * open / (1.0 + d2 * look.lamp_at[i].w);
    }
    light = mix(light, vec3<f32>(1.0), look.style.x);

    var out: Corner;
    var clip = position_world_to_clip(world.xyz);
    if (clip.w > 0.02 && look.style.z > 0.0) {
        let grid = look.style.zw * 0.5;
        let snapped = floor(clip.xy / clip.w * grid + 0.5) / grid;
        clip = vec4<f32>(snapped * clip.w, clip.z, clip.w);
    }
    out.clip = clip;
    out.uv = v.uv + look.motion.xy;
    let w = max(clip.w, 0.05);
    out.warped = vec3<f32>(out.uv * w, w);
    let far = exp(-max(clip.w - 1.5, 0.0) * look.motion.w);
    out.color = v.color.rgb * look.tint.rgb * light * mix(far, 1.0, look.style.x);
    return out;
}

@fragment
fn fragment(in: Corner) -> @location(0) vec4<f32> {
    let uv = mix(in.uv, in.warped.xy / in.warped.z, look.style.y);
    var texel = textureSample(picture, picture_sampler, uv);
    if (look.style.y == 0.0) {
        // Something to be read: look at every texel under this pixel, or thin strokes vanish.
        let u = dpdx(uv) * 0.3;
        let v = dpdy(uv) * 0.3;
        var sum = texel;
        for (var i = 0; i < 9; i++) {
            if (i != 4) {
                let at = uv + u * f32(i % 3 - 1) + v * f32(i / 3 - 1);
                sum += textureSampleLevel(picture, picture_sampler, at, 0.0);
            }
        }
        texel = sum / 9.0;
    }
    let alpha = texel.a * look.tint.a;
    if (alpha < 0.05) {
        discard;
    }
    return vec4<f32>(texel.rgb * in.color, alpha);
}
