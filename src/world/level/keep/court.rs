//! The controls are the stops on the organ, the four faces of the
//! game and the levers next to the three different standards.
use super::*;
use clock::handle;
fn handle_set(b: &mut Builder, p: Vec3, d: Vec3, dev: Device, slot: usize) {
    b.usable(UseKind::Device(dev), p, -d, dev.needs.is_none());
    let q = p + d * 1.021;
    let side = Y.cross(d);
    let key = dev.sets.unwrap_or(RookCrown);
    let c = match key {
        DeckWest | WestHalf | StagPanel => PINE,
        DeckEast | EastHalf | BoarScreen => WINE,
        ChoirStep => LAKE,
        _ => INK,
    };
    let mut g = Buf {
        tint: c,
        ..Default::default()
    };
    g.lathe(
        Frame3::at(q),
        &[
            (0.62, -0.124),
            (0.62, 0.163),
            (0.442, 0.237),
            (0.251, 0.684),
            (0.33, 1.087),
            (0., 1.087),
        ],
        10,
        false,
    );
    cast(b, Mat::Trim, q, &g);
    ring(b.buf(Mat::Gold, q), q + Y * 0.213, Y, 0.497, 0.053, 13);
    let a = q + Y * 1.328;
    let mut head = Buf {
        tint: c,
        ..Default::default()
    };
    head.lathe(
        Frame3 {
            at: a,
            rot: Quat::from_rotation_arc(Y, d),
        },
        &[
            (0., -0.135),
            (0.411, -0.144),
            (0.486, -0.186),
            (0.461, 0.17),
            (0., 0.17),
        ],
        15,
        false,
    );
    cast(b, Mat::Cloth, a, &head);
    let mid = a - d * 0.214;
    ring(b.buf(Mat::Gold, mid), mid, d, 0.469, 0.057, 17);
    if dev.sets.is_none() || key == IvoryRook {
        let mut m = Model::new();
        board::rook(&mut m, 0.79);
        if dev.sets.is_none() {
            let seat = a + Y * 0.453;
            tube(b, seat - Y * 0.107, seat + Y * 0.019, 0.5, Mat::Gold, BRASS);
            ring(b.buf(Mat::Gold, a), seat + Y * 0.044, Y, 0.533, 0.079, 16);
        } else {
            heights::moving(
                b,
                m,
                a + Y * 0.54,
                Vec3::splat(0.286),
                Quat::IDENTITY,
                -Y * 3.21,
                IvoryRook,
            );
        }
    } else if matches!(key, GuardSeat | RookCrown) {
        let (x, y) = signals::DIRS[slot];
        let axis = side * x as f32 + Y * y as f32;
        rod(
            b,
            Mat::Marble,
            mid - axis * 0.304,
            mid + axis * 0.13,
            0.071,
            IVORY,
        );
        b.buf(Mat::Gold, mid)
            .tube(&[mid + axis * 0.053, mid + axis * 0.347], 0.198, 0.01, 5);
    } else if matches!(
        key,
        StagPanel | BoarScreen | ChoirStep | SpearRack | Belfry | FalconPerch
    ) {
        let n = if key == FalconPerch && slot == 1 {
            3
        } else {
            slot + 1
        };
        for i in 0..n {
            let x = (i as f32 - (n - 1) as f32 * 0.5) * 0.146;
            let q = mid + side * x;
            rod(b, Mat::Marble, q - Y * 0.199, q + Y * 0.211, 0.052, IVORY);
        }
    } else {
        let mut face = Buf {
            tint: IVORY,
            ..Default::default()
        };
        let mark = match key {
            DeckWest | WestHalf => 0,
            DeckEast | EastHalf => 1,
            _ => 2,
        };
        heraldry::crest(&mut face, Vec3::ZERO, mark, 0.361);
        b.buf(Mat::Marble, q).append(
            &face,
            Mat4::from_rotation_translation(Quat::from_rotation_y(dir_yaw(d)), mid),
        );
    }
    let lever = mid + Y * 0.487 + side * 0.367;
    tube(b, a + side * 0.33, lever, 0.063, Mat::Gold, IVORY);
    ball(b.buf(Mat::Ember, lever), lever, 0.098);
}
fn series(
    b: &mut Builder,
    p: Vec3,
    n: usize,
    needs: Option<Flag>,
    goal: Flag,
    prompt: &'static str,
) {
    for i in 0..n {
        let t = if matches!(goal, GuardSeat | RookCrown) {
            [
                "prompt.keep_right",
                "prompt.keep_down",
                "prompt.keep_up",
                "prompt.keep_left",
            ][i]
        } else if goal == FalconPerch && i == 1 {
            "prompt.keep_thrice"
        } else {
            prompt
        };
        handle_set(
            b,
            handle(p, n, i),
            Z,
            Device {
                needs,
                sets: Some(goal),
                prompt: t,
            },
            i,
        );
    }
}
pub(super) fn fit(b: &mut Builder) {
    for (p, n, k, g, t) in [
        (J, 4, None, GuardSeat, "prompt.guardseat"),
        (H, 4, Some(IvoryRook), RookCrown, "prompt.guardseat"),
        (K, 3, Some(GuardSeat), StagPanel, "prompt.stagpanel"),
        (M, 3, Some(GuardSeat), BoarScreen, "prompt.boarscreen"),
        (C, 4, Some(StagPanel), ChoirStep, "prompt.choirstep"),
        (E, 3, Some(BoarScreen), SpearRack, "prompt.spearrack"),
        (N, 3, Some(SpearRack), Belfry, "prompt.belfry"),
        (O, 2, Some(BenchTwo), FalconPerch, "prompt.falconperch"),
    ] {
        series(b, p, n, k, g, t);
    }
    for (p, d, t, needs, sets) in [
        (
            L - X * 4.66,
            -X,
            "prompt.shieldcrypt",
            ChoirStep,
            ShieldCrypt,
        ),
        (D + Z * 4.66, Z, "prompt.westhalf", ShieldCrypt, WestHalf),
        (F + Z * 4.66, Z, "prompt.easthalf", Belfry, EastHalf),
        (
            G + X * 4.58 - Z * 3.31,
            X,
            "prompt.benchone",
            BothWings,
            BenchOne,
        ),
        (
            G + X * 4.58 + Z * 6.56,
            X,
            "prompt.benchtwo",
            RatchetDoor,
            BenchTwo,
        ),
        (H - Z * 5.47, -Z, "prompt.collect", FalconPerch, IvoryRook),
    ] {
        handle_set(
            b,
            p,
            d,
            Device {
                prompt: t,
                needs: Some(needs),
                sets: Some(sets),
            },
            0,
        );
    }
    handle_set(
        b,
        H - X * 7.47,
        -X,
        Device {
            prompt: "prompt.keep_crown",
            needs: Some(RookCrown),
            sets: None,
        },
        0,
    );
    for (d, k, t) in [
        (-X, DeckWest, "prompt.deckwest"),
        (X, DeckEast, "prompt.deckeast"),
        (Z, DeckNorth, "prompt.decknorth"),
    ] {
        let side = Y.cross(d);
        let needs = (d == Z).then_some(BothWings);
        let dev = Device {
            prompt: t,
            needs,
            sets: Some(k),
        };
        handle_set(b, B + d * 6.17 + side * 2.21, side, dev, 0);
        handle_set(b, B + d * 34.26 + side * 2.07, side, dev, 0);
    }
    for k in [-1., 1.] {
        let p = G - X * 2.64 + X * k * 0.76;
        tube(b, p - Z * 9.18, p + Z * 11.78, 0.082, Mat::Gold, IVORY);
    }
}
