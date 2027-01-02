// Static and skinned meshes: toon surfaces, outlines and shadow casters.
override SHADING: u32 = 0u;
override CUTOUT: bool = false;
override BLENDED: bool = false;
override VEILED: bool = false;
override SKINNED: bool = false;
// Whether it may dissolve or come too close to the lens. A shader that can discard keeps the GPU from skipping what lies behind.
override FADES: bool = false;
// How far the lawns keep all their blades, 1 = highest quality.
override LUSH: f32 = 1.0;

const TOON = 0u;
const SKIN = 1u;
const FACE = 2u;
const HAIR = 3u;
const EYE = 4u;
const FOLIAGE = 5u;
const WATER = 6u;
const UNLIT = 7u;
const OUTFIT = 8u;
const MIRROR = 9u;
const MASONRY = 10u;
const BRONZE = 11u;
const TIMBER = 12u;
const RIME = 13u;
const GLAZE = 14u;
const ORE = 15u;
const ASHLAR = 16u;
const SLATE = 17u;
const BASALT = 18u;
const OBSIDIAN = 19u;
const MAGMA = 20u;
const TUFA = 21u;
const INLAY = 22u;
const ALABASTER = 23u;
const WEAVE = 24u;
const CLOTH = 25u;
const WARE = 26u;

// Cut, cast, woven or grown, with a relief that the light shows. Their pattern is laid out from the origin of the model: what stands still is
// built where it stands, and what moves takes its joints along.
fn in_relief() -> bool {
    return SHADING == WEAVE || SHADING == ALABASTER || SHADING == TUFA || SHADING == INLAY || SHADING == OBSIDIAN || SHADING == BASALT
        || SHADING == ASHLAR || SHADING == SLATE || SHADING == MASONRY || SHADING == BRONZE || SHADING == TIMBER || SHADING == RIME
        || SHADING == GLAZE || SHADING == ORE;
}

struct MaterialU {
    color: vec4f,
    shade: vec4f,     // w = alpha cutoff
    emissive: vec4f,
    outline: vec4f,   // w = metres at 1 m
}
@group(1) @binding(0) var<uniform> mat: MaterialU;
@group(1) @binding(1) var base_tex: texture_2d<f32>;
@group(1) @binding(2) var emissive_tex: texture_2d<f32>;
@group(1) @binding(3) var mat_smp: sampler;

struct SkinU {
    face_sun: vec4f,     // x = 1 when left of the face, y = turn, z = height, w = flash
    head: vec4f,         // centre; w = dissolve
    joints: array<vec4f, 768>,
    wet: array<vec4f, 32>,
    atlas: vec4f,
}
@group(2) @binding(0) var<uniform> skin: SkinU;

// Centroid: with MSAA, a plain value at the rim of a triangle is extrapolated and leaves black specks.
struct VsOut {
    @builtin(position) clip: vec4f,
    @location(0) world: vec3f,
    @location(1) @interpolate(perspective, centroid) normal: vec3f,
    @location(2) uv: vec2f,
    @location(3) @interpolate(perspective, centroid) color: vec4f,   // tint; a = opacity, for hair how open it lies
    @location(4) fx: vec4f,      // flash, dissolve, phase, 1 = characters; scenery: 1 = corner of a chamfered block
    @location(5) extra: vec4f,   // characters: position from the centre of the head, wetness. Others: movable, crown of leaves, unused, wind.
    @location(6) @interpolate(flat) face_sun: vec3f,
    @location(7) @interpolate(perspective, centroid) around: vec4f,  // foliage: light of the room, and what is left of the lamps
    @location(8) haze: vec4f,    // simple scenery: colour and amount of the fog
}

fn srgb(c: vec3f) -> vec3f { return pow(c, vec3f(2.2)); }

// ---------- Vertex ----------
struct StaticIn {
    @location(0) pos: vec3f,
    @location(1) normal: vec3f,
    @location(2) uv: vec2f,
    @location(3) color: vec4f,
    @location(4) smooth_normal: vec4f,
    @location(5) row0: vec4f,
    @location(6) row1: vec4f,
    @location(7) row2: vec4f,
    @location(8) tint: vec4f,
    @location(9) fx: vec4f,
}

// 0.1 to 1: waves that run over the meadows with the wind, wherever it turns. Crossed, so that they never line up. `Bloom` in fauna has the same.
fn gusts(p: vec2f) -> f32 {
    let q = p - vec2f(g.sun_color.w, g.ambient.w) * 1.6;
    return 0.55 + 0.27 * sin(q.x * 0.21 + q.y * 0.16) + 0.18 * sin(q.x * 0.13 - q.y * 0.31 + 1.7);
}

// Bends foliage with the wind and away from the player.
fn sway(p: vec3f, weight: f32, phase: f32) -> vec3f {
    let t = g.eye.w;
    let gust = gusts(p.xz);
    let flutter = sin(p.x * 1.7 + p.z * 2.3 + t * 3.1 + phase * 6.28);
    // It leans where the wind blows, and trembles more the harder it does.
    let force = min(length(g.wind.xz) * 0.084, 0.46);
    let lean = g.wind.xz * (0.084 * force / max(length(g.wind.xz) * 0.084, 1e-4));
    let tremble = flutter * (0.35 + 3.4 * force);
    var q = p;
    q.x += weight * (lean.x * gust + 0.045 * tremble);
    q.z += weight * (lean.y * gust - 0.035 * tremble);
    q.y -= weight * 0.27 * force * gust;
    let away = p.xz - g.player.xz;
    let d = length(away);
    let near = smoothstep(1.05, 0.25, d) * smoothstep(1.6, 0.8, abs(p.y - g.player.y)) * weight;
    q.x += away.x / max(d, 0.05) * near * 0.42;
    q.z += away.y / max(d, 0.05) * near * 0.42;
    q.y -= near * 0.22;
    return q;
}

// Colour of the soil below a tuft, whose own colour is the lush one of the tips. The same as `turf` in terrain.rs, in linear light.
fn soil(lush: vec3f) -> vec3f { return mix(pow(lush, vec3f(1.0 / 2.2)) * 0.69, lush, 0.5) * 0.83; }

// Metres at which the extra blades of the near lawn and the near tall grass are gone, 1 before `THIN` in `paint_lawns` and `paint_thickets`.
const LAWN_GONE = 23.0;
const REEDS_GONE = 15.0;

// Blades of grass, see `Blade` in terrain.rs. uv.x = 1 along the edges; uv.y = share of the colour that comes from the soil, plus 2 or 4
// for the blades that the distant models of the lawn and of the tall grass lack. Those sink into the ground before the models change.
fn blade(v: StaticIn, stands: VsOut) -> VsOut {
    var o = stands;
    let late = floor(v.uv.y * 0.5);
    let root = v.uv.y - 2.0 * late;
    let dist = distance(o.world, g.eye.xyz);
    let gone = LUSH * select(LAWN_GONE, REEDS_GONE, late > 1.5);
    if late > 0.0 { o.world.y -= 1.5 * smoothstep(gone * 0.6, gone, dist); }
    // Wide enough for the pixels at any distance: thin blades would flicker.
    let right = vec3f(g.view[0].x, g.view[1].x, g.view[2].x);
    let pixel = 0.966 * g.misc.x * g.screen.w * dist;
    o.world += right * sign(dot(o.normal, right)) * v.uv.x * pixel * 0.4;
    if root > 0.0 {
        let earth = soil(v.tint.rgb);
        // From afar all blades of a tuft melt into one colour.
        let own = mix(o.color.rgb, mix(earth, v.tint.rgb, 0.7), 0.7 * smoothstep(10.0, 45.0, dist));
        o.color = vec4f(mix(own, earth, root), o.color.a);
    }
    o.uv = vec2f(0.0);
    return o;
}

// See `RISE` in terrain.rs.
const RISE = 0.4;

// Cards of leaves lie flat on the crown. This one turns towards the viewer, or the sun in its shadow map, so that no card shows its
// edge and the outline of the tree stays full. See `Cluster` in terrain.rs for `uv`.
fn turn_card(v: StaticIn, flat: VsOut) -> VsOut {
    var o = flat;
    let whole = floor(v.uv) - 2.0;
    let corner = whole % 2.0;
    let size = fract(v.uv.x) * 2.0;
    let spin = fract(v.uv.y) * 2.0 * PI;
    let k = (corner * 2.0 - 1.0) * size;
    let n = v.normal;
    // The same axes as `any_orthonormal_pair` of glam.
    let s = select(-1.0, 1.0, n.z >= 0.0);
    let a = -1.0 / (s + n.z);
    let b = n.x * n.y * a;
    let x = vec3f(1.0 + s * n.x * n.x * a, s * b, -s * n.x);
    let y = vec3f(b, s + n.y * n.y * a, -n.y);
    let t = vec2f(cos(spin), sin(spin));
    let arm = x * (k.x * t.x - k.y * t.y) + y * (k.x * t.y + k.y * t.x);
    let p = vec4f(v.pos - arm - vec3f(0.0, RISE * size * max(n.y, 0.0), 0.0), 1.0);
    let middle = sway(vec3f(dot(v.row0, p), dot(v.row1, p), dot(v.row2, p)), v.color.a, v.fx.z);
    let out_arm = vec3f(dot(v.row0.xyz, arm), dot(v.row1.xyz, arm), dot(v.row2.xyz, arm));
    // Only shadow maps have a projection without perspective.
    let parallel = abs(g.view_proj[0].w) + abs(g.view_proj[1].w) + abs(g.view_proj[2].w) < 1e-6;
    let viewer = select(normalize(g.eye.xyz - middle), g.sun_dir.xyz, parallel);
    let c = normalize(mix(o.normal, viewer, 0.62));
    let turned = out_arm - (o.normal + c) * (dot(out_arm, c) / max(1.0 + dot(o.normal, c), 1e-3));
    let rustle = 0.07 * sin(g.eye.w * 2.1 + dot(middle, vec3f(1.9, 1.3, 2.3)));
    o.world = middle + turned + cross(c, turned) * rustle;
    // Bulges a little, so that the light runs on from card to card.
    o.normal = normalize(o.normal + turned * 0.35);
    o.uv = (floor(whole * 0.5) + corner) * 0.25;
    return o;
}

fn ripple(p: vec3f) -> f32 {
    let t = g.eye.w;
    return 0.035 * sin(p.x * 0.9 + t * 1.4) + 0.03 * sin(p.z * 1.1 - t * 1.1 + p.x * 0.4);
}

fn static_vertex(v: StaticIn) -> VsOut {
    let p = vec4f(v.pos, 1.0);
    var o: VsOut;
    o.world = vec3f(dot(v.row0, p), dot(v.row1, p), dot(v.row2, p));
    if SHADING == WATER { o.world.y += ripple(o.world); }
    o.normal = instance_normal(v, v.normal);
    o.uv = v.uv;
    o.color = vec4f(srgb(v.color.rgb) * v.tint.rgb, v.tint.a);
    o.fx = vec4f(v.fx.xyz, v.smooth_normal.w);
    o.extra = vec4f(v.fx.w, 0.0, 0.0, v.color.a);
    o.face_sun = vec3f(0.0);
    // Joints, veins and glaze belong to the thing and go where it goes. None of these has leaf or wind data.
    if in_relief() || SHADING == WARE { o.extra = vec4f(v.fx.w, v.pos); }
    if SHADING == CLOTH {
        let moved = drape(o.world, o.normal, v.uv, v.color.a);
        o.extra = vec4f(v.fx.w, o.world);
        o.world = moved.at;
        o.normal = moved.normal;
    }
    if SHADING == FOLIAGE {
        o.world = sway(o.world, v.color.a, v.fx.z);
        if !CUTOUT { o = blade(v, o); }
        else if v.uv.x > 1.0 {
            // Part of a crown: a card, or else the core, which is a closed ball.
            o.extra.y = 1.0;
            if v.uv.x >= 2.0 { o = turn_card(v, o); } else { o.uv.x -= 1.0; }
        }
    }
    o.clip = g.view_proj * vec4f(o.world, 1.0);
    return o;
}

// Cofactor matrix: right for non-uniform scales; the sign undoes mirroring.
fn instance_normal(v: StaticIn, n: vec3f) -> vec3f {
    let c = cross(v.row1.xyz, v.row2.xyz);
    let m = vec3f(dot(c, n), dot(cross(v.row2.xyz, v.row0.xyz), n), dot(cross(v.row0.xyz, v.row1.xyz), n));
    return normalize(m * sign(dot(v.row0.xyz, c)) + vec3f(0.0, 1e-9, 0.0));
}

@vertex fn vs_static(v: StaticIn) -> VsOut {
    var o = static_vertex(v);
    if SHADING == CLOTH && v.uv.x >= 256.0 { o.clip.z = on_top(o.clip, o.world); }
    // Leaves and blades are small and lie on top of each other: once per corner is enough for them.
    if SHADING == FOLIAGE { o.around = scenery_light(o.world, normalize(o.normal + vec3f(0.0, 2.0, 0.0))); }
    if SIMPLE && SHADING != WATER {
        let v = o.world - g.eye.xyz;
        o.haze = vec4f(fog_color(normalize(v)), fog_amount(o.world));
        if SHADING == FOLIAGE { o = simple_plant(o, normalize(-v)); }
    }
    return o;
}

// Blades of grass get their final colour here, leaves only the parts that change slowly.
override PAINTED: bool = false;
fn simple_plant(plain: VsOut, v: vec3f) -> VsOut {
    var o = plain;
    let crown = o.extra.y > 0.5;
    o.extra.z = sun_visibility(o.world, select(vec3f(0.0, 1.0, 0.0), o.normal, crown), select(0.05, 1.3, crown));
    if PAINTED {
        var s: Surface;
        s.albedo = o.color.rgb * mat.color.rgb;
        let c = shade(o, o.normal, v, s);
        o.color = vec4f(mix(c, o.haze.rgb, o.haze.w), o.color.a);
    }
    return o;
}

// Light of the room for things without a character, and in w how much lamps add: they hardly reach into corners.
fn scenery_light(p: vec3f, n: vec3f) -> vec4f {
    let around = room_light(p, n);
    let left = contact(p, n);
    return vec4f(around.light * mix(vec3f(0.0, 0.03, 0.10), vec3f(1.0), left), mix(0.4, 1.0, around.open) * mix(0.4, 1.0, left));
}

@vertex fn vs_static_shadow(v: StaticIn) -> VsOut { return static_vertex(v); }

@vertex fn vs_static_outline(v: StaticIn) -> VsOut {
    var o = static_vertex(v);
    return extrude(o, instance_normal(v, v.smooth_normal.xyz), 1.0);
}

struct SkinnedIn {
    @location(0) pos: vec3f,
    @location(1) normal: vec3f,
    @location(2) uv: vec2f,
    @location(3) joints: vec4u,
    @location(4) weights: vec4f,
    @location(5) outline: vec4f,
    @location(6) morph_pos: vec3f,
    @location(7) morph_normal: vec3f,
}

struct Blend {
    r0: vec4f,
    r1: vec4f,
    r2: vec4f,
}

fn skin_matrix(v: SkinnedIn) -> Blend {
    let w = v.weights / max(dot(v.weights, vec4f(1.0)), 1e-5);
    let j = min(v.joints, vec4u(255u)) * 3u;
    var b: Blend;
    b.r0 = skin.joints[j.x] * w.x + skin.joints[j.y] * w.y + skin.joints[j.z] * w.z + skin.joints[j.w] * w.w;
    b.r1 = skin.joints[j.x + 1u] * w.x + skin.joints[j.y + 1u] * w.y + skin.joints[j.z + 1u] * w.z + skin.joints[j.w + 1u] * w.w;
    b.r2 = skin.joints[j.x + 2u] * w.x + skin.joints[j.y + 2u] * w.y + skin.joints[j.z + 2u] * w.z + skin.joints[j.w + 2u] * w.w;
    return b;
}

fn rotate(b: Blend, n: vec3f) -> vec3f { return vec3f(dot(b.r0.xyz, n), dot(b.r1.xyz, n), dot(b.r2.xyz, n)); }

// Bind-space coordinates match the probes in character/wet.rs. The wet
// line stays attached to the garment when a knee bends or an arm lifts.
fn wetness(p: vec3f) -> f32 {
    let arm = abs(p.x) > 0.17 && p.y > 1.23;
    let f = select(clamp(p.y / 0.06, 0.0, 23.0), 24.0 + clamp((abs(p.x) - 0.17) / 0.07, 0.0, 6.0), arm);
    let row = mix(skin.wet[u32(f)], skin.wet[u32(ceil(f))], fract(f));
    let lr = mix(row.xy, row.zw, smoothstep(-0.062, 0.032, p.z));
    let width = mix(0.009, 0.072, smoothstep(0.84, 0.98, p.y));
    return mix(lr.x, lr.y, smoothstep(-width, width, p.x));
}

fn skinned_vertex(v: SkinnedIn, b: Blend) -> VsOut {
    let p = vec4f(v.pos + v.morph_pos, 1.0);
    var o: VsOut;
    o.world = vec3f(dot(b.r0, p), dot(b.r1, p), dot(b.r2, p));
    o.normal = normalize(rotate(b, v.normal + v.morph_normal) + vec3f(0.0, 1e-9, 0.0));
    o.uv = v.uv * skin.atlas.xy + skin.atlas.zw;
    o.color = vec4f(1.0);
    o.fx = vec4f(skin.face_sun.w, skin.head.w, 0.0, 1.0);
    o.extra = vec4f(o.world - skin.head.xyz, 0.0);
    if SHADING == OUTFIT { o.extra = vec4f(v.pos, wetness(v.pos)); }
    if SHADING == HAIR {
        let w = skin.wet[31];
        let sides = mix(w.y, w.x, smoothstep(1.43, 1.65, v.pos.y));
        let tail = mix(w.w, w.z, smoothstep(1.13, 1.52, v.pos.y));
        o.extra.w = mix(sides, tail, smoothstep(-0.10, -0.16, v.pos.z) * smoothstep(1.74, 1.62, v.pos.y));
        // Short normals lie in the shelter of other locks, see `openness` in tools/kaia_hair.py.
        o.color.a = clamp(2.0 * length(v.normal) - 1.0, 0.0, 1.0);
    }
    o.face_sun = skin.face_sun.xyz;
    o.clip = g.view_proj * vec4f(o.world, 1.0);
    // In front of the fringe, but behind everything else: the cuff of the beanie lies 4 cm before her brows, a hand hardly more.
    if VEILED { o.clip.z *= 1.0 + 0.040 / o.clip.w; }
    return o;
}

@vertex fn vs_skinned(v: SkinnedIn) -> VsOut { return skinned_vertex(v, skin_matrix(v)); }

@vertex fn vs_skinned_outline(v: SkinnedIn) -> VsOut {
    let b = skin_matrix(v);
    var o = skinned_vertex(v, b);
    return extrude(o, normalize(rotate(b, v.outline.xyz) + vec3f(0.0, 1e-9, 0.0)), v.outline.w);
}

// Width of the line in metres: constant on screen up to 7 m, thinner beyond.
fn line_width(dist: f32) -> f32 { return mat.outline.w * g.misc.x * min(dist, 7.0); }

fn extrude(v: VsOut, n: vec3f, thickness: f32) -> VsOut {
    var o = v;
    let dist = distance(v.world, g.eye.xyz);
    // Without MSAA a line thinner than a pixel breaks into dots.
    let least = g.misc.z * dist * smoothstep(0.0, 0.2, thickness);
    o.world += n * max(line_width(dist) * thickness, least);
    o.clip = g.view_proj * vec4f(o.world, 1.0);
    // Pushing the hull back hides the lines that would cross flat surfaces.
    // Locks cut through each other: there it always goes back by some millimetres, or it would show as specks.
    o.clip.z *= select(0.9985, 0.9990 - 0.0050 / max(dist, 0.3), SHADING == HAIR);
    return o;
}

// ---------- Fragment ----------
struct Surface {
    albedo: vec3f,
    alpha: f32,
    emissive: vec3f,
    map: vec3f,        // painted shading data, see character::look
    weave: f32,        // millimetres of cloth that a pixel covers; for hair, how much of the width of the sheet
    edge: f32,         // hair: change of the painted shade from one pixel to the next
}

// Which way the flat piece of the surface looks, seen from the thing itself. The normals of a chamfer turn from one face to the other, and
// a pattern that changed sides halfway would leave a dotted line.
fn facet(p: vec3f) -> vec3f { return abs(normalize(cross(dpdx(p), dpdy(p)) + vec3f(0.0, 1e-12, 0.0))); }

fn surface(in: VsOut) -> Surface {
    let t = textureSample(base_tex, mat_smp, in.uv);
    var s: Surface;
    s.albedo = t.rgb * mat.color.rgb * in.color.rgb;
    if SHADING == WEAVE {
        // Warp and weft stay with the cloth. Fade the fine threads
        // to the underlying dye before a single pixel covers a stitch.
        let p = in.extra.yzw;
        let uv = p.xy+p.z*vec2f(0.587,0.913);
        let scale = uv*194.0;
        let warp = sin(scale);
        let thread = vec2f(1.0)-smoothstep(vec2f(0.76),vec2f(3.127),fwidth(scale));
        let nap = noise(uv*0.397).rb;
        let dye = noise(uv*0.071).g;
        let loom = 0.777+0.193*nap.y+0.157*dye+0.097*dot(thread,warp);
        let fold = 0.918+0.082*sin(8.3*uv.x-4.018*uv.y+nap.x*1.968);
        s.albedo = mat.color.rgb*in.color.rgb*loom*fold;
    }
    if SHADING == CLOTH {
        // Uneven dye, and threads for as long as a pixel does not cover them. Both stay with the cloth while it moves.
        let p = in.extra.yzw;
        let uv = p.xy + p.z * vec2f(0.587, 0.913);
        var dye = 0.93 + 0.16 * (noise(uv * 0.061).g - 0.5);
        if !SIMPLE {
            let thread = vec2f(1.0) - smoothstep(vec2f(0.7), vec2f(2.6), fwidth(uv * 260.0));
            dye += 0.055 * dot(thread, sin(uv * 260.0)) + 0.07 * (noise(uv * 0.43).r - 0.5);
        }
        s.albedo = mat.color.rgb * in.color.rgb * dye;
    }
    if SHADING == WARE {
        // Fingers leave rings in clay, and the fire burns it unevenly.
        let p = in.extra.yzw;
        let burnt = noise(p.xy * 0.37 + p.z * vec2f(0.61, 0.29)).r - 0.5;
        var tone = 1.0 + 0.22 * burnt;
        if in.uv.x > 6.0 {
            // Planks: broad years and thin dark fibres along them.
            let w = in.uv;
            let years = noise(vec2f(w.x * 1.1, w.y * 0.07)).rg;
            let fibre = noise(vec2f(w.x * 5.3 + years.x * 0.2, w.y * 0.13)).r;
            let crisp = 1.0 - smoothstep(0.01, 0.05, fwidth(w.x));
            tone = 0.82 + 0.36 * years.x - 0.34 * crisp * smoothstep(0.52, 0.72, fibre) + 0.1 * burnt;
        } else if !SIMPLE {
            let ring = noise(vec2f(p.y * 2.9, burnt * 0.05)).a - 0.5;
            let crisp = 1.0 - smoothstep(0.004, 0.02, fwidth(p.y));
            tone += 0.13 * ring * crisp + 0.05 * (noise(p.xz * 1.7 + p.y * vec2f(1.9, 1.1)).a - 0.5) * crisp;
        }
        s.albedo = mat.color.rgb * in.color.rgb * mix(vec3f(tone), vec3f(1.0, tone, tone * tone), 0.3);
    }
    if SHADING == ALABASTER {
        // Folded calcite veins. Use the sculptor's space so the streaks
        // follow the hands as they rise to present a district seal.
        let p = in.extra.yzw;
        let uv = p.xz + p.y * vec2f(0.39, 0.68);
        let drift = noise(uv*0.034).gb;
        let flakes = noise(uv*0.279).rg;
        let thread = p.y*0.46 + p.x*0.224 + p.z*0.167 + 2.5*drift.x + 0.192*flakes.y;
        let strand = abs(fract(thread)-0.5);
        let distance_band = fwidth(thread);
        let band = (1.0-smoothstep(0.017,0.182,strand))*(1.0-smoothstep(0.07,0.41,distance_band));
        let streak = (1.0-smoothstep(0.009,0.029,strand))*(1.0-smoothstep(0.028,0.19,distance_band));
        let stone = mix(vec3f(0.79,0.89,0.874),vec3f(1.09,1.043,0.897),drift.y);
        let grain = 0.912+0.154*flakes.x+0.076*band-0.184*streak;
        s.albedo = mat.color.rgb*in.color.rgb*stone*grain;
    }
    if SHADING == TUFA {
        // Flowstone laid down on the karst wall. The mineral ribs follow
        // the contour, with cracks and moss along the breaks in the crust.
        let p = in.extra.yzw;
        let axis = facet(p);
        let upright = axis.y < 0.99 * max(axis.x, axis.z);
        let uv = select(p.xz, vec2f(select(p.x, p.z, axis.x > 1.01 * axis.z), p.y), upright);
        let bed = noise(uv*vec2f(0.017,0.023)).rg;
        let drip = noise(uv*vec2f(0.132,0.014)).rgb;
        let pores = noise(uv*0.451).br;
        let f = uv.y*0.455 + sin(uv.x*0.132+0.17*p.z)*0.38 + bed.x*1.56 + drip.g*0.17;
        let fine = 1.0-smoothstep(0.057,0.43,fwidth(uv.y*0.455));
        let shelf = abs(fract(f)-0.5);
        let vein = smoothstep(0.38,0.468,shelf)*fine;
        let fissure = smoothstep(0.463,0.49,shelf)*fine;
        let stain = smoothstep(0.511,0.816,bed.y+0.28*drip.x+0.17*pores.x-0.248);
        let dark = mix(vec3f(0.351,0.571,0.498),vec3f(0.821,0.88,0.43),pores.y);
        let bands = mix(vec3f(0.651,0.751,0.83),vec3f(1.272,1.045,0.756),bed.y);
        let pit = smoothstep(0.688,0.924,pores.y)*0.157;
        let chalk = 0.723+0.382*drip.g+0.194*vein-0.551*fissure-pit;
        s.albedo = mat.color.rgb*in.color.rgb*mix(bands,dark,stain)*chalk*(0.763+0.454*t.r);
    }
    if SHADING == INLAY {
        // Alternating cut squares and quatrefoils. Bevel, mortar and
        // calcite bleed are continuous across neighbouring floor meshes.
        let p = in.extra.yzw;
        let axis = facet(p);
        let uv = select(p.xz, vec2f(select(p.x,p.z,axis.x > 1.01 * axis.z), p.y), axis.y < 0.99 * max(axis.x, axis.z));
        let scale = uv*0.647;
        let salt = noise(uv*0.159).rg;
        let warped = scale + (salt-0.5)*0.033;
        let fine = 1.0-smoothstep(0.029,0.238,max(fwidth(scale.x),fwidth(scale.y)));
        let r = abs(fract(warped)-0.5);
        let tile = noise((floor(warped)+0.5)*vec2f(0.125,0.064)).gb;
        let gap = max(max(r.x,r.y),0.597*(r.x+r.y));
        let edge = (0.126*smoothstep(0.431,0.472,gap)-0.548*smoothstep(0.467,0.498,gap))*fine;
        let lobe = vec2f(max(r.x,r.y)-0.139,min(r.x,r.y)*1.39);
        let leaf = abs(length(lobe)-0.121);
        let cut = (1.0-smoothstep(0.004,0.019,leaf))*fine;
        let diamond = smoothstep(0.49,0.528,gap);
        let wear = smoothstep(0.576,0.787,tile.y+salt.x*0.231);
        let patina = mix(vec3f(1.032,0.899,0.733),vec3f(0.427,0.691,0.742),tile.x);
        let pigment = mix(patina,vec3f(0.135,0.384,0.369),min(1.0,cut*wear+diamond*0.71));
        let light = mix(0.426+0.583*t.r+edge+0.182*salt.g,0.731+0.25*salt.x,diamond);
        s.albedo = mat.color.rgb*in.color.rgb*pigment*light;
    }
    if SHADING == BASALT {
        // Cooling joints run across the face of the cliff. The thin
        // pale bands weather fastest above the tide of the intake.
        let p = in.extra.yzw;
        let axis = facet(p);
        let upright = axis.y < 0.99 * max(axis.x, axis.z);
        let uv = select(p.xz, vec2f(select(p.x,p.z,axis.x > 1.01 * axis.z), p.y), upright);
        let ragged = noise(uv*0.123).rg;
        let vein = noise(uv*vec2f(0.031,0.049)).gb;
        let band = uv * select(vec2f(0.356,0.437),vec2f(0.489,0.263),upright);
        let seam = band + vec2f(vein.x*0.23,vein.y*0.34)+(ragged-0.51)*0.062;
        let joint = abs(fract(seam+vec2f(0.29*floor(seam.y),0.0))-0.5);
        let lip = max(joint.x,joint.y);
        let fine = 1.0-smoothstep(0.076,0.51,max(fwidth(band.x),fwidth(band.y)));
        let cells = noise((floor(seam)+0.426)*0.057).rgb;
        let crack = smoothstep(0.469,0.496,lip)*fine;
        let mica = smoothstep(0.806,0.943,ragged.y);
        let patina = 0.72+vein.y*0.412+ragged.x*0.207+mica*0.157;
        let ash = mix(vec3f(0.619,0.743,0.973),vec3f(1.18,0.971,0.883),cells.r);
        let bed = (0.838+0.26*cells.b-0.72*crack+0.197*smoothstep(0.411,0.474,lip)*fine);
        let salt = smoothstep(0.612,0.804,vein.x+0.193*(ragged.x-0.4));
        let colour = mix(ash,vec3f(1.37,1.63,1.524),salt*0.347);
        s.albedo=mat.color.rgb*in.color.rgb*bed*colour*patina*(0.65+0.63*t.r);
    }
    if SHADING == OBSIDIAN {
        let p = in.extra.yzw;
        let uv = p.xz+p.y*vec2f(0.162,0.818);
        let cloud = noise(uv*0.079).gb;
        let grain = noise(uv*0.286);
        let split = dot(uv,vec2f(1.46,0.753))+cloud.x*3.64+grain.x*0.12;
        let fine = 1.0-smoothstep(0.084,0.412,fwidth(split));
        let fault = (1.0-smoothstep(0.0,0.068,abs(fract(split)-0.5)))*fine;
        let streak = smoothstep(0.5,0.8,cloud.y+0.122*grain.g);
        let body = mix(vec3f(0.023,0.042,0.077),vec3f(0.069,0.238,0.261),streak);
        s.albedo = (body+vec3f(0.12,0.319,0.385)*fault)*mix(vec3f(0.34),in.color.rgb,0.712);
    }
    if SHADING == MAGMA {
        let p = in.world.xz;
        let time = g.eye.w;
        let pull = vec2f(0.0019,-0.0046)*time;
        let r = noise(p*0.0094+pull).rg;
        let shear = noise(p*0.021+r*0.05-pull*0.74).rb;
        let cell = noise(p*0.049+shear*0.031+pull);
        let detail = noise(p*0.172+r*0.03-pull).rg;
        let crust = shear.x*0.416+r.x*0.267+0.169*detail.g+0.193*cell.g;
        let cuts = abs(cell.r-0.51)*0.73+abs(shear.y-0.48)*0.19;
        let fissure = 1.0-smoothstep(0.027,0.101,cuts);
        let rock = mix(vec3f(0.047,0.027,0.052),vec3f(0.21,0.048,0.037),cell.b);
        let melt = mix(vec3f(1.112,0.097,0.014),vec3f(2.31,1.243,0.21),smoothstep(0.603,0.806,crust+0.127*fissure));
        s.albedo = mix(rock,melt,max(smoothstep(0.471,0.598,crust),fissure));
    }
    if SHADING == ASHLAR {
        // Split limestone laid in broken courses. Use metre-space joints
        // so the drip lines carry through the coping and the buttresses.
        let p = in.extra.yzw;
        let axis = facet(p);
        let upright = axis.y < 0.99 * max(axis.x, axis.z);
        let uv = select(p.xz, vec2f(select(p.x,p.z,axis.x > 1.01 * axis.z),p.y),upright);
        let course = uv * select(vec2f(0.915,1.276),vec2f(0.788,1.742),upright);
        let chips = noise(uv*0.196).rg;
        let grid = course + vec2f(0.47 * floor(course.y),0.0) + (chips-0.5)*vec2f(0.039,0.072);
        let r = abs(fract(grid)-0.5);
        let edge = max(r.x,0.98*r.y) + 0.096*min(r.x,r.y)*smoothstep(0.315,0.488,min(r.x,r.y));
        let fine = 1.0 - smoothstep(0.057,0.595,max(fwidth(course.x),fwidth(course.y)));
        let seam = smoothstep(0.439,0.496,edge)*fine;
        let fleck = noise((floor(grid)+0.5)*0.039).rgb;
        let drift = noise(uv*vec2f(0.028,0.013)).rb;
        let lime = mix(vec3f(0.61,0.661,0.724),vec3f(1.21,1.097,0.932),fleck.b);
        let pits = smoothstep(0.78,0.956,chips.g) * (0.079+0.21*seam);
        let bed = 1.0 - 0.62*seam + 0.169*smoothstep(0.398,0.432,edge)*fine-pits;
        let lichen = smoothstep(0.626,0.781,drift.y + 0.211*(chips.x-0.46) + 0.063*seam);
        let slab = mix(vec3f(0.92),lime,0.5+0.5*fine) * (0.688+0.356*drift.x+0.18*chips.x);
        let stain = mix(slab,vec3f(0.339,0.472,0.226),lichen*0.75);
        s.albedo = mat.color.rgb * in.color.rgb * bed * stain * (0.861+0.298*t.r);
    }
    if SHADING == SLATE {
        let p = in.extra.yzw;
        let slope = abs(cross(dpdx(p),dpdy(p)));
        let uv = select(p.zy,p.xy,slope.z>slope.x);
        let y = uv.y*1.861;
        let cell = vec2f(uv.x*1.944+0.5*floor(y),y);
        let dye = noise((floor(cell)+0.477)*0.061).rb;
        let scale = fract(cell);
        let lip = abs(scale.y-0.066-0.491*pow(abs(scale.x-0.5),2.0));
        let rim = 1.0 - smoothstep(0.02,0.096,min(lip,0.5-abs(scale.x-0.5)));
        let fine = 1.0 - smoothstep(0.07,0.97,max(fwidth(uv.x),fwidth(uv.y))*1.9);
        let cut = (0.83+0.37*dye.x)*(1.09-0.521*rim-0.219*scale.y);
        s.albedo = in.color.rgb*mat.color.rgb*mix(0.928,cut,fine)*(0.87+0.214*dye.y);
    }
    if SHADING == GLAZE {
        // Fired square tiles, a rolled edge and recessed salt-darkened grout.
        // Suppress the relief once a grout joint is smaller than a pixel.
        let p = in.extra.yzw;
        let n = abs(cross(dpdx(p),dpdy(p)));
        let tile = select(select(p.zy,p.xy,n.z>n.x),p.xz,n.y>max(n.z,n.x))*2.14;
        let chip = (noise(tile*0.237).rg-0.5)*0.023;
        let seam = abs(fract(tile+chip)-0.5);
        let edge = max(seam.x,seam.y);
        let glaze = noise((floor(tile)+0.5)*0.049).rb;
        let fine = 1.0-smoothstep(0.052,0.63,max(fwidth(tile.x),fwidth(tile.y)));
        let bed = mix(0.93,1.0-smoothstep(0.421,0.491,edge)*0.69,fine);
        s.albedo = mat.color.rgb * in.color.rgb * (0.80+0.35*glaze.x) * bed;
        s.albedo *= 0.97+0.06*t.r+0.05*glaze.y;
    }
    if SHADING == ORE {
        // Deposits are cut by the same dipping seam on both sides of a fissure.
        // Filter before computing the height gradient to avoid distant flicker.
        let p = in.extra.yzw;
        let q = p.xz + vec2f(-0.46,0.613) * p.y;
        let shift = noise(q * 0.011).rg;
        let salts = noise(q * 0.142).rg;
        let line = p.y + 0.191 * p.x - 0.127 * p.z + 7.6 * shift.y + 0.419 * salts.y;
        let strata = noise(vec2f((p.x+p.z)*0.002, line*0.039)).rg;
        let dip = line * 0.163;
        let seam = abs(fract(dip)-0.5);
        let fine = 1.0 - smoothstep(0.031,0.416,fwidth(dip));
        let ore = smoothstep(0.451,0.496,seam) * smoothstep(0.57,0.757,shift.x+0.18*(salts.x-0.5)) * fine;
        let ribs = cos(23.0 * dip + shift.x) * 0.065 * (1.0-smoothstep(0.018,0.121,fwidth(dip)));
        let band = mix(vec3f(0.632,0.477,0.59),vec3f(1.21,1.22,1.11),smoothstep(0.21,0.78,strata.g));
        let cut = smoothstep(0.45,0.53,strata.r) * (1.0-smoothstep(0.55,0.59,strata.r));
        let rock = s.albedo * band * (0.71 + 0.449 * salts.r + 0.178 * shift.g + ribs - 0.116*cut*fine);
        s.albedo = mix(rock, mix(vec3f(0.045,0.222,0.238),vec3f(0.208,0.55,0.409),salts.y),ore);
    }
    if SHADING == RIME {
        // Packed layers run through the glacier. Wind deposits a finer,
        // brighter crust only on upward-facing shelves.
        let p = in.extra.yzw;
        let uv = p.xz + p.y * vec2f(0.53,0.28);
        let drift = noise(uv * 0.069);
        let dust = noise(uv * 0.83).g;
        let seam = sin(p.y * 5.4 + drift.x * 6.0 + 0.8 * sin(p.z * 0.76));
        let crust = smoothstep(0.37,0.89,normalize(in.normal).y + 0.18*(drift.y-0.5));
        let layer = smoothstep(0.81,0.97,seam) * (1.0 - smoothstep(0.1,0.68,fwidth(seam)));
        let ice = mix(vec3f(0.38,0.62,0.88),vec3f(0.68,1.04,1.21),drift.x+layer*0.25);
        s.albedo *= mix(ice,vec3f(1.19,1.06,1.02),crust) * (0.94 + 0.15 * dust);
    }
    if SHADING == TIMBER {
        // Follow the local fibres when a plank or an entire basket moves.
        // The two frequencies are filtered separately before differentiating
        // the surface so distant roof ridges stay steady while running.
        let wood = in.uv;
        let rings = noise(wood * vec2f(0.26,0.043)).gb;
        let phase = wood.x * 58.0 + 2.3 * rings.x + 0.4 * sin(wood.y * 12.0);
        let fine = 1.0 - smoothstep(0.44,2.6,fwidth(phase));
        let streak = 0.5 + 0.5 * sin(phase + 0.5 * sin(phase * 2.0));
        let split = smoothstep(0.62,0.83,rings.y) * smoothstep(0.74,0.96,streak);
        let fibre = (0.12 * (streak - 0.5) - 0.44 * split) * fine;
        s.albedo *= 0.87 + rings.x * 0.28 + fibre;
    }
    s.alpha = t.a * mat.color.a * in.color.a;
    // A brow that turns away from the camera would lie across the locks at the side.
    if VEILED { s.alpha *= 0.65 * smoothstep(0.18, 0.50, dot(normalize(in.normal), normalize(g.eye.xyz - in.world))); }
    // Without a glow the second texture holds shading data.
    if !SIMPLE || SKINNED || max(mat.emissive.r, max(mat.emissive.g, mat.emissive.b)) > 0.0 {
        s.map = textureSample(emissive_tex, mat_smp, in.uv).rgb;
        s.emissive = s.map * mat.emissive.rgb;
    }
    return s;
}

// Burning edge of dissolving objects; discards what is gone.
fn dissolve(in: VsOut) -> vec3f {
    if !FADES || in.fx.y <= 0.0 { return vec3f(0.0); }
    // People just fade, and so does what they carry: a negative flash marks it.
    if SKINNED || in.fx.x < 0.0 {
        if dither(in.clip.xy) < in.fx.y { discard; }
        return vec3f(0.0);
    }
    let n = noise(in.world.xy * 0.35 + in.world.zz * 0.27).r * 0.8 + noise(in.world.zy * 1.1).g * 0.2;
    let edge = n - in.fx.y * 1.05;
    if edge < 0.0 { discard; }
    return vec3f(0.35, 1.6, 1.8) * smoothstep(0.09, 0.0, edge) * 2.0;
}

// Fades characters that get too close to the lens, and leaves: the camera passes through the crowns of trees.
fn near_fade(in: VsOut) {
    if SHADING == FOLIAGE && CUTOUT { if distance(in.world, g.eye.xyz) < 0.8 + 1.7 * dither(in.clip.xy) { discard; } }
    if SKINNED && FADES { if distance(in.world, g.eye.xyz) < 0.3 + 0.5 * dither(in.clip.xy) { discard; } }
}

// Light of the room for characters. They take on its colour and its glow but none of its darkness: whoever is played has to stand out
// in every corner.
var<private> room_tint: vec3f = vec3f(1.0);

// Skylight for characters: closer to neutral, so that skin keeps its hue, and never too dark to read.
fn character_ambient(n: vec3f) -> vec3f {
    let a = ambient_light(n) * room_tint;
    return max(mix(vec3f(luma(a)), a, 0.3) * 1.06, vec3f(0.44, 0.44, 0.48));
}

// Shade colour of the scenery, softened so that pale stone does not turn blue.
fn scenery_shade() -> vec3f { return mix(mat.shade.rgb, vec3f(luma(mat.shade.rgb)), 0.48) * 1.06; }

// Shade colour of characters, lifted so that the dark side stays fresh instead of muddy.
fn character_shade() -> vec3f {
    let c = mat.shade.rgb;
    return min(mix(c, vec3f(luma(c)), 0.30) * 1.16, vec3f(1.0));
}

// Sunlight for characters, less yellow than on the ground.
fn character_sun() -> vec3f {
    let c = g.sun_color.rgb;
    return mix(c, vec3f(max(c.r, max(c.g, c.b))), 0.45);
}

fn warm_edge(albedo: vec3f, lit: f32) -> vec3f {
    return saturation(albedo, 1.5) * vec3f(1.0, 0.42, 0.2) * (lit * (1.0 - lit) * 4.0) * 0.16;
}

// Line of light along the silhouette: sunny on the side of the sun, wide against it, and in the shade a thin one from the sky.
fn rim(n: vec3f, v: vec3f, shadow: f32) -> vec3f {
    let grazing = 1.0 - max(dot(n, v), 0.0);
    let against = max(-dot(v, g.sun_dir.xyz), 0.0);
    let sunny = smoothstep(0.0, 0.25, dot(n, g.sun_dir.xyz) + 0.35 * against) * shadow;
    let sky = mix(g.sky_horizon.rgb, vec3f(0.75, 0.85, 1.0) * max(luma(g.ambient.rgb), 0.3), g.player.w);
    let above = 0.55 + 0.45 * n.y;
    return g.sun_color.rgb * (0.30 + 0.75 * against) * sunny * smoothstep(0.66, 0.74, grazing)
        + sky * 0.34 * (1.0 - sunny) * above * smoothstep(0.70, 0.80, grazing);
}

fn toon(in: VsOut, n: vec3f, v: vec3f, s: Surface, around: vec3f) -> vec3f {
    let ndl = dot(n, g.sun_dir.xyz);
    var lit = smoothstep(0.02, 0.24, ndl);
    if lit > 0.0 { lit *= sun_visibility(in.world, n, 0.0); }
    // Hand-painted variation so that large surfaces do not look flat.
    let own = select(in.world, in.extra.yzw, in_relief() || SHADING == WARE);
    let brush = noise(own.xz * 0.045 + own.yy * vec2f(0.031, 0.057)).r - 0.5;
    let albedo = s.albedo * (1.0 + vec3f(0.16, 0.10, 0.02) * brush);
    let dark = albedo * scenery_shade() * ambient_light(n) * around;
    let bright = albedo * g.sun_color.rgb * (0.78 + 0.22 * max(ndl, 0.0));
    return mix(dark, max(bright, dark), lit) + warm_edge(albedo, lit) * 0.7 * (1.0 - g.player.w);
}

// One drawn highlight of the sun on a smooth belly.
fn polish(p: vec3f, n: vec3f, v: vec3f) -> vec3f {
    let shine = smoothstep(0.90, 0.94, dot(reflect(-v, n), g.sun_dir.xyz));
    if shine <= 0.0 { return vec3f(0.0); }
    return g.sun_color.rgb * (0.15 * shine * sun_visibility(p, n, 0.0));
}

// Derive a surface gradient from the painted joints, without depending
// on a tangent basis (pillars, vaults and the radial floors all differ).
fn relief_normal(in: VsOut, normal: vec3f, source: Surface) -> vec3f {
    let p = in.world;
    let local = in.extra.yzw;
    let uv = local.xz + local.y * vec2f(0.43, 0.87);
    let grain = noise(uv * 0.38).gb;

    let near = 1.0 - smoothstep(9.0, 31.0, distance(g.eye.xyz, p));
    var n = normal;
    if !SIMPLE {
        let height = luma(source.albedo) * 0.048 + grain.x * 0.004;
        let dx = dpdx(p);
        let dy = dpdy(p);
        let a = cross(dy, n);
        let b = cross(n, dx);
        let det = dot(dx, a);
        let slope = (a * dpdx(height) + b * dpdy(height)) * sign(det) / max(abs(det), 0.0000001);
        // Around a narrow edge the painting jumps from one side to the other within a few pixels. Taken for a relief it would be a dotted line.
        let bend = length(dpdx(normal)) + length(dpdy(normal));
        let calm = 1.0 - smoothstep(0.015, 0.06, bend);
        n = normalize(n - slope * (calm * near * 0.72 / max(length(slope), 0.62)));
    }
    return n;
}

fn relief(in: VsOut, n: vec3f, v: vec3f, source: Surface, around: vec3f) -> vec3f {
    let p = in.world;
    let local = in.extra.yzw;
    let uv = local.xz + local.y * vec2f(0.43, 0.87);
    let grain = noise(uv * 0.38).gb;
    let wash = noise(uv * 0.045).r;
    let near = 1.0 - smoothstep(9.0, 31.0, distance(g.eye.xyz, p));
    let facing = max(0.0, dot(n, v));
    let rim = pow(1.0 - facing, 3.0);
    let r = reflect(-v, n);
    let sun = max(0.0, dot(r, g.sun_dir.xyz));
    let sky = mix(g.fog.rgb * 0.36, g.sky_horizon.rgb, smoothstep(-0.3, 0.4, r.y));
    var s = source;
    if SHADING == WEAVE {
        return toon(in,n,v,s,around)+sky*(0.031*rim+0.058*rim*grain.x);
    }
    if SHADING == ALABASTER {
        let glint = pow(sun,31.0)*sun_visibility(p,n,0.0);
        let edge = sky * (0.028+0.225*rim);
        return toon(in,n,v,s,around)+edge+g.sun_color.rgb*glint*0.308;
    }
    if SHADING == OBSIDIAN {
        let flash = pow(sun,87.0)*sun_visibility(p,n,0.0);
        let rainbow = mix(vec3f(0.092,0.42,0.5),vec3f(0.43,0.126,0.31),grain.g);
        let veil = sky*(0.173+0.57*rim)+rainbow*(0.104+0.197*rim);
        return toon(in,n,v,s,around)+veil+g.sun_color.rgb*flash;
    }
    if SHADING == RIME {
        let crust = smoothstep(0.45,0.92,n.y);
        let glint = pow(sun,27.0) * sun_visibility(p,n,0.0);
        let bounce = vec3f(0.06,0.20,0.32) * (0.27 + 0.7*grain.x) * (1.0-crust);
        let edge = sky * (0.07 + 0.53 * rim * (1.0-0.74*crust));
        return toon(in,n,v,s,around) + bounce + edge + g.sun_color.rgb * glint * (0.47-0.29*crust);
    }
    if SHADING == BRONZE {
        let tarnish = smoothstep(0.59, 0.76, wash + 0.28 * (grain.y - 0.5));
        s.albedo = mix(s.albedo, vec3f(0.042, 0.19, 0.16), tarnish * 0.78);
        let highlight = pow(sun, 45.0) * sun_visibility(p, n, 0.0);
        return toon(in, n, v, s, around) + (sky * (0.14 + rim * 0.43) + g.sun_color.rgb * highlight) * (1.0 - tarnish);
    }
    let stain = g.water.z + 0.35 + wash * 0.9 + grain.y * 0.16 - p.y;
    let outside = max(g.water_bounds.xy - p.xz, p.xz - g.water_bounds.zw);
    let bank = max(outside.x, outside.y);
    var wet = smoothstep(-0.33, 0.35, stain) * (1.0 - smoothstep(0.0, 3.1, bank));
    if SHADING == TIMBER {
        let drip = noise(uv * vec2f(0.17,0.014)).r;
        wet = max(wet, 0.52 * smoothstep(0.57, 0.84, wash + 0.26 * (drip - 0.4)));
    }
    if SHADING == ASHLAR {
        let weather = noise(uv*0.021).gr;
        let run = noise(vec2f(local.x+local.z,0.093*local.y)*0.104).g;
        let patina = weather.r+0.236*(run-0.5)+0.141*(grain.x-0.5);
        let slick = smoothstep(0.518,0.703,patina);
        // Years of damp, for walls. A thing that is moved about has dried.
        wet = max(wet, slick*(0.353+0.458*max(0.0,n.y))*step(distance(p,local),0.01));
    }
    if SHADING == TUFA || SHADING == INLAY {
        let dew = noise(vec2f(local.x+local.z,0.162*local.y)*0.137).b;
        let seep = smoothstep(0.571,0.769,wash+0.239*dew+0.079*(grain.x-0.47));
        wet = max(wet, seep*select(0.601,0.367,SHADING==INLAY));
    }
    if SHADING == BASALT {
        let frost = noise(uv*vec2f(0.092,0.016)).r;
        wet = max(wet, 0.413*smoothstep(0.384,0.651,wash+0.13*frost));
    }
    if SHADING == SLATE { wet = max(wet,0.42+0.21*grain.x); }
    let submerged_depth = g.water.w - p.y;
    let below = smoothstep(-0.05, 0.28, submerged_depth) * (1.0 - smoothstep(0.0, 0.15, bank));
    let moss = smoothstep(0.48, 0.73, wash + 0.2 * (grain.x - 0.5)) * wet;
    s.albedo *= 0.79 + wash * 0.33 + near * (grain.x - 0.5) * 0.17;
    s.albedo *= mix(vec3f(1.0), vec3f(0.42, 0.61, 0.66), wet);
    s.albedo = mix(s.albedo, vec3f(0.06, 0.145, 0.095), moss * 0.64);
    var c = toon(in, n, v, s, around);
    let shine = (sky * (0.1 + rim * 0.55) + pow(sun, 38.0) * g.sun_color.rgb) * wet * (1.0 - below);
    c += shine * (0.45 + 0.55 * sun_visibility(p, n, 0.0));
    if SHADING == ORE {
        let mica = smoothstep(0.653,0.797,grain.x) * near;
        c += g.sun_color.rgb * (pow(sun,37.0) * 0.69 + 0.071 * rim) * mica * sun_visibility(p,n,0.0);
    }
    if SHADING == GLAZE {
        let enamel = (sky * (0.048+0.35*rim) + g.sun_color.rgb*pow(sun,66.0)*sun_visibility(p,n,0.0));
        c += enamel * (0.82 - 0.55*below) * (1.0-0.52*moss);
    }
    if below > 0.0 && !SIMPLE {
        let a = noise(uv * 0.076 + g.eye.w * vec2f(0.005,0.012)).r;
        let b = noise(uv.yx * 0.084 - g.eye.w * vec2f(0.01,0.007)).g;
        let lace = 1.0 - smoothstep(0.0, 0.052, abs(a - b));
        c += vec3f(0.055, 0.21, 0.2) * lace * below * exp(-submerged_depth * 0.25);
    }
    return c;
}

// Leaves of a tree or bush. The light follows the round crown in three painted tones, whose borders run along the leaves.
fn crown(in: VsOut, v: vec3f, s: Surface, around: vec3f) -> vec3f {
    let n = normalize(in.normal);
    let leaf = s.albedo.g / max(in.color.g, 1e-3) - 0.8;
    // The lift skips the shadows of the neighbouring leaves, which would only speckle; the rest falls leaf by leaf, not across the flat cards.
    var shadow = in.extra.z;
    if !SIMPLE { shadow = sun_visibility(in.world + vec3f(0.0, 2.0 * leaf, 0.0), n, 1.3); }
    let facing = dot(normalize(n + vec3f(0.0, 0.4, 0.0)), g.sun_dir.xyz) + leaf * 0.6;
    let lit = smoothstep(-0.05, 0.25, facing) * shadow;
    let top = smoothstep(0.70, 0.88, facing) * shadow;
    let patches = noise(in.world.xz * 0.021).r - 0.5;
    let albedo = saturation(s.albedo, 0.95) * (1.0 + vec3f(0.60, 0.22, -0.1) * patches);
    let bright = albedo * g.sun_color.rgb * mix(1.0, 1.3, top);
    // Against the sun the leaves let some light through, most of all at the thin border of the crown.
    let against = smoothstep(0.1, 0.8, dot(-v, g.sun_dir.xyz)) * shadow;
    let border = smoothstep(0.3, 0.9, 1.0 - max(dot(n, v), 0.0));
    // Green turns cool in the shade, gold and blossom stay warm.
    let tint = mix(vec3f(0.56, 0.42, 0.50), mat.shade.rgb * 1.7, smoothstep(-0.05, 0.10, in.color.g - in.color.r));
    let dark = albedo * tint * ambient_light(n) * around;
    let glow = albedo * g.sun_color.rgb * vec3f(1.1, 1.0, 0.45) * against * (0.2 + border);
    return mix(dark, max(bright, dark), lit) + glow;
}

fn foliage(in: VsOut, n0: vec3f, v: vec3f, s: Surface, around: vec3f) -> vec3f {
    if in.extra.y > 0.5 { return crown(in, v, s, around); }
    let n = normalize(mix(n0, vec3f(0.0, 1.0, 0.0), 0.65));
    var shadow = in.extra.z;
    if !SIMPLE { shadow = sun_visibility(in.world, vec3f(0.0, 1.0, 0.0), 0.05); }
    let lit = smoothstep(0.0, 0.45, dot(n, g.sun_dir.xyz)) * shadow;
    let tip = in.extra.w;
    let patches = noise(in.world.xz * 0.021).r - 0.5;
    var albedo = saturation(s.albedo, 0.92) * (1.0 + vec3f(0.60, 0.22, -0.1) * patches) * mix(0.8, 1.08, tip);
    let gust = smoothstep(0.6, 1.0, gusts(in.world.xz)) * min(0.3 + length(g.wind.xz) * 0.25, 1.4);
    albedo += albedo * vec3f(0.5, 0.5, 0.2) * gust * tip * 0.35;
    // Without the sun only depth tells the blades apart: dark between the roots, sky on the tips. From afar it would speckle.
    let near = smoothstep(45.0, 10.0, distance(in.world, g.eye.xyz));
    let depth = select(1.0 + near * mix(-0.30, 0.40, smoothstep(0.0, 0.6, tip)), 1.0, CUTOUT);
    let dark = albedo * scenery_shade() * ambient_light(n) * around * depth;
    let bright = albedo * g.sun_color.rgb * 1.22;
    let through = pow(max(dot(-v, g.sun_dir.xyz), 0.0), 3.0) * shadow * tip;
    return mix(dark, max(bright, dark), lit) + albedo * vec3f(1.0, 0.9, 0.3) * through * 0.6;
}

// Shade of characters from `lit` = 0 to 1, with a warm seam where both meet.
fn two_tone(albedo: vec3f, shade: vec3f, ambient: vec3f, bright: vec3f, lit: f32) -> vec3f {
    let dark = albedo * shade * ambient;
    return mix(dark, max(bright, dark), lit) + warm_edge(albedo, lit);
}

// Relief of the cloth: the folds and seams of the fine garment, baked by tools/kaia_sew.py
// along the directions in which its texture runs.
fn cloth_normal(in: VsOut, n: vec3f, map: vec3f) -> vec3f {
    let a = dpdx(in.world);
    let b = dpdy(in.world);
    let ua = dpdx(in.uv);
    let ub = dpdy(in.uv);
    let side = sign(ua.x * ub.y - ua.y * ub.x);
    if map.b < 0.1 || side == 0.0 { return n; }
    let t = (a * ub.y - b * ua.y) * side;
    let w = (b * ua.x - a * ub.x) * side;
    let along = t - n * dot(t, n);
    let down = w - n * dot(w, n);
    let d = map.rg * 2.0 - 1.0;
    let up = sqrt(max(0.02, 1.0 - dot(d, d)));
    return normalize(n * up + along * (d.x / max(length(along), 1e-9)) + down * (d.y / max(length(down), 1e-9)));
}

// What the fibres do to the light: x = dye, y = shift of the shadow edge, z = gloss when dry, w = fuzz at the rim.
// Without a map the material follows from the alpha of the atlas.
fn fibres(in: VsOut, s: Surface) -> vec4f {
    var kind = s.map.b;
    if kind < 0.1 { kind = select(0.25, 0.98, s.alpha < 0.45); }
    let p = in.extra.xyz * 1000.0;
    let uv = p.xy + p.z * vec2f(0.587, 0.913);
    // Threads fade before a pixel covers them, larger grain remains.
    let fine = 1.0 - smoothstep(0.35, 1.3, s.weave);
    let grain = noise(uv * 0.0061).rg - 0.5;
    let nap = noise(uv * 0.031).gb - 0.5;
    if kind < 0.36 {
        // Twill: diagonal ribs over a faintly uneven dye.
        let rib = sin((uv.x + uv.y * 0.77) * 2.6) * fine;
        return vec4f(0.055 * rib + 0.07 * grain.x + 0.06 * nap.x, 0.05 * nap.y + 0.03 * rib, 0.035, 0.05);
    }
    if kind < 0.6 { return vec4f(0.05 * grain.x, 0.02 * nap.x, 0.20, 0.0); }
    if kind < 0.86 { return vec4f(0.16 * nap.x + 0.10 * nap.y * fine, 0.20 * nap.y, 0.0, 0.17); }
    // Hide: pores and worn patches.
    return vec4f(0.10 * grain.x + 0.10 * nap.x, 0.05 * nap.y, 0.26 + 0.3 * grain.y, 0.0);
}

// Skin, and every toon part of a skinned mesh. Half transparent texels are metal.
fn skin_or_cloth(in: VsOut, n: vec3f, v: vec3f, source: Surface) -> vec3f {
    var s = source;
    var fibre = vec4f(0.0);
    if SHADING == OUTFIT {
        fibre = fibres(in, s) * (1.0 - smoothstep(0.73, 0.94, s.alpha)) * smoothstep(0.04, 0.25, s.alpha);
        // Wet threads lie flat and stick together.
        fibre *= vec4f(1.0, 0.5, 1.0, 0.1) + vec4f(0.0, 0.5, 0.0, 0.9) * (1.0 - smoothstep(0.0, 0.7, in.extra.w));
        s.albedo *= 1.0 + fibre.x;
    }
    let ndl = dot(n, g.sun_dir.xyz) + fibre.y;
    // The lift skips noisy self-shadowing but keeps the shadows of the world.
    // Where the shade under her chin is painted the sun adds none of its own, until it stands behind her.
    var painted = 0.0;
    if SHADING == OUTFIT { painted = smoothstep(0.945, 0.955, s.alpha) * smoothstep(0.985, 0.970, s.alpha) * smoothstep(0.85, 0.55, in.face_sun.y); }
    let shadow = sun_visibility(in.world, n, 0.10 + 0.28 * painted);
    let lit = max(smoothstep(0.0, 0.10, ndl), painted) * shadow;
    let ambient = character_ambient(n);
    let sun = character_sun() * 1.04;
    var metal = 0.0;
    if !CUTOUT && !BLENDED && SHADING == SKIN { metal = clamp(2.0 - 2.0 * s.alpha, 0.0, 1.0); }
    // Gold stays warm in the shade.
    var shade = mix(character_shade(), vec3f(0.98, 0.78, 0.55), metal);
    if SHADING == OUTFIT {
        // Opaque atlas. Alpha distinguishes steel, leather, cotton and skin.
        metal = 1.0 - smoothstep(0.04, 0.25, s.alpha);
        let fabric = mix(vec3f(0.59, 0.52, 0.57), vec3f(0.65, 0.64, 0.57), smoothstep(0.38, 0.62, s.alpha));
        // Light wanders through fur, so its shadows stay pale.
        let fur = smoothstep(0.62, 0.72, s.map.b) * smoothstep(0.88, 0.78, s.map.b) * smoothstep(0.35, 0.6, luma(s.albedo));
        let fabric_shade = mix(fabric, vec3f(0.86, 0.82, 0.80), fur);
        shade = mix(mix(fabric_shade, character_shade(), smoothstep(0.73, 0.94, s.alpha)), vec3f(0.68, 0.73, 0.82), metal);
    }
    var c = two_tone(s.albedo, shade, ambient, s.albedo * sun, lit);
    // Polished: it mirrors the sky where it looks up, and the ground below the horizon.
    let up = dot(n, vec3f(g.view[0].y, g.view[1].y, g.view[2].y));
    let ground = 0.20 * smoothstep(0.05, -0.15, up);
    let glint = smoothstep(0.30, 0.38, up) * smoothstep(0.75, 0.6, up);
    c += metal * (mix(ambient * 0.5, sun * 0.6, lit) * (0.15 + s.albedo) * glint - c * ground);
    if SHADING == OUTFIT {
        // Leather and nylon keep a soft sheen, wool glows at its edge.
        let half_way = max(0.0, dot(n, normalize(g.sun_dir.xyz + v)));
        let sheen = (smoothstep(0.80, 0.98, half_way) * sun * lit + 0.25 * smoothstep(0.3, 0.9, up) * mix(ambient * 0.5, sun, lit)) * (0.10 + 0.5 * s.albedo);
        let edge = 1.0 - clamp(dot(n, v), 0.0, 1.0);
        c += fibre.z * sheen + fibre.w * edge * edge * (ambient + sun * lit) * (0.15 + s.albedo);
    }
    if SHADING == OUTFIT && in.extra.w > 0.001 {
        // Water fills the fibres, reducing scattered light. The much smoother
        // surface of wet leather catches narrower highlights. Always opaque.
        let flesh = smoothstep(0.74, 0.94, s.alpha);
        let cotton = smoothstep(0.39, 0.61, s.alpha) * (1.0 - flesh);
        let leather = max(0.0, 1.0 - cotton - flesh - metal);
        let damp = smoothstep(0.0, 0.9, in.extra.w);
        let film = in.extra.w * in.extra.w;
        let reflection = reflect(-v, n);
        let gloss = pow(max(0.0, dot(reflection, g.sun_dir.xyz)), 26.0 + leather * 42.0) * shadow;
        let fresnel = pow(1.0 - clamp(dot(n, v), 0.0, 1.0), 4.0);
        c *= 1.0 - damp * (0.46 * cotton + 0.31 * leather + 0.044 * flesh);
        let sky = ambient * vec3f(0.71, 0.84, 1.0) * (0.055 - 0.04 * leather + 0.24 * fresnel);
        c += film * (sky + sun * gloss * (0.47 + 0.35 * leather)) * (0.18 * cotton + 0.58 * leather + 0.14 * flesh + 0.31 * metal);
    }
    return c + rim(n, v, shadow) * (0.35 + s.albedo);
}

// The shape of the shadow is painted, see `face_thresholds` in tools/build_kaia.py; normals would draw every bump of the cheeks.
fn face(in: VsOut, n: vec3f, v: vec3f, s: Surface) -> vec3f {
    let shadow = sun_visibility(in.world, n, 0.38);
    let turned = mix(s.map.g, s.map.r, in.face_sun.x);
    // The shadow of the fringe is sharp beside the locks and soft above the brows.
    let fringe = smoothstep(-0.03, 0.36, s.map.b - in.face_sun.z);
    let form = smoothstep(-0.018, 0.018, turned - in.face_sun.y) * fringe;
    // Alpha: how deep the shade of the face gets. Its front stays fair until the sun is behind her.
    let depth = mix(s.alpha, 1.0, smoothstep(0.55, 0.85, in.face_sun.y));
    let lit = (1.0 - depth * (1.0 - form)) * shadow;
    let ambient = character_ambient(vec3f(0.0, 0.3, 0.0));
    let dark = s.albedo * character_shade() * ambient;
    let bright = s.albedo * character_sun() * 1.04;
    return mix(dark, max(bright, dark), lit) + rim(n, v, shadow) * 0.2;
}

// Drawn like the sheets: flat colour, two steps of shade that grow out of wedges along the strands, a few strokes of the pen and short
// gleams. tools/kaia_hair.py paints where they go, `tone_lock`; how much of each shows follows the light and the camera.
const HAIR_SHADE = vec3f(0.76, 0.60, 0.48);
const HAIR_DEEP = vec3f(0.48, 0.32, 0.20);

fn hair(in: VsOut, n: vec3f, v: vec3f, s: Surface) -> vec3f {
    let shadow = sun_visibility(in.world, n, 0.30);
    let strand = s.map.g;
    let ndl = dot(n, g.sun_dir.xyz);
    let lit = smoothstep(-0.05, 0.05, ndl + 0.5 * (strand - 0.5)) * shadow;
    // Shelter: 1 deep between the locks, where little light gets in.
    let shelter = 1.0 - s.alpha;
    let soft = max(s.edge * 0.8, 0.015);
    let fair = smoothstep(-soft, soft, strand - 0.26 - 0.80 * shelter);
    let mild = smoothstep(-soft, soft, strand - max(0.05, 0.95 * shelter - 0.40));
    var tone = mix(HAIR_DEEP, mix(HAIR_SHADE, vec3f(1.0), fair), mild);
    // The pen keeps its width on the screen. Strokes that would crowd together in the distance are left out.
    let texel = max(s.weave, 1e-6);
    let dist = distance(in.world, g.eye.xyz);
    let nib = 0.28 * line_width(dist) / (0.966 * g.misc.x * g.screen.w * dist);
    let ink = smoothstep(nib + 0.5, nib - 0.5, s.map.b * 0.012 / texel) * smoothstep(12.0, 32.0, 0.06 / texel);
    tone *= mix(vec3f(1.0), vec3f(0.52, 0.34, 0.23), 0.85 * ink);

    // Gleams sit at a fixed height as seen by the camera, so they slide over the crown as either moves. The head is taken as a sphere,
    // which keeps them in one row over all locks.
    let r = length(in.extra.xyz);
    let head = smoothstep(0.170, 0.145, r);
    let round = mix(n, normalize(mix(n, in.extra.xyz / r, 0.72)), head);
    let up = dot(round, vec3f(g.view[0].y, g.view[1].y, g.view[2].y));
    // On the tails, which fall steeply, they sit a little lower and fade out below the shoulders.
    let middle = mix(0.41, 0.50, head);
    let crown = max(head, 0.8 * smoothstep(-0.35, -0.10, in.extra.y)) * smoothstep(0.0, 0.45, dot(round, v));
    let gleam = s.map.r * 2.0 - 1.0;
    let size = 0.13 * abs(gleam);
    let spark = smoothstep(0.0, 0.05, size - abs(up - middle - 0.07 * sign(gleam))) * crown * fair;
    let glow = smoothstep(0.16, 0.02, abs(up - middle)) * crown * fair;

    // A little below white, which leaves headroom for the shine.
    let bright = s.albedo * character_sun() * 0.95;
    let ambient = character_ambient(n);
    let dark = s.albedo * mat.shade.rgb * ambient;
    let c = mix(dark, max(bright, dark), lit) * tone;
    // Cream in the light around her, so that it stands out in the shade as well.
    let cream = mix(ambient * vec3f(1.0, 0.92, 0.76), character_sun() * vec3f(1.0, 0.97, 0.86), lit);
    // Water deepens the colour and joins the gleams on the locks.
    let wet = in.extra.w;
    let lock = c * (1.0 - vec3f(0.22, 0.26, 0.30) * wet);
    let streak = smoothstep(0.03, -0.01, abs(up - middle - 0.03 * gleam) - 0.03 - 0.12 * abs(gleam)) * crown;
    let shine = mix(0.24 * glow + 0.55 * spark, 0.70 * streak, wet);
    return mix(lock, max(lock, cream), shine * (1.0 - 0.8 * ink)) + rim(n, v, shadow) * (0.3 + s.albedo) * mix(0.5, 1.0, fair);
}

// Eyes gather light: they are always a little brighter than the face around them.
fn eye(in: VsOut, n: vec3f, v: vec3f, s: Surface) -> vec3f {
    let shadow = sun_visibility(in.world, n, 0.38);
    let light = mix(character_ambient(vec3f(0.0, 0.3, 0.0)), character_sun(), shadow * smoothstep(0.75, 0.45, in.face_sun.y));
    return s.albedo * max(light * 1.10, vec3f(0.66));
}

// Coloured light on vivid paint: gold trims stay gold next to a turquoise crystal instead of turning green.
fn kept_hue(light: vec3f, albedo: vec3f) -> vec3f {
    let high = max(albedo.r, max(albedo.g, albedo.b));
    let vivid = 1.0 - min(albedo.r, min(albedo.g, albedo.b)) / max(high, 1e-3);
    return mix(light, vec3f(luma(light)), 0.7 * vivid * vivid * g.player.w);
}

fn shade(in: VsOut, n: vec3f, v: vec3f, s: Surface) -> vec3f {
    var c = s.albedo;
    if SHADING == UNLIT || SHADING == MAGMA { return c; }
    var around = vec4f(1.0);
    var open = 1.0;
    if SKINNED {
        let light = room_light(in.world, n).light;
        let level = luma(light);
        room_tint = mix(vec3f(1.0), light / max(level, 0.05), 0.2) * (1.0 + 0.12 * g.player.w + 0.3 * clamp(level - 1.0, 0.0, 0.5));
    } else {
        if SHADING == FOLIAGE { around = in.around; } else { around = scenery_light(in.world, n); }
        open = clamp((around.w - 0.4) / 0.6, 0.0, 1.0) * (1.0 - g.player.w);
        // Indoors lamps draw pools of light on floors and walls.
        around.w *= 1.0 + 0.8 * g.player.w;
        // Things to fight, push or pick up stand out from the walls of a dark hall.
        if in.extra.x > 0.5 { around = max(around, vec4f(0.62, 0.66, 0.74, 0.0)); }
        around = vec4f(kept_hue(around.rgb, s.albedo), around.w);
    }
    if in_relief() { c = relief(in, n, v, s, around.rgb); }
    else if SHADING == WARE { c = toon(in, n, v, s, around.rgb) + polish(in.world, n, v); }
    else if SHADING == CLOTH { c = toon(in, n, v, s, around.rgb) + sheer(in.world, n, s.albedo); }
    else if SHADING == TOON {
        if SKINNED { c = skin_or_cloth(in, n, v, s); } else { c = toon(in, n, v, s, around.rgb); }
    } else if SHADING == SKIN || SHADING == OUTFIT { c = skin_or_cloth(in, n, v, s); }
    else if SHADING == FACE { c = face(in, n, v, s); }
    else if SHADING == HAIR { c = hair(in, n, v, s); }
    else if SHADING == EYE { c = eye(in, n, v, s); }
    else if SHADING == FOLIAGE { c = foliage(in, n, v, s, around.rgb); }
    // Lamps wrap around the face, which has to stay clean.
    let wrap = select(0.35, 1.0, SHADING == FACE || SHADING == EYE);
    var lamps = point_lights(in.world, n, wrap, select(g.player.w, 0.0, SKINNED)) * around.w;
    if !SKINNED { lamps = kept_hue(lamps, s.albedo); }
    c += s.albedo * lamps;
    if !SKINNED && SHADING != FOLIAGE { c = rained(c, in.world, n, v, open); }
    return c + s.albedo * torch_light(in.world, n, wrap * 0.5);
}

// Stone under the rain: darker, with the sky in its film of water and in the puddles of its hollows.
fn rained(c: vec3f, p: vec3f, n: vec3f, v: vec3f, open: f32) -> vec3f {
    let wet = g.weather.w * smoothstep(0.3, 0.75, open);
    if wet < 0.01 { return c; }
    let up = smoothstep(0.3, 0.9, n.y);
    let dark = c * (1.0 - wet * (0.16 + 0.2 * up));
    if SIMPLE { return dark; }
    let hollow = noise(p.xz * 0.037).r * 0.72 + noise(p.xz * 0.21 + 0.4).r * 0.28;
    let puddle = smoothstep(0.94, 0.99, n.y) * smoothstep(0.53, 0.60, hollow + 0.05 * g.weather.y) * wet;
    var m = normalize(mix(n, vec3f(0.0, 1.0, 0.0), puddle));
    let near = smoothstep(26.0, 6.0, distance(p, g.eye.xyz));
    if near > 0.0 && g.weather.y > 0.02 && up > 0.5 {
        // Each cell gets its drop at its own time.
        var push = vec2f(0.0);
        for (var k = 0; k < select(1, 3, RICH); k++) {
            let q = p.xz * (1.9 + 0.7 * f32(k)) + f32(k) * 7.3;
            let cell = floor(q);
            let h = fract(sin(vec2f(dot(cell, vec2f(127.1, 311.7)), dot(cell, vec2f(269.5, 183.3)))) * 43758.5453);
            let age = fract(g.eye.w * (0.9 + 0.5 * h.x) + h.y);
            let d = fract(q) - 0.3 - 0.4 * h;
            let r = length(d);
            push += d / max(r, 0.01) * sin((r - age * 0.55) * 34.0) * smoothstep(0.14, 0.0, abs(r - age * 0.5)) * sq(1.0 - age);
        }
        m = normalize(m + vec3f(push.x, 0.0, push.y) * (0.05 + 0.3 * puddle) * near * min(g.weather.y * 2.0, 1.0));
    }
    let r = reflect(-v, m);
    let sky = mix(sky_color(vec3f(r.x, max(r.y, 0.03), r.z)), g.sky_horizon.rgb, 0.3 * g.weather.x);
    let edge = pow(1.0 - clamp(dot(m, v), 0.0, 1.0), 5.0);
    let film = clamp(wet * up * (0.05 + 0.5 * edge) + puddle * (0.18 + 0.72 * edge), 0.0, 0.86);
    let glint = pow(max(dot(r, g.sun_dir.xyz), 0.0), 120.0) * (1.0 - g.weather.x);
    var out = mix(dark, sky, film);
    if glint * film > 0.002 { out += g.sun_color.rgb * glint * film * 3.0 * sun_visibility(p, n, 0.0); }
    return out;
}

@fragment fn fs_main(in: VsOut, @builtin(front_facing) front: bool) -> @location(0) vec4f { return paint(in, front); }

// The same where the world has contours: what those are made from goes to a second target, see `ink.rs`.
struct Lined {
    @location(0) color: vec4f,
    @location(1) line: vec4f,
}
@fragment fn fs_main_lined(in: VsOut, @builtin(front_facing) front: bool) -> Lined {
    var o: Lined;
    o.color = paint(in, front);
    o.line = line_data(in, front, o.color.a);
    return o;
}
@fragment fn fs_outline_lined(in: VsOut) -> Lined {
    var o: Lined;
    o.color = contour(in);
    o.line = line_data(in, true, o.color.a);
    return o;
}

// With `LATE_INK` the target also holds the distance, for a picture whose own alpha does not.
override LATE_INK: bool = false;

// Kinds of lines. None for whoever has a hull of their own, for grass and for what dissolves; a faint border for leaves, and for glowing
// things only their silhouette.
const LINE_LEAVES = 0.35;
const LINE_GLOW = 0.7;
// Everything else from here to 1, by how much of the pixel is the edge of a chamfered block.
const LINE_SOLID = 0.86;
// A chamfer of a few pixels: `ink.wgsl` looks for its middle, sample by sample.
const LINE_CHAMFER = 0.78;
fn line_data(in: VsOut, front: bool, a: f32) -> vec4f {
    if BLENDED { return vec4f(0.0, 0.0, 0.0, a); }
    var kind = 1.0;
    if SKINNED || mat.outline.w > 0.0 || SHADING == MAGMA || (SHADING == FOLIAGE && !CUTOUT) { kind = 0.0; }
    else if SHADING == FOLIAGE { kind = LINE_LEAVES; }
    else if SHADING == UNLIT { kind = LINE_GLOW; }
    if FADES && in.fx.y > 0.0 { kind = 0.0; }
    var n = normalize(in.normal);
    if !front && dot(n, g.eye.xyz - in.world) < 0.0 { n = -n; }
    if !LATE_INK {
        if kind == 1.0 { kind = chamfer(in); }
        return vec4f(n * 0.5 + 0.5, kind);
    }
    // As seen by the camera it never turns away, so two parts are enough.
    let seen = vec2f(dot(n, vec3f(g.view[0].x, g.view[1].x, g.view[2].x)), dot(n, vec3f(g.view[0].y, g.view[1].y, g.view[2].y)));
    return vec4f(seen * 0.5 + 0.5, kind, log2(max(a, 0.25) * 4.0) / 12.0);
}

// Kind of line for a solid: the middle of a chamfer is where its normals have turned as far as the surface itself. Before they are brought
// to length 1 they change evenly from one end to the other, so the whole chamfer comes to the same decision.
fn chamfer(in: VsOut) -> f32 {
    let n = in.normal;
    let turn = length(vec2f(length(dpdx(n)), length(dpdy(n))));
    var flat = cross(dpdx(in.world), dpdy(in.world));
    if in.fx.w < 0.98 || turn < 0.0002 { return LINE_SOLID; }
    if turn > 0.2 { return LINE_CHAMFER; }
    flat = normalize(flat);
    if dot(flat, n) < 0.0 { flat = -flat; }
    return mix(LINE_SOLID, 1.0, clamp(0.75 * g.screen.y / 1080.0 + 0.5 - distance(n, flat * dot(n, flat)) / turn, 0.0, 1.0));
}

fn paint(in: VsOut, front: bool) -> vec4f {
    let to_eye = g.eye.xyz - in.world;
    let dist = length(to_eye);
    let v = to_eye / dist;
    if SHADING == MIRROR {
        // The opaque pass borrows the water snapshot binding. The reflected
        // scene already has its own fog, lighting and distance attenuation.
        let p = in.uv * 2.0 - 1.0;
        let edge = smoothstep(0.76, 1.0, dot(p, p));
        let image = textureSampleLevel(opaque_scene, smp, clamp(in.uv, vec2f(0.005), vec2f(0.995)), 0.0).rgb;
        let silver = image * vec3f(0.78, 0.9, 0.98) + vec3f(0.032, 0.063, 0.095);
        return vec4f(mix(silver, vec3f(0.12, 0.34, 0.43), 0.52 * edge), dist);
    }
    if SHADING == WATER {
        let w = water(in, v);
        return vec4f(apply_fog(w.color, in.world) * w.alpha, w.alpha);
    }
    if PAINTED { return vec4f(in.color.rgb, dist); }
    var s = surface(in);
    if CUTOUT && s.alpha < mat.shade.w { discard; }
    near_fade(in);
    let burn = dissolve(in);
    // Winding is reversed for mirrored instances, so trust the view direction instead of `front` alone.
    var n = normalize(in.normal);
    let inside = !front && dot(n, v) < 0.0;
    if inside { n = -n; }
    if in_relief() { n = relief_normal(in, n, s); }
    if SHADING == OUTFIT {
        s.weave = 1000.0 * length(fwidth(in.extra.xyz));
        // A fold that stands out on one side is a hollow on the other.
        n = select(1.0, -1.0, inside) * cloth_normal(in, normalize(in.normal), s.map);
    }
    if SHADING == HAIR {
        s.weave = length(vec2f(dpdx(in.uv.x), dpdy(in.uv.x)));
        s.edge = fwidth(s.map.g);
    }
    var c = shade(in, n, v, s) + s.emissive + burn;
    c = mix(c, vec3f(1.6, 1.5, 1.45), clamp(in.fx.x, 0.0, 1.0) * 0.8);
    if SIMPLE && !SKINNED {
        // On large triangles only the colour changes slowly enough.
        var amount = in.haze.w;
        if SHADING != FOLIAGE { amount = plain_fog(dist, in.world.y); }
        c = mix(c, in.haze.rgb, amount);
    } else { c = apply_fog(c, in.world); }
    if g.water.x > 0.0 { c = submerged(c, in.world, n, dist); }
    if BLENDED { return vec4f(c * s.alpha, s.alpha); }
    return vec4f(c, dist);
}

@fragment fn fs_outline(in: VsOut) -> @location(0) vec4f { return contour(in); }

fn contour(in: VsOut) -> vec4f {
    let s = surface(in);
    if CUTOUT && s.alpha < mat.shade.w { discard; }
    near_fade(in);
    let burn = dissolve(in);
    let ink = mix(mat.outline.rgb, mat.outline.rgb * saturation(s.albedo, 1.6) * 2.2, 0.6);
    let light = clamp(luma(ambient_light(vec3f(0.0, 1.0, 0.0))), 0.25, 1.0);
    // A line that had to be widened to one pixel loses contrast instead.
    let dist = distance(in.world, g.eye.xyz);
    let strength = clamp(line_width(dist) / max(g.misc.z * dist, 1e-6), 0.0, 1.0);
    let line = mix(s.albedo * 0.7, ink, strength * strength) * light;
    return vec4f(apply_fog(line, in.world) + burn, dist);
}

@fragment fn fs_shadow_cutout(in: VsOut) {
    if textureSample(base_tex, mat_smp, in.uv).a * mat.color.a < mat.shade.w { discard; }
}
