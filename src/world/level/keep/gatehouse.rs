use super::*;
use livery::*;
use towers::*;
pub(super) fn build(b: &mut Builder) {
    // Split road between the customs tower and a ragged outer bastion.
    tower(b, A + vec3(6.27, 0., 15.24), 6.063, 15.84, true, 1);
    tower(b, A + vec3(-16.41, 0., 19.77), 4.93, 12.87, false, 0);
    for k in [-1., 1.] {
        let x = -5. + k * 4.864;
        let p = vec3(x, 9., -125.999);
        brazier(b, p, true);
        if k > 0. {
            standard(b, vec3(5.99, 20.46, -128.33), -Z, 1.72, 8.79, 1);
            ivy(b, vec3(8.71, 20.53, -127.71), -Z, 0.995, 7.66);
        } else {
            standard(b, vec3(-16.21, 18.41, -122.81), -Z, 1.482, 6.312, 0);
            ivy(b, vec3(-13.37, 17.626, -121.84), -Z, 0.716, 5.87);
        }
        let p = A + vec3(k * 12.81, 0., 0.);
        crenels(b, p, k * X, 21.74);
        bed(b, p - X * k * 1.98 + Z * 3.81, 1.847, 540 + k as i32);
        pennon(b, p - Z * 5.61, 7.49, if k > 0. { WINE } else { PINE });
    }
    for (p, r) in [
        (vec3(3., 9., -128.5), 1.75),
        (vec3(8.42, 9., -129.76), 2.13),
        (vec3(-10.89, 9., -126.98), 1.29),
    ] {
        bed(b, p, r, 833 + p.x as i32);
    }
    let p = A + Z * 1.34;
    for r in [2.734, 2.947, 3.744] {
        ring(b.buf(Mat::Gold, p), p - Y * 0.041, Y, r, 0.064, 37);
    }
    for i in 0..18 {
        let a = i as f32 * PI / 9.;
        b.show_at(
            Mat::Marble,
            Frame3::yaw(p + vec3(a.sin(), 0., a.cos()) * 3.316 - Y * 0.072, a),
            vec3(0.153, 0.112, 0.153),
            IVORY,
        );
    }
    let mut g = Buf {
        tint: BRASS,
        ..Default::default()
    };
    heraldry::crest(&mut g, Vec3::ZERO, 2, 1.921);
    b.buf(Mat::Gold, p).append(
        &g,
        Mat4::from_scale_rotation_translation(
            vec3(1., 1., 0.093),
            Quat::from_rotation_x(FRAC_PI_2),
            p + Y * 0.019,
        ),
    );
    let port = vec3(-5., 17.9, -109.32);
    bay(b, port, -Z, 12.741, 7.83, 11.786, 0.);
    for k in [-1., 1.] {
        let u = port + X * k * 5.679;
        sconce(b, u - Z * 1.039 + Y * 2.413, -Z, true);
        ivy(b, u - Z * 0.589 + Y * 11.85, -Z, 0.991, 6.56);
        let a = port + X * k * 4.86 + Y * 6.98;
        standard(b, a - Z * 0.962, -Z, 0.869, 4.17, 2);
    }
    let p = port + Y * 11.88;
    crenels(b, p, -Z, 13.);
    tower(b, vec3(7.28, 19., -106.044), 2.971, 11.94, false, 1);
    tower(b, vec3(-16.95, 18.74, -104.76), 5.167, 22.27, true, 0);
    for p in [J + vec3(13.72, 0., -11.37), J + vec3(-13.84, 0., -10.741)] {
        tower(b, p, 4.73, 17.51, p.x > 0., 1);
        ivy(
            b,
            p + Y * 8.95 + X * 4.63 * p.x.signum(),
            p.x.signum() * X,
            0.87,
            8.34,
        );
    }
    // A framed entrance above the breach, open all the way to the two wings.
    bay(b, J + vec3(4., 0., -12.73), -Z, 13.691, 8.426, 12.641, 0.);
    for k in [-1., 1.] {
        let a = J + X * 13.27 * k;
        bay(b, a, k * X, 12.97, 6.721, 12.53, 1.36);
        bed(b, a - X * k * 2.41 - Z * 3.26, 1.65, 571 + k as i32);
        standard(b, a + vec3(-k * 1.12, 11.58, 4.992), -X * k, 1.129, 7.49, 1);
        sconce(b, a - k * X * 1.09 + Y * 2.614, -k * X, true);
        let head = J + X * k * 6.414 + Z * 10.82;
        brazier(b, head - Z * 4.23, false);
        if k > 0. {
            tower(b, head + X * 3.67 + Z * 2.142, 3.824, 18.411, true, 1);
            standard(b, head + vec3(2.71, 10.12, -2.172), -Z, 1.43, 6.69, 1);
        }
    }
    let crest = J + Y * 12.911 + Z * 10.33;
    tube(b, crest, crest + Y * 0.529, 1.563, Mat::Stone, IVORY);
    pennon(b, crest, 5.62, WINE);
    // The raised wall walk is carried above the playable route on two arches.
    for k in [-1., 1.] {
        let q = vec3(k * 18.14, 24., -47.613);
        if k > 0. {
            tower(b, q, 3.02, 15.716, false, 2);
        }
        let beam = vec3(k * 6.719, 24., -40.);
        tube(
            b,
            beam.with_y(-14.),
            beam + Y * 8.03,
            0.861,
            Mat::Stone,
            IVORY,
        );
        brazier(b, vec3(k * 3.081, 24., -32.39), false);
    }
    for k in [-1., 1.] {
        let foot = vec3(0., 24., -40. + k * 2.56);
        masonry::arch(b, foot + Y * 3.683, Z, 6.59, 4.141, 0.412, IVORY);
    }
}
