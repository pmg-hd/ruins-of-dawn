// The night before the title screen: a star, and around it a ring that closes while the game loads.
struct Look {
    size: vec2f,
    time: f32,
    done: f32,
}
@group(0) @binding(0) var<uniform> look: Look;

@vertex
fn vs_loading(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(f32((i << 1u) & 2u) * 2.0 - 1.0, f32(i & 2u) * 2.0 - 1.0, 0.0, 1.0);
}

const GOLD: vec3f = vec3f(1.0, 0.78, 0.42);
const TURN: f32 = 6.2831853;

@fragment
fn fs_loading(@builtin(position) at: vec4f) -> @location(0) vec4f {
    let short_side = min(look.size.x, look.size.y);
    let p = (at.xy - look.size * 0.5) / short_side;
    let px = 1.0 / short_side;
    let r = length(p);
    // A little dawn below.
    let low = at.y / look.size.y;
    var c = mix(vec3f(0.004, 0.009, 0.018), vec3f(0.03, 0.026, 0.05), low * low);

    // Four slender rays: thin where the product of the coordinates grows.
    let breath = 0.5 + 0.5 * sin(look.time * 2.2);
    let q = abs(p) / (0.05 + 0.006 * breath);
    let star = 1.0 - smoothstep(0.9, 1.1, pow(q.x, 0.55) + pow(q.y, 0.55));
    c += GOLD * star + GOLD * 0.10 * exp(-r * 22.0) * (0.6 + 0.4 * breath);

    // Clockwise from the top, 0 to 1.
    let turn = fract(atan2(p.x, -p.y) / TURN + 1.0);
    let line = 1.0 - smoothstep(px, px * 2.5, abs(r - 0.1));
    let closed = 1.0 - smoothstep(look.done - 0.002, look.done + 0.002, turn);
    // A gleam keeps running, so that it never looks stuck.
    let behind = fract(look.time * 0.45 - turn);
    let gleam = exp(-behind * 9.0);
    c += GOLD * line * (0.10 + 0.75 * closed + 0.6 * gleam);
    return vec4f(c, 1.0);
}
