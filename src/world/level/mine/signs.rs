//! Three lanes through each bench. Repeat the symbols on the levers
//! and machines so they can still be read with bloom and hints disabled.
use super::*;
use smith::*;
pub(super) const STOP: Vec3 = vec3(134., 44., 164.22);
pub(super) fn badge(g: &mut Buf, p: Vec3, k: usize, r: f32) {
    let n = [3, 6, 4][k];
    let mut shape: Vec<_> = (0..=n).map(|i| radius(p, r, i, n)).collect();
    if k == 1 {
        shape.push(shape[1]);
    }
    g.tube(&shape, r * 0.174, r * 0.174, 7);
    if k == 1 {
        ball(g, p, r * 0.33);
    }
    if k == 2 {
        g.tube(&[p - Y * r, p + Y * r], r * 0.131, r * 0.131, 7);
    }
}
fn lever(b: &mut Builder, p: Vec3, d: Vec3, button: Device, slot: usize) {
    b.usable(UseKind::Device(button), p, -d, button.needs.is_none());
    let k = button.sets.unwrap();
    let q = p + d * 0.96;
    if k == CopperStamp {
        assay(b, q);
        return;
    }
    let axis = Y.cross(d);
    let mut stand = Buf {
        tint: if k == SafetyCatch && slot == 1 {
            RED
        } else {
            TARNISH
        },
        ..Default::default()
    };
    stand.lathe(
        Frame3::at(q),
        &[
            (0.621, -0.148),
            (0.651, 0.131),
            (0.483, 0.196),
            (0.323, 0.361),
            (0.296, 0.646),
            (0.537, 0.792),
            (0.551, 0.989),
            (0., 0.989),
        ],
        12,
        false,
    );
    cast(b, Mat::Trim, q, &stand);
    for y in [0.136, 0.781] {
        ring(
            b.buf(Mat::Gold, q),
            q + Y * y,
            Y,
            if y > 0.5 { 0.535 } else { 0.616 },
            0.059,
            14,
        );
    }
    let mut m = Model::new();
    let hub = q + Y * 1.454;
    let g = part(&mut m, Mat::Gold, WHITE);
    g.tube(&[-d * 0.013, d * 0.135], 0.456, 0.491, 18);
    ring(g, -d * 0.039, d, 0.445, 0.06, 24);
    g.tube(&[Y * 0.017, -Y * 0.617], 0.092, 0.113, 7);
    let g = part(&mut m, Mat::Trim, NIGHT);
    g.tube(&[-d * 0.029, -d * 0.081], 0.402, 0.393, 20);
    if k == InspectMirror {
        badge(
            part(&mut m, Mat::Marble, [HONEY, WHITE, TARNISH][slot]),
            -Z * 0.136,
            slot,
            0.283,
        );
    } else if [TipBridge, Ratchet, LampGrate, SafetyCatch].contains(&k) {
        let n = if k == SafetyCatch {
            codes::STROKE[slot].unsigned_abs() as usize
        } else {
            slot + 1
        };
        ticks(
            part(&mut m, Mat::Marble, WHITE),
            -Z * 0.134,
            n,
            if n > 3 { 0.724 } else { 1. },
        );
    } else {
        for i in 0..6 {
            let a = i as f32 * PI / 3.;
            part(&mut m, Mat::Gold, WHITE).tube(
                &[
                    -d * 0.097,
                    -d * 0.096 + (Y * a.cos() + axis * a.sin()) * 0.425,
                ],
                0.044,
                0.041,
                8,
            );
        }
        ball(part(&mut m, Mat::Glow, WHITE), -d * 0.124, 0.137);
    }
    let crank = Y * 0.489 + axis * 0.221;
    part(&mut m, Mat::Trim, IRON).tube(&[Y * 0.343, crank], 0.087, 0.069, 8);
    ball(
        part(
            &mut m,
            if slot == 1 { Mat::Glow } else { Mat::Ember },
            WHITE,
        ),
        crank,
        0.116,
    );
    heights::moving(
        b,
        m,
        hub,
        vec3(0.397, 0.448, 0.137),
        Quat::from_rotation_y(dir_yaw(d)),
        -Y * 0.297,
        k,
    );
}
pub(super) fn controls(b: &mut Builder) {
    for (at, tag, need, names, hint) in [
        (
            J,
            TipBridge,
            None,
            [
                "prompt.mine_weigh",
                "prompt.mine_ticket",
                "prompt.mine_reject",
            ],
            "hint.mine_weigh",
        ),
        (
            K,
            LampGrate,
            Some(TipBridge),
            [
                "prompt.mine_lshift",
                "prompt.mine_cross",
                "prompt.mine_rshift",
            ],
            "hint.mine_key",
        ),
        (
            L,
            Ratchet,
            Some(PumpDrain),
            [
                "prompt.mine_line",
                "prompt.mine_pocket_a",
                "prompt.mine_pocket_b",
            ],
            "hint.mine_traverse",
        ),
        (
            M,
            InspectMirror,
            Some(TipBridge),
            [
                "prompt.mine_triangle",
                "prompt.mine_halo",
                "prompt.mine_diamond",
            ],
            "hint.mine_glass",
        ),
        (
            O,
            SafetyCatch,
            Some(JawLift),
            [
                "prompt.mine_stoke",
                "prompt.mine_purge",
                "prompt.mine_boost",
            ],
            "hint.mine_steam",
        ),
    ] {
        for (i, prompt) in names.into_iter().enumerate() {
            lever(
                b,
                works::handle(at, i),
                Z,
                Device {
                    prompt,
                    needs: need,
                    sets: Some(tag),
                },
                i,
            );
        }
        b.near(at + Z * 1.82, 5.91, Action::Hint(hint));
    }
    for (q, d, text, needs, tag) in [
        (A - X * 5., -X, "prompt.testcar", None, YardTub),
        (A - Z * 3., -Z, "prompt.turnout", None, YardFork),
        (C - X * 5., -X, "prompt.pump", Some(LampGrate), PumpDrain),
        (D - Z * 5., -Z, "prompt.mine_west", Some(Ratchet), RailUp),
        (
            E - X * 4.23 - Z * 3.53,
            -Z,
            "prompt.mine_west",
            Some(Ratchet),
            RailUp,
        ),
        (
            E + X * 4.23 - Z * 3.53,
            -Z,
            "prompt.mine_east",
            Some(InspectMirror),
            ShortRail,
        ),
        (
            E - Z * 3.53,
            -Z,
            "prompt.testcar",
            Some(InspectMirror),
            BellTest,
        ),
        (N - Z * 6., -Z, "prompt.dispatch", Some(BellTest), Dispatch),
        (G + X * 5., X, "prompt.wide", Some(LoadAshore), CableLoop),
        (G - X * 5., -X, "prompt.narrow", Some(LoadAshore), CableLoop),
        (
            G + X * 5. + Z * 5.,
            Z,
            "prompt.jaw",
            Some(LoadAshore),
            JawLift,
        ),
        (
            H + Z * 5.,
            Z,
            "prompt.collect",
            Some(SafetyCatch),
            CopperStamp,
        ),
    ] {
        lever(
            b,
            q,
            d,
            Device {
                prompt: text,
                needs,
                sets: Some(tag),
            },
            0,
        );
    }
    b.near(E, 6.13, Action::Hint("hint.mine_points"));
    b.near(G, 6.33, Action::Hint("hint.mine_jaw"));
    b.near(N, 6.1, Action::Hint("hint.mine_grade"));
    b.usable(
        UseKind::Device(Device {
            prompt: "prompt.mine_depart",
            needs: Some(CopperStamp),
            sets: None,
        }),
        STOP,
        -Z,
        false,
    );
}

// A working press with a removable crossed-picks die. The handle and
// die pull into the case together when the player takes the stamp.
fn assay(b: &mut Builder, p: Vec3) {
    let q = p + Z * 0.243;
    let shoe = q + Y * 0.386;
    solid(b, Mat::Wood, shoe, vec3(1.15, 0.448, 0.611), WHITE);
    for h in [0.13, 0.864] {
        let t = q + Y * h;
        painted(b, Mat::Trim, t, vec3(1.231, 0.072, 0.696), TARNISH, 0.036);
        for s in [1., -1.] {
            rivet(
                b.buf(Mat::Gold, q),
                t + X * s * 1.012 - Z * 0.706,
                -Z,
                0.091,
            );
        }
    }
    for s in [-1., 1.] {
        let r = q + X * s * 0.918 + Z * 0.334;
        tube(b, r + Y * 0.892, r + Y * 2.791, 0.119, Mat::Gold, WHITE);
        tube(b, r + Y * 1.122, r + Y * 2.433, 0.162, Mat::Trim, IRON);
    }
    let l = q + Z * 0.326 + Y * 2.623;
    girder(
        b,
        l - X * 1.144,
        l + X * 1.144,
        0.142,
        0.18,
        Mat::Trim,
        TARNISH,
    );
    tube(b, l - Y * 0.172, l - Y * 0.469, 0.288, Mat::Trim, RED);
    lamp(
        b,
        l - Y * 0.464 - Z * 0.671,
        vec3(2.644, 1.241, 0.464),
        4.78,
    );
    let mut m = Model::new();
    let g = part(&mut m, Mat::Gold, COPPER);
    g.lathe(
        Frame3::at(Vec3::ZERO),
        &[
            (0., -0.223),
            (0.476, -0.223),
            (0.476, 0.04),
            (0.409, 0.103),
            (0.133, 0.217),
            (0.116, 0.426),
            (0.247, 0.561),
            (0.26, 0.664),
            (0.192, 0.812),
            (0., 0.841),
        ],
        20,
        true,
    );
    ring(g, Y * 0.211, Y, 0.151, 0.042, 16);
    let coat = -Z * 0.444 - Y * 0.069;
    g.tube(&[coat, coat - Z * 0.092], 0.311, 0.297, 20);
    ring(g, coat - Z * 0.099, Z, 0.28, 0.036, 20);
    part(&mut m, Mat::Trim, NIGHT).tube(&[coat - Z * 0.087, coat - Z * 0.119], 0.251, 0.25, 20);
    for i in [1., -1.] {
        let d = (X * i + Y * 1.371).normalize();
        let c = coat - Z * (0.14 + 0.012 * i);
        let g = part(&mut m, Mat::Gold, WHITE);
        g.tube(&[c - d * 0.196, c + d * 0.167], 0.022, 0.025, 6);
        let tip = c + d * 0.115;
        let u = d.cross(Z) * 0.12;
        g.tube(
            &[tip - u - d * 0.067, tip, tip + u - d * 0.067],
            0.016,
            0.032,
            7,
        );
    }
    heights::moving(
        b,
        m,
        q + Y * 1.214 - Z * 0.216,
        vec3(0.428, 0.214, 0.457),
        Quat::IDENTITY,
        -Y * 2.819,
        CopperStamp,
    );
}
