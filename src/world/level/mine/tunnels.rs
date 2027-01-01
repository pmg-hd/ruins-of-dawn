//! The old galleries follow the bedding rather than the plan of the
//! headframes above. Leave one lip exposed to light at each change of grade.
use super::*;
use smith::*;
use terrain::hash;
fn bore(b: &mut Builder, p: Vec3, d: Vec3, r: f32, depth: f32, rise: f32, seed: i32) {
    let side = Y.cross(d);
    let yaw = dir_yaw(d);
    let spring = p + Y * 3.91;
    let mut crown = Buf {
        tint: vec3(0.661, 0.692, 0.732),
        ..Default::default()
    };
    crown.arch(
        Frame3::yaw(spring, yaw),
        2. * r,
        1.747,
        2. * depth + 0.359,
        0.,
        PI,
    );
    cast(b, Mat::Rock, spring, &crown);
    let ceiling = p + Y * (3.91 + r + 0.703);
    let half = side.abs() * (r + 3.69) + d.abs() * depth + Y * (rise * 0.5);
    solid(b, Mat::Rock, ceiling + Y * rise * 0.5, half, WHITE);
    // Flanking rock extends to the canyon floor. The spring line projects
    // beneath the cap so the bore never shows sky through a corner.
    for k in [1., -1.] {
        let n = side * k;
        let floor = p.with_y(-16.);
        let m = (ceiling + floor) * 0.5 + n * (r + 2.21);
        solid(
            b,
            Mat::Rock,
            m,
            side.abs() * 2.263 + d.abs() * (depth + 0.073) + Y * ((ceiling.y + 16.) * 0.5 + 0.142),
            WHITE,
        );
        let rib = Frame3::yaw(spring + n * (r + 0.083), yaw);
        b.show_at(
            Mat::StoneDeep,
            rib,
            vec3(0.257, 0.329, depth + 0.092),
            WHITE,
        );
        let q = spring + n * (r - 0.49);
        let diff = Y * (if k > 0. { 0.76 } else { 1.32 });
        pipe(
            b,
            &[
                q - d * depth - diff + Y * 0.932,
                q - d * (depth - 1.28) - diff,
                q + d * (depth - 0.694) - diff,
                q + d * depth - diff - Y * 1.039,
            ],
            0.229,
            if k > 0. { COPPER } else { TARNISH },
        );
        for j in 0..4 {
            let t = (j as f32 + 0.5) * 0.5 - 1.;
            let pt = ceiling + n * (r + 0.86) + d * t * depth;
            let h = rise * (0.579 + hash(j, seed, k as i32) * 0.476);
            let a = pt - Y * 0.51;
            let tip = a + Y * h + n * 1.896 + d * (0.838 + 1.229 * t);
            let mut g = Buf {
                tint: WHITE * (0.73 + hash(seed, j, 17) * 0.31),
                ..Default::default()
            };
            g.tube(&[a, tip], 3.006, 2.397, 7);
            cast(b, Mat::Rock, pt, &g);
        }
    }
    for (i, t) in [-1., 0.167, 1.].into_iter().enumerate() {
        let point = spring + d * (depth * t);
        let mat = if i == 1 { Mat::Wood } else { Mat::Trim };
        let mut brace = Buf {
            tint: if i == 1 { WHITE } else { IRON },
            ..Default::default()
        };
        brace.arch(
            Frame3::yaw(point, yaw),
            r * 2. - 1.191,
            0.846,
            1.084,
            0.,
            PI,
        );
        cast(b, mat, point, &brace);
        for k in [-1., 1.] {
            let a = point + side * k * (r - 0.303);
            let f = Frame3::yaw(a.with_y((a.y - 14.) * 0.5), yaw);
            b.solid_at(mat, f, vec3(0.366, (a.y + 14.) * 0.5 + 0.066, 0.499));
            let q = a - side * k * 0.732;
            if seed == 612 && i == 2 && k > 0. {
                // Hang the washery light from the arch. A wall sconce here
                // sits at eye height between the towpath and the weight.
                let lamp = q + Y * 1.872;
                pipe(b, &[lamp + Y * 0.53, q + Y * 3.79], 0.067, IRON);
                lamp_housing(b, lamp, true);
            } else if i == 0 || k.signum() == t.signum() {
                lamp_housing(b, q - Y * 0.471, i != 0);
            }
        }
    }
}
fn pump_hall(b: &mut Builder) {
    for s in [-1., 1.] {
        let p = vec3(-34., 21.47, 62. + 21.082 * s);
        let mut cap = Buf::default();
        cap.arch(Frame3::at(p), 23.39, 3.29, 14.616, 0., PI);
        cast(b, Mat::Rock, p, &cap);
        for k in [-1., 1.] {
            let q = p + X * 13.34 * k;
            girder(b, q.with_y(-15.), q, 1.894, 4.016, Mat::Rock, WHITE);
        }
    }
    for k in [-1., 1.] {
        let q = vec3(-34. + k * 11.87, 25.1, 62.);
        let mut g = Buf {
            tint: TARNISH,
            ..Default::default()
        };
        g.arch(Frame3::yaw(q, PI * 0.5), 34., 1.418, 2.302, 0., PI);
        cast(b, Mat::Trim, q, &g);
        for s in [-1., 1.] {
            let a = q + Z * 17.47 * s;
            tube(b, a.with_y(10.), a + Y * 0.35, 1.004, Mat::StoneDeep, WHITE);
        }
        let a = q.with_y(42.518);
        tube(b, a, a - Y * 13.82, 0.078, Mat::Trim, IRON);
        lamp_housing(b, a - Y * 14.22, true);
    }
}
pub(super) fn build(b: &mut Builder) {
    bore(b, vec3(46., 25., 35.426), Z, 6.441, 14.07, 9.613, 581);
    bore(b, vec3(134., 16., -24.), Z, 6.11, 9.136, 15.41, 605);
    bore(b, vec3(-9.25, 16., 123.), X, 7.949, 6.901, 11.183, 612);
    bore(b, vec3(0., 19., 31.), Z, 7.513, 7.826, 19.733, 617);
    bore(b, vec3(-68., 12.6, 97.), Z, 7.611, 8.193, 12.276, 631);
    pump_hall(b);
    // Canted seams in the lower galleries carry the light back to the ore.
    for (i, p) in [
        K + vec3(8.61, 0., 6.12),
        C + vec3(-8.69, 0., -8.69),
        L + vec3(8.49, 0., 6.31),
        D + vec3(8.83, 0., -8.04),
        E + vec3(-9.71, 0., 8.84),
        M + vec3(-9.14, 0., 7.18),
        N + vec3(-9.66, 0., -6.22),
        G + vec3(-9.73, 0., -8.12),
        O + vec3(9.54, 0., -7.62),
        J + vec3(-9.137, 0., -6.529),
        B + vec3(8.48, 0., -8.13),
        T + vec3(2.16, 0., -3.047),
    ]
    .into_iter()
    .enumerate()
    {
        strata::geode(
            b,
            p,
            1.413 + terrain::hash(i as i32, 7, 34) * 0.832,
            730 + i as i32,
            i % 4 != 0,
        );
    }
}
