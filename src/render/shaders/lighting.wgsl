// Sun shadows, ambient and point lights.
override SHADOW_TAPS: u32 = 9u;

// Clip-space position inside a cascade.
fn cascade_pos(i: i32, p: vec3f) -> vec3f { return (g.cascades[i] * vec4f(p, 1.0)).xyz; }

fn cascade_uv(i: i32, ndc: vec2f) -> vec2f {
    let uv = ndc * vec2f(0.5, -0.5) + 0.5;
    // Half a texel of margin keeps the filter from reading the neighbour cascade.
    let m = g.shadow.x * 1.5;
    return vec2f((clamp(uv.x, m, 1.0 - m) + f32(i)) * 0.5, uv.y);
}

fn cascade_shadow(i: i32, c: vec3f) -> f32 {
    let uv = cascade_uv(i, c.xy);
    let texel = vec2f(g.shadow.x * 0.5, g.shadow.x);
    if SHADOW_TAPS <= 1u { return textureSampleCompareLevel(shadow_map, shadow_cmp, uv, c.z); }
    var sum = 0.0;
    if SHADOW_TAPS <= 4u {
        for (var k = 0; k < 4; k++) {
            let o = vec2f(f32(k & 1), f32(k >> 1)) * 1.5 - 0.75;
            sum += textureSampleCompareLevel(shadow_map, shadow_cmp, uv + o * texel, c.z);
        }
        return sum * 0.25;
    }
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let o = vec2f(f32(x), f32(y));
            let w = (2.0 - abs(o.x)) * (2.0 - abs(o.y));
            sum += w * textureSampleCompareLevel(shadow_map, shadow_cmp, uv + o * 1.25 * texel, c.z);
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

// Point lights with a soft two-step falloff.
fn point_lights(p: vec3f, n: vec3f, wrap: f32) -> vec3f {
    var sum = vec3f(0.0);
    let count = i32(g.shadow_center.w);
    for (var i = 0; i < count; i++) {
        let l = g.lights[i];
        let v = l.pos_radius.xyz - p;
        let d2 = dot(v, v);
        let r2 = sq(l.pos_radius.w);
        if d2 >= r2 { continue; }
        let d = sqrt(d2);
        let k = sq(1.0 - d2 / r2);
        let facing = clamp((dot(n, v / max(d, 1e-3)) + wrap) / (1.0 + wrap), 0.0, 1.0);
        let stepped = mix(facing, smoothstep(0.15, 0.4, facing), 0.6);
        sum += l.color.rgb * k * stepped;
    }
    // Several lamps close together must not wash out the surface.
    return sum * 0.75 / (1.0 + 0.55 * max(sum.r, max(sum.g, sum.b)));
}
