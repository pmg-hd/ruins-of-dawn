//! Shared stonework of the canal houses. Sills, glazing bars and projecting
//! arches pick up the evening sun at different depths. Every large stand-off
//! has a physical edge. The inset glass and the fillets sit on solid masonry.
use super::super::{
    craft::{fixtures::*, flora},
    shapes::Buf,
};
use super::*;
use bells::{BRASS, IVORY, TEAL};
pub(super) const INK: Vec3 = vec3(0.058, 0.101, 0.163);
pub(super) const MINT: Vec3 = vec3(0.184, 0.561, 0.501);
pub(super) const PINK: Vec3 = vec3(0.973, 0.447, 0.315);
pub(super) const HONEY: Vec3 = vec3(0.974, 0.824, 0.559);
const Y: Vec3 = Vec3::Y;
pub(super) fn block(b: &mut Builder, mat: Mat, at: Vec3, half: Vec3, tone: Vec3) {
    painted(b, mat, at, half, tone, half.min_element().min(0.036) * 0.79);
    b.hull_at(
        Frame3::at(at),
        half - Vec3::splat(0.017),
        if mat == Mat::Wood {
            Surface::Wood
        } else {
            Surface::Stone
        },
    );
}
pub(super) fn arch(b: &mut Builder, p: Vec3, n: Vec3, r: f32, depth: f32, thick: f32, tone: Vec3) {
    let mut g = Buf {
        tint: tone,
        uv_scale: 2.16,
        ..Default::default()
    };
    g.arch(Frame3::yaw(p, dir_yaw(n)), 2. * r, thick, depth, 0., PI);
    cast(b, Mat::Stone, p, &g);
}
/// Bifora with two lit lancets beneath a turned rosette.
pub(super) fn light(b: &mut Builder, p: Vec3, n: Vec3, r: f32, h: f32, lit: bool) {
    let t = Y.cross(n);
    let half = |w: f32, height: f32, depth: f32| t.abs() * w + Y * height + n.abs() * depth;
    let c = p + Y * h;
    let x = p + n * 0.113;
    let mut pane = Buf::default();
    let mut leads = Buf {
        tint: INK,
        ..Default::default()
    };
    let mut fillet = Buf {
        tint: BRASS,
        ..Default::default()
    };
    let mut rock = Buf {
        tint: IVORY,
        uv_scale: 2.16,
        ..Default::default()
    };
    rock.arch(
        Frame3::yaw(c + n * 0.124, dir_yaw(n)),
        r * 2.,
        r * 0.169,
        0.377,
        0.,
        PI,
    );
    let off = c + n * 0.036;
    leads.cylinder(
        Frame3 {
            at: off - n * 0.068,
            rot: Quat::from_rotation_arc(Y, n),
        },
        r * 1.014,
        r,
        0.081,
        16,
    );
    leads.bevel_box(
        Frame3::at(p + Y * h * 0.479 + n * 0.027),
        half(r * 1.016, h * 0.518, 0.041),
        0.014,
    );
    for s in [-1., 1.] {
        let q = x + t * r * s * 0.487;
        let m = q + Y * (h * 0.52);
        pane.bevel_box(Frame3::at(m), half(r * 0.419, h * 0.481, 0.04), 0.012);
        pane.cylinder(
            Frame3 {
                at: q + Y * h - n * 0.061,
                rot: Quat::from_rotation_arc(Y, n),
            },
            r * 0.422,
            r * 0.422,
            0.137,
            12,
        );
        rock.bevel_box(
            Frame3::at(p + t * s * r * 1.09 + Y * (h * 0.485) + n * 0.109),
            half(r * 0.096, h * 0.504, 0.217),
            0.019,
        );
        rock.bevel_box(
            Frame3::at(c + t * s * r * 1.084 + n * 0.133),
            half(r * 0.149, 0.097, 0.247),
            0.026,
        );
        let a = q + n * 0.068;
        leads.tube(&[a, a + Y * (h + r * 0.47)], 0.037, 0.041, 6);
        for v in [0.45, 0.95] {
            let u = a + Y * (h * v);
            leads.tube(&[u - t * r * 0.449, u + t * r * 0.449], 0.044, 0.044, 6)
        }
        let line: Vec<_> = (0..=12)
            .map(|i| {
                let angle = i as f32 * PI / 12.;
                a + Y * h + (t * angle.cos() + Y * angle.sin()) * (r * 0.445)
            })
            .collect();
        fillet.tube(&line, 0.057, 0.057, 6);
    }
    rock.bevel_box(
        Frame3::at(p + Y * (h * 0.47) + n * 0.194),
        half(r * 0.061, h * 0.514, 0.126),
        0.024,
    );
    let iris = c + Y * r * 0.548 + n * 0.197;
    ring(&mut fillet, iris, n, r * 0.251, 0.052, 16);
    pane.cylinder(
        Frame3 {
            at: iris - n * 0.063,
            rot: Quat::from_rotation_arc(Y, n),
        },
        r * 0.192,
        r * 0.205,
        0.076,
        12,
    );
    cast(b, Mat::Marble, p, &rock);
    cast(b, Mat::Trim, p, &leads);
    cast(b, Mat::Gold, p, &fillet);
    cast(b, if lit { Mat::Ember } else { Mat::Rune }, p, &pane);
    block(
        b,
        Mat::Stone,
        p + n * 0.213 - Y * 0.089,
        half(r * 1.277, 0.142, 0.324),
        IVORY,
    );
}
pub(super) fn sconce(b: &mut Builder, p: Vec3, n: Vec3, scale: f32) {
    let a = p + n * scale * 0.731;
    let top = a + Y * scale * 0.858;
    let f = Frame3::at(a);
    let mut g = Buf {
        tint: INK,
        ..Default::default()
    };
    g.tube(
        &[
            p - n * 0.104,
            p + n * scale * 0.297,
            top + Y * scale * 0.134,
            top,
        ],
        0.086 * scale,
        0.061 * scale,
        8,
    );
    let shape = |t: &[(f32, f32)]| {
        t.iter()
            .map(|&(x, y)| (x * scale, y * scale))
            .collect::<Vec<_>>()
    };
    g.lathe(
        f,
        &shape(&[(0., -0.608), (0.239, -0.423), (0.291, -0.293), (0., -0.285)]),
        8,
        false,
    );
    g.lathe(
        f,
        &shape(&[
            (0., 0.326),
            (0.371, 0.358),
            (0.384, 0.428),
            (0.187, 0.593),
            (0.078, 0.814),
            (0., 0.935),
        ]),
        8,
        false,
    );
    for d in [N, S, E, W] {
        g.tube(
            &[
                a + d * scale * 0.242 - Y * scale * 0.332,
                a + d * scale * 0.351 + Y * scale * 0.403,
            ],
            0.032 * scale,
            0.036 * scale,
            5,
        )
    }
    cast(b, Mat::Trim, p, &g);
    let mut glass = Buf::default();
    glass.cylinder(
        Frame3::at(a - Y * scale * 0.321),
        0.247 * scale,
        0.351 * scale,
        0.701 * scale,
        8,
    );
    cast(b, Mat::Ember, p, &glass);
    lamp(
        b,
        a + n * scale * 0.494,
        vec3(2.897, 1.508, 0.374) * scale,
        5.686 * scale,
    )
}
pub(super) fn planter(b: &mut Builder, foot: Vec3, scale: f32, k: i32) {
    let mut g = Buf {
        tint: if k % 2 == 0 { PINK } else { TEAL },
        ..Default::default()
    };
    let shape = [
        (0., -0.141),
        (0.341, -0.077),
        (0.387, 0.14),
        (0.273, 0.195),
        (0.326, 0.302),
        (0.565, 0.708),
        (0.531, 0.831),
        (0.632, 0.871),
        (0.615, 0.968),
        (0., 0.947),
    ]
    .map(|(x, y)| (x * scale, y * scale));
    g.lathe(Frame3::at(foot), &shape, 13, false);
    cast(b, Mat::Tiles, foot, &g);
    let p = foot + Y * scale * 0.951;
    flora::tuft(b, p, 1.13 * scale, k);
    for j in 0..4 {
        let a = (k + j * 7) as f32 * 0.683;
        let u = p + (Y * (0.369 + 0.097 * j as f32) + vec3(a.cos(), 0., a.sin()) * 0.387) * scale;
        flora::orchid(
            b,
            u,
            0.244 * scale,
            if j == 1 { HONEY } else { PINK },
            k + j * 56,
        )
    }
}
