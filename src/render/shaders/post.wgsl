// Bloom, light shafts and final grading.
struct Post {
    inv_view_proj: mat4x4f,
    eye: vec4f,
    fx: vec4f,     // hurt, slowmo, fade, bloom
    flags: vec4f,  // manual sRGB, shafts, indoor, aspect
}
@group(0) @binding(0) var<uniform> post: Post;
@group(0) @binding(1) var a_tex: texture_2d<f32>;
@group(0) @binding(2) var b_tex: texture_2d<f32>;
@group(0) @binding(3) var c_tex: texture_2d<f32>;
@group(0) @binding(4) var smp: sampler;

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

fn encode(c: vec3f) -> vec3f {
    return select(1.055 * pow(c, vec3f(1.0 / 2.4)) - 0.055, c * 12.92, c <= vec3f(0.0031308));
}

@fragment fn fs_composite(in: Out) -> @location(0) vec4f {
    var c = max(textureSampleLevel(a_tex, smp, in.uv, 0.0).rgb, vec3f(0.0));
    c += textureSampleLevel(b_tex, smp, in.uv, 0.0).rgb * 0.35 * post.fx.w;
    c += textureSampleLevel(c_tex, smp, in.uv, 0.0).rgb * post.flags.y;
    c = tone_map(c);
    c = mix(vec3f(luma(c)), c, 1.12);
    let q = in.uv * 2.0 - 1.0;
    let r = dot(q, q) * 0.5;
    c *= 1.0 - 0.16 * smoothstep(0.35, 1.0, r);
    let hurt = post.fx.x * smoothstep(0.15, 0.95, r);
    c = mix(c, vec3f(0.62, 0.03, 0.05), hurt * 0.75);
    let slow = post.fx.y;
    c = mix(c, vec3f(luma(c)) * vec3f(0.72, 0.95, 1.18), slow * 0.4);
    c *= 1.0 - clamp(post.fx.z, 0.0, 1.0);
    c = clamp(c, vec3f(0.0), vec3f(1.0));
    if post.flags.x > 0.5 { c = encode(c); }
    return vec4f(c, 1.0);
}
