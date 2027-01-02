// Inputs of `ink.wgsl` with MSAA.
@group(1) @binding(2) var line_tex: texture_multisampled_2d<f32>;
@group(1) @binding(3) var depth_tex: texture_depth_multisampled_2d;
fn line_at(p: vec2i, s: i32) -> vec4f { return textureLoad(line_tex, p, s); }
fn depth_at(p: vec2i, s: i32) -> f32 { return textureLoad(depth_tex, p, s); }
