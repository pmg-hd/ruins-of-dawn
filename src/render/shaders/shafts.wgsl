// Sunlight scattered by dust: a short march through the shadow atlas at quarter resolution.
// The scene alpha holds the distance to the surface.
@group(1) @binding(1) var scene_tex: texture_2d<f32>;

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

fn lit_at(p: vec3f) -> f32 {
    let near = cascade_pos(0, p);
    if max(abs(near.x), abs(near.y)) < 0.95 { return textureSampleCompareLevel(shadow_map, shadow_cmp, cascade_uv(0, near.xy), near.z); }
    let far = cascade_pos(1, p);
    if max(abs(far.x), abs(far.y)) < 0.97 { return textureSampleCompareLevel(shadow_map, shadow_cmp, cascade_uv(1, far.xy), far.z); }
    return 1.0 - g.player.w;
}

const STEPS = 12;

@fragment fn fs_shafts(in: Out) -> @location(0) vec4f {
    let ndc = vec2f(in.uv.x, 1.0 - in.uv.y) * 2.0 - 1.0;
    let far = g.inv_view_proj * vec4f(ndc, 0.0, 1.0);
    let d = normalize(far.xyz / far.w - g.eye.xyz);
    let size = vec2f(textureDimensions(scene_tex));
    let dist = textureLoad(scene_tex, vec2i(in.uv * size), 0).a;
    let indoor = g.player.w;
    let reach = min(dist, mix(46.0, 30.0, indoor));
    let step_length = reach / f32(STEPS);
    var sum = 0.0;
    for (var i = 0; i < STEPS; i++) {
        let p = g.eye.xyz + d * step_length * (f32(i) + dither(in.clip.xy));
        let dust = 0.55 + 0.9 * noise(p.xz * 0.05 + p.yy * 0.04 + g.eye.w * 0.006).r;
        sum += lit_at(p) * dust;
    }
    let s = max(dot(d, g.sun_dir.xyz), 0.0);
    let outdoor = pow(s, 5.0) * 0.011;
    let inside = 0.007 + 0.016 * pow(s, 3.0);
    return vec4f(g.sun_color.rgb * sum * step_length * mix(outdoor, inside, indoor), 1.0);
}
