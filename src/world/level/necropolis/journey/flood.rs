//! The southern catchment is one flooded court with two drowned walls
//! and a dry island of air between them. Follow the turquoise mouths.
use super::*;
const SAND: f32 = -7.61;
const SURFACE: f32 = -0.38;
pub(super) fn build(b: &mut Builder) {
    tile(b, (73.5, 85.5), (17., 26.), 0.);
    stone(b, (73.46, 77.), (24.83, 25.96), 11.76, Mat::Stone);
    stone(b, (82., 85.52), (24.85, 25.98), 11.48, Mat::Stone);
    stone(b, (72.14, 73.5), (16.94, 26.04), 9.57, Mat::Stone);
    stone(b, (85.5, 86.97), (16.84, 26.12), 10.01, Mat::Stone);
    stone(b, (58.79, 73.5), (17., 18.47), 10.23, Mat::Stone);
    stone(b, (85.5, 99.15), (17., 18.68), 10.39, Mat::Stone);
    let lo = vec3(59., SAND, -19.);
    let hi = vec3(99., SURFACE, 17.);
    b.water_rect(vec2(lo.x, lo.z), vec2(hi.x, hi.z), SURFACE, SURFACE - SAND);
    b.level.pools.push(Aabb::new(lo - Y * 0.21, hi));
    tile(b, (59., 99.), (-19., 17.), SAND);
    stone(b, (57.41, 59.), (-19.17, 17.14), 12.82, Mat::StoneDeep);
    stone(b, (99., 100.42), (-19.28, 17.07), 11.19, Mat::StoneDeep);
    for (z, x) in [(8., 77.), (-8., 82.)] {
        stone(
            b,
            (58.91, x - 5.3),
            (z - 1.64, z + 1.64),
            10.37,
            Mat::StoneDeep,
        );
        stone(
            b,
            (x + 5.3, 99.2),
            (z - 1.64, z + 1.64),
            10.26,
            Mat::StoneDeep,
        );
        b.solid(
            Mat::Stone,
            vec3(x - 5.34, -3.17, z - 1.74),
            vec3(x + 5.35, 8.74, z + 1.74),
        );
        for side in [-1., 1.] {
            let face = vec3(x, 1.27, z + side * 1.78);
            disk(b, face, Z * side, 1.65);
            let sill = vec3(x, -3.02, z + side * 1.84);
            tint(b, sill, vec3(5.18, 0.143, 0.13), JADE);
            lamp(b, sill - Y * 1.98 + Z * side, vec3(0.26, 1.92, 2.52), 9.38);
        }
        b.item(Pickup::Gem, vec3(x, -5.62, z));
    }
    b.level
        .shafts
        .push((vec3(82., 11., -2.), vec3(76., -7., 1.), 3.76));
    tile(b, (52., 141.), (-44., -19.), 0.);
    b.footprints.pop();
    stone(b, (51.87, 59.16), (-19., -17.26), 11.22, Mat::Stone);
    stone(b, (99., 116.), (-19., -17.41), 13.35, Mat::StoneDeep);
    stone(b, (50.67, 52.), (-44.24, -18.87), 12.82, Mat::StoneDeep);
    stone(b, (51.88, 141.17), (-45.73, -44.), 14.35, Mat::Stone);
    stone(b, (141., 142.66), (-44.13, 32.26), 15.72, Mat::Stone);
    camp(b, vec3(88., 0., -26.), X, None);
    for (i, x) in [92., 98., 104.].into_iter().enumerate() {
        let p = vec3(x, 0.14, -30.74);
        let bed = Island {
            discs: vec![(p, 3.63)],
            thickets: vec![(vec2(p.x, p.z), 2.04)],
            bumps: 0.05,
            depth: 0.7,
            grass: 0.7,
            seed: 26. + i as f32 * 3.,
            ..Default::default()
        };
        super::super::super::cliffs::finish_island(b, &bed, 0);
    }
    sentry(
        b,
        vec3(102., 0., -34.53),
        vec3(102., 0., -23.81),
        SpawnKind::Sentinel,
        9,
    );
    b.item(Pickup::Medkit, vec3(84., 0.56, -35.));
    tile(b, (116., 141.), (-19., -13.), 0.);
    stone(b, (114.34, 116.17), (-18.84, 32.17), 12.84, Mat::Stone);
    for x in [(116., 122.), (134., 141.)] {
        stone(b, x, (-13., 32.), 12.64, Mat::StoneDeep);
    }
    stair(b, vec3(128., 0., -13.), vec3(128., 6., -1.), 12.);
    tile(b, (122., 134.), (-1., 9.), 6.);
    crossing(b, vec3(128., 6., 9.), Z, X);
    tile(b, (122., 134.), (19., 32.), 6.);
    tile(b, (113., 144.), (32., 57.), 6.);
    stone(b, (113., 116.31), (30.57, 32.), 15.17, Mat::Stone);
    stone(b, (140.72, 144.), (30.62, 31.91), 15.29, Mat::Stone);
    stone(b, (144., 145.58), (31.74, 57.18), 15.91, Mat::Stone);
    stone(b, (112.84, 144.13), (57., 58.51), 13.84, Mat::Stone);
    stone(b, (111.72, 113.), (31.85, 37.), 15.48, Mat::Stone);
    stone(b, (111.76, 113.), (49., 57.), 15.14, Mat::Stone);
    camp(b, vec3(131., 6., 39.), -X, None);
    pad(b, FloodWon, Z);
    throat(b, vec3(111.73, 6., 43.), -X, FloodWon);
    tile(b, (109., 113.), (37., 49.), 6.);
    stair(b, vec3(109., 6., 43.), vec3(96., 0., 43.), 12.);
    tile(b, (85., 96.), (37., 49.), 0.);
    stone(b, (84.93, 112.86), (35.54, 37.12), 11.82, Mat::Stone);
    stone(b, (84.92, 112.84), (48.89, 50.54), 12.63, Mat::Stone);
    stone(b, (85.04, 86.41), (37., 41.), 10.83, Mat::Stone);
    stone(b, (85.06, 86.46), (45., 49.), 10.81, Mat::Stone);
}
