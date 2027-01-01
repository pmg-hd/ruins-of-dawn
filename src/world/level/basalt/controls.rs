//! Each valve is a small capstan. The socket on the face repeats the
//! colour and number of the recess, fork or weight above it.
use super::*;
use kiln::handle;
pub(super) const DYES: [Vec3; 5] = [OXIDE, JADE, BRASS, SEA, SALT];
fn fit(
    b: &mut Builder,
    p: Vec3,
    d: Vec3,
    prompt: &'static str,
    needs: Option<Flag>,
    sets: Option<Flag>,
    i: usize,
) {
    let dev = Device {
        prompt,
        needs,
        sets,
    };
    b.usable(UseKind::Device(dev), p, -d, needs.is_none());
    let q = p + d * 1.01;
    let side = Y.cross(d);
    let c = DYES[i];
    let mut g = Buf {
        tint: INK,
        ..Default::default()
    };
    g.lathe(
        Frame3::yaw(q, 0.23),
        &[
            (0.667, -0.23),
            (0.634, 0.11),
            (0.423, 0.31),
            (0.318, 0.98),
            (0.459, 1.081),
            (0., 1.081),
        ],
        8,
        false,
    );
    cast(b, Mat::Trim, q, &g);
    tube(b, q + Y * 0.561, q + Y * 0.941, 0.366, Mat::Cloth, c);
    let hub = q + Y * 1.374;
    let mut face = Buf {
        tint: c,
        ..Default::default()
    };
    face.lathe(
        Frame3 {
            at: hub,
            rot: Quat::from_rotation_arc(Y, d),
        },
        &[
            (0., -0.221),
            (0.267, -0.187),
            (0.31, -0.068),
            (0.242, 0.102),
            (0., 0.151),
        ],
        10,
        false,
    );
    cast(b, Mat::Cloth, hub, &face);
    let mut rim = Buf {
        tint: BRASS,
        ..Default::default()
    };
    ring(&mut rim, hub, d, 0.536, 0.075, 18);
    for j in 0..5 {
        let a = TAU * j as f32 / 5.;
        let tip = hub + (side * a.sin() + Y * a.cos()) * 0.592;
        rim.tube(&[hub, tip], 0.082, 0.054, 6);
        rivet(&mut rim, tip, -d, 0.109);
    }
    cast(b, Mat::Gold, q, &rim);
    for n in 0..=i {
        let r = hub - d * 0.222 + side * (n as f32 - i as f32 * 0.5) * 0.094;
        rod(b, Mat::Glow, r - Y * 0.092, r + Y * 0.092, 0.024, SALT);
    }
}
pub(super) fn build(b: &mut Builder) {
    for p in [J, K, L, M, E, N, G, O] {
        b.level.camera_hints.push(crate::world::CameraHint {
            min: p + vec3(-6.926, -0.346, -1.417),
            max: p + vec3(6.926, 1.881, 4.153),
            dir: vec3(0., if p == E { 0.114 } else { 0.083 }, 1.),
            dist: if p == E { 7.62 } else { 6.68 },
            fov: 1.17,
        });
    }

    for (at, n, text, needs, key) in [
        (J, 4, "prompt.pumice", None, Pumice),
        (K, 3, "prompt.saltflap", Some(Pumice), SaltFlap),
        (L, 3, "prompt.brace", Some(Pumice), HammerLock),
        (M, 4, "prompt.forkleft", Some(RibReady), RibSocket),
        (N, 5, "prompt.shieldpipe", Some(GlassCast), SprayShield),
        (G, 3, "prompt.steam_meter", Some(SeaValve), EvenHead),
        (O, 3, "prompt.arrest", Some(VentOpen), ArrestCar),
    ] {
        for i in 0..n {
            fit(b, handle(at, n, i), Z, text, needs, Some(key), i)
        }
    }
    for (i, text) in [
        "prompt.spout",
        "prompt.pourglass",
        "prompt.quench",
        "prompt.recycle",
    ]
    .into_iter()
    .enumerate()
    {
        let key = if i == 0 { MiddleSpout } else { GlassCast };
        fit(
            b,
            handle(E, 4, i),
            Z,
            text,
            Some(RibSocket),
            Some(key),
            [2, 0, 1, 4][i],
        );
    }
    for (p, d, text, need, key, i) in [
        (C + X * 6.34, X, "prompt.headtank", SaltFlap, HeaderTank, 1),
        (D + Z * 4.78, Z, "prompt.ribcart", HammerLock, RibCart, 0),
        (M + X * 7.91, X, "prompt.forkright", RibReady, RibSocket, 4),
        (
            G + X * 7.18,
            X,
            "prompt.seashutter",
            SprayShield,
            SeaValve,
            1,
        ),
        (G - X * 7.18, -X, "prompt.inland", SprayShield, VentOpen, 0),
    ] {
        fit(b, p, d, text, Some(need), Some(key), i)
    }
    let pickup = H - Z * 5.48;
    b.usable(
        UseKind::Device(Device {
            prompt: "prompt.collect",
            needs: Some(ArrestCar),
            sets: Some(BlackLens),
        }),
        pickup,
        Z,
        false,
    );
    let exit = skyline::TOP + X * 0.626;
    b.usable(
        UseKind::Device(Device {
            prompt: "prompt.ashboat",
            needs: Some(BlackLens),
            sets: None,
        }),
        exit,
        -X,
        false,
    );
}
