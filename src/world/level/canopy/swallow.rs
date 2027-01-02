//! A flooded swallow hole connects the eel screen to the rain terraces.
//! Two glints are visible under the second fall. The same mineral circles
//! the perches on the way out, with a dry return to the upland workshop.
use super::super::craft::fixtures::*;
use super::*;
const WATER: f32 = 7.55;
const FLOOR: f32 = 0.63;
const HIGH: f32 = 15.82;
const BASE: f32 = 8.24;
const MALACHITE: Vec3 = vec3(0.124, 0.536, 0.456);
const LIMESTONE: Vec3 = vec3(0.714, 0.841, 0.693);
const OCHRE: Vec3 = vec3(0.962, 0.493, 0.144);
const COBALT: Vec3 = vec3(0.136, 0.362, 0.664);
const INK: Vec3 = vec3(0.116, 0.172, 0.219);
const POOL: Vec3 = vec3(128., WATER, 134.211);
fn basin(b: &mut Builder) {
    // The narrow underwater throat and the larger pool share a waterline
    // with the spring. No seam in the collision bed or the air meter.
    for (l, r, a, c) in [(124.9, 131.12, 116., 122.), (113., 143., 122., 144.4)] {
        b.level
            .pools
            .push(Aabb::new(vec3(l, FLOOR - 0.176, a), vec3(r, WATER, c)));
        b.water_rect(vec2(l, a), vec2(r, c), WATER, WATER - FLOOR);
    }
    slab(
        b,
        vec3(128., FLOOR, 130.318),
        15.23,
        14.009,
        2.228,
        Mat::Ground,
    );
    // The flood line continues under the ledge where the ropes vanish.
    for (x, r) in [(118.924, 5.991), (137.071, 5.962)] {
        solid(
            b,
            Mat::Rock,
            vec3(x, 9.694, 120.438),
            vec3(r, 10.15, 1.568),
            LIMESTONE,
        );
    }
    let lintel = vec3(128., 12.871, 120.564);
    solid(
        b,
        Mat::StoneDeep,
        lintel,
        vec3(3.109, 7.423, 1.643),
        LIMESTONE,
    );
    let center = vec3(128., 2.732, 116.827);
    let mut bars = Model::new();
    for i in -6..=6 {
        let p = X * i as f32 * 0.473;
        let g = buf(&mut bars, Mat::Trim);
        g.tint = MALACHITE;
        g.tube(&[p - Y * 2.838, p + Y * 2.952], 0.133, 0.119, 8);
        for k in [-1., 1.] {
            let q = p + Y * k * 1.872;
            buf(&mut bars, Mat::Gold).tube(&[q - Y * 0.131, q + Y * 0.08], 0.165, 0.164, 9)
        }
    }
    for k in [-1., 1.] {
        let q = Y * k * 1.994;
        box_at(&mut bars, Mat::Wood, q, vec3(3.152, 0.139, 0.198), BARK);
    }
    heights::moving(
        b,
        bars,
        center,
        vec3(3.129, 2.813, 0.177),
        Quat::IDENTITY,
        Y * 5.84,
        ScreenOff,
    );
    // Calcite ribs grow out of the two walls. A warm-coloured seam and
    // paired turquoise beads can be followed back even on the low preset.
    for (i, z) in [114.039, 118.183, 120.377, 122.924, 125.477]
        .into_iter()
        .enumerate()
    {
        let p = vec3(128., FLOOR, z);
        for sign in [-1., 1.] {
            let side = X * sign;
            let foot = p + side * (if i == 0 || i > 2 { 3.746 } else { 2.88 });
            let high = foot + Y * (if i == 0 || i > 2 { 5.134 } else { 4.865 });
            let w = 0.328 + 0.069 * (i % 3) as f32;
            // The carvings are solid all the way down to the bed.
            tube(b, foot - Y * 0.279, high, w, Mat::StoneDeep, LIMESTONE);
            for j in -1..=1 {
                let c = foot + Y * (2.367 + j as f32 * 1.042);
                let band = c - side * (w - 0.031);
                ring(b.buf(Mat::Gold, c), band, side, 0.278, 0.058, 13);
                let g = b.buf(Mat::Glow, band);
                g.tint = vec3(0.079, 0.768, 0.588);
                ball(g, band, 0.193);
                g.tint = Vec3::ONE;
            }
            if i == 0 || i > 2 {
                tuft(b, foot - side * 0.766, 1.821, 706 + i as i32 + sign as i32);
                let a = foot + side * 0.541;
                terrain::rock(b, a + Y * 0.371, vec3(1.821, 1.724, 1.137), 797 + i as i32);
            }
        }
        if i == 0 || i == 3 {
            lamp(b, p + Y * 1.892, vec3(0.071, 0.437, 0.588), 4.428);
        }
    }
    // A brass lip glints in front of the flooded opening even with
    // the low-water preset or the waterfall outside the camera frustum.
    let crown = vec3(128., 5.237, 115.649);
    for s in [-1., 1.] {
        let a = crown + X * s * 3.144;
        tube(
            b,
            a.with_y(0.312),
            a + Y * 0.285,
            0.213,
            Mat::Trim,
            MALACHITE,
        );
    }
    for i in 0..3 {
        let top = crown + Y * (i as f32 * 0.693 + 2.547) - Z * 0.482;
        let v = X * (0.65 + i as f32 * 0.374);
        b.buf(Mat::Gold, top)
            .tube(&[top + v, top - Y * 0.447, top - v], 0.091, 0.077, 7);
    }
    // Layered basalt and a living deposit of tufa enclose the water.
    for (x, s) in [(111.703, 1.), (144.297, -1.)] {
        let p = vec3(x, 5.782, 133.21);
        // Cap the rough rock behind the high landing. Break the rim
        // at the vine, where the two elevations genuinely meet.
        let wall = |b: &mut Builder, a: f32, c: f32, top: f32| {
            let h = (top + 0.65) * 0.5;
            solid(
                b,
                Mat::Rock,
                vec3(x, top - h, (a + c) * 0.5),
                vec3(1.39, h, (c - a) * 0.5),
                LIMESTONE,
            );
        };
        if x < 129. {
            wall(b, 121.768, 137.897, 26.335);
            wall(b, 137.897, 142.756, 15.713);
            wall(b, 142.756, 144.652, 26.442);
        } else {
            wall(b, 121.768, 144.652, 24.983);
        }
        for j in 0..5 {
            let h = terrain::hash(j, 34, x as i32);
            let c = p + Z * (j as f32 - 2.) * 4.296;
            if s < 0. || j < 3 {
                let shelf = c.with_y(22.487 + h * 2.731) + X * s * 0.937;
                terrain::hanging_vines(
                    b,
                    shelf - Z * 1.916,
                    shelf + Z * 2.31,
                    X * s,
                    8.3 + h * 2.45,
                    2882 + j as u32,
                );
                terrain::rock(b, shelf + Y * 1.547, vec3(2.727, 3.971, 3.129), 2345 + j);
                tuft(b, shelf - X * s * 0.46 + Y * 4.58, 4.39, 2772 + j);
            }
            terrain::rock(b, c, vec3(3.331, 7.819 + h * 4.238, 3.712), j + 854);
            if x > 129. || j < 2 {
                terrain::rock(
                    b,
                    c + Y * 5.332 - X * s * 1.728,
                    vec3(3.061, 5.397 + h * 4.834, 3.361),
                    j + 867,
                );
            }
            tuft(b, c + Y * 6.911 + X * s * 1.217, 2.463, j + 871);
            if j % 2 == 0 && (x > 129. || j == 0) {
                terrain::tree(
                    b,
                    c + Y * 8.4 - X * s * 1.97,
                    11.647 + h * 7.462,
                    7.216,
                    h * 0.27,
                    j as u32 + 1799,
                )
            }
        }
    }
    let crag = vec3(127.99, 6.007, 145.741);
    solid(
        b,
        Mat::Rock,
        crag + Y * 6.24,
        vec3(15.169, 12.968, 1.371),
        LIMESTONE,
    );
    for i in 0..8 {
        let h = terrain::hash(i, 42, 117);
        let p = crag + X * (i as f32 - 3.5) * 4.237;
        let head = p + Y * (7.628 + 5.211 * h);
        terrain::rock(b, p, vec3(3.266, 8.652, 2.346), i + 1452);
        terrain::rock(b, head, vec3(3.638, 5.119 + h * 3.491, 3.123), i + 1497);
        tuft(b, head + Y * 3.341 - Z * 1.514, 3.051, i + 1479);
        if i % 3 == 1 {
            terrain::tree(
                b,
                head + Y * 3.94,
                10.8 + h * 5.,
                7.418,
                0.12,
                1497 + i as u32,
            );
        }
    }
    let spout = vec3(128., 20.311, 143.163);
    terrain::waterfall(b, spout, -Z, 2.47, spout.y - WATER, 1.2);
    for s in [-1., 1.] {
        let heel = spout + X * 3.142 * s;
        terrain::hanging_vines(
            b,
            heel - X * 1.77,
            heel + X * 1.877,
            -Z,
            4.618,
            1949 + (s > 0.) as u32,
        );
        orchid(
            b,
            heel - Z * 1.152 + Y * 0.271,
            1.671,
            OCHRE,
            1911 + s as i32,
        );
    }
}

fn headrace(b: &mut Builder) {
    let z = POOL.z;
    let low = vec3(137.936, BASE, z - 1.884);
    slab(b, low, 2.933, 4.24, 7.931, Mat::Rock);
    // A swimmer can launch at either edge of this shallow ramp.
    stair(
        b,
        vec3(130.278, 5.278, z - 2.221),
        vec3(135.027, BASE, z - 2.221),
        3.894,
        Mat::StoneDeep,
    );
    let edge = vec3(137.279, BASE, 132.037);
    let mid = edge + Y * ((HIGH - BASE) * 0.5);
    solid(
        b,
        Mat::StoneDeep,
        mid + Z * 0.874,
        vec3(1.778, 3.681, 0.879),
        LIMESTONE,
    );
    b.vines(mid - Z * 0.103, -Z, 1.462, (HIGH - BASE) * 0.5, true);
    // The perch faces back over open water. A narrow gap beside
    // the east jamb is left for the climb-out onto the back of the bough.
    let start = vec3(131., HIGH, z);
    let end = vec3(121., HIGH, z);
    slab(b, start + X * 4.503, 4.503, 2.225, 0.768, Mat::Wood);
    for k in [-1., 1.] {
        let q = edge + X * k * 1.752;
        tube(
            b,
            q - Y * 0.049,
            q.with_y(HIGH + 0.526),
            0.238,
            Mat::Wood,
            BARK,
        );
        let v = q.with_y(HIGH);
        tube(b, v - Y * 0.222, v + Y * 0.112, 0.305, Mat::Trim, MALACHITE);
        let near = start + X * 1.156 + Z * k * 1.924;
        // Splay the roots around the lower flight, clear of her head.
        let p = near.with_y(1.022) + Z * k * 2.64;
        trunk(
            b,
            &[p - Y * 1.437, p + X * 1.614 + Y * 5.29, near + X * 0.11],
            0.671,
            0.318,
            BARK,
        );
        weave::brace(b, near - Y * 3.782, near - Y * 0.666 + X * 3.902, 0.218);
        ring(
            b.buf(Mat::Gold, near),
            near + Y * 0.035,
            Y,
            0.286,
            0.065,
            12,
        );
        let far = end - X * 1.182 + Z * 1.988 * k;
        tube(
            b,
            far - Y * 0.783,
            far + Y * 0.664,
            0.271,
            Mat::Stone,
            LIMESTONE,
        );
        ring(b.buf(Mat::Gold, far), far + Y * 0.557, Y, 0.305, 0.089, 12);
    }
    // A pair of orange orchids on basalt flutes gives the eye an
    // aiming point across the dark pool. Keep the centre of the sill bare.
    for k in [-1., 1.] {
        let shoe = end - X * 0.338 + Z * k * 2.593;
        let bottom = shoe.with_y(0.42);
        tube(
            b,
            bottom,
            shoe + Y * 1.123,
            0.437,
            Mat::StoneDeep,
            MALACHITE,
        );
        for h in [0.226, 0.901, -4.627, -6.316] {
            let q = shoe + Y * h;
            tube(b, q - Y * 0.134, q + Y * 0.123, 0.499, Mat::Trim, OCHRE);
        }
        let head = shoe + Y * 1.194;
        tuft(b, head, 1.427, 977 + k as i32);
        orchid(b, head + Y * 0.191, 1.381, OCHRE, 989 + k as i32);
        let cord = shoe - Y * 1.517 + X * 0.404;
        terrain::hanging_vines(
            b,
            cord,
            cord - Z * 1.104 * k,
            X,
            2.936,
            1671 + (k > 0.) as u32,
        );
        let foot = vec3(134.963, 7.417, 131.99 + k * 3.362);
        tube(
            b,
            foot.with_y(0.58),
            foot + Y * 1.766,
            0.321,
            Mat::Wood,
            BARK,
        );
        let cap = foot + Y * 1.471;
        tube(
            b,
            cap - Y * 0.227,
            cap + Y * 0.117,
            0.354,
            Mat::Trim,
            MALACHITE,
        );
        ring(b.buf(Mat::Gold, cap), cap + Y * 0.078, Y, 0.374, 0.054, 14);
        orchid(b, cap + Y * 0.263, 0.802, OCHRE, 1941 + k as i32);
    }
    let rim = vec3(116.77, HIGH, z);
    slab(b, rim, 4.23, 3.161, 15.784, Mat::Rock);
    // A square above the old race ties the cliff to the archer's bank.
    slab(
        b,
        vec3(115.49, HIGH, 139.974),
        2.949,
        2.602,
        8.491,
        Mat::Stone,
    );
    let exit = vec3(112.541, HIGH, 140.322);
    let high = vec3(112.541, M.y, 140.322);
    let wall = exit.lerp(high, 0.5);
    solid(
        b,
        Mat::StoneDeep,
        wall - X * 1.507 - Y * 3.61,
        vec3(1.529, 6.218, 2.426),
        LIMESTONE,
    );
    b.vines(wall + X * 0.086, X, 1.864, 2.59, true);
    let lip = vec3(104.742, 21.092, 140.322);
    slab(b, lip + X * 0.09, 4.868, 2.484, 0.998, Mat::Wood);
    slab(
        b,
        vec3(98.379, 20.934, 140.322),
        1.591,
        2.241,
        1.437,
        Mat::PavingDeep,
    );
    for k in [-1., 1.] {
        let p = lip + Z * 2.039 * k;
        let root = p.with_y(-16.) + X * 2.948;
        let high = p + Y * 4.276;
        trunk(
            b,
            &[
                root,
                p - Y * 7.163 + X * (0.288 * k),
                p,
                high,
                high + Y * 7.93 + Z * k * 5.17,
            ],
            1.513,
            0.654,
            BARK,
        );
        for s in [-1., 1.] {
            weave::brace(b, p - Y * 4.423, p + X * s * 4.139 - Y * 0.853, 0.329);
        }
        tuft(b, p + Y * 0.113, 1.923, 1823 + k as i32);
        orchid(b, p + Y * 0.312, 1.324, OCHRE, 1890 + k as i32);
        fig::pendant(b, high + Z * k * 0.794, 1.217, 0.429);
    }
    // A crossing here is always voluntary. The dry handle opens this
    // water route and the original causeway together.
    let hook = vec3(126., HIGH + 7.7, z);
    b.grapple_facing(hook, 5.5, hook + Y * 1.53, -X);
    b.leg(Move::Swing, start + X * 0.37, end - X * 0.37);
    b.leg(Move::Walk, end - X * 0.297, rim);
    b.leg(Move::Walk, rim, exit + X * 2.767);
    b.leg(Move::Walk, high - X * 1.104, lip);
    let trunk_at = hook + Z * 6.511;
    let a = trunk_at.with_y(3.807);
    let crown = trunk_at + Y * 8.782 + X * 0.894;
    trunk(
        b,
        &[
            a.with_y(-15.),
            a,
            trunk_at - Y * 6.048 - X * 1.746,
            trunk_at + X * 0.718,
            crown,
        ],
        2.792,
        1.116,
        BARK,
    );
    terrain::tree(b, crown, 13.728, 11.461, 0.158, 9754);
    let bow = hook + Y * 2.183;
    trunk(
        b,
        &[
            trunk_at + Y * 0.957 + X * 0.783,
            bow + Z * 3.688,
            bow,
            bow - Z * 3.121 + Y * 1.266,
            bow - Z * 5.713 + Y * 2.331,
        ],
        1.263,
        0.367,
        BARK,
    );
    for k in [-1., 1.] {
        let q = bow + Z * k * 1.175;
        weave::ring(b, q, Z, 0.997, 0.141, Mat::Gold);
        fig::pendant(b, bow + Z * k * 2.746 - X * 0.637, 1.381, 0.414);
    }
    bird(b, bow + Y * 1.764);
    // A few lilies hide the low deep-water landing, never the swing.
    springs::lilies(b, vec3(120.787, WATER, 128.641), 3.455, 1903);
    springs::lilies(b, vec3(135.726, WATER, 139.439), 2.74, 1905);
    for (i, p) in [
        vec3(118.893, HIGH, 136.012),
        vec3(135.413, HIGH, 132.421),
        vec3(139.513, BASE, 129.437),
        vec3(116.827, HIGH, 141.629),
    ]
    .into_iter()
    .enumerate()
    {
        tuft(b, p, 1.373, i as i32 + 881);
        orchid(
            b,
            p + Y * 0.116,
            0.81,
            vec3(1., 0.439, 0.376),
            1838 + i as i32,
        );
    }
}
fn bird(b: &mut Builder, at: Vec3) {
    // A carved kingfisher points across the drain with its beak.
    let mut g = Buf {
        tint: COBALT,
        ..Default::default()
    };
    let c = at + Y * 0.66 - X * 0.444;
    g.tube(
        &[
            at + Y * 0.186 - X * 0.441,
            at,
            at + X * 1.162 - Y * 0.473,
            at + X * 2.088 - Y * 0.291,
        ],
        0.792,
        0.194,
        12,
    );
    ball(&mut g, c, 0.734);
    let beak = c - X * 0.467 - Y * 0.133;
    g.tint = INK;
    g.tube(&[beak, beak - X * 1.827 - Y * 0.342], 0.254, 0.019, 9);
    g.tint = OCHRE;
    ball(&mut g, at - X * 0.33 - Y * 0.217, 0.712);
    for k in [-1., 1.] {
        let side = Z * k;
        let eye = c + side * 0.589 - X * 0.213;
        g.tint = LIMESTONE;
        ball(&mut g, eye, 0.206);
        g.tint = INK;
        ball(&mut g, eye + side * 0.104 - X * 0.043, 0.121);
        let elbow = at + side * 1.832 + Y * 1.543;
        for j in 0..8 {
            let t = j as f32 / 7.;
            let a = at + side * 0.487 + X * (t * 0.772 - 0.258);
            let m = elbow + X * (t * 0.915 - 0.73) - Y * t * 0.356;
            let q = m + side * (1.427 - 0.793 * t) + X * (0.24 + 1.023 * t) + Y * 0.337;
            g.tint = COBALT.lerp(MALACHITE, t);
            g.tube(&[a, m, q], 0.236, 0.069, 8);
            g.tint = LIMESTONE;
            g.tube(&[m, q + X * 0.072 + side * 0.21], 0.137, 0.026, 8);
        }
    }
    cast(b, Mat::Wood, at, &g);
}
pub(super) fn build(b: &mut Builder) {
    basin(b);
    headrace(b);
}
