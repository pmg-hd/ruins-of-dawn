//! The grade and the passenger walk meet twice. A fallen rider need
//! never chase a departed car. Under the suspended chains, duck or detour.
use super::*;
use smith::*;
use traffic::{Trial, axis, dock, turnout};

pub(super) fn yard(x: f32, z: f32) -> Vec3 {
    A + vec3(-5. + x, 1., -6.5 + z)
}
fn points(b: &mut Builder, start: Vec3, length: f32) {
    let size = length * 0.5 + 1.13;
    let q = start + X * length * 0.5;
    solid(
        b,
        Mat::Wood,
        q - Z * 2.13 - Y * 0.643,
        vec3(size, 0.371, 3.39),
        WHITE,
    );
    painted(
        b,
        Mat::Trim,
        q + Z * 1.208 - Y * 0.548,
        vec3(size + 0.026, 0.092, 0.137),
        TARNISH,
        0.038,
    );
    for s in [-1., 1.] {
        let a = start + Z * 0.474 * s;
        rod(
            b,
            Mat::Trim,
            a - Y * 0.196,
            a + X * length - Y * 0.196,
            0.09,
            WHITE,
        );
    }
    for i in 0..length as i32 * 2 {
        let a = start + X * (0.1 + i as f32 * 0.5) - Y * 0.266;
        painted(b, Mat::Wood, a, vec3(0.091, 0.064, 0.818), IRON, 0.036);
    }
    for i in 0..if length > 11. { 2 } else { 1 } {
        let long = if length > 11. { 4. } else { 5. };
        let a = start + X * ((i + 1) as f32 * 5.);
        let end = a - Z * long;
        for s in [-1., 1.] {
            let u = X * 0.476 * s - Y * 0.164;
            rod(b, Mat::Trim, a + u, end + u, 0.083, WHITE);
            let r = end + X * s * 1.14;
            painted(
                b,
                Mat::Gold,
                r - Y * 0.187,
                vec3(0.092, 0.109, 0.93),
                WHITE,
                0.065,
            );
        }
        solid(
            b,
            Mat::Trim,
            end - Z * 0.854 + Y * 0.054,
            vec3(0.981, 0.454, 0.163),
            RED,
        );
        for j in -1..=1 {
            let s = end - Z * 0.662 + X * (j as f32 * 0.613) + Y * 0.023;
            for d in [-1., 1.] {
                rod(
                    b,
                    Mat::Gold,
                    s + Y * 0.26 + X * 0.186 * d,
                    s - Y * 0.21 - X * 0.186 * d,
                    0.056,
                    WHITE,
                );
            }
        }
        lift(
            b,
            a - Z * 0.76,
            vec3(0.124, 0.103, 0.742),
            Mat::Gold,
            X * 0.63,
            if length < 11. {
                YardFork
            } else if i == 0 {
                RailUp
            } else {
                ShortRail
            },
        );
    }
    let finish = start + X * length;
    if length > 11. {
        let mut bell = Buf::default();
        bell.lathe(
            Frame3::at(finish + Y * 0.417),
            &[
                (0.573, 0.041),
                (0.758, -0.16),
                (0.809, -0.04),
                (0.565, 0.29),
                (0.427, 0.936),
                (0.24, 1.12),
                (0., 1.16),
            ],
            18,
            true,
        );
        ball(&mut bell, finish + Y * 0.14, 0.19);
        cast(b, Mat::Gold, finish, &bell);
        girder(
            b,
            finish - Z * 1.05 - Y * 0.31,
            finish - Z * 1.05 + Y * 2.11,
            0.168,
            0.177,
            Mat::Wood,
            WHITE,
        );
        girder(
            b,
            finish - Z * 1.321 + Y * 1.87,
            finish + Z * 0.38 + Y * 1.87,
            0.216,
            0.329,
            Mat::Wood,
            WHITE,
        );
    } else {
        solid(
            b,
            Mat::Trim,
            finish + X * 0.872,
            vec3(0.181, 0.498, 0.814),
            TARNISH,
        );
    }
}
fn tub(b: &mut Builder) -> usize {
    let mut m = Model::new();
    box_at(
        &mut m,
        Mat::Wood,
        Y * 0.237,
        vec3(0.876, 0.143, 0.737),
        WHITE,
    );
    for s in [-1., 1.] {
        let a = X * s * 0.477;
        part(&mut m, Mat::Trim, IRON).tube(&[a - Z * 0.686, a + Z * 0.686], 0.241, 0.241, 11);
        box_at(
            &mut m,
            Mat::Trim,
            Z * s * 0.578 + Y * 0.537,
            vec3(0.824, 0.294, 0.113),
            RED,
        );
        box_at(
            &mut m,
            Mat::Gold,
            Z * s * 0.58 + Y * 0.844,
            vec3(0.847, 0.073, 0.139),
            WHITE,
        );
        box_at(
            &mut m,
            Mat::Trim,
            X * s * 0.717 + Y * 0.53,
            vec3(0.067, 0.26, 0.471),
            RED,
        );
        box_at(
            &mut m,
            Mat::Gold,
            X * s * 0.77 + Y * 0.878,
            vec3(0.143, 0.073, 0.411),
            WHITE,
        );
    }
    b.model(m)
}

fn wagon(b: &mut Builder) -> (usize, usize, u32) {
    let mut m = Model::new();
    let half = vec3(2.14, 0.24, 3.35);
    box_at(&mut m, Mat::Wood, Vec3::ZERO, half, WHITE);
    for side in [-1., 1.] {
        let d = X * side;
        for z in [-2.1, 2.1] {
            let q = d * 1.421 - Y * 0.529 + Z * z;
            part(&mut m, Mat::Trim, IRON).tube(&[q - X * 0.22, q + X * 0.22], 0.511, 0.511, 18);
            ring(
                part(&mut m, Mat::Gold, WHITE),
                q + d * 0.21,
                X,
                0.369,
                0.068,
                19,
            );
        }
        box_at(&mut m, Mat::Trim, d * 2.13, vec3(0.083, 0.21, 3.333), RED);
        box_at(
            &mut m,
            Mat::Wood,
            d * 1.96 + Y * 0.7,
            vec3(0.13, 0.551, 3.084),
            WHITE,
        );
        box_at(
            &mut m,
            Mat::Gold,
            d * 1.96 + Y * 1.273,
            vec3(0.146, 0.085, 3.126),
            WHITE,
        );
        for j in -3..=3 {
            let q = d * 1.537 + Z * (j as f32 * 0.858);
            let h = terrain::hash(4, 3, j);
            let g = part(&mut m, Mat::Rock, if j % 2 == 0 { TARNISH } else { COPPER });
            g.bevel_box(
                Frame3::yaw(q + Y * (0.537 + h * 0.23), 0.17 * j as f32),
                vec3(0.347, 0.38 + h * 0.224, 0.489),
                0.182,
            );
            box_at(
                &mut m,
                Mat::Trim,
                q + d * 0.635 + Y * 0.68,
                vec3(0.082, 0.563, 0.088),
                IRON,
            );
            rivet(
                part(&mut m, Mat::Gold, WHITE),
                q + d * 0.721 + Y * 1.047,
                d,
                0.068,
            );
        }
    }
    let hub = Z * 1.27 + Y * 1.336 + X * 0.663;
    part(&mut m, Mat::Trim, RED).tube(&[Z * 1.37 + X * 0.69, hub], 0.089, 0.099, 10);
    ring(part(&mut m, Mat::Gold, WHITE), hub, Z, 0.412, 0.078, 20);
    for j in 0..4 {
        let q = hub + vec3((j as f32 * PI * 0.5).cos(), (j as f32 * PI * 0.5).sin(), 0.) * 0.42;
        part(&mut m, Mat::Trim, RED).tube(&[hub, q], 0.048, 0.044, 6);
    }
    let cart = b.model(m);
    let a = dock(false);
    let collider = b.hull_at(
        Frame3 {
            at: a,
            rot: heading(),
        },
        half - vec3(0.037, 0., 0.051),
        Surface::Wood,
    );
    b.leg(Move::Ride, a + Y * 0.24, dock(true) + Y * 0.24);
    let brake = b.usable(
        UseKind::Device(Device {
            prompt: "prompt.handbrake",
            needs: Some(Dispatch),
            sets: Some(HandBrake),
        }),
        a + brake_pos(),
        -axis(),
        false,
    );
    (cart, collider, brake)
}

fn railway_bed(b: &mut Builder) {
    let (a, c) = (dock(false), dock(true));
    let bed = |t| a.lerp(c, t) - Y * 1.216;
    let line = |t| N.lerp(F, t) - Z * 10.16;
    // The rail bed has square end beams proud of both bevels. An empty
    // platform exposes these faces when the wagon is at the other end.
    for (p, dir) in [(bed(0.), -X), (bed(1.), X)] {
        let toe = p + dir * 0.427 - Y * 0.387;
        solid(b, Mat::Trim, toe, vec3(0.596, 0.323, 2.921), TARNISH);
        for s in [-1., 1.] {
            let q = toe + dir * 0.589 + Z * 2.416 * s;
            rivet(b.buf(Mat::Gold, q), q, dir, 0.13);
        }
    }
    // Leave the centre bay free for the lifting track, including the ties.
    for (s, t) in [(0., 0.437), (0.563, 1.)] {
        let start = bed(s);
        let end = bed(t);
        heights::deck(b, start, end, 5.6, Mat::Wood, None);
        for k in [-1., 1.] {
            let q = Z * 1.42 * k + Y * 0.197;
            rod(b, Mat::Trim, start + q, end + q, 0.096, IRON);
        }
        for i in 0..27 {
            let p = start.lerp(end, (i as f32 + 0.5) / 27.) + Y * 0.063;
            painted(b, Mat::Wood, p, vec3(0.227, 0.087, 2.343), WHITE, 0.037);
            for k in [-1., 1.] {
                rivet(b.buf(Mat::Gold, p), p + Z * 1.649 * k + Y * 0.087, Y, 0.056);
            }
        }
    }
    let u = bed(0.437);
    let v = bed(0.563);
    let mut m = Model::new();
    let half = vec3(u.distance(v) * 0.5 + 0.11, 0.38, 2.931);
    let grade = (v.y - u.y).atan2(v.x - u.x);
    let rot = Quat::from_rotation_z(grade);
    part(&mut m, Mat::Wood, WHITE).bevel_box(
        Frame3 {
            at: Vec3::ZERO,
            rot,
        },
        half,
        0.024,
    );
    for s in [-1., 1.] {
        let q = Y * 0.559 + Z * 1.42 * s;
        part(&mut m, Mat::Trim, IRON).tube(
            &[rot * (q - X * half.x), rot * (q + X * half.x)],
            0.096,
            0.096,
            9,
        );
    }
    heights::moving(
        b,
        m,
        (u + v) * 0.5 - Y * 8.312,
        half - vec3(0.025, 0., 0.023),
        rot,
        Y * 8.,
        Dispatch,
    );
    let w = line(13. / 134.).with_y(N.y);
    let e = line(121. / 134.).with_y(F.y);
    let path = |t| w.lerp(e, t);
    let middle = path(0.5);
    let sill = path(0.696);
    for (a, c) in [(w, path(0.397)), (path(0.603), e)] {
        let p = a.lerp(c, 0.5);
        if a.x < middle.x {
            stair(b, a, p - X * 2.61, 5.06, Mat::Wood);
        } else {
            // The beam fell onto a level joint between two separate
            // flights. Crawling both ways is tested at the joint.
            stair(b, a, sill - X * 2.21, 5.06, Mat::Wood);
            slab(b, sill, 2.21, 2.53, 0.701, Mat::Wood);
            stair(b, sill + X * 2.21, p - X * 2.61, 5.06, Mat::Wood);
        }
        slab(b, p, 2.61, 2.734, 0.643, Mat::Wood);
        stair(b, p + X * 2.61, c, 5.06, Mat::Wood);
    }
    let lhs = path(0.397);
    let rhs = path(0.603);
    stair(b, lhs, middle - X * 6.85, 5.13, Mat::Wood);
    pit::gate(b, middle - X * 6.85, middle + X * 6.85, 5.13, Dispatch);
    stair(b, middle + X * 6.85, rhs, 5.13, Mat::Wood);
    for t in [0.237, 0.792] {
        let p = bed(t);
        let q = path((p.x - w.x) / (e.x - w.x));
        stair(b, p - Z * 2.83, q + Z * 2.61, 3.36, Mat::Wood);
    }
    // A support fell across the outer trestle. The clear height along
    // its whole width is enough to pass while crawling in either direction.
    let cap = sill + Y * 1.702;
    solid(b, Mat::Wood, cap, vec3(0.674, 0.472, 3.014), WHITE);
    for s in [-1., 1.] {
        let j = cap + Z * 2.857 * s;
        girder(b, j - Y * 3., j + Y * 1.25, 0.32, 0.321, Mat::Wood, WHITE);
        painted(b, Mat::Trim, j, vec3(0.746, 0.504, 0.198), RED, 0.034);
    }
    for j in 0..9 {
        let p = cap + Z * (j as f32 - 4.) * 0.515;
        for s in [-1., 1.] {
            let q = p + X * 0.69 * s;
            rod(
                b,
                Mat::Gold,
                q - Y * 0.21 - Z * 0.17,
                q + Y * 0.21 + Z * 0.17,
                0.069,
                WHITE,
            );
        }
    }
    for (i, t) in [0.017, 0.173, 0.315, 0.419, 0.589, 0.674, 0.848, 0.978]
        .into_iter()
        .enumerate()
    {
        let q = bed(t) - Y * 1.334;
        let a = q + Z * 3.41;
        let c = q - Z * 12.94;
        girder(b, a, c, 0.426, 0.348, Mat::Trim, IRON);
        for s in [a, c] {
            let x = (s - q).normalize();
            let toe = s.with_y(-14.);
            girder(b, toe, s + Y * 0.19, 0.671, 0.708, Mat::Stone, WHITE);
            for h in [0.51, 5.93, 6.91] {
                let at = s - Y * h;
                girder(
                    b,
                    at - Y * 0.19,
                    at + Y * 0.113,
                    0.761,
                    0.781,
                    Mat::Trim,
                    IRON,
                );
            }
            girder(b, s - Y * 6.03, s - x * 5.22, 0.339, 0.276, Mat::Trim, RED);
            if i % 2 == 1 {
                let column = s + Y * 5.19;
                girder(b, s, column, 0.237, 0.211, Mat::Wood, WHITE);
                lamp_housing(b, column + Y * 0.4, i < 5);
            }
        }
    }
    let hook = a.lerp(c, 7. / 16.);
    let top = hook + Y * 7.39;
    for s in [-1., 1.] {
        let q = top + Z * 3.67 * s;
        girder(
            b,
            q.with_y(-14.),
            q + Y * 0.84,
            0.379,
            0.347,
            Mat::Trim,
            RED,
        );
        girder(
            b,
            q - Y * 2.86,
            top + Z * s * 1.012,
            0.214,
            0.211,
            Mat::Wood,
            WHITE,
        );
    }
    girder(
        b,
        top - Z * 4.64,
        top + Z * 4.64,
        0.511,
        0.503,
        Mat::Trim,
        RED,
    );
    for j in -4..=4 {
        let head = top + Z * (j as f32 * 0.467);
        let p = head - Y * 5.24;
        for n in 0..11 {
            let q = head - Y * (n as f32 * 0.477 + 0.09);
            let g = b.buf(Mat::Trim, head);
            let v = if n % 2 == 0 { X } else { Z };
            let pts: Vec<_> = (0..=10)
                .map(|m| {
                    let a = m as f32 * TAU * 0.1;
                    q + v * (0.124 * a.sin()) + Y * (0.318 * a.cos())
                })
                .collect();
            g.tube(&pts, 0.041, 0.041, 5);
        }
        rod(b, Mat::Gold, p - Y * 0.21, p + Y * 0.16, 0.114, WHITE);
    }
    b.usable(
        UseKind::Device(Device {
            prompt: "prompt.dispatch",
            needs: Some(BellTest),
            sets: Some(Dispatch),
        }),
        N + X * 14.36,
        -X,
        false,
    );
}
pub(super) fn railway(b: &mut Builder) {
    let (cart, collider, brake) = wagon(b);
    railway_bed(b);
    let start = turnout(Trial::Ready, 0.);
    points(b, start, 15.);
    points(b, yard(0., 0.), 10.);
    let tub = tub(b);
    let cages = lifts::pair(b);
    let plant = foundry::build(b);
    b.level.stock = Some(Stock {
        cart,
        collider,
        tub,
        tubs: [start, yard(0., 0.)].map(|p| {
            b.hull_at(
                Frame3::at(p + Y * 0.47),
                vec3(0.834, 0.428, 0.654),
                Surface::Wood,
            )
        }),
        brake,
        cages,
        plant,
    });
}
