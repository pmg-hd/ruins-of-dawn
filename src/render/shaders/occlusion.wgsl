// Contact shadows from the depth of the picture, at half resolution: corners, joints and whatever touches something else.
// Follows `post.wgsl` and uses its bindings; the scene alpha holds the distance to the surface.
const TAPS = 12;
// Metres around a point that can hide it.
const RADIUS = 0.7;
const STRENGTH = 13.0;
// Length over which the direction of a surface is measured, at 1 m.
const BASE = 0.010;
// What rises less than this above a surface (sine of the angle) belongs to it: flat walls and the facets of columns stay clean.
const LEVEL = 0.14;

fn seen_distance(p: vec2i) -> f32 { return textureLoad(a_tex, clamp(p, vec2i(0), vec2i(textureDimensions(a_tex)) - 1), 0).a; }

// From the camera through a pixel of the scene, length 1.
fn ray(p: vec2f) -> vec3f {
    let uv = p / vec2f(textureDimensions(a_tex));
    let far = post.inv_view_proj * vec4f(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0);
    return normalize(far.xyz / far.w - post.eye.xyz);
}

// Place of a pixel, as seen from the camera.
fn place(p: vec2i) -> vec3f { return ray(vec2f(p) + 0.5) * seen_distance(p); }

// Direction of the surface along `step`, taken on the side that goes on as straight as it begins: there it is still the same surface.
// Along a line on a plane the inverse of the depth changes (almost) evenly.
fn along(p: vec2i, here: vec3f, step: vec2i) -> vec3f {
    let axis = normalize(here);
    let a = place(p + step);
    let b = place(p - step);
    let w = 1.0 / length(here);
    let bend_a = abs(1.0 / dot(place(p + 2 * step), axis) + w - 2.0 / dot(a, axis));
    let bend_b = abs(1.0 / dot(place(p - 2 * step), axis) + w - 2.0 / dot(b, axis));
    return select(here - b, a - here, bend_a < bend_b);
}

@fragment fn fs_occlude(in: Out) -> @location(0) vec4f {
    let p = vec2i(in.clip.xy) * 2;
    let here = place(p);
    let dist = length(here);
    let pixel = distance(ray(vec2f(p) + 1.5), ray(vec2f(p) + 0.5)) * dist * 0.7071;
    let reach = min(RADIUS / max(pixel, 1e-5), 160.0);
    if dist < 0.05 || reach < 3.0 { return vec4f(1.0, dist, 0.0, 1.0); }
    // The distance has only 11 bits: a shorter base than this would tilt the surface.
    let base = max(i32(BASE * dist / pixel), 1);
    var n = normalize(cross(along(p, here, vec2i(0, base)), along(p, here, vec2i(base, 0))) + vec3f(0.0, 1e-9, 0.0));
    n = select(n, -n, dot(n, here) > 0.0);
    // Every pixel of a 4x4 cell turns the spiral by another sixteenth: `fs_soften` averages exactly one cell.
    let cell = vec2u(in.clip.xy) % 4u;
    let turn = f32((cell.x * 4u + cell.y * 7u + (cell.x ^ cell.y) * 2u) % 16u) / 16.0;
    var sum = 0.0;
    for (var i = 0; i < TAPS; i++) {
        let r = (f32(i) + 0.5 + turn * 0.5) / f32(TAPS);
        let a = (f32(i) * 0.381966 + turn) * 6.2831853;
        let v = place(p + vec2i(vec2f(cos(a), sin(a)) * r * reach)) - here;
        let d2 = dot(v, v);
        // Nothing beyond the radius counts, so that a figure casts no halo on the wall far behind it.
        let near = max(1.0 - d2 / (RADIUS * RADIUS), 0.0);
        sum += near * near * max(dot(v, n) - LEVEL * sqrt(d2) - 0.01 - 0.0024 * dist, 0.0) / (sqrt(d2) + 0.02);
    }
    // Far away the haze lies on top. Folds and hair of whoever is played stay bright.
    let at = here + post.eye.xyz - post.player.xyz;
    let figure = distance(at, vec3f(0.0, clamp(at.y, 0.45, 1.5), 0.0));
    let fade = smoothstep(3.0, 8.0, reach) * smoothstep(60.0, 20.0, dist) * smoothstep(0.35, 0.75, figure);
    return vec4f(exp(-sum * STRENGTH / f32(TAPS) * fade), dist, 0.0, 1.0);
}

@fragment fn fs_soften(in: Out) -> @location(0) vec4f {
    let p = vec2i(in.clip.xy);
    let last = vec2i(textureDimensions(a_tex)) - 1;
    let dist = textureLoad(a_tex, p, 0).g;
    var sum = vec2f(0.0);
    for (var y = -1; y <= 2; y++) {
        for (var x = -1; x <= 2; x++) {
            let t = textureLoad(a_tex, clamp(p + vec2i(x, y), vec2i(0), last), 0).rg;
            sum += vec2f(t.r, 1.0) * max(1.0 - abs(t.g - dist) / (0.04 * dist + 0.05), 0.0);
        }
    }
    return vec4f(sum.x / max(sum.y, 1e-4), dist, 0.0, 1.0);
}
