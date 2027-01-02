//! A second pose, never a second model. Turning the fitting-room view must
//! not tug the springs, wetness probes or weapon anchors in a paused game.
use super::{Clothes, Expression, Kaia, Model, Skeleton, Springs};
use crate::{anim::Animator, assets, gpu::Gpu, render::Renderer, types::*};

pub(crate) struct Studio {
    clothes: Clothes,
    rig: Skeleton,
    springs: Springs,
    expression: Expression,
    anim: Animator,
    ground: MeshId,
    previous: Option<(u8, f32)>,
    elapsed: f32,
}

impl Studio {
    pub fn new(gpu: &Gpu, r: &mut Renderer) -> Self {
        let model = Model::parse(assets::load("kaia/kaia.bin")).unwrap();
        Self {
            clothes: Clothes::MODEL,
            rig: Skeleton::new(&model),
            springs: Springs::new(&model),
            expression: Expression::new(&model.morphs),
            anim: Animator::new(),
            ground: backdrop(gpu, r),
            previous: None,
            elapsed: 0.,
        }
    }

    fn pose(&mut self, stance: u8, time: f32) {
        // Settle on the chosen pose even when reduced motion is enabled.
        let dt = match self.previous {
            Some((prev, t)) if prev == stance && (0.0..0.25).contains(&(time - t)) => time - t,
            _ => {
                self.elapsed = 0.;
                self.anim = Animator::new();
                self.springs.reset();
                self.expression.reset();
                0.9
            }
        };
        self.previous = Some((stance, time));
        let steps = (dt * 60.).ceil() as usize;
        for _ in 0..steps {
            let h = dt / steps as f32;
            self.elapsed += h;
            let mut i = AnimInput {
                t: self.elapsed,
                ..Default::default()
            };
            if stance == 1 {
                i.speed = 5.6;
                i.local_vel = vec2(0., 5.6);
            }
            if stance == 2 {
                i.state = MoveState::Guard;
            }
            self.anim.update(h, Vec3::ZERO, Quat::IDENTITY, &i);
            self.rig.pose(Vec3::ZERO, Quat::IDENTITY, &self.anim.pose);
            self.expression.update(h, &self.anim.face, None);
            self.springs.step(
                h,
                &mut self.rig,
                (Vec3::ZERO, Quat::IDENTITY),
                vec3(0.6, 0., -0.3),
                [0.; 4],
            );
        }
    }

    pub fn show(&mut self, kaia: &Kaia, (turn, stance, time): (f32, u8, f32), aspect: f32) -> Frame {
        if self.clothes != kaia.clothes {
            self.clothes = kaia.clothes;
            let mut model = Model::parse(assets::load("kaia/kaia.bin")).unwrap();
            if self.clothes.apply(&mut model).is_some() {
                self.rig = Skeleton::new(&model);
                self.springs = Springs::new(&model);
                self.previous = None;
            }
        }
        self.pose(stance, time);
        let mut f = Frame::default();
        let scale = (aspect * 0.75).min(1.);
        let height = 1.49 / scale;
        let eye = vec3(-1.16, 1.62, 7.8);
        f.camera = Camera {
            eye,
            target: vec3(-1.16, 1.16, 0.),
            fov_y: 2. * (height / 7.8).atan(),
            ..Default::default()
        };
        f.env.sun_dir = vec3(-0.44, -0.62, -0.68).normalize();
        f.env.fog_density = 0.;
        f.time = time;
        f.draws.push(Draw::new(self.ground, Mat4::IDENTITY));
        let rot = Quat::from_rotation_y(turn);
        let mut palette = self.rig.palette();
        for bone in &mut palette {
            *bone = Mat4::from_quat(rot) * *bone;
        }
        f.skinned.push(SkinnedDraw {
            mesh: kaia.mesh,
            atlas: vec4(1., 1., 0., 0.),
            palette,
            head_fwd: rot * self.rig.rot(kaia.head) * Vec3::Z,
            morphs: self.expression.weights.clone(),
            flash: 0.,
            dissolve: 0.,
            wet: None,
        });
        f
    }
}

/// A shaded sweep and a brass inlay under the feet. Agnostic to the level,
/// camera, light and sky behind the options screen.
fn backdrop(gpu: &Gpu, r: &mut Renderer) -> MeshId {
    let mat = r.add_material(
        gpu,
        &Material {
            shading: Shading::Unlit,
            double_sided: true,
            ..Default::default()
        },
    );
    let mut verts = vec![];
    let mut indices = vec![];
    let mut strip = |rows: Vec<Vec<(Vec3, [u8; 3])>>| {
        let n = rows[0].len() as u32;
        for (i, row) in rows.into_iter().enumerate() {
            for (j, (p, [r, g, b])) in row.into_iter().enumerate() {
                let v = verts.len() as u32;
                verts.push(Vertex {
                    pos: p.to_array(),
                    normal: Vec3::Y.to_array(),
                    uv: [0.; 2],
                    color: [r, g, b, 0],
                });
                if i > 0 && j > 0 {
                    indices.extend([v - n - 1, v - n, v, v - n - 1, v, v - 1]);
                }
            }
        }
    };
    strip(
        [
            (0., 18., [2, 4, 9]),
            (0., -0.9, [12, 23, 39]),
            (0.05, -1.2, [22, 39, 57]),
            (0.22, -1.45, [31, 53, 72]),
            (0.6, -1.55, [35, 63, 85]),
            (1.4, -1.55, [32, 57, 82]),
            (2.15, -1.55, [14, 26, 47]),
            (3.25, -1.55, [2, 4, 11]),
            (12., -1.55, [1, 2, 6]),
        ]
        .into_iter()
        .map(|(y, z, c)| vec![(vec3(-80., y, z), c), (vec3(80., y, z), c)])
        .collect(),
    );
    strip(
        [
            (0.001, [5, 9, 14]),
            (0.29, [11, 19, 34]),
            (0.60, [19, 30, 48]),
            (0.612, [84, 66, 36]),
            (0.622, [12, 19, 33]),
            (0.66, [9, 17, 30]),
            (0.666, [122, 88, 36]),
            (0.676, [12, 23, 39]),
        ]
        .into_iter()
        .map(|(radius, c)| {
            (0..=64)
                .map(|i| {
                    let a = i as f32 * std::f32::consts::TAU / 64.;
                    (
                        vec3(a.sin() * radius * 0.94, 0.006, a.cos() * radius * 0.94),
                        c,
                    )
                })
                .collect()
        })
        .collect(),
    );
    // Faint compass divisions behind the display, in the colours of the atlas.
    // They are far enough behind her that the fringe never touches the dial.
    let dial = vec3(0.15, 0.79, -1.04);
    let mark = |a: f32, r: f32| dial + r * vec3(a.sin(), a.cos(), 0.);
    for (radius, colour) in [(0.66, [49, 75, 94]), (0.73, [59, 75, 88])] {
        strip(
            [radius - 0.002, radius + 0.002]
                .into_iter()
                .map(|r| {
                    (0..=120)
                        .map(|i| (mark(i as f32 * std::f32::consts::TAU / 120., r), colour))
                        .collect()
                })
                .collect(),
        );
    }
    for i in 0..48 {
        let a = i as f32 * std::f32::consts::TAU / 48.;
        let main = i % 6 == 0;
        let colour = if main { [138, 126, 91] } else { [60, 83, 99] };
        let size = if main { 0.014 } else { 0.003 };
        let end = if main { 0.76 } else { 0.711 };
        strip(
            [0.673, end]
                .into_iter()
                .map(|r| vec![(mark(a - size, r), colour), (mark(a + size, r), colour)])
                .collect(),
        );
    }
    let parts = vec![Part {
        mat,
        start: 0,
        count: indices.len() as u32,
    }];
    r.add_mesh(
        gpu,
        &MeshData {
            verts,
            indices,
            parts,
        },
    )
}
