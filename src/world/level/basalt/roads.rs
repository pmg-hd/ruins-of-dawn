//! Survey of the salt cliffs. The lower arm goes to the two cisterns.
//! On the upper arm the suspended track and the hammer share a yard.
use super::*;
use shelf::*;

pub(super) fn low(b: &mut Builder) {
    foot(b, A + Z * 1.5, 15., 11.5, Mat::PavingDeep);
    path(
        b,
        vec3(-30., 6., -125.),
        vec3(-30., 6., -115.),
        8.62,
        Mat::Stone,
    );
    run(b, vec3(-30., 6., -115.), vec3(-30., 14., -99.), 7.834);
    foot(b, vec3(-30., 14., -90.), 7., 9., Mat::Paving);
    let lip = vec3(-23., 14., -88.);
    breakwater(b, lip, lip + X * 3.49, 6.29);
    path(b, lip + X * 3.49, lip + X * 9.44, 6.985, Mat::PavingDeep);
    breakwater(b, lip + X * 9.44, lip + X * 12.96, 6.48);
    foot(b, vec3(2., 14., -76.), 12.04, 15., Mat::Stone);
    path(
        b,
        vec3(9., 14., -61.),
        vec3(9., 14., -54.),
        7.281,
        Mat::PavingDeep,
    );
    ram(b, vec3(9., 14., -54.), vec3(9., 14., -42.), 7.28, Pumice);
    run(b, vec3(9., 14., -42.), vec3(9., 24., -21.), 7.28);
    foot(b, vec3(5., 24., -16.5), 9., 4.5, Mat::Paving);
    foot(b, B, 14., 12., Mat::Stone);
    // Steps behind the copper pipe, below the dry shortcut.
    path(
        b,
        vec3(14., 24., -7.1),
        vec3(28., 24., -7.1),
        6.784,
        Mat::PavingDeep,
    );
    foot(b, vec3(32., 24., -7.1), 4., 4., Mat::PavingDeep);
    run(b, vec3(32., 24., -11.1), vec3(32., 9., -39.5), 7.36);
    path(
        b,
        vec3(32., 9., -39.5),
        vec3(32., 9., -47.),
        7.37,
        Mat::Stone,
    );
    breakwater(b, vec3(32., 9., -47.), vec3(32., 9., -50.51), 6.82);
    path(
        b,
        vec3(32., 9., -50.51),
        vec3(32., 9., -70.),
        7.37,
        Mat::PavingDeep,
    );
    foot(b, vec3(32., 9., -75.), 5., 5., Mat::Paving);
    path(
        b,
        vec3(37., 9., -75.),
        vec3(54., 9., -75.),
        6.933,
        Mat::Paving,
    );
    // Outer path beneath a broken pipe, with the option of passing
    // the skitter through the dense sea grass below the cisterns.
    path(
        b,
        vec3(32., 9., -80.),
        vec3(32., 9., -84.),
        5.62,
        Mat::StoneDeep,
    );
    foot(b, vec3(32., 9., -86.5), 3., 2.5, Mat::StoneDeep);
    super::super::craft::pier(b, vec3(35., 9., -86.5), vec3(54., 9., -86.5), 4.31, None);
    foot(b, K - X, 13., 14., Mat::Paving);
    ram(b, K + X * 12., K + X * 22.4, 8.37, SaltFlap);
    foot(b, C, 14., 14., Mat::PavingDeep);
    run(b, C + Z * 14., vec3(137., 17., -39.), 7.52);
    foot(b, vec3(137., 17., -34.), 7., 5., Mat::Paving);
    path(
        b,
        vec3(130., 17., -34.),
        vec3(125., 17., -34.),
        7.263,
        Mat::Stone,
    );
    ram(
        b,
        vec3(125., 17., -34.),
        vec3(113., 17., -34.),
        7.264,
        HeaderTank,
    );
    path(
        b,
        vec3(113., 17., -34.),
        vec3(102., 17., -34.),
        7.266,
        Mat::Stone,
    );
    breakwater(b, vec3(102., 17., -34.), vec3(98.52, 17., -34.), 6.17);
    path(
        b,
        vec3(98.52, 17., -34.),
        vec3(73., 17., -34.),
        7.29,
        Mat::Stone,
    );
    foot(b, vec3(68., 17., -34.), 5., 5., Mat::PavingDeep);
    run(b, vec3(68., 17., -29.), L - Z * 14., 7.62);
    // The open ring above the split and the service floor after the
    // hammer is balanced are separate structures and different routes.
    for (z, key) in [(7.27, None), (0.47, Some(HammerLock))] {
        let a = vec3(14., 24., z);
        path(b, a, a + X * 12., 6.11, Mat::Paving);
        if let Some(k) = key {
            ram(b, a + X * 12., a + X * 22., 6.08, k)
        } else {
            sling(b, a + X * 17., X)
        }
        path(b, a + X * 22., a + X * 32., 6.12, Mat::Paving);
        run(b, a + X * 32., vec3(54., 23., z), 6.112);
    }
    foot(b, L, 14., 14., Mat::PavingDeep);
    path(b, L + X * 14., L + X * 19., 7.93, Mat::Stone);
    ram(b, L + X * 19., L + X * 31., 7.92, HammerLock);
    run(b, L + X * 31., vec3(123., 38., 0.), 7.95);
    foot(b, D, 14., 14., Mat::Paving);
}

pub(super) fn high(b: &mut Builder) {
    path(b, D + Z * 14., D + Z * 20., 7.286, Mat::StoneDeep);
    ram(b, D + Z * 20., D + Z * 31.68, 7.289, RibReady);
    path(b, D + Z * 31.68, D + Z * 40., 7.28, Mat::Stone);
    sling(b, D + Z * 45., Z);
    path(b, D + Z * 50., D + Z * 66., 7.31, Mat::PavingDeep);
    foot(b, D + Z * 72., 8., 6., Mat::Paving);
    path(b, D + Z * 72. - X * 8., M + X * 19., 7.61, Mat::Stone);
    foot(b, M + X * 2.5, 16.5, 14., Mat::PavingDeep);
    path(b, M - X * 14., M - X * 23., 7.98, Mat::Paving);
    ram(b, M - X * 23., M - X * 35., 7.97, RibSocket);
    run(b, M - X * 35., vec3(30., 24., 72.), 8.);
    path(b, vec3(30., 24., 72.), E + X * 15., 8., Mat::Paving);
    foot(b, E + Z, 15., 13., Mat::Paving);
    let mut from = E - Z * 12.;
    for (p, key) in PLATES.into_iter().zip(design::BRIDGES) {
        let a = p + Z * 6.172;
        let c = p - Z * 6.172;
        path(b, from, a, 8.272, Mat::StoneDeep);
        ram(b, a, c, 7.81, key);
        from = c;
    }
    path(b, from, B + Z * 12., 8.27, Mat::StoneDeep);
    path(b, B - X * 14., B - X * 25., 7.184, Mat::Stone);
    ram(b, B - X * 25., B - X * 38., 7.18, GlassCast);
    path(b, B - X * 38., N + X * 14., 7.184, Mat::Stone);
    foot(b, N, 14., 14., Mat::PavingDeep);
    let a = N - X * 9.1;
    path(b, a + Z * 14., a + Z * 18., 7.42, Mat::Paving);
    ram(b, a + Z * 18., a + Z * 29.5, 7.43, SprayShield);
    foot(b, vec3(-71.55, 24., 32.), 8.562, 2.5, Mat::PavingDeep);
    run(b, N + Z * 34.5, F - Z * 14., 7.52);
    foot(b, F, 14., 14., Mat::Paving);
    // Narrow crack in the folded coast with a way back up on each lip.
    let pocket = F + Z * 14. + X * 9.32;
    foot(
        b,
        pocket + Z * 4.17 - Y * 6.36,
        4.233,
        4.17,
        Mat::PavingDeep,
    );
    ladder(b, pocket, Z, 6.36);
    path(b, F - X * 14., F - X * 27., 7.278, Mat::PavingDeep);
    sling(b, F - X * 32., -X);
    path(b, F - X * 37., F - X * 39., 7.28, Mat::StoneDeep);
    run(b, F - X * 39., G + X * 14., 7.28);
    foot(b, G, 14., 14., Mat::Paving);
    let rail = G - X * 9.02;
    path(b, rail - Z * 14., rail - Z * 20., 7.112, Mat::Stone);
    ram(b, rail - Z * 20., rail - Z * 31.71, 7.113, VentOpen);
    run(b, rail - Z * 31.71, O - X * 9.02 + Z * 14., 7.114);
    foot(b, O, 14., 14., Mat::PavingDeep);
    path(b, O - Z * 14., O - Z * 18., 7.982, Mat::Stone);
    ram(b, O - Z * 18., O - Z * 29.56, 7.981, ArrestCar);
    run(b, O - Z * 29.56, H + Z * 19., 7.978);
    path(b, H + Z * 19., H + Z * 16.03, 7.976, Mat::Paving);
    breakwater(b, H + Z * 16.03, H + Z * 12.55, 6.3);
    foot(b, H, 14., 12.55, Mat::Stone);
}
