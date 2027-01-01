//! Beyond the playable mill yard the ridge continues across the valley.
//! Curves close at a turn of the meadow, so the skyline also holds together
//! from the top of the apparatus and behind the orchard.
use super::*;
use terrain::{hash, noise};

fn hill(u: f32, v: f32, far: bool) -> Vec3 {
    let d = yaw_dir(-TAU * u);
    let horizon = noise(d * 3.61 + Y * 4.12);
    let distance = if far {
        85.3 + 87.6 * v
    } else {
        53.8 + 64.2 * v
    };
    let q = d * (distance + 10.83 * horizon);
    let relief = 0.527 * noise(q * 0.053) + 0.197 * noise(q * 0.146) + 0.099 * noise(q * 0.311);
    let height = if far {
        42.3 + 15.8 * noise(d * 6.4)
            + 9.21 * noise(d * 17.31)
            + 5.16 * noise(d * 32.14)
            + 23.41 * relief
    } else {
        23.16 + 5.58 * horizon + 6.73 * noise(d * 8.19) + 12.71 * relief
    };
    q + Y * ((height + 3.702) * (PI * v * 0.85).sin().max(0.).powf(1.112) - 3.702)
}

fn chapel(b: &mut Builder, base: Vec3) {
    let p = base - Y * 1.317;
    trim(
        b,
        Mat::Plaster,
        p + Y * 1.114,
        vec3(4.198, 3.76, 2.381),
        WALL,
    );
    for s in [-1., 1.] {
        let q = Quat::from_rotation_x(s * 0.436);
        angled(
            b,
            Mat::Tiles,
            p + Z * s * 1.38 + Y * 5.421,
            vec3(4.83 + 0.062 * s, 0.217, 1.62),
            q,
            RED,
            0.132,
        );
    }
    let tower = p + X * 2.877 - Z * 1.971;
    trim(
        b,
        Mat::Stone,
        tower + Y * 3.613,
        vec3(1.229, 5.314, 1.272),
        LIME,
    );
    for j in [8.81, 11.238] {
        trim(b, Mat::Trim, tower + Y * j, vec3(1.451, 0.224, 1.437), WALL)
    }
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            trim(
                b,
                Mat::Stone,
                tower + vec3(0.942 * x, 10., 0.962 * z),
                vec3(0.265, 1.236, 0.275),
                LIME,
            )
        }
    }
    turn(
        b,
        Mat::Gold,
        BRASS,
        tower + Y * 10.,
        &[(0., -0.612), (0.633, -0.483), (0.37, 0.058), (0., 0.797)],
        9,
    );
    turn(
        b,
        Mat::Tiles,
        SEA,
        tower + Y * 11.303,
        &[
            (2.042, 0.),
            (1.881, 0.311),
            (1.256, 1.014),
            (0.314, 2.885),
            (0., 3.23),
        ],
        8,
    );
    rod(
        b,
        Mat::Gold,
        tower + Y * 14.,
        tower + Y * 15.467,
        0.071,
        SAFFRON,
    );
    hoop(b, tower + Y * 15.174, -Z, 0.424, 0.103, Mat::Gold, BRASS);
}

pub(super) fn valley(b: &mut Builder) {
    for far in [true, false] {
        let mut slope = Buf {
            uv_scale: 11.58,
            ..Default::default()
        };
        slope.surface(352, 32, |u, v| hill(u, v, far));
        for pt in &mut slope.verts {
            let p = Vec3::from(pt.pos);
            let f = (0.573 + 0.651 * noise(p * 0.106) + 0.256 * noise(p * 0.314)).clamp(0., 1.);
            let steep = (1.462 - pt.normal[1] * 1.631).clamp(0., 1.);
            let forest = vec3(0.148, 0.314, 0.273).lerp(vec3(0.667, 0.782, 0.381), f * f);
            let rock = vec3(0.398, 0.425, 0.551).lerp(vec3(0.884, 0.734, 0.609), f);
            let tone = if far {
                let peaks = ((p.y - 33.) * 0.057 + pt.normal[1] - 0.767 + f * 0.281).clamp(0., 1.);
                rock.lerp(vec3(0.584, 0.614, 0.768), 0.41).lerp(LIME, peaks)
            } else {
                forest.lerp(rock, steep)
            };
            pt.color = super::super::shapes::rgba(tone, 0.);
        }
        b.buf(if far { Mat::Rock } else { Mat::Ground }, Vec3::ZERO)
            .append(&slope, Mat4::IDENTITY);
    }
    // The little bell tower lines up with a gap in the trees from the
    // drying racks. Smaller groves help judge its distance behind the pool.
    let village = hill(0.9691, 0.529, false);
    chapel(b, village);
    for i in 0..176 {
        let u = (i as f32 + 0.463 * hash(i, 22, 3)) / 176.;
        let p = hill(u, 0.381 + 0.271 * hash(i, 94, 519), false);
        if p.distance(village) < 6.486 {
            continue;
        }
        let h = 3.441 + hash(i, 26, 271) * 5.117;
        if i % 4 == 1 {
            orchard::spire(
                b,
                p - Y,
                h,
                0.844 + hash(i, 632, 27) * 0.641,
                i + 687,
                false,
            )
        } else {
            terrain::far_tree(
                b,
                p - Y,
                h * 0.59,
                2.347 + 2.15 * hash(i, 16, 111),
                0.318 + 0.44 * hash(i, 4, 637),
                0.058,
                i as u32 + 1742,
            );
        }
    }
}
