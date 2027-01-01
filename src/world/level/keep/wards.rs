use super::*;
use masonry::*;
// A postern set off the road protects the back of the ward. At the
// crossing the timber wall walk is a full storey above the first road.
pub(super) fn approach(b: &mut Builder) {
    plinth(b, A, 14., 12., Mat::Paving);
    flight(b, vec3(-5., 9., -125.), vec3(-5., 19., -107.), 7.76);
    plinth(b, vec3(0., 19., -103.5), 10., 3.5, Mat::Paving);
    let a = vec3(4., 19., -100.);
    let c = a + Z * 3.51;
    split(b, a, c, 6.6, 6.34);
    road(b, c, vec3(4., 19., -92.46), 6.6, Mat::PavingDeep);
    split(b, vec3(4., 19., -92.46), vec3(4., 19., -89.), 6.6, 6.23);
    plinth(b, J, 15., 14., Mat::Paving);
    road(
        b,
        vec3(-9., 19., -61.),
        vec3(-9., 19., -55.),
        7.7,
        Mat::Stone,
    );
    grille(b, vec3(-9., 19., -58.), Z, 10., GuardSeat, WINE);
    flight(b, vec3(-9., 19., -55.), vec3(-9., 24., -43.), 7.7);
    plinth(b, vec3(-4., 24., -39.), 10., 4., Mat::PavingDeep);
    road(
        b,
        vec3(0., 24., -35.),
        vec3(0., 24., -11.58),
        7.74,
        Mat::Paving,
    );
    for k in [-1., 1.] {
        let p = B + X * k * 68.;
        flight(b, p - Z * 14., p + vec3(0., 8.6, -36.), 6.84);
        plinth(b, p + vec3(0., 8.6, -40.), 5., 4., Mat::PavingDeep);
        let a = p + vec3(-5. * k, 8.6, -40.);
        let c = vec3(k * 14.4, 32.6, -40.);
        road(b, a, c, 6.47, Mat::Stone);
    }
    super::super::craft::pier(
        b,
        vec3(-14.4, 32.6, -40.),
        vec3(14.4, 32.6, -40.),
        6.46,
        None,
    );
    grille(b, vec3(0., 32.6, -40.), X, 9.61, LinkWings, BRASS);
}
pub(super) fn wings(b: &mut Builder) {
    for (k, p, key, clan) in [(-1., D, WestHalf, PINE), (1., F, EastHalf, WINE)] {
        let near = B + X * k * 48.;
        plinth(b, B + X * k * 68., 14., 14., Mat::Paving);
        plinth(b, near, 6., 6., Mat::PavingDeep);
        road(b, B + X * k * 31.08, B + X * k * 42., 7.43, Mat::Stone);
        plinth(b, p, 14., 14., Mat::Paving);
        road(b, near + Z * 6., near + Z * 19., 6.91, Mat::Paving);
        grille(b, near + Z * 13., Z, 9.74, key, clan);
        flight(b, near + Z * 19., p - Z * 14., 6.91);
    }
    // Western wing. A processional stair rises into a lower, flooded cemetery.
    road(b, K - X * 14., K - X * 21., 8.56, Mat::PavingDeep);
    grille(b, K - X * 17.25, -X, 10.67, StagPanel, PINE);
    flight(b, K - X * 21., C + X * 14., 8.56);
    plinth(b, C, 14., 14., Mat::Paving);
    let rear = C + vec3(-15.97, 0., -7.42);
    plinth(b, rear, 1.97, 3.67, Mat::Stone);
    let foot = C - X * 8.7 + Z * 14.;
    road(b, foot, foot + Z * 7.3, 7.49, Mat::PavingDeep);
    grille(b, foot + Z * 3.61, Z, 10.42, ChoirStep, LAKE);
    split(b, foot + Z * 7.3, foot + Z * 10.86, 7.49, 6.34);
    plinth(b, vec3(-128., 31., 27.43), 9., 2.57, Mat::Stone);
    flight(b, vec3(-124., 31., 30.), L + vec3(0., 7., -18.), 7.32);
    plinth(b, vec3(-119., 23., 46.), 10., 2., Mat::PavingDeep);
    flight(b, vec3(-113., 23., 48.), vec3(-113., 16., 60.), 7.31);
    plinth(b, L - X * 2., 10.67, 14.139, Mat::Paving);
    plinth(b, vec3(-112.665, 16., 68.), 2.665, 8., Mat::Stone);
    // East. The entry to the mews descends under a pair of guard towers.
    road(b, M + X * 14., M + X * 22., 7.58, Mat::PavingDeep);
    grille(b, M + X * 18., X, 10.13, BoarScreen, WINE);
    flight(b, M + X * 22., E - X * 14., 7.58);
    plinth(b, E, 14., 14., Mat::Paving);
    plinth(b, N + Z * 4., 14., 10., Mat::Paving);
    let start = N - X * 14. + Z * 4.;
    road(b, start, start - X * 12., 6.66, Mat::Stone);
    grille(b, start - X * 4.4, -X, 9.6, Belfry, WINE);
    split(b, start - X * 12., start - X * 15.48, 6.66, 6.12);
    road(
        b,
        start - X * 15.48,
        start - X * 20.38,
        6.66,
        Mat::PavingDeep,
    );
    split(b, start - X * 20.38, start - X * 23.94, 6.66, 6.47);
    plinth(b, start - X * 26.97, 3.03, 6.8, Mat::Stone);
    flight(b, start - X * 30. - Z * 4., F + X * 14., 7.23);
}
pub(super) fn high(b: &mut Builder) {
    road(b, B + Z * 31.08, G - Z * 14., 7.52, Mat::Paving);
    grille(b, B + Z * 40., Z, 10.4, BothWings, BRASS);
    plinth(b, G - Z, 14., 13., Mat::Paving);
    grille(b, G + Z * 2.26, Z, 11.57, BenchOne, WINE);
    for k in [-1., 1.] {
        solid(
            b,
            Mat::StoneDeep,
            G + X * k * 10.3 + Z * 2.27 + Y * 4.47,
            vec3(3.722, 5.366, 1.46),
            IVORY,
        );
    }
    let start = G - X * 6. + Z * 12.;
    road(b, start, start + Z * 8.5, 6.98, Mat::PavingDeep);
    grille(b, start + Z * 4.25, Z, 9.51, BenchTwo, BRASS);
    let turn = vec3(-6., 32.5, 99.5);
    flight(b, start + Z * 8.5, turn, 6.98);
    plinth(b, turn + vec3(3., 0., 1.8), 7., 1.8, Mat::PavingDeep);
    flight(b, turn + vec3(6., 0., 3.6), O - Z * 12., 6.98);
    plinth(b, O, 14., 12., Mat::Paving);
    super::winch::build(b);
    let a = O - X * 14.;
    road(b, a, a - X * 9., 7.22, Mat::Stone);
    grille(b, a - X * 4.57, -X, 10.59, FalconPerch, IVORY);
    flight(b, a - X * 9., H + X * 19., 7.22);
    road(b, H + X * 19., H + X * 17.47, 7.22, Mat::Stone);
    split(b, H + X * 17.47, H + X * 14., 7.22, 6.34);
    plinth(b, H, 14., 14., Mat::Paving);
}
