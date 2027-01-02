// Shared by every scene shader: globals, sky colour, fog and small helpers.
struct Light {
    pos_radius: vec4f,
    color: vec4f,
}
struct Room {
    lo: vec4f,      // corner, w = depth where the room takes over
    scale: vec4f,   // cells per metre
}
struct Mover {
    center: vec4f,  // w = radius around the core
    core: vec4f,    // half the size, w = squared distance from the centre where its effect ends
}
struct Globals {
    view_proj: mat4x4f,
    inv_view_proj: mat4x4f,
    view: mat4x4f,
    cascades: array<mat4x4f, 2>,
    eye: vec4f,            // xyz, w = time
    player: vec4f,         // xyz, w = indoor
    sun_dir: vec4f,        // towards the sun
    sun_color: vec4f,      // w = way the wind has come in X, metres
    ambient: vec4f,        // w = the same in Z
    sky_top: vec4f,
    sky_horizon: vec4f,
    fog: vec4f,            // rgb, w = density
    screen: vec4f,         // size, 1 / size
    water: vec4f,          // x = immersion, y = swimmer speed, zw = high and current water levels
    water_bounds: vec4f,   // XZ limits of the waterline
    wake: vec4f,           // hull centre and forward half-length in XZ
    shadow: vec4f,         // 1 / cascade size, texel sizes in metres, far radius
    shadow_center: vec4f,  // xyz, w = light count
    misc: vec4f,           // x = outline scale for the field of view, y = water quality, z = thinnest outline at 1 m, in metres, w = number of movers
    wind: vec4f,           // metres per second, w = strength of the rainbow
    weather: vec4f,        // clouds, rain, snow, water on the ground
    torch: vec4f,          // flashlight: xyz, w = reach
    torch_dir: vec4f,      // xyz, w = cosine at the edge of the cone
    torch_color: vec4f,    // black while it is off
    lights: array<Light, 48>,
    rooms: array<Room, 16>,
    movers: array<Mover, 12>,
}

@group(0) @binding(0) var<uniform> g: Globals;
// Sun shadows around the player: near, and far (10) with the same as plain depth (3).
@group(0) @binding(1) var shadow_near: texture_depth_2d;
@group(0) @binding(11) var opaque_scene: texture_2d<f32>;
@group(0) @binding(10) var shadow_far: texture_depth_2d;
@group(0) @binding(2) var shadow_cmp: sampler_comparison;
@group(0) @binding(3) var shadow_raw: texture_2d<f32>;
// r = soft fbm, g = billows (inverted cells), b = cell edges, a = fine grain. Tiles.
@group(0) @binding(4) var noise_tex: texture_2d<f32>;
// Painted cloud panorama: r = light, g = depth layer, b = silver lining, a = coverage.
@group(0) @binding(5) var cloud_tex: texture_2d<f32>;
@group(0) @binding(6) var smp: sampler;
@group(0) @binding(7) var nearest_smp: sampler;
// Ambient light of the scenery in cells, see `light.rs`: colour, and the side it comes from with the openness in alpha.
@group(0) @binding(8) var room_color: texture_3d<f32>;
@group(0) @binding(9) var room_from: texture_3d<f32>;

// For phones with a small GPU: light and fog once per corner of a triangle where that does not show.
override SIMPLE: bool = false;
// For desktop cards: detail that no phone is asked for. See `tiers.rs`.
override RICH: bool = false;

const PI: f32 = 3.14159265;

fn sq(x: f32) -> f32 { return x * x; }
fn luma(c: vec3f) -> f32 { return dot(c, vec3f(0.2126, 0.7152, 0.0722)); }
fn saturation(c: vec3f, s: f32) -> vec3f { return max(mix(vec3f(luma(c)), c, s), vec3f(0.0)); }

// Ordered dither in 0..1 from the pixel position.
fn dither(p: vec2f) -> f32 {
    let q = vec2u(p);
    let x = q.x ^ q.y;
    // The bits of the 4x4 Bayer matrix, without a table: those are slow on phones.
    let m = ((x & 1u) << 3u) | ((q.y & 1u) << 2u) | (x & 2u) | ((q.y & 2u) >> 1u);
    return (f32(m) + 0.5) / 16.0;
}

// Sky without clouds, also used by fog and reflections.
fn sky_color(d: vec3f) -> vec3f {
    let h = max(d.y, 0.0);
    let up = 1.0 - exp(-h * 2.6);
    var c = mix(g.sky_horizon.rgb, g.sky_top.rgb, up);
    let s = max(dot(d, g.sun_dir.xyz), 0.0);
    c += g.sun_color.rgb * (pow(s, 6.0) * 0.10 + pow(s, 48.0) * 0.22) * (1.0 - 0.5 * up);
    return c;
}

// Amount of fog between the camera and `p`: denser below, clear for the first metres.
fn fog_amount(p: vec3f) -> f32 {
    let v = p - g.eye.xyz;
    let dist = length(v);
    let k = 0.028;
    let y0 = clamp(g.eye.y, -60.0, 120.0);
    let y1 = clamp(p.y, -60.0, 120.0);
    let dy = y1 - y0;
    let e0 = exp(-k * y0);
    let e1 = exp(-k * y1);
    var height = 0.5 * (e0 + e1);
    if abs(dy) > 0.5 { height = (e0 - e1) / (k * dy); }
    height = mix(height, 1.0, g.player.w);
    if RICH {
        // Banks of mist that roll with the wind through the low places.
        let at = p.xz * 0.0045 - g.wind.xz * g.eye.w * 0.0006;
        let bank = noise(at).r * 0.7 + noise(at * 2.9 + 0.37).r * 0.3;
        height *= mix(1.0, 0.45 + 1.25 * smoothstep(0.35, 0.75, bank), smoothstep(20.0, 90.0, dist) * (1.0 - g.player.w));
    }
    return 1.0 - exp(-g.fog.w * max(dist - 8.0, 0.0) * height);
}

// About the same with the density halfway.
fn plain_fog(dist: f32, y: f32) -> f32 {
    let far = max(dist - 8.0, 0.0);
    let middle = 0.5 * (clamp(g.eye.y, -60.0, 120.0) + clamp(y, -60.0, 120.0));
    return 1.0 - exp(-g.fog.w * far * mix(exp(-0.028 * middle), 1.0, g.player.w));
}

fn fog_color(dir: vec3f) -> vec3f {
    let flat_dir = normalize(vec3f(dir.x, max(dir.y, 0.02), dir.z));
    let s = max(dot(dir, g.sun_dir.xyz), 0.0);
    let outdoor = mix(g.fog.rgb, sky_color(flat_dir), 0.55) + g.sun_color.rgb * pow(s, 8.0) * 0.18;
    return mix(outdoor, g.fog.rgb, g.player.w);
}

fn apply_fog(c: vec3f, p: vec3f) -> vec3f {
    let v = p - g.eye.xyz;
    if dot(v, v) <= 64.0 { return c; }
    let dir = normalize(v);
    return mix(c, fog_color(dir), fog_amount(p));
}

fn noise(uv: vec2f) -> vec4f { return textureSampleLevel(noise_tex, smp, uv, 0.0); }
