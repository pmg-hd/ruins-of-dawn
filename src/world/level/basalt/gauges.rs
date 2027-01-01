//! Shadow plates and salt pans. Every handle has a repeat of its
//! footprint in the register below the hot image. The white metal
//! target stays lit even when both rooms are unpowered.
use super::*;
use controls::DYES;
use design::*;
#[derive(Default)]
pub(super) struct Gauges {
    pub selected: usize,
    window: [usize; 2],
    marker: usize,
    measures: usize,
    float: usize,
    running: usize,
}
// Glass tiles are fitted to heated brick. The elevated balances and
// guide sit in open iron cages. The two alembics have their own pipes
// and the boiler behind them remains visible through the supports.
pub(super) fn frame(b: &mut Builder, p: Vec3, width: f32, high: f32) {
    let wet = p == K || p == G;
    let arch = p == J || p == N || p == O;
    let wall = p + Z * 10.831;
    let tone = if p == K {
        JADE
    } else if p == G || p == M || p == N {
        FLINT
    } else if p == O {
        SALT
    } else {
        OXIDE
    };
    let hem = if p == L || p == M {
        Mat::Trim
    } else if p == O {
        Mat::Marble
    } else {
        Mat::Tiles
    };
    if wet {
        let floor = wall - Y * 0.419;
        solid(b, Mat::StoneDeep, floor, vec3(width, 0.746, 1.112), SHALE);
        for j in 0..3 {
            let slot = wall + X * ((j as f32 - 1.) * 4.229);
            let top = slot + Y * (1.037 + CAPACITY[usize::from(p == G)][j] as f32 * 0.615 + 0.591);
            let exit = top.with_y(wall.y + high + 0.647);
            let z = Z * 1.684;
            works::pipe(
                b,
                &[
                    top - z,
                    top + Z * 0.259,
                    exit + Z * 0.259,
                    exit + Z * 2.884,
                    exit + Z * 3.312 - Y * 0.553,
                    exit + Z * 3.312 - Y * 13.422,
                ],
                0.215 + 0.023 * j as f32,
                JADE,
            );
        }
    } else {
        solid(
            b,
            Mat::StoneDeep,
            wall + Y * high * 0.5,
            vec3(width + 0.133, high * 0.5 + 0.162, 1.102),
            FLINT,
        );
        solid(
            b,
            if p == L || p == M {
                Mat::StoneDeep
            } else {
                Mat::Trim
            },
            wall + Y * (high * 0.5) - Z * 1.046,
            vec3(width - 0.441, high * 0.5 - 0.26, 0.317),
            INK,
        );
    }
    for s in [-1., 1.] {
        let edge = wall + X * width * s - Z * 0.736;
        if p == L || p == M {
            let top = edge + Y * high;
            for q in [edge - X * s * 0.381, edge + X * s * 0.457] {
                tube(
                    b,
                    q - Y * 1.27,
                    q + Y * (high + 0.981),
                    0.173,
                    Mat::Trim,
                    INK,
                )
            }
            for k in 0..9 {
                let flip = if k % 2 == 0 { 1. } else { -1. };
                let c = edge.lerp(top, k as f32 / 9.);
                let gap = X * s * flip * 0.481;
                tube(
                    b,
                    c - gap,
                    c + gap + Y * (high / 9.),
                    0.131,
                    Mat::Trim,
                    tone,
                );
            }
            solid(
                b,
                Mat::StoneDeep,
                edge + Y * 0.441,
                vec3(0.761, 0.73, 0.817),
                SHALE,
            );
            works::porthole(b, edge + Y * 0.441 - Z * 0.857, -Z, 0.369, p == L);
        } else {
            let mut column = Buf {
                tint: tone,
                ..Default::default()
            };
            column.lathe(
                Frame3::yaw(edge, s * 0.41),
                &[
                    (0.887, -0.953),
                    (0.822, 0.726),
                    (0.447, 1.263),
                    (0.532, high - 1.637),
                    (0.788, high - 1.151),
                    (0.847, high + 0.38),
                    (0., high + 0.38),
                ],
                if p == J { 7 } else { 10 },
                false,
            );
            cast(b, hem, edge, &column);
            for y in [0.674, high - 1.109, high - 0.487] {
                let q = edge + Y * y;
                tube(b, q, q + Y * 0.131, 0.862, Mat::Trim, BRASS);
            }
            for k in -1..=1 {
                let q = edge + X * (k as f32 * 0.329) - Z * 0.437;
                tube(
                    b,
                    q + Y * 0.797,
                    q + Y * (high - 1.039),
                    0.098,
                    Mat::Trim,
                    if k == 0 { BRASS } else { INK },
                );
            }
        }
        let a = edge + Y * (high + 0.53);
        tube(
            b,
            a - Y * 0.297,
            a + Y * 0.824,
            0.403,
            if wet { Mat::Glow } else { Mat::Ember },
            SALT,
        );
        tube(b, a + Y * 0.713, a + Y * 0.928, 0.578, Mat::Trim, BRASS);
    }
    let q = wall + Y * high - Z * 0.896;
    if wet {
        tube(
            b,
            q - X * (width + 0.54),
            q + X * (width + 0.54),
            0.423,
            Mat::Trim,
            INK,
        );
        for j in -3..=3 {
            let a = q + X * (j as f32 * 1.769);
            tube(b, a - X * 0.148, a + X * 0.148, 0.537, Mat::Trim, BRASS);
        }
    } else if arch {
        solid(b, Mat::Trim, q, vec3(width + 0.43, 0.325, 1.038), BRASS);
        for i in 0..11 {
            let x = (i as f32 - 5.) * width * 2. / 11.;
            let lift = 0.361 + (1. - (x / width).abs()) * (if p == O { 2.35 } else { 1.19 });
            let r = q + X * x + Y * (lift + 0.253);
            solid(b, hem, r, vec3(width / 11. - 0.021, lift, 1.25), tone);
            let tip = r + Y * lift;
            solid(
                b,
                Mat::Trim,
                tip,
                vec3(width / 11. + 0.023, 0.107, 1.397),
                INK,
            );
        }
        works::porthole(b, q + Y * 1.683 - Z * 1.281, -Z, 0.932, p == J);
    } else {
        solid(b, Mat::Trim, q, vec3(width + 0.733, 0.442, 1.036), INK);
        let rail = q - Z * 0.731;
        tube(
            b,
            rail - X * width,
            rail + X * width,
            0.349,
            Mat::Trim,
            BRASS,
        );
    }
    lamp(
        b,
        wall - Z * 5.941 + Y * 6.52,
        if wet {
            vec3(0.716, 1.281, 1.23)
        } else {
            vec3(1.456, 0.922, 0.613)
        },
        9.356,
    );
}
fn tile(i: usize, j: usize, u: f32) -> Vec3 {
    let n = i + 3;
    vec3(
        (j % n) as f32 - 0.5 * (n as f32 - 1.),
        (j / n) as f32 - 0.5 * (n as f32 - 1.),
        0.,
    ) * u
}
fn picture(i: usize) -> Vec3 {
    [J, N][i] + vec3(-2.894, 5.539, 9.287)
}
fn label(i: usize, j: usize) -> Vec3 {
    [J, N][i]
        + vec3(
            (j as f32 - 0.5 * (CUTS[i].len() - 1) as f32) * 3.07,
            1.56,
            9.184,
        )
}
fn screen_room(b: &mut Builder, i: usize) {
    let p = [J, N][i];
    frame(b, p, 7.853, 8.904);
    let center = picture(i);
    let n = i + 3;
    for side in [0, 1] {
        let c = center + X * side as f32 * 5.706;
        let tint = if side == 0 { BRASS } else { SALT };
        solid(b, Mat::Trim, c + Z * 0.171, vec3(2.592, 2.598, 0.162), tint);
        let size = 4.691 / n as f32;
        for j in 0..n * n {
            let at = c + tile(i, j, size);
            let hit = side == 1 && light(TARGET[i], j);
            painted(
                b,
                if hit { Mat::Glow } else { Mat::Trim },
                at,
                vec3(size * 0.472, size * 0.472, 0.136),
                if hit { JADE } else { INK },
                0.077,
            );
        }
        for u in [-1., 1.] {
            for v in [-1., 1.] {
                let t = c + vec3(2.462 * u, 2.462 * v, -0.144);
                ball(b.buf(Mat::Gold, t), t, 0.077);
            }
        }
    }
    for (j, &mask) in CUTS[i].iter().enumerate() {
        let t = label(i, j);
        solid(
            b,
            Mat::Cloth,
            t + Z * 0.091,
            vec3(1.052, 0.958, 0.219),
            DYES[j],
        );
        for h in 0..n * n {
            let a = t + tile(i, h, 1.51 / n as f32) - Z * 0.146;
            let s = 0.669 / n as f32;
            let bright = light(mask, h);
            painted(
                b,
                if bright { Mat::Gold } else { Mat::Trim },
                a,
                vec3(s, s, 0.069),
                if bright { SALT } else { INK },
                0.021,
            );
        }
    }
}
fn tank(i: usize, j: usize) -> Vec3 {
    [K, G][i] + vec3((j as f32 - 1.) * 4.229, 1.037, 8.756)
}
fn pan_room(b: &mut Builder, i: usize) {
    let p = [K, G][i];
    frame(b, p, 6.941, 8.769);
    for j in 0..3 {
        let at = tank(i, j);
        let cap = CAPACITY[i][j] as f32;
        let last = at + Y * cap * 0.615;
        let mut urn = Buf {
            tint: DYES[j],
            ..Default::default()
        };
        urn.lathe_arc(
            Frame3::at(at),
            &[
                (1.403, -1.173),
                (1.311, 0.177),
                (1.294, cap * 0.615),
                (1.127, cap * 0.615 + 0.301),
            ],
            19,
            false,
            -0.71 * PI,
            0.71 * PI,
        );
        cast(b, Mat::Tiles, at, &urn);
        solid(
            b,
            Mat::Trim,
            at + Y * (cap * 0.308) - Z * 0.827,
            vec3(0.93, cap * 0.308 + 0.021, 0.34),
            INK,
        );
        for h in [at, last] {
            let mut lip = Buf {
                tint: BRASS,
                ..Default::default()
            };
            ring(&mut lip, h, Y, 1.437, 0.143, 22);
            cast(b, Mat::Trim, h, &lip);
        }
        for s in [-1., 1.] {
            let a = at + X * s * 1.023 - Z * 1.018;
            tube(b, a - Y, a + Y * cap * 0.615, 0.125, Mat::Trim, BRASS);
            for v in 1..=cap as usize {
                let q = a + Y * (v as f32 * 0.615) - Z * 0.185;
                let target = j < 2 && v == CAPACITY[i][0] as usize / 2;
                let cut = if target { 0.479 } else { 0.228 };
                painted(
                    b,
                    if target { Mat::Ember } else { Mat::Marble },
                    q + X * s * 0.104,
                    vec3(cut, if target { 0.104 } else { 0.052 }, 0.081),
                    SALT,
                    0.028,
                );
            }
        }
        let q = last + Y * 0.591;
        let mut pipe = Buf {
            tint: BRASS,
            ..Default::default()
        };
        pipe.tube(&[last, q, q + Z * 1.614], 0.227, 0.239, 10);
        cast(b, Mat::Trim, q, &pipe);
        let foot = at - Y * 0.698;
        tube(
            b,
            foot - Y * 0.561,
            foot + Y * 0.382,
            1.421,
            Mat::Stone,
            FLINT,
        );
        lamp(
            b,
            at - Z * 1.976 + Y * 2.872,
            vec3(0.09, 0.833, 1.345),
            5.545,
        );
    }
}

pub(super) fn marker(b: &mut Builder, m: Mat, h: Vec3, dye: Vec3) -> usize {
    let mut x = Model::new();
    box_at(&mut x, m, Vec3::ZERO, h, dye);
    b.model(x)
}
pub(super) fn build(b: &mut Builder, w: &mut Molds) {
    for i in 0..2 {
        screen_room(b, i);
        pan_room(b, i);
        let h = 2.057 / (i + 3) as f32;
        w.gauges.window[i] = marker(b, Mat::Ember, vec3(h, h, 0.072), SALT);
    }
    let g = &mut w.gauges;
    g.selected = marker(b, Mat::Ember, vec3(0.271, 0.271, 0.112), SALT);
    g.marker = marker(b, Mat::Glow, vec3(0.257, 0.257, 0.062), JADE);
    g.measures = marker(b, Mat::Glow, vec3(0.729, 0.281, 0.074), SEA);
    g.float = marker(b, Mat::Marble, vec3(0.801, 0.061, 0.169), SALT);
    g.running = marker(b, Mat::Glow, Vec3::splat(0.086), JADE);
}
impl Gauges {
    pub fn draw(&self, k: &Kiln, t: f32, f: &Keys, put: &mut impl FnMut(usize, Vec3, Quat)) {
        let id = Quat::IDENTITY;
        for i in 0..2 {
            let n = i + 3;
            let mask = shutters(i, f);
            let live = screen(i, mask);
            for j in 0..n * n {
                if light(live, j) {
                    put(
                        self.window[i],
                        picture(i) + tile(i, j, 4.691 / n as f32) - Z * 0.143,
                        id,
                    )
                }
            }
            for j in 0..CUTS[i].len() {
                if mask & (1 << j) != 0 {
                    put(
                        self.marker,
                        label(i, j) + vec3(-0.86, 1.087, -0.248),
                        Quat::from_rotation_z(0.789),
                    )
                }
            }
            let show = Pans::read(i, f);
            for j in 0..3 {
                let q = tank(i, j) - Z * 1.293;
                let mut h = show.0[j] as f32;
                if let Some((idx, src, dst, u)) = k.flow
                    && idx == i
                    && j == dst
                {
                    let v = cycles::ease(u / 1.31);
                    let a = tank(i, src) + Y * (show.0[src] as f32 * 0.615 + 0.34) - Z * 1.46;
                    let b = q + Y * (h * 0.615 + 0.41);
                    for m in 0..9 {
                        let r = (v * 1.61 - m as f32 * 0.076).clamp(0., 1.);
                        if r > 0. && r < 1. {
                            put(self.running, a.lerp(b, r) + Y * (8.96 * r * (1. - r)), id)
                        }
                    }
                    h -= 0.413 * (1. - v);
                }
                for v in 0..show.0[j] {
                    put(self.measures, q + Y * ((v as f32 + 0.5) * 0.615), id)
                }
                put(self.float, q + Y * (h * 0.615) - Z * 0.154, id);
                if k.held == Some(([SaltFlap, EvenHead][i], j)) {
                    let p = q + Y * (CAPACITY[i][j] as f32 * 0.615 + 0.865) - Z * 0.451;
                    let lever = kiln::handle([K, G][i], 3, j) + vec3(0., 2.648, 0.628);
                    for peg in [p, lever] {
                        put(
                            self.selected,
                            peg + Y * 0.142 * (t * 4.715).sin(),
                            Quat::from_rotation_z(0.78),
                        );
                    }
                }
            }
        }
    }
}
