// Bloom, light shafts and final grading.
struct Post {
    inv_view_proj: mat4x4f,
    eye: vec4f,
    player: vec4f,
    fx: vec4f,     // hurt, slowmo, fade, bloom
    flags: vec4f,  // manual sRGB, shafts, indoor, edge smoothing
}
@group(0) @binding(0) var<uniform> post: Post;
@group(0) @binding(1) var a_tex: texture_2d<f32>;
@group(0) @binding(2) var b_tex: texture_2d<f32>;
@group(0) @binding(3) var c_tex: texture_2d<f32>;
@group(0) @binding(4) var smp: sampler;
@group(0) @binding(5) var d_tex: texture_2d<f32>;

struct Out {
    @builtin(position) clip: vec4f,
    @location(0) uv: vec2f,
}

@vertex fn vs_fullscreen(@builtin(vertex_index) i: u32) -> Out {
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    var o: Out;
    o.clip = vec4f(p * 2.0 - 1.0, 0.0, 1.0);
    o.uv = vec2f(p.x, 1.0 - p.y);
    return o;
}

fn luma(c: vec3f) -> f32 { return dot(c, vec3f(0.2126, 0.7152, 0.0722)); }
fn texel() -> vec2f { return 1.0 / vec2f(textureDimensions(a_tex)); }
fn tap(uv: vec2f) -> vec3f { return textureSampleLevel(a_tex, smp, uv, 0.0).rgb; }

fn box4(uv: vec2f, r: f32) -> vec3f {
    let t = texel() * r;
    return (tap(uv + t) + tap(uv - t) + tap(uv + vec2f(t.x, -t.y)) + tap(uv + vec2f(-t.x, t.y))) * 0.25;
}

@fragment fn fs_bright(in: Out) -> @location(0) vec4f {
    let c = min(box4(in.uv, 1.0), vec3f(12.0));
    let l = max(c.r, max(c.g, c.b));
    let knee = smoothstep(0.85, 1.5, l);
    return vec4f(c * knee, 1.0);
}
@fragment fn fs_down(in: Out) -> @location(0) vec4f { return vec4f(box4(in.uv, 1.0), 1.0); }
@fragment fn fs_up(in: Out) -> @location(0) vec4f { return vec4f(box4(in.uv, 0.75) * 0.8, 1.0); }

// Averages exactly one 4x4 dither cell, which cancels the pattern of the light shafts.
@fragment fn fs_smooth(in: Out) -> @location(0) vec4f { return vec4f(box4(in.uv + texel() * 0.5, 1.0), 1.0); }

// Identity up to the mid tones, then a soft shoulder that keeps hue.
fn tone_map(c: vec3f) -> vec3f {
    let peak = max(c.r, max(c.g, c.b));
    let k = 0.62;
    let mapped = select(peak, k + (1.0 - k) * (1.0 - exp(-(peak - k) / (1.0 - k))), peak > k);
    let kept = c * (mapped / max(peak, 1e-4));
    // Very bright colours drift to white, as on film.
    return mix(kept, vec3f(mapped), smoothstep(1.0, 6.0, peak) * 0.75);
}

// Livens up muted colours and holds back the ones that are already vivid.
fn vibrance(c: vec3f) -> vec3f {
    let hi = max(c.r, max(c.g, c.b));
    let lo = min(c.r, min(c.g, c.b));
    let vivid = (hi - lo) / max(hi, 1e-3);
    return max(mix(vec3f(luma(c)), c, mix(1.20, 0.90, smoothstep(0.35, 1.0, vivid))), vec3f(0.0));
}

fn encode(c: vec3f) -> vec3f {
    return select(1.055 * pow(c, vec3f(1.0 / 2.4)) - 0.055, c * 12.92, c <= vec3f(0.0031308));
}

// Perceived brightness for edge detection, compressed so that HDR pixels do not dominate.
fn edge_luma(c: vec3f) -> f32 {
    let l = luma(c);
    return sqrt(l / (1.0 + l));
}

// FXAA for the quality level without MSAA: blurs along the direction of the local edge.
fn antialiased(uv: vec2f) -> vec3f {
    let t = texel();
    let mid = tap(uv);
    let nw = edge_luma(tap(uv + vec2f(-0.75, -0.75) * t));
    let ne = edge_luma(tap(uv + vec2f(0.75, -0.75) * t));
    let sw = edge_luma(tap(uv + vec2f(-0.75, 0.75) * t));
    let se = edge_luma(tap(uv + vec2f(0.75, 0.75) * t));
    let m = edge_luma(mid);
    let lo = min(m, min(min(nw, ne), min(sw, se)));
    let hi = max(m, max(max(nw, ne), max(sw, se)));
    if hi - lo < 0.04 { return mid; }
    var dir = vec2f((sw + se) - (nw + ne), (nw + sw) - (ne + se));
    let shorter = min(abs(dir.x), abs(dir.y)) + max((nw + ne + sw + se) * 0.03, 0.008);
    dir = clamp(dir / shorter, vec2f(-6.0), vec2f(6.0)) * t;
    let near = 0.5 * (tap(uv - dir / 6.0) + tap(uv + dir / 6.0));
    let wide = near * 0.5 + 0.25 * (tap(uv - dir * 0.5) + tap(uv + dir * 0.5));
    let l = edge_luma(wide);
    return select(wide, near, l < lo || l > hi);
}

// Contact shadows, taken from the texels that belong to the same surface. They tint the colour instead of greying it.
fn contact_shadow(uv: vec2f, c: vec3f) -> vec3f {
    let size = vec2i(textureDimensions(d_tex));
    if size.x == 1 { return c; }
    let dist = textureLoad(a_tex, vec2i(uv * vec2f(textureDimensions(a_tex))), 0).a;
    let at = uv * vec2f(size) - 0.5;
    let corner = vec2i(floor(at));
    let f = fract(at);
    var sum = vec2f(0.0);
    for (var i = 0; i < 4; i++) {
        let o = vec2i(i & 1, i >> 1);
        let t = textureLoad(d_tex, clamp(corner + o, vec2i(0), size - 1), 0).rg;
        let w = mix(1.0 - f.x, f.x, f32(o.x)) * mix(1.0 - f.y, f.y, f32(o.y));
        sum += vec2f(t.r, 1.0) * (w + 0.001) / (0.02 * dist + abs(t.g - dist));
    }
    let left = mix(sum.x / sum.y, 1.0, smoothstep(0.7, 1.5, luma(c)));
    return c * mix(vec3f(0.18, 0.20, 0.36), vec3f(1.0), left);
}

// The finished picture on a screen with more pixels.
@fragment fn fs_enlarge(in: Out) -> @location(0) vec4f { return vec4f(tap(in.uv), 1.0); }

@fragment fn fs_composite(in: Out) -> @location(0) vec4f {
    var c = tap(in.uv);
    if post.flags.w > 0.5 { c = antialiased(in.uv); }
    c = contact_shadow(in.uv, max(c, vec3f(0.0)));
    c += textureSampleLevel(b_tex, smp, in.uv, 0.0).rgb * 0.35 * post.fx.w;
    c += textureSampleLevel(c_tex, smp, in.uv, 0.0).rgb * post.flags.y;
    c = tone_map(c);
    c = vibrance(c);
    let q = in.uv * 2.0 - 1.0;
    let r = dot(q, q) * 0.5;
    c *= 1.0 - 0.16 * smoothstep(0.35, 1.0, r);
    let hurt = post.fx.x * smoothstep(0.45, 1.05, r);
    c = mix(c, vec3f(0.62, 0.03, 0.05), hurt * 0.5);
    let slow = post.fx.y;
    c = mix(c, vec3f(luma(c)) * vec3f(0.72, 0.95, 1.18), slow * 0.4);
    c *= 1.0 - clamp(post.fx.z, 0.0, 1.0);
    c = clamp(c, vec3f(0.0), vec3f(1.0));
    // Noise of one step of the display breaks up the bands in skies and fog. The steps are finer in the dark: the factor is about the
    // slope of the sRGB curve, and zero for black.
    let grain = fract(52.9829189 * fract(dot(in.clip.xy, vec2f(0.06711056, 0.00583715)))) - 0.5;
    let root = sqrt(c);
    c = max(c + root * (1.55 + 0.75 * root) * grain / 255.0, vec3f(0.0));
    if post.flags.x > 0.5 { c = encode(c); }
    return vec4f(c, 1.0);
}
