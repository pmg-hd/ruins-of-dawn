//! The mill's first winding drum is down in the press room. The foot
//! track goes past a watchman. A belt guard and a gap under the drive
//! shaft let Kaia approach the same drum without fighting him.
use super::super::craft::fixtures::*;
use super::*;
const SHALE: Vec3 = vec3(0.41, 0.521, 0.468);
const WAX: Vec3 = vec3(0.987, 0.647, 0.282);
const OIL: Vec3 = vec3(0.218, 0.267, 0.286);
const VERMILION: Vec3 = vec3(0.909, 0.193, 0.066);
pub(super) const WINCH: Vec3 = vec3(-84.483, 15.918, 81.271);
const BACK: Vec3 = vec3(-87.624, 15.918, 84.536);
const TOP: f32 = 20.834;
const TAIL: Vec3 = vec3(-85.164, TOP, 88.721);
const MAT: Vec3 = vec3(-85.164, 19.128, 93.216);
fn base(b: &mut Builder) {
    // The far side of the Weir bridge is a sheltered landing with
    // sight lines to both the low shaft and the outer stairs.
    let landing = vec3(-89.687, WINCH.y + 0.029, 81.191);
    slab(b, landing, 7.284, 3.451, 1.473, Mat::Wood);
    let edge = vec3(-96.04, WINCH.y - 0.079, 83.712);
    slab(b, edge, 2.024, 1.523, 1.719, Mat::StoneDeep);
    for (q, r) in [(landing - X * 4.418, 1.117), (landing + X * 5.733, 1.292)] {
        let foot = q.with_y(-16.57);
        trunk(
            b,
            &[foot, foot + Y * 15.611 + X * 1.187, q - Y * 1.551],
            r * 1.615,
            r,
            BARK,
        );
    }
    // An oil-black axle. The lower edge is high enough for a running
    // slide or a crouch. Both ends are supported by stone sockets.
    let axle = vec3(-92.931, WINCH.y + 1.608, 81.167);
    tube(b, axle - Z * 3.018, axle + Z * 3.018, 0.481, Mat::Wood, OIL);
    for s in [-1., 1.] {
        let a = axle + Z * s * 2.698;
        let end = a + Z * s * 0.693;
        let head = a + Y * 7.11;
        solid(
            b,
            Mat::StoneDeep,
            a + Y * 2.709,
            vec3(0.719, 4.564, 0.761),
            SHALE,
        );
        let roller = a - Z * s * 0.844;
        tube(
            b,
            roller - Z * 0.149,
            roller + Z * 0.139,
            0.66,
            Mat::Trim,
            WAX,
        );
        ring(
            b.buf(Mat::Gold, a),
            roller - Z * s * 0.112,
            Z,
            0.634,
            0.068,
            15,
        );
        tube(
            b,
            end - Z * s * 0.87,
            end + Z * s * 0.377,
            0.583,
            Mat::Trim,
            VERMILION,
        );
        let rail = head + Z * s * 0.523;
        girder(
            b,
            rail - X * 0.879,
            rail + X * 11.484,
            0.292,
            0.306,
            Mat::Wood,
            BARK,
        );
        fig::pendant(b, head - X * 0.167 - Z * s * 0.793, 2.318, 0.548);
    }
    let guard = axle + Y * 2.384;
    solid(b, Mat::Wood, guard, vec3(0.336, 1.949, 2.169), BARK);
    // The pegs and two forks repeat on the winch and counterweight.
    for s in [-1., 1.] {
        let c = guard - X * 0.364 + Z * s * 1.167;
        let p = c + Y * 1.477;
        rod(b, Mat::Trim, p, p - Y * 3.076, 0.084, WAX);
        for j in -1..=1 {
            let q = c + Y * (j as f32) * 0.762 - X * 0.092;
            rod(b, Mat::Trim, q + Z * 0.527, q - Y * 0.291, 0.112, VERMILION);
            rod(b, Mat::Trim, q - Z * 0.527, q - Y * 0.291, 0.112, VERMILION);
        }
    }
    let left = vec3(-94.179, 20.218, 85.416);
    solid(b, Mat::Rock, left, vec3(4.588, 5.116, 0.827), SHALE);
    terrain::hanging_vines(
        b,
        left + Y * 4.76 - X * 4.409 - Z,
        left + Y * 4.781 + X * 3.916 - Z,
        -Z,
        3.958,
        2471,
    );
    let corner = vec3(-82.357, 20.147, 81.591);
    solid(b, Mat::Stone, corner, vec3(0.491, 4.837, 4.296), SHALE);
    for k in [-1., 1.] {
        let p = corner + Z * k * 2.913 - X * 0.556;
        tube(b, p - Y * 5.021, p + Y * 5.418, 0.286, Mat::Wood, BARK);
        for y in [-3.916, -1.879, 2.319, 4.689] {
            let c = p + Y * y;
            tube(b, c - Y * 0.121, c + Y * 0.171, 0.331, Mat::Trim, VERMILION);
        }
    }
    // An angled shaft visible from the pool and its upper landing.
    let crown = vec3(-87.463, 26.841, 81.309);
    weave::roof(b, crown, X, 6.7, 4.284, vec3(0.537, 0.212, 0.133));
    for i in 0..3 {
        let p = crown - X * (i as f32 * 4.289 - 4.271);
        weave::brace(b, p, p - Y * 2.431 + Z * 3.641, 0.337);
        weave::brace(b, p, p - Y * 2.431 - Z * 3.641, 0.337);
    }
    let press = WINCH + X * 1.154 - Z * 2.021;
    let ceiling = press + Y * 8.391;
    tube(b, press + Y * 2.239, ceiling, 0.229, Mat::Wood, OIL);
    for i in 0..4 {
        let mid = press + Y * (2.46 + i as f32 * 0.338);
        tube(b, mid, mid + Y * 0.227, 0.297, Mat::Trim, VERMILION);
    }
    lamp(
        b,
        press - X * 2.49 + Y * 4.31,
        vec3(1.181, 0.609, 0.233),
        7.439,
    );
    b.inscription(vec3(-89.157, WINCH.y, 78.362), Z, "reading.tackle");
    b.item(Pickup::Medkit, vec3(-84.134, 16.578, 78.772));
}
fn loft(b: &mut Builder) {
    // Steps outside, a climb inside. The stair under the transfer
    // drum is open on its left, so a missed jump leads back to the lever.
    let mid = BACK + Y * ((TOP - WINCH.y) * 0.5);
    solid(
        b,
        Mat::StoneDeep,
        mid + Z * 0.876,
        vec3(1.966, 2.392, 0.877),
        SHALE,
    );
    b.vines(mid - Z * 0.098, -Z, 1.518, (TOP - WINCH.y) * 0.5, true);
    let high = BACK.with_y(TOP);
    let shelf = vec3(-86.411, TOP, 86.654);
    slab(b, shelf, 3.232, 2.144, 0.614, Mat::Wood);
    let catch = vec3(-85.263, WINCH.y - 1.317, 90.235);
    slab(b, catch, 2.622, 2.377, 0.768, Mat::Wood);
    let mount = TAIL - Y * ((TOP - catch.y) * 0.5) - Z * 0.113;
    solid(
        b,
        Mat::Wood,
        mount - Z * 0.712,
        vec3(1.699, 3.041, 0.793),
        BARK,
    );
    b.vines(mount + Z * 0.273, Z, 1.361, (TOP - catch.y) * 0.5, true);
    slab(b, MAT, 2.342, 1.486, 5.341, Mat::Stone);
    slab(
        b,
        vec3(-85.063, 19.049, 95.613),
        1.913,
        0.925,
        2.719,
        Mat::Plaster,
    );
    b.leg(Move::Walk, high + Z * 0.665, TAIL);
    b.leg(Move::Jump, TAIL, MAT - Z * 1.428);
    for s in [-1., 1.] {
        let p = TAIL + X * s * 1.859 - Z * 0.172;
        tube(b, p - Y * 1.121, p + Y * 0.803, 0.177, Mat::Wood, BARK);
        let a = MAT + X * s * 2.013 - Z * 1.092;
        tube(
            b,
            a - Y * 0.452,
            a + Y * 1.128,
            0.263,
            Mat::StoneDeep,
            SHALE,
        );
        for point in [a + Y * 0.966, p + Y * 0.764] {
            tube(
                b,
                point - Y * 0.219,
                point + Y * 0.148,
                0.297,
                Mat::Trim,
                WAX,
            );
            ring(
                b.buf(Mat::Gold, point),
                point + Y * 0.045,
                Y,
                0.314,
                0.036,
                15,
            );
        }
    }
    let foot = catch + X * 1.837;
    let branch = foot + X * 0.753 + Y * 10.163;
    trunk(
        b,
        &[
            foot.with_y(-16.),
            foot + X * 1.221,
            branch,
            branch + Y * 8.841 - X * 0.857,
        ],
        1.346,
        0.763,
        BARK,
    );
    tuft(b, branch, 3.84, 1128);
    orchid(b, branch + Y * 0.839, 2.547, VERMILION, 1136);
    terrain::hanging_vines(b, branch - Y * 0.251, branch + Z * 2.841, -X, 3.737, 1394);
    // Pulleys wrap the corner above the exterior stair. The striped
    // guide on each end identifies the empty socket in the upper bank.
    let first = vec3(-83.331, 24.041, 79.249);
    let arm = vec3(-91.717, 25.583, 85.467);
    let next = vec3(-99.992, 27.122, 93.399);
    let last = vec3(-104.55, 27.992, 96.68);
    for (a, d) in [(first, arm), (arm, next), (next, last)] {
        rope(b, a, d, 0.691, 0.108);
        rope(b, a + Y * 0.406, d + Y * 0.406, 0.527, 0.074);
    }
    for q in [first, arm, next, last] {
        let face = q + Y * 0.148;
        tube(
            b,
            face - Z * 0.169,
            face + Z * 0.178,
            0.613,
            Mat::Wood,
            BARK,
        );
        for k in [-1., 1.] {
            let cap = face + Z * k * 0.193;
            tube(
                b,
                cap - Z * 0.056,
                cap + Z * 0.056,
                0.464,
                Mat::Trim,
                VERMILION,
            );
            ring(
                b.buf(Mat::Gold, cap),
                cap + Z * k * 0.062,
                Z,
                0.35,
                0.077,
                14,
            );
        }
    }
    let socket = C - X * 4.966 - Z * 3.32;
    let end = socket + Y * 0.263;
    tube(b, socket - Y * 0.248, end, 0.688, Mat::StoneDeep, SHALE);
    ring(b.buf(Mat::Gold, end), end + Y * 0.039, Y, 0.567, 0.063, 14);
    tube(b, end, end + Y * 0.179, 0.439, Mat::Trim, VERMILION);
    tube(
        b,
        next - Y * 2.987,
        next + Y * 0.317,
        0.138,
        Mat::Trim,
        VERMILION,
    );
    girder(
        b,
        next - Y * 2.617,
        next - Y * 2.617 + Z * 3.748,
        0.202,
        0.19,
        Mat::Wood,
        BARK,
    );
    tube(
        b,
        end + Y * 0.124,
        end + Y * 5.364,
        0.141,
        Mat::Trim,
        VERMILION,
    );
    let link = next - Y * 2.598 + Z * 3.202;
    tube(b, link - X * 0.389, link + X * 0.389, 0.418, Mat::Trim, WAX);
    b.inscription(C - X * 4.47 - Z * 5.13, X, "hint.rain_mill");
    let post = vec3(-103.69, 19., 88.731);
    b.sentry(
        SpawnKind::Sentinel,
        post,
        134,
        Watch::Round(post, vec3(-103.69, 19., 92.047)),
    );
    b.trigger(
        Aabb::around(vec3(-96., 18., 87.141), vec3(14.705, 5.931, 8.448)),
        Action::Wake(134),
    );
}
pub(super) fn build(b: &mut Builder) {
    base(b);
    loft(b);
}

// A repeater behind the winch saves a trip upstairs for each trial.
// These three floats use exactly the same interpolated knot counts.
pub(super) fn gauge(i: usize) -> Vec3 {
    WINCH + X * 1.348 + Y * 1.584 + Z * ((i as f32 - 1.) * 1.162 + 0.713)
}
pub(super) fn dial(b: &mut Builder) -> Model {
    for i in 0..3 {
        let p = gauge(i);
        solid(
            b,
            Mat::Wood,
            p + X * 0.271 + Y * 1.473,
            vec3(0.191, 1.914, 0.552),
            OIL,
        );
        for j in 0..7 {
            let q = p + Y * j as f32 * 0.518 + X * 0.042;
            let mat = if j == 2 { Mat::Gold } else { Mat::Trim };
            rod(
                b,
                mat,
                q - Z * 0.536,
                q + Z * 0.536,
                if j == 2 { 0.083 } else { 0.051 },
                if j == 2 { WAX } else { SHALE },
            );
        }
    }
    let mut m = Model::new();
    let brass = buf(&mut m, Mat::Gold);
    brass.tube(&[Z * 0.326, -X * 0.181, -Z * 0.326], 0.132, 0.124, 9);
    ball(buf(&mut m, Mat::Ember), -X * 0.213, 0.175);
    m
}
