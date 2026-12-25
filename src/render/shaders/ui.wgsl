// Interface: virtual pixels, 720 high.
struct UiU { scale: vec4f }
@group(0) @binding(0) var<uniform> u: UiU;
@group(1) @binding(0) var tex: texture_2d<f32>;
@group(1) @binding(1) var smp: sampler;

struct Out {
    @builtin(position) clip: vec4f,
    @location(0) uv: vec2f,
    @location(1) color: vec4f,
}

fn to_linear(c: vec3f) -> vec3f {
    return select(pow((c + 0.055) / 1.055, vec3f(2.4)), c / 12.92, c <= vec3f(0.04045));
}

@vertex fn vs_ui(@location(0) pos: vec2f, @location(1) uv: vec2f, @location(2) color: vec4f) -> Out {
    var o: Out;
    o.clip = vec4f(pos * u.scale.xy + vec2f(-1.0, 1.0), 0.0, 1.0);
    o.uv = uv;
    o.color = vec4f(to_linear(color.rgb), color.a);
    return o;
}

@fragment fn fs_ui(in: Out) -> @location(0) vec4f {
    var c = textureSample(tex, smp, in.uv) * in.color;
    if u.scale.z > 0.5 {
        c = vec4f(select(1.055 * pow(c.rgb, vec3f(1.0 / 2.4)) - 0.055, c.rgb * 12.92, c.rgb <= vec3f(0.0031308)), c.a);
    }
    return c;
}
