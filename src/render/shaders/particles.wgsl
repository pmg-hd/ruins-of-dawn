// Billboards with procedural sprites. Premultiplied output: additive ones write zero alpha.
struct In {
    @location(0) pos_size: vec4f,
    @location(1) stretch_rot: vec4f,
    @location(2) color: vec4f,
    @location(3) kind: vec4f,
}
struct Out {
    @builtin(position) clip: vec4f,
    @location(0) uv: vec2f,
    @location(1) color: vec4f,
    @location(2) @interpolate(flat) kind: vec4f,
    @location(3) world: vec3f,
}

const SOFT = 0u;
const SPARK = 1u;
const RING = 2u;
const LEAF = 3u;
const SMOKE = 4u;
const STAR = 5u;
const BEAM = 6u;

@vertex fn vs_particle(v: In, @builtin(vertex_index) i: u32) -> Out {
    var corners = array<vec2f, 6>(vec2f(-1.0, -1.0), vec2f(1.0, -1.0), vec2f(1.0, 1.0), vec2f(-1.0, -1.0), vec2f(1.0, 1.0), vec2f(-1.0, 1.0));
    let c = corners[i];
    let right = vec3f(g.view[0].x, g.view[1].x, g.view[2].x);
    let up = vec3f(g.view[0].y, g.view[1].y, g.view[2].y);
    let size = v.pos_size.w;
    let len = length(v.stretch_rot.xyz);
    var world: vec3f;
    if len > 1e-4 {
        // Ribbon from `pos` to `pos + stretch`, turned towards the camera.
        let axis = v.stretch_rot.xyz / len;
        let mid = v.pos_size.xyz + v.stretch_rot.xyz * (c.y * 0.5 + 0.5);
        let side = normalize(cross(axis, g.eye.xyz - mid) + vec3f(1e-5, 0.0, 0.0));
        world = mid + side * c.x * size;
    } else {
        let s = sin(v.stretch_rot.w);
        let k = cos(v.stretch_rot.w);
        let r = vec2f(c.x * k - c.y * s, c.x * s + c.y * k) * size;
        world = v.pos_size.xyz + right * r.x + up * r.y;
        // Lies on the ground.
        if v.kind.z > 0.5 { world = v.pos_size.xyz + vec3f(r.x, 0.0, r.y); }
    }
    var o: Out;
    o.clip = g.view_proj * vec4f(world, 1.0);
    o.uv = c;
    o.color = v.color;
    o.kind = vec4f(v.kind.xy, fract(v.stretch_rot.w * 0.37 + v.pos_size.x * 0.13), f32(len > 1e-4));
    o.world = world;
    return o;
}

// x = opacity, y = white-hot core.
fn sprite(kind: u32, uv: vec2f, seed: f32, stretched: bool) -> vec2f {
    let r = length(uv);
    switch kind {
        case 1u: {
            if stretched {
                let body = (1.0 - abs(uv.x)) * smoothstep(1.0, 0.3, abs(uv.y));
                return vec2f(body * body, sq(body) * 0.9);
            }
            let glow = max(1.0 - r, 0.0);
            return vec2f(sq(glow), smoothstep(0.45, 0.1, r));
        }
        case 2u: {
            let ring = smoothstep(0.16, 0.0, abs(r - 0.82)) + 0.25 * smoothstep(0.4, 0.82, r) * step(r, 0.82);
            return vec2f(ring, smoothstep(0.05, 0.0, abs(r - 0.82)) * 0.7);
        }
        case 3u: {
            // Two arcs that meet in points, with a lighter vein.
            let w = 0.42 * (1.0 - sq(uv.y)) * (1.0 + 0.3 * uv.y);
            let shape = smoothstep(0.06, 0.0, abs(uv.x) - w);
            return vec2f(shape, smoothstep(0.07, 0.02, abs(uv.x)) * 0.25);
        }
        case 4u: {
            let n = noise(uv * 0.11 + vec2f(seed, seed * 1.7)).g * 0.7 + noise(uv * 0.23 + seed).r * 0.3;
            let puff = smoothstep(0.0, 0.30, 1.0 - r - (1.0 - n) * 0.55);
            // Lit from above, like a small cumulus.
            return vec2f(puff, smoothstep(-0.2, 0.9, uv.y + (n - 0.5) * 0.9) * 0.35);
        }
        case 5u: {
            let a = abs(uv);
            let cross_shape = max(1.0 - (a.x * 7.0 + a.y), 0.0) + max(1.0 - (a.y * 7.0 + a.x), 0.0);
            let glow = sq(max(1.0 - r, 0.0)) * 0.35;
            return vec2f(min(cross_shape + glow, 1.0), smoothstep(0.35, 0.05, r));
        }
        case 6u: {
            let x = abs(uv.x);
            let ends = smoothstep(1.0, 0.9, abs(uv.y));
            return vec2f((sq(1.0 - x) * 0.7 + smoothstep(0.35, 0.2, x)) * ends, smoothstep(0.3, 0.1, x));
        }
        default: {
            let glow = max(1.0 - r, 0.0);
            return vec2f(glow * glow * (3.0 - 2.0 * glow), sq(sq(glow)) * 0.5);
        }
    }
}

@fragment fn fs_particle(in: Out) -> @location(0) vec4f {
    let kind = u32(in.kind.x + 0.5);
    let additive = in.kind.y;
    let s = sprite(kind, in.uv, in.kind.z, in.kind.w > 0.5);
    let near = smoothstep(0.15, 0.7, distance(in.world, g.eye.xyz));
    let a = clamp(s.x, 0.0, 1.0) * in.color.a * near;
    if a < 0.002 { discard; }
    var c = in.color.rgb;
    if additive > 0.5 {
        c = c * 1.6 + s.y * (luma(c) * 0.9 + 0.35);
        return vec4f(c * a * (1.0 - fog_amount(in.world)), 0.0);
    }
    if kind == LEAF || kind == SMOKE {
        let light = mix(ambient_light(vec3f(0.0, 1.0, 0.0)) * 0.75, g.sun_color.rgb, 0.7 * (1.0 - g.player.w));
        c = c * light * (0.85 + s.y);
    } else {
        c += c * s.y;
    }
    return vec4f(apply_fog(c, in.world) * a, a);
}
