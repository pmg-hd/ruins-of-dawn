// Cloth, paper and ropes of the level in the wind. `world::level::cloth` writes what this needs:
// uv.x = 32 * (way of hanging + heading / TAU), uv.y = metres from where it is held + 16 * how far the rope it hangs from has sunk there,
// in 1/64 m; alpha = how freely the wind gets at it. What is painted or sewn on a cloth has 256 more in uv.x.
const SPREAD = 0.0;   // held all around, like an awning: uv.y is how far it can give
const HUNG = 1.0;     // from a line or a rod; the heading is that of its front
const LIGHT = 2.0;    // the same of paper or thin ribbon
const ROPE = 3.0;     // slack rope: swings about the line between its ends
const FLAG = 4.0;     // held by a pole at one side; the heading points away from the pole

// Cloth is thin and takes more of a breeze than what grows.
const CATCH = 1.9;

struct Draped { at: vec3f, normal: vec3f }

// Smooth noise, -1..1. Shadows need it too, and they have no textures.
fn flow(p: vec2f) -> f32 {
    let cell = floor(p);
    let t = p - cell;
    let k = t * t * (3.0 - 2.0 * t);
    let i = vec2i(cell);
    let low = mix(speck(i), speck(i + vec2i(1, 0)), k.x);
    let high = mix(speck(i + vec2i(0, 1)), speck(i + vec2i(1, 1)), k.x);
    return mix(low, high, k.y);
}
fn speck(i: vec2i) -> f32 {
    var h = (bitcast<u32>(i.x) * 0x8da6b343u) ^ (bitcast<u32>(i.y) * 0xd8163841u);
    h = (h ^ (h >> 13u)) * 0x5bd1e995u;
    return f32((h ^ (h >> 15u)) & 0xffffu) / 32767.5 - 1.0;
}

// -1..1, twice: what the air does in a place besides blowing. It travels with the wind, so that folds run through a cloth from the
// windward side, one long and one short, and never come back the same.
fn eddies(p: vec2f, high: f32) -> vec2f {
    let q = p - vec2f(g.sun_color.w, g.ambient.w) * 1.7;
    if SIMPLE {
        return vec2f(0.62 * sin(q.x * 1.31 + q.y * 0.87 + high * 1.3) + 0.38 * sin(q.x * 0.57 - q.y * 2.23 - high * 2.1 + 1.7),
            0.6 * sin(q.x * 2.9 - q.y * 1.7 + high * 3.7) + 0.4 * sin(q.x * 1.3 + q.y * 4.1 - high * 2.3 + 0.6));
    }
    let a = flow(q * 0.44 + high * vec2f(0.33, 0.12));
    let b = flow(q * 1.27 + high * vec2f(-0.47, 0.71) + 17.3);
    return clamp(vec2f(a + 0.3 * b, b + 0.25 * a) * 1.15, vec2f(-1.0), vec2f(1.0));
}

fn drape_at(p: vec3f, kind: f32, heading: vec2f, r: f32, sunk: f32, free: f32) -> vec3f {
    if kind == FLAG {
        let pole = p.xz - heading * r;
        let air = g.wind.xz * (CATCH * free * (0.35 + 0.9 * gusts(pole)));
        let speed = length(air);
        let meander = 0.42 * eddies(pole, 0.0).x;
        let blown = normalize(air + heading * 0.02);
        let d = vec2f(blown.x * cos(meander) - blown.y * sin(meander), blown.x * sin(meander) + blown.y * cos(meander));
        // A light breeze lets it sink against the pole, a fresh one holds it out.
        let taut = 1.0 - exp(-speed * 0.85);
        let sink = 1.25 * (1.0 - taut);
        let fold = eddies(pole + d * r, p.y * 0.35);
        let side = (fold.y * 0.3 + fold.x * 0.16) * min(r, 1.4) * (0.45 + 0.55 * taut);
        let at = pole + d * (r * cos(sink)) + vec2f(-d.y, d.x) * side;
        return vec3f(at.x, p.y - r * sin(sink) + 0.1 * r * fold.x * taut, at.y);
    }
    let air = g.wind.xz * (CATCH * free * (0.3 + 0.95 * gusts(p.xz)));
    let speed = length(air);
    let e = eddies(p.xz, r);
    if kind == SPREAD {
        // The wind gets below it and runs along in waves.
        let lift = min(speed * 0.15, 1.0);
        return p + vec3f(0.0, r * (lift * (0.5 + 0.5 * e.x) + (0.1 * free + 0.55 * lift) * e.y), 0.0);
    }
    let along = vec2f(heading.y, -heading.x);
    let light = kind == LIGHT;
    // Whatever hangs edge on to the wind flaps to both sides.
    let force = dot(air, heading) * (1.0 + 0.35 * e.x) + 0.9 * speed * e.x;
    // A slack rope swings about the line between its ends and takes along what is tied to it.
    let sway = swung(force * 0.14);
    let swing = swung(force * select(0.16, 0.27, light));
    var out = sunk * sin(sway) + r * sin(swing);
    out += min(speed, 3.5) * select(0.036, 0.024, light) * min(r * 2.6, 1.0) * e.y;
    // It gives way to Kaia.
    let gap = p.xz - g.player.xz;
    let across = dot(gap, heading);
    let near = smoothstep(0.95, 0.3, length(gap)) * smoothstep(2.1, 1.5, p.y - g.player.y) * smoothstep(-0.4, 0.0, p.y - g.player.y);
    out += near * min(r, 0.5) * across / (abs(across) + 0.1);
    let at = p.xz + heading * out + along * (r * 0.11 * dot(air, along) / (1.0 + 0.3 * speed));
    return vec3f(at.x, p.y + sunk * (1.0 - cos(sway)) + r * (1.0 - cos(swing)) + 0.14 * near * min(r, 0.5), at.y);
}

// The angle at which weight and wind balance.
fn swung(x: f32) -> f32 { return 1.35 * x / (1.0 + abs(x)); }

fn drape(p: vec3f, normal: vec3f, uv: vec2f, free: f32) -> Draped {
    const E = 0.05;
    let kind = floor(uv.x / 32.0) % 8.0;
    let turn = fract(uv.x / 32.0) * 2.0 * PI;
    let heading = vec2f(sin(turn), cos(turn));
    var o: Draped;
    let sunk = floor(uv.y / 16.0) / 64.0;
    let r = uv.y - 1024.0 * sunk;
    o.at = drape_at(p, kind, heading, r, sunk, free);
    if SIMPLE {
        // Folds only show in the light: leaning the normal with them is enough.
        let e = eddies(p.xz, r);
        o.normal = normalize(normal + vec3f(heading.y, 0.0, -heading.x) * (0.55 * free * e.y * min(r, 1.0)) + vec3f(0.0, 0.25 * free * e.x * min(r, 1.0), 0.0));
        return o;
    }
    // Two directions within the sheet, and how far from its hold each one leads.
    var a = vec3f(heading.y, 0.0, -heading.x);
    var b = vec3f(0.0, -1.0, 0.0);
    var held = vec2f(0.0, E);
    if kind == SPREAD { a = vec3f(1.0, 0.0, 0.0); b = vec3f(0.0, 0.0, 1.0); held = vec2f(0.0); }
    if kind == FLAG { a = vec3f(heading.x, 0.0, heading.y); held = vec2f(E, 0.0); }
    let u = normalize(drape_at(p + a * E, kind, heading, r + held.x, sunk, free) - o.at);
    let v = normalize(drape_at(p + b * E, kind, heading, r + held.y, sunk, free) - o.at);
    let c = cross(a, b);
    o.normal = normalize(u * dot(normal, a) + v * dot(normal, b) + normalize(cross(u, v)) * dot(normal, c));
    return o;
}

// Depth of a mark on a cloth: that of a place nearer to the eye, as the facets of the bent cloth may lie in front of it.
fn on_top(clip: vec4f, p: vec3f) -> f32 {
    let to_eye = g.eye.xyz - p;
    let far = length(to_eye);
    let near = g.view_proj * vec4f(p + to_eye * min((0.04 + 0.012 * far) / max(far, 0.01), 0.5), 1.0);
    return near.z / near.w * clip.w;
}

// Sun that comes through thin cloth from its other side. What stands in its way is found beyond the cloth itself.
fn sheer(p: vec3f, n: vec3f, albedo: vec3f) -> vec3f {
    let through = smoothstep(0.02, 0.5, -dot(n, g.sun_dir.xyz));
    if through <= 0.0 { return vec3f(0.0); }
    let shadow = sun_visibility(p, g.sun_dir.xyz, 0.34);
    return albedo * mix(albedo, vec3f(1.0), 0.35) * g.sun_color.rgb * (0.44 * through * shadow);
}
