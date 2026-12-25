// Fullscreen sky behind everything.
struct SkyOut {
    @builtin(position) clip: vec4f,
    @location(0) ndc: vec2f,
}

@vertex fn vs_sky(@builtin(vertex_index) i: u32) -> SkyOut {
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0;
    var o: SkyOut;
    o.clip = vec4f(p, 1.0, 1.0);
    o.ndc = p;
    return o;
}

@fragment fn fs_sky(in: SkyOut) -> @location(0) vec4f {
    let far = g.inv_view_proj * vec4f(in.ndc, 1.0, 1.0);
    let d = normalize(far.xyz / far.w - g.eye.xyz);
    var c = sky_color(d);
    let s = dot(d, g.sun_dir.xyz);
    c += g.sun_color.rgb * smoothstep(0.9992, 0.9996, s) * 6.0;
    c = mix(c, g.fog.rgb, g.player.w);
    return vec4f(c, 2000.0);
}
