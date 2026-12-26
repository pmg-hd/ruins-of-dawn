// Fullscreen sky behind everything: gradient, sun, painted clouds and a sea of clouds below.
struct SkyOut {
    @builtin(position) clip: vec4f,
    @location(0) ndc: vec2f,
}

@vertex fn vs_sky(@builtin(vertex_index) i: u32) -> SkyOut {
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0;
    var o: SkyOut;
    o.clip = vec4f(p, 0.0, 1.0);
    o.ndc = p;
    return o;
}

// Elevation covered by the panorama, in radians.
const CLOUD_TOP: f32 = 0.95;

fn cloud_colors(light: f32, haze: f32, s: f32) -> vec3f {
    let shade = mix(g.sky_top.rgb, g.sky_horizon.rgb, 0.55) * vec3f(1.05, 0.88, 0.95);
    let mid = mix(g.sky_horizon.rgb, vec3f(luma(g.sky_horizon.rgb)), 0.25) * 0.93 + 0.02;
    let bright = mix(g.sun_color.rgb, vec3f(1.0), 0.5) * 1.08;
    let c = mix(mix(shade, mid, smoothstep(0.10, 0.50, light)), bright, smoothstep(0.48, 0.80, light));
    return mix(c, sky_color(vec3f(0.0, 0.03, 0.0)) * 1.02, haze) + g.sun_color.rgb * pow(s, 10.0) * 0.12;
}

fn cumulus(c: vec3f, d: vec3f, s: f32) -> vec3f {
    let e = asin(clamp(d.y, -1.0, 1.0)) / CLOUD_TOP;
    if e <= 0.0 || e >= 1.0 { return c; }
    let u = atan2(d.x, d.z) / (2.0 * PI) + g.eye.w * 0.00025;
    let t = textureSampleLevel(cloud_tex, smp, vec2f(u, 1.0 - e), 0.0);
    // Fine noise frays the upscaled edge.
    let fray = (noise(vec2f(u * 30.0, e * 4.5)).g - 0.5) * 0.16;
    let f = (t.a - 0.5) * 2.0 + fray;
    let a = smoothstep(-0.02, 0.06, f) * smoothstep(1.0, 0.86, e);
    let haze = clamp(0.55 - e * 3.0, 0.0, 0.55) + t.g * 0.22;
    var k = cloud_colors(t.r + fray * 0.5, haze, s);
    k += g.sun_color.rgb * t.b * smoothstep(0.75, 1.0, s) * 0.8;
    return mix(c, k, a);
}

fn cirrus(c: vec3f, d: vec3f, s: f32) -> vec3f {
    if d.y < 0.12 { return c; }
    let p = d.xz / (d.y + 0.25) * 0.22 + g.eye.w * vec2f(0.0006, 0.0003);
    let streak = noise(vec2f(p.x * 0.55 + p.y * 0.25, p.y * 2.6 - p.x * 0.9)).r;
    let body = noise(p * 0.7 + 0.21).r;
    let a = smoothstep(0.50, 0.95, streak * 0.55 + body * 0.62) * smoothstep(0.12, 0.45, d.y) * 0.5;
    return mix(c, g.sun_color.rgb * 1.02 + pow(s, 8.0) * 0.3, a);
}

// Height of the cloud tops in 0..1: rounded billows on a slow swell.
fn sea_height(p: vec2f, detail: f32) -> f32 {
    let swell = noise(p * 0.37).r;
    let puffs = noise(p + 0.17).g;
    let small = noise(p * 2.9).g;
    let h = swell * 0.60 + puffs * 0.40 + (small - 0.5) * 0.26 * detail;
    return clamp((h - 0.16) * 1.55, 0.0, 1.0);
}

// The same clouds as a painting without depth. Reads small versions of the noise, which the GPU has at hand.
fn plain_sea(d: vec3f) -> vec3f {
    let t = clamp(g.eye.y + 70.0, 30.0, 260.0) / max(-d.y, 1e-3);
    let detail = 1.0 - smoothstep(120.0, 900.0, t);
    let p = g.eye.xz * 0.0015 + g.eye.w * vec2f(0.0005, 0.0003) + d.xz * t * 0.0015;
    let mip = log2(max(t * 0.0015 * f32(textureDimensions(noise_tex).x) * 1.4 * g.screen.w, 1.0));
    let sun = normalize(g.sun_dir.xz + vec2f(1e-4, 0.0)) * 0.017;
    let swell = textureSampleLevel(noise_tex, smp, p * 0.37, mip).r;
    let puffs = textureSampleLevel(noise_tex, smp, p + 0.17, mip).g;
    let behind = textureSampleLevel(noise_tex, smp, p + sun + 0.17, mip).g;
    let h = clamp((swell * 0.60 + puffs * 0.40 - 0.16) * 1.55, 0.0, 1.0);
    let light = clamp(0.24 + h * 0.58 + (puffs - behind) * 1.9 * detail, 0.0, 1.0);
    return mix(cloud_colors(light, 0.10, 0.0), fog_color(d), smoothstep(150.0, 1900.0, t));
}

// Clouds under the floating islands: a height field marched for a few steps, flat in the distance.
fn cloud_sea(d: vec3f) -> vec3f {
    if SIMPLE { return plain_sea(d); }
    let height = clamp(g.eye.y + 70.0, 30.0, 260.0);
    let down = max(-d.y, 1e-3);
    let start = height / down;
    let detail = 1.0 - smoothstep(120.0, 900.0, start);
    let thick = 52.0 * detail;
    let scale = 0.0015;
    let origin = g.eye.xz * scale + g.eye.w * vec2f(0.0005, 0.0003);
    let steps = i32(g.misc.y);
    let slice = 1.0 / f32(steps);
    var t = start;
    var h = sea_height(origin + d.xz * t * scale, detail);
    var level = 1.0;
    var gap_before = level - h;
    for (var i = 0; i < steps && thick > 0.5; i++) {
        let next = level - slice;
        let far = start + thick * (1.0 - next) / down;
        let below = sea_height(origin + d.xz * far * scale, detail);
        if below >= next {
            // Crossing point between the last two samples.
            let k = gap_before / max(gap_before + below - next, 1e-4);
            t = mix(t, far, k);
            h = sea_height(origin + d.xz * t * scale, detail);
            break;
        }
        gap_before = next - below;
        level = next;
        t = far;
        h = below;
    }
    let p = origin + d.xz * t * scale;
    let sun = normalize(g.sun_dir.xz + vec2f(1e-4, 0.0)) * 0.017;
    let slope = h - sea_height(p + sun, detail);
    let grain = (noise(p * 8.0).g - 0.5) * 0.22 * detail;
    let light = clamp(0.24 + h * 0.58 + slope * 1.7 + grain, 0.0, 1.0);
    let clouds = cloud_colors(light, 0.10, 0.0);
    return mix(clouds, fog_color(d), smoothstep(150.0, 1900.0, t));
}

@fragment fn fs_sky(in: SkyOut) -> @location(0) vec4f {
    let far = g.inv_view_proj * vec4f(in.ndc, 0.0, 1.0);
    let d = normalize(far.xyz / far.w - g.eye.xyz);
    let s = max(dot(d, g.sun_dir.xyz), 0.0);
    var c = sky_color(d);
    c = cirrus(c, d, s);
    let disc = smoothstep(0.99935, 0.99965, s) * 7.0 + pow(s, 900.0) * 1.2;
    c += g.sun_color.rgb * disc;
    c = cumulus(c, d, s);
    // Haze band that joins the sky with the fogged horizon.
    c = mix(c, fog_color(d), exp(-max(d.y, 0.0) * 26.0) * 0.85);
    if d.y < 0.0 { c = mix(c, cloud_sea(d), smoothstep(0.0, -0.012, d.y)); }
    return vec4f(c, 2000.0);
}
