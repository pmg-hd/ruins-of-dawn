// Drawn contours of the world on desktops, over the opaque scene. See `ink.rs`; `ink_one.wgsl` and `ink_many.wgsl` hold the other inputs.
//
// Every sample of a pixel looks for edges by itself, which smooths the lines exactly as MSAA smooths the surfaces. Reversed depth is
// (almost) one over the distance along the view, and that changes evenly across any plane, however flat the view on it: the second
// difference is zero there, and what remains is a gap or a bend.
struct Post {
    inv_view_proj: mat4x4f,
    eye: vec4f,
    player: vec4f,
    fx: vec4f,
    flags: vec4f,
    ink: vec4f,    // strength of silhouettes and of inner edges, width, 1 = drawn later
    lens: vec4f,   // near / (far - near), that times far, and the slopes of the view at its borders
}
@group(1) @binding(0) var<uniform> post: Post;
@group(1) @binding(1) var scene_tex: texture_2d<f32>;

// Samples that look for edges.
override LOOKS: i32 = 4;

// In pixels at a height of 1080: how far silhouettes reach outwards and into the shape, and inner edges to both sides.
const OUTER = 1.6;
const INSIDE = 0.6;
const INNER = 0.75;
// Widest chamfer that is searched for its middle. Wider ones find it themselves, see `chamfer` in `mesh.wgsl`.
const REACH = 12;

@vertex fn vs_fullscreen(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(vec2f(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0, 0.0, 1.0);
}

// See `LINE_SOLID` and `LINE_CHAMFER` in `mesh.wgsl`.
const SOLID = 0.86;
const CHAMFER = 0.78;

struct Stroke {
    outer: f32,
    inner: f32,
    // Pixel of the surface the silhouette belongs to, and its depth.
    at: vec2i,
    depth: f32,
}

// Gap in metres between a surface at `near` and what lies `lift` behind it, both as depth.
fn behind(near: f32, here: f32, lift: f32) -> f32 { return max(lift, 0.0) / max(here, 1e-9) * (post.lens.y / max(near, 1e-9)); }

fn on_screen(p: vec2i) -> vec2i { return clamp(p, vec2i(0), vec2i(g.screen.xy) - 1); }

fn on_chamfer(kind: f32) -> bool { return abs(kind - CHAMFER) < 0.02; }

// Steps from `p` to the first face along `step`, from number `first` on. Chamfers are skipped.
fn face(p: vec2i, s: i32, step: vec2i, first: i32) -> i32 {
    var i = first;
    while i <= REACH && on_chamfer(line_at(on_screen(p + step * i), s).a) { i++; }
    return i;
}

// How much of the line along the nearest edge inside the shape covers this sample. Counting whole samples would make dotted lines: the
// edge lies halfway between the faces to both sides, and the distance to it decides.
fn crease(p: vec2i, s: i32, axis: vec2i, line: vec4f) -> f32 {
    let half = INNER * post.ink.z;
    let inside = on_chamfer(line.a);
    var found = 0.0;
    for (var r = 1; r <= i32(ceil(half)); r++) {
        let a = face(p, s, axis, r);
        let b = face(p, s, -axis, r);
        if max(a, b) > REACH { break; }
        let u = line_at(on_screen(p + axis * a), s);
        let v = line_at(on_screen(p - axis * b), s);
        if min(u.a, v.a) < SOLID - 0.01 { break; }
        // The directions are stored at half their length.
        let jump = 2.0 * distance(u.xyz, v.xyz);
        let to_u = 2.0 * distance(u.xyz, line.xyz);
        let to_v = 2.0 * distance(v.xyz, line.xyz);
        // Across an edge the direction jumps, and the middle is like one of the sides. Around a column it turns bit by bit.
        var turn = select(jump - 2.0 * min(to_u, to_v), jump, inside);
        // Often the second face is hidden and something else goes on behind the chamfer, which looks the same way as the first: the lip of a
        // board on a wall, two blocks side by side. Then the chamfer itself has to tell.
        for (var i = 1 - b; i < a && turn < 0.8 && a + b > 2; i++) {
            let n = line_at(on_screen(p + axis * i), s);
            if on_chamfer(n.a) { turn = max(turn, 2.0 * max(distance(n.xyz, u.xyz), distance(n.xyz, v.xyz))); }
        }
        // Behind which neighbour the edge is: the one that looks elsewhere, or the chamfer.
        let there = select(to_u > to_v, a > b, a != b && abs(to_u - to_v) < 0.3);
        let away = select(f32(select(b, a, there)) * 0.5 + f32(r - 1) * 0.5, abs(f32(a - b)) * 0.5, inside);
        found = max(found, smoothstep(0.42, 0.80, turn) * clamp(half + 0.5 - away, 0.0, 1.0));
        if inside { break; }
    }
    return found;
}

// From the eye through the pixel.
fn ray(p: vec2i) -> vec3f {
    let ndc = vec2f((vec2f(p) + 0.5) * g.screen.zw) * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0);
    let at = g.inv_view_proj * vec4f(ndc, 0.01, 1.0);
    return normalize(at.xyz / at.w - g.eye.xyz);
}

// Where both surfaces look the same way, the step between them counts and not how far one sees past it: otherwise every soft hump in a path
// would get a line across it.
fn step_up(p: vec2i, gap: f32, near: vec3f, far: vec3f) -> f32 {
    if distance(near, far) > 0.2 { return 1.0; }
    return smoothstep(0.08, 0.18, gap * abs(dot(ray(p), normalize(far * 2.0 - 1.0))));
}

// Strength of a silhouette by the gap behind it and the kind of its surface, `z` metres away.
fn rim(gap: f32, kind: f32, z: f32) -> f32 {
    if kind > 0.6 { return smoothstep(0.04 + 0.004 * z, 0.10 + 0.010 * z, gap); }
    // Leaves: only the border of the whole crown, and not right in front of the lens.
    if kind > 0.2 { return 0.5 * smoothstep(2.0 + 0.02 * z, 5.0 + 0.05 * z, gap) * smoothstep(3.0, 7.0, z); }
    return 0.0;
}

// What sample `s` finds to both sides of `p` along `axis`.
fn stroke(p: vec2i, s: i32, axis: vec2i, here: f32, line: vec4f) -> Stroke {
    let reach = max(OUTER * post.ink.z, 1.0);
    let whole = i32(reach);
    var o: Stroke;
    o.at = p;
    o.depth = here;
    // Silhouettes of what lies in front: full strength within the whole pixels of the width, then what is left of it.
    for (var k = 0; k < 2; k++) {
        let share = select(1.0, reach - f32(whole), k == 1);
        let q = on_screen(p + axis * (whole + k));
        let r = on_screen(p - axis * (whole + k));
        let a = depth_at(q, s) + post.lens.x;
        let b = depth_at(r, s) + post.lens.x;
        let near = max(a, b);
        let z = post.lens.y / near;
        let gap = behind(near, here, a + b - 2.0 * here);
        if share <= o.outer || gap <= 0.04 + 0.004 * z { continue; }
        let at = select(r, q, a > b);
        let owner = line_at(at, s);
        var k = share * rim(gap, owner.a, z);
        if k > 0.0 && owner.a > 0.6 && line.a > 0.6 { k *= step_up(p, gap, owner.xyz, line.xyz); }
        if k > o.outer {
            o.outer = k;
            o.at = at;
            o.depth = near;
        }
    }
    if line.a < 0.6 { return o; }
    let a = depth_at(on_screen(p + axis), s) + post.lens.x;
    let b = depth_at(on_screen(p - axis), s) + post.lens.x;
    let z = post.lens.y / here;
    let bend = a + b - 2.0 * here;
    // The same edge seen from the surface it belongs to.
    if bend < 0.0 {
        let gap = behind(here, min(a, b), -bend);
        var k = min(INSIDE * post.ink.z, 1.0) * rim(gap, line.a, z);
        let past = line_at(on_screen(p + select(-axis, axis, a < b)), s);
        if k > 0.0 && past.a > 0.6 { k *= step_up(p, gap, line.xyz, past.xyz); }
        if k > o.outer {
            o.outer = k;
            o.at = p;
            o.depth = here;
        }
    }
    if line.a < CHAMFER - 0.02 { return o; }
    o.inner = clamp((line.a - SOLID) / (1.0 - SOLID), 0.0, 1.0);
    // Where one side is far away it is a silhouette, which has its line already.
    let near = max(a, b);
    let joined = 1.0 - smoothstep(0.04 + 0.006 * z, 0.12 + 0.015 * z, behind(near, min(a, b), abs(bend)));
    if joined > 0.0 { o.inner = max(o.inner, joined * crease(p, s, axis, line)); }
    return o;
}

// The ink takes its hue from what it borders: dark, more saturated, a touch of violet, as the lines of the people.
fn ink_of(c: vec3f) -> vec3f { return saturation(min(c, vec3f(1.5)), 1.55) * vec3f(0.085, 0.060, 0.098); }

@fragment fn fs_ink(@builtin(position) clip: vec4f) -> @location(0) vec4f {
    let p = vec2i(clip.xy);
    var sum = vec4f(0.0);
    var depth = 0.0;
    for (var i = 0; i < LOOKS; i++) {
        let s = select(i, i * 3, LOOKS == 2);
        let here = depth_at(p, s) + post.lens.x;
        let line = line_at(p, s);
        var best = vec4f(0.0);
        // Every sample looks both ways: one that only looked sideways would leave gaps in lines that are almost level.
        for (var k = 0; k < 2; k++) {
            let axis = vec2i(1 - k, k);
            let o = stroke(p, s, axis, here, line);
            if max(o.outer, o.inner) <= 0.0 { continue; }
            let z = post.lens.y / o.depth;
            let outer = o.outer * post.ink.x * smoothstep(260.0, 60.0, z);
            let inner = o.inner * post.ink.y * smoothstep(75.0, 22.0, z);
            let a = max(outer, inner);
            if a <= best.a { continue; }
            best = vec4f(ink_of(textureLoad(scene_tex, select(p, o.at, outer >= inner), 0).rgb) * a, a);
            depth = max(depth, o.depth);
        }
        sum += best;
    }
    if sum.a <= 0.0 { discard; }
    let ndc = vec2f(clip.x * g.screen.z, 1.0 - clip.y * g.screen.w) * 2.0 - 1.0;
    let far = g.inv_view_proj * vec4f(ndc, max(depth - post.lens.x, 1e-6), 1.0);
    let place = far.xyz / far.w;
    // Haze and water take the lines away sooner than the shapes.
    let air = 1.0 - fog_amount(place);
    let clear = air * mix(1.0, exp(-0.11 * distance(place, g.eye.xyz)), g.water.x);
    return sum * (clear / f32(LOOKS));
}
