//! Rounded bartizans, corbel tables, slit windows and slate roofs.
//! Collision follows the taper up to the crown of each accessible wall.
use super::*;
use livery::*;
pub(super) fn spire(b: &mut Builder, p: Vec3, r: f32, steep: f32, c: Vec3) {
    let mut cap = Buf {
        tint: c,
        ..Default::default()
    };
    cap.lathe(
        Frame3::at(p),
        &[
            (0., -0.42),
            (r * 1.238, -0.216),
            (r * 1.253, 0.124),
            (r * 0.964, r * 0.251),
            (r * 0.899, r * 0.321),
            (r * 0.86, r * 0.544),
            (r * 0.619, steep * 0.501),
            (r * 0.57, steep * 0.584),
            (0.177, steep),
        ],
        12,
        false,
    );
    cast(b, Mat::Tiles, p, &cap);
    for (h, rho) in [(0., 1.241), (r * 0.296, 0.933), (steep * 0.576, 0.579)] {
        ring(
            b.buf(Mat::Gold, p),
            p + Y * h,
            Y,
            r * rho,
            r.min(6.) * 0.032,
            24,
        );
    }
    for i in 0..12 {
        let a = TAU * i as f32 / 12.;
        let d = vec3(a.sin(), 0., a.cos());
        b.buf(Mat::StoneDeep, p).tube(
            &[
                p + d * r * 1.241,
                p + Y * r * 0.326 + d * r * 0.928,
                p + Y * steep * 0.584 + d * r * 0.564,
                p + Y * steep + d * 0.131,
            ],
            0.103,
            0.059,
            6,
        );
    }
    ball(b.buf(Mat::Gold, p), p + Y * steep, 0.329);
}
pub(super) fn loophole(b: &mut Builder, p: Vec3, d: Vec3, w: f32, h: f32, lamp: bool) {
    let frame = Frame3::yaw(p, dir_yaw(d));
    b.show_at(Mat::Trim, frame, vec3(w, h, 0.171), INK);
    let q = p + d * 0.175;
    let m = if lamp { Mat::Ember } else { Mat::PavingDeep };
    b.show_at(
        m,
        Frame3::yaw(q, dir_yaw(d)),
        vec3(0.49 * w, 0.831 * h, 0.027),
        if lamp { IVORY } else { INK },
    );
    for k in [-1., 1.] {
        let edge = q + k * Y.cross(d) * (w + 0.181);
        rod(b, Mat::Marble, edge - Y * h, edge + Y * h, 0.153, IVORY);
    }
    let crown = q + Y * h;
    b.buf(Mat::Stone, crown)
        .arch(Frame3::yaw(crown, dir_yaw(d)), 2. * w, 0.347, 0.357, 0., PI);
    b.show_at(
        Mat::Stone,
        Frame3::yaw(p - Y * h + d * 0.17, dir_yaw(d)),
        vec3(w + 0.486, 0.154, 0.384),
        IVORY,
    );
}
pub(super) fn tower(b: &mut Builder, p: Vec3, r: f32, h: f32, roof: bool, clan: usize) {
    let high = p + Y * h;
    let mut stone = Buf::default();
    stone.lathe(
        Frame3::at(high),
        &[
            (1.359 * r, -high.y - 18.),
            (1.099 * r, -h - 3.8),
            (r, -h),
            (r, -2.084),
            (r * 1.142, -1.391),
            (1.142 * r, -0.291),
            (r * 1.081, 0.),
            (0., 0.),
        ],
        16,
        false,
    );
    cast(b, Mat::Stone, p, &stone);
    for (y, w) in [(-1.413, 1.127), (-0.35, 1.133), (-h * 0.72, 1.)] {
        let base = high + Y * y;
        let mut g = Buf {
            tint: IVORY,
            ..Default::default()
        };
        g.lathe(
            Frame3::at(base),
            &[
                (r * w - 0.13, -0.257),
                (r * w + 0.183, -0.118),
                (r * w + 0.176, 0.16),
                (r * w - 0.145, 0.263),
            ],
            16,
            false,
        );
        b.buf(Mat::StoneDeep, base).append(&g, Mat4::IDENTITY);
    }
    for i in 0..16 {
        let a = (i as f32 + 0.5) * TAU / 16.;
        let d = vec3(a.sin(), 0., a.cos());
        let beam = high + d * r * 1.021 - Y * 1.911;
        let f = Frame3::yaw(beam, a);
        b.show_at(Mat::StoneDeep, f, vec3(r * 0.09, 0.692, r * 0.112), IVORY);
        if i % 2 == 0 {
            let w = (r * 0.138).min(0.769);
            loophole(
                b,
                high + d * r * 0.991 - Y * 5.414,
                d,
                w,
                1.634,
                (i / 2 + clan) % 3 != 1,
            );
            if h > 18. {
                loophole(
                    b,
                    high + d * r * 0.987 - Y * 12.712,
                    d,
                    w * 0.743,
                    1.274,
                    i % 4 == 0,
                );
            }
        } else if !roof {
            let p = high + d * r * 0.934 + Y * 0.626;
            b.solid_at(
                Mat::Stone,
                Frame3::yaw(p, a),
                vec3(r * 0.174, 0.732, r * 0.207),
            );
        }
    }
    let peak = if roof {
        let pitch = r * (2.32 + 0.493 * terrain::hash(p.x as i32, p.z as i32, 97));
        spire(b, high, r, pitch, IVORY);
        high + Y * pitch
    } else {
        high
    };
    pennon(b, peak, 5.39, [PINE, WINE, LAKE][clan]);
}
pub(super) fn bay(b: &mut Builder, p: Vec3, d: Vec3, w: f32, open: f32, h: f32, sill: f32) {
    let f = Frame3::yaw(p, dir_yaw(d));
    let spring = h - open * 0.5 - 1.83;
    let mut wall = Buf {
        tint: IVORY,
        ..Default::default()
    };
    wall.arched_wall(f, w, h, 1.079, open, sill, spring);
    cast(b, Mat::Stone, p, &wall);
    let q = p + Y * spring;
    for k in [-1., 1.] {
        let a = q + d * k * 0.529;
        let g = b.buf(Mat::StoneDeep, p);
        g.arch(
            Frame3::yaw(a, dir_yaw(d)),
            open + 0.044,
            0.656,
            0.577,
            0.,
            PI,
        );
    }
    for k in [-1., 1.] {
        let base = p + Y.cross(d) * k * (open * 0.5 + 0.363);
        let top = base + Y * spring;
        tube(b, base - Y * 0.19, top, 0.713, Mat::StoneDeep, IVORY);
        for y in [0.389, spring - 0.194] {
            let q = base + Y * y;
            tube(b, q - Y * 0.216, q + Y * 0.177, 0.948, Mat::Marble, IVORY);
        }
    }
    let side = Y.cross(d);
    let across = side.abs() * (w * 0.5 - 0.078);
    solid(
        b,
        Mat::PavingDeep,
        p + Y * h,
        across + Y * 0.302 + d.abs() * 0.826,
        IVORY,
    );
}
pub(super) fn crenels(b: &mut Builder, p: Vec3, d: Vec3, w: f32) {
    let side = Y.cross(d);
    let foot = p + Y * 0.369;
    solid(
        b,
        Mat::StoneDeep,
        foot,
        side.abs() * w * 0.5 + Y * 0.494 + d.abs() * 0.512,
        IVORY,
    );
    let n = (w / 2.911).round().max(1.) as i32;
    let step = w / n as f32;
    for j in 0..n {
        let u = foot + side * ((j as f32 + 0.5) * step - w * 0.5);
        solid(
            b,
            Mat::Stone,
            u + Y * 0.972,
            side.abs() * 0.266 * step + Y * 0.597 + d.abs() * 0.469,
            IVORY,
        );
        painted(
            b,
            Mat::Marble,
            u + Y * 1.636,
            side.abs() * 0.292 * step + Y * 0.108 + d.abs() * 0.519,
            IVORY,
            0.045,
        );
    }
}
