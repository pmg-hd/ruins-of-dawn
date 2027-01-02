// Sun shadows, ambient and point lights.
override SHADOW_TAPS: u32 = 9u;

// Clip-space position inside a cascade.
fn cascade_pos(i: i32, p: vec3f) -> vec3f { return (g.cascades[i] * vec4f(p, 1.0)).xyz; }

fn cascade_uv(ndc: vec2f) -> vec2f { return ndc * vec2f(0.5, -0.5) + 0.5; }

// 1 = lit.
fn shadow_tap(i: i32, uv: vec2f, z: f32) -> f32 {
    if i == 0 { return textureSampleCompareLevel(shadow_near, shadow_cmp, uv, z); }
    return textureSampleCompareLevel(shadow_far, shadow_cmp, uv, z);
}

fn cascade_shadow(i: i32, c: vec3f) -> f32 {
    let uv = cascade_uv(c.xy);
    let texel = g.shadow.x;
    if SHADOW_TAPS <= 1u { return shadow_tap(i, uv, c.z); }
    var sum = 0.0;
    if SHADOW_TAPS <= 4u {
        for (var k = 0; k < 4; k++) {
            let o = vec2f(f32(k & 1), f32(k >> 1)) * 1.5 - 0.75;
            sum += shadow_tap(i, uv + o * texel, c.z);
        }
        return sum * 0.25;
    }
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let o = vec2f(f32(x), f32(y));
            let w = (2.0 - abs(o.x)) * (2.0 - abs(o.y));
            sum += w * shadow_tap(i, uv + o * 1.25 * texel, c.z);
        }
    }
    return sum / 16.0;
}

// 1 = fully lit by the sun. `lift` moves the sample towards the sun to skip self-shadowing.
fn sun_visibility(p: vec3f, n: vec3f, lift: f32) -> f32 {
    let slope = 1.0 - max(dot(n, g.sun_dir.xyz), 0.0);
    let base = p + g.sun_dir.xyz * lift;
    let near = cascade_pos(0, base + n * g.shadow.y * (1.0 + 2.0 * slope));
    let edge_near = max(abs(near.x), abs(near.y));
    let blend_near = smoothstep(0.96, 0.84, edge_near);
    var near_v = 1.0;
    if blend_near > 0.0 { near_v = cascade_shadow(0, near); }
    if blend_near >= 1.0 { return near_v; }
    let far = cascade_pos(1, base + n * g.shadow.z * (1.0 + 2.0 * slope));
    let edge = smoothstep(0.98, 0.86, max(abs(far.x), abs(far.y)));
    // Beyond the map everything is sunny outdoors and dark indoors.
    let unknown = 1.0 - g.player.w;
    var far_v = unknown;
    if edge > 0.0 { far_v = mix(unknown, cascade_shadow(1, far), edge); }
    return mix(far_v, near_v, blend_near);
}

// Skylight, brighter from above and warmer from below; roughly 1 with the default outdoor ambient.
fn ambient_light(n: vec3f) -> vec3f {
    let level = luma(g.ambient.rgb);
    let tint = mix(vec3f(level), g.ambient.rgb, 0.30) / 0.368;
    let bounce = mix(vec3f(1.0, 0.93, 0.86) * 0.86, vec3f(1.06), n.y * 0.5 + 0.5);
    return tint * bounce;
}

struct Ambient {
    light: vec3f,   // times `ambient_light`
    open: f32,      // 1 = nothing near
}

const ROOM_CELLS = vec3f(56.0, 36.0, 64.0);
const ROOM_PEAK = 4.0;

// What a surface at `p` sees of its surroundings.
fn room_light(p: vec3f, n: vec3f) -> Ambient {
    var i = 0u;
    // A wall right on the border belongs to the room it faces; rounding would pick one of both for every pixel.
    let front = p + n * 0.1;
    if front.z >= g.rooms[8].lo.w { i = 8u; }
    if front.z >= g.rooms[i + 4u].lo.w { i += 4u; }
    if front.z >= g.rooms[i + 2u].lo.w { i += 2u; }
    if front.z >= g.rooms[i + 1u].lo.w { i += 1u; }
    let wings = g.rooms[i].scale.w;
    if wings > 0.0 && abs(front.x) > wings { i -= select(1u, 2u, front.x > 0.0); }
    // Closed boxes under the others, see `Room::inner`.
    for (var k = 15u; k >= 14u; k--) {
        let shut = g.rooms[k];
        if shut.scale.w >= 0.0 { continue; }
        let q = (front - shut.lo.xyz) * shut.scale.xyz;
        if all(q >= vec3f(0.0)) && all(q < ROOM_CELLS) { i = u32(-shut.scale.w) - 1u; }
    }
    let room = g.rooms[i];
    var o: Ambient;
    if room.scale.x == 0.0 {
        o.light = vec3f(1.0);
        o.open = 1.0;
        return o;
    }
    // One cell in front of the surface; half a cell of margin keeps the filter inside the room.
    let cell = clamp((p - room.lo.xyz) * room.scale.xyz + n * 0.9, vec3f(0.5), ROOM_CELLS - 0.5);
    let at = (cell + ROOM_CELLS * vec3f(f32(i & 1u), f32(i >> 1u), 0.0)) / vec3f(textureDimensions(room_color));
    let c = textureSampleLevel(room_color, smp, at, 0.0).rgb;
    let side = textureSampleLevel(room_from, smp, at, 0.0);
    let light = c * c * ROOM_PEAK * max(1.0 + dot(n, side.xyz * 2.0 - 1.0), 0.0);
    // The darkest corner still shows its stones, in a deep blue.
    o.light = mix(vec3f(0.11, 0.13, 0.20), vec3f(1.0), light);
    o.open = side.a;
    return o;
}

// Metres around a moving thing that it darkens.
const REACH = 0.9;

// Light that is left next to the things that move: they darken what faces them, on the floor and on walls.
fn contact(p: vec3f, n: vec3f) -> f32 {
    var left = 1.0;
    let count = i32(g.misc.w);
    for (var i = 0; i < count; i++) {
        let m = g.movers[i];
        let v = p - m.center.xyz;
        if dot(v, v) >= m.core.w { continue; }
        let gap = clamp(v, -m.core.xyz, m.core.xyz) - v;
        let d2 = dot(gap, gap);
        let r = m.center.w;
        let reach = r + REACH;
        if d2 >= reach * reach { continue; }
        let d = sqrt(d2);
        let facing = max(dot(n, gap) / max(d, 1e-3) + 0.15, 0.0) / 1.15;
        left *= 1.0 - 0.72 * facing * sq(min(r / max(d, 1e-3), 1.0)) * smoothstep(reach, r, d);
    }
    return left;
}

// Flashlight: a bright middle inside a softer cone.
fn torch_light(p: vec3f, n: vec3f, wrap: f32) -> vec3f {
    if g.torch_color.w == 0.0 { return vec3f(0.0); }
    let v = g.torch.xyz - p;
    let d2 = dot(v, v);
    if d2 >= sq(g.torch.w) { return vec3f(0.0); }
    let to = v / max(sqrt(d2), 1e-3);
    let c = dot(-to, g.torch_dir.xyz);
    let edge = g.torch_dir.w;
    if c <= edge { return vec3f(0.0); }
    let spot = smoothstep(edge, mix(edge, 1.0, 0.42), c) * 0.62 + 0.38 * smoothstep(mix(edge, 1.0, 0.5), mix(edge, 1.0, 0.86), c);
    let fall = sq(1.0 - d2 / sq(g.torch.w)) / (1.0 + 0.018 * d2);
    return g.torch_color.rgb * spot * fall * clamp((dot(n, to) + wrap) / (1.0 + wrap), 0.0, 1.0);
}

// Point lights with a soft two-step falloff. `pool` = 1 gathers the light around the lamp: bright next to it, with dark between two lamps.
fn point_lights(p: vec3f, n: vec3f, wrap: f32, pool: f32) -> vec3f {
    var sum = vec3f(0.0);
    let count = i32(g.shadow_center.w);
    for (var i = 0; i < count; i++) {
        let l = g.lights[i];
        let v = l.pos_radius.xyz - p;
        let d2 = dot(v, v);
        let r2 = sq(l.pos_radius.w);
        if d2 >= r2 { continue; }
        let d = sqrt(d2);
        let near = sq(1.0 - d2 / r2);
        let k = near * mix(1.0, 2.0 * near * near, pool);
        let facing = clamp((dot(n, v / max(d, 1e-3)) + wrap) / (1.0 + wrap), 0.0, 1.0);
        let stepped = mix(facing, smoothstep(0.15, 0.4, facing), 0.6);
        sum += l.color.rgb * k * stepped;
    }
    // Several lamps close together must not wash out the surface.
    return sum * 0.75 / (1.0 + 0.55 * max(sum.r, max(sum.g, sum.b)));
}
