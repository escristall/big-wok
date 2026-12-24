// The small picture blown up: few colors, ordered dither, and whatever craving does to it.
import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;

struct Screen {
    // Width and height of the small picture, seconds, darkness of the whole.
    size: vec4<f32>,
    // Swimming, color drift, doubled picture, closing in from the edges.
    craving: vec4<f32>,
    // Steps per color channel, dither strength, unused, unused.
    print: vec4<f32>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> screen: Screen;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var picture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var picture_sampler: sampler;

fn bayer(p: vec2<u32>) -> f32 {
    let x = p.x & 3u;
    let y = p.y & 3u;
    let a = x ^ y;
    let v = ((a & 1u) << 3u) | ((y & 1u) << 2u) | (a & 2u) | ((y & 2u) >> 1u);
    return (f32(v) + 0.5) / 16.0 - 0.5;
}

fn look(uv: vec2<f32>) -> vec3<f32> {
    let texel = (floor(uv * screen.size.xy) + 0.5) / screen.size.xy;
    return textureSampleLevel(picture, picture_sampler, clamp(texel, vec2<f32>(0.001), vec2<f32>(0.999)), 0.0).rgb;
}

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    let t = screen.size.z;
    let cell = floor(mesh.uv * screen.size.xy);
    var uv = (cell + 0.5) / screen.size.xy;
    let mid = uv - 0.5;

    let swim = screen.craving.x;
    uv += swim * vec2<f32>(
        sin(uv.y * 9.0 + t * 1.3) * 0.010 + sin(uv.y * 23.0 - t * 0.9) * 0.004,
        sin(uv.x * 7.0 - t * 1.1) * 0.012,
    );
    let split = screen.craving.y * 0.010 * vec2<f32>(cos(t * 0.7), sin(t * 0.5));
    var c = vec3<f32>(look(uv + split).r, look(uv).g, look(uv - split).b);
    let ghost = screen.craving.z;
    if (ghost > 0.0) {
        let lean = vec2<f32>(sin(t * 0.8) * 0.03, cos(t * 0.6) * 0.012);
        c = mix(c, look(uv + lean), 0.4 * ghost);
    }

    // Colors drift around the wheel, slowly.
    let turn = screen.craving.y * sin(t * 0.45) * 0.9;
    let k = vec3<f32>(0.57735);
    c = c * cos(turn) + cross(k, c) * sin(turn) + k * dot(k, c) * (1.0 - cos(turn));

    let edge = dot(mid, mid) * 2.0;
    c *= 1.0 - edge * (0.55 + 0.9 * screen.craving.w);
    c = max(c * screen.size.w, vec3<f32>(0.0));

    var g = pow(c, vec3<f32>(1.0 / 2.2));
    let steps = screen.print.x;
    g = floor(g * steps + 0.5 + bayer(vec2<u32>(cell)) * screen.print.y) / steps;
    g = clamp(g, vec3<f32>(0.0), vec3<f32>(1.0));
    return vec4<f32>(pow(g, vec3<f32>(2.2)), 1.0);
}
