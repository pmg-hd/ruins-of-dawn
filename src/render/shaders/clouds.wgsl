// Paints the cloud panorama once: x = azimuth, y = elevation from the horizon up to CLOUD_TOP.
// Coverage is stored as a soft field, so the sky shader can cut crisp edges at any resolution.
struct Out {
    @builtin(position) clip: vec4f,
    @location(0) uv: vec2f,
}

@vertex fn vs_clouds(@builtin(vertex_index) i: u32) -> Out {
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    var o: Out;
    o.clip = vec4f(p * 2.0 - 1.0, 0.0, 1.0);
    o.uv = vec2f(p.x, 1.0 - p.y);
    return o;
}

const CLOUDS = 34u;
const PUFFS = 15u;
// Radians covered by the panorama vertically; matches `CLOUD_TOP` in sky.wgsl.
const TOP: f32 = 0.95;

fn hash(n: u32) -> f32 {
    var h = n * 0x9E3779B1u;
    h = (h ^ (h >> 15u)) * 0x2C1B3C6Du;
    h = (h ^ (h >> 12u)) * 0x297A2D39u;
    return f32((h ^ (h >> 15u)) & 0xFFFFu) / 65535.0;
}

struct Cloud {
    center: vec2f,   // middle of the base: azimuth, elevation
    size: vec2f,     // half width, height
    seed: u32,
}

// Back to front: a hazy bank along the horizon, a few towers, then small loose clouds.
fn cloud(i: u32) -> Cloud {
    let seed = i * 97u + 11u;
    let r = vec4f(hash(seed), hash(seed + 1u), hash(seed + 2u), hash(seed + 3u));
    var c: Cloud;
    c.seed = seed;
    if i < 18u {
        c.center = vec2f((f32(i) + r.x) / 18.0, -0.035);
        c.size = vec2f(0.16 + 0.16 * r.y, 0.06 + 0.10 * r.z);
    } else if i < 26u {
        c.center = vec2f((f32(i - 18u) + 0.2 + 0.6 * r.x) / 8.0, -0.02 + 0.03 * r.w);
        c.size = vec2f(0.24 + 0.20 * r.y, 0.24 + 0.34 * r.z * r.z);
    } else {
        c.center = vec2f((f32(i - 26u) + r.x) / 8.0, 0.24 + 0.30 * r.w);
        c.size = vec2f(0.09 + 0.12 * r.y, 0.045 + 0.05 * r.z);
    }
    c.center.x *= 2.0 * PI;
    return c;
}

struct Shape {
    field: f32,   // > 0 inside
    bulge: f32,   // height towards the viewer
}

// Pile of spheres, wide at the base and narrow at the top, roughened with billows.
fn shape(p: vec2f, c: Cloud) -> Shape {
    let unit = min(c.size.x, c.size.y);
    let rough = noise(p * vec2f(0.55, 0.55) + f32(c.seed) * 0.013).g - 0.5;
    let fine = noise(p * 1.7 + f32(c.seed) * 0.029).g - 0.5;
    var field = -1.0;
    var bulge = 0.0;
    for (var k = 0u; k < PUFFS; k++) {
        let s = c.seed + 7u * k;
        let t = f32(k) / f32(PUFFS - 1u);
        let level = t * t;
        let spread = (1.0 - 0.80 * level) * c.size.x;
        let at = vec2f((hash(s + 20u) * 2.0 - 1.0) * spread * 0.85, level * c.size.y * 0.80 + unit * 0.14);
        let radius = unit * mix(0.46, 0.24, level) * (0.75 + 0.5 * hash(s + 21u));
        let d = length(p - at) / radius;
        let f = 1.0 - d;
        field = max(field, f * radius / unit * 2.6);
        bulge = max(bulge, sqrt(max(1.0 - d * d, 0.0)) * radius);
    }
    var o: Shape;
    o.field = field + rough * 0.42 + fine * 0.26;
    // Flat bottom.
    let floor_line = p.y + (rough * 0.45 + fine * 0.2 - 0.06) * unit;
    o.field = min(o.field, floor_line / unit * 3.0);
    o.bulge = bulge + (rough * 0.34 + fine * 0.20) * unit;
    return o;
}

@fragment fn fs_clouds(in: Out) -> @location(0) vec4f {
    let q = vec2f(in.uv.x * 2.0 * PI, (1.0 - in.uv.y) * TOP);
    // Sun in the frame of this azimuth: right, up, towards the viewer.
    let right = vec3f(cos(q.x), 0.0, -sin(q.x));
    let ahead = vec3f(sin(q.x), 0.0, cos(q.x));
    let sun = g.sun_dir.xyz;
    let l = normalize(vec3f(dot(sun, right), max(sun.y, 0.45) + 0.15, max(-dot(sun, ahead), 0.10) + 0.25));
    var light = 0.0;
    var haze = 1.0;
    var lining = 0.0;
    var cover = -1.0;
    for (var i = 0u; i < CLOUDS; i++) {
        let c = cloud(i);
        var p = q - c.center;
        p.x -= 2.0 * PI * round(p.x / (2.0 * PI));
        if abs(p.x) > c.size.x * 1.5 || p.y > c.size.y * 1.6 || p.y < -0.05 { continue; }
        let s = shape(p, c);
        cover = max(cover, s.field);
        let a = smoothstep(-0.02, 0.05, s.field);
        if a <= 0.0 { continue; }
        let e = 0.006;
        let dx = shape(p + vec2f(e, 0.0), c).bulge - s.bulge;
        let dy = shape(p + vec2f(0.0, e), c).bulge - s.bulge;
        let n = normalize(vec3f(-dx / e, -dy / e, 0.9));
        let lift = smoothstep(0.0, 0.85, p.y / c.size.y);
        let form = dot(n, l) * 0.6 + 0.4;
        light = mix(light, clamp(form * (0.42 + 0.62 * lift) + 0.02, 0.0, 1.0), a);
        haze = mix(haze, select(select(0.0, 0.25, i >= 18u && i < 26u), 1.0, i < 18u), a);
        lining = mix(lining, smoothstep(0.30, 0.0, s.field), a);
    }
    return vec4f(light, haze, lining, clamp(cover * 0.5 + 0.5, 0.0, 1.0));
}
