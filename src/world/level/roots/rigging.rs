//! Slung inspection walkways continue underneath each moving car.
//! The short ladder belongs to the forum. A return car must clear it
//! even while it is being recalled from the opposite landing.
use super::super::craft::sling;
use super::*;

pub(super) const TURN: f32 = 0.445;
pub(super) const HIGH: Vec3 = vec3(37., 72.774, 118.);
fn tie(b: &mut Builder, a: Vec3, c: Vec3, d: Vec3, n: usize, dye: Vec3) {
    let side = Y.cross(d);
    for j in 0..n {
        let at = a.lerp(c, (j as f32 + 0.58) / n as f32);
        for s in [-1., 1.] {
            let q = at + side * s * 3.264;
            // The cables above the nursery span it without intermediate
            // feet. Stay the two long spans back to the same saddle.
            let wire = q + side * s * 0.773 + Y * 11.791;
            let edge = q + Y * 0.894;
            tube(b, q - Y * 0.494, edge, 0.113, Mat::Trim, BRASS);
            let mut bronze = Buf {
                tint: BRASS,
                ..Default::default()
            };
            ring(&mut bronze, edge, d, 0.183, 0.057, 10);
            if d == X || d == -X || (at.x < 0. && at.z < 89.) {
                let post = q - Y * 0.296;
                tube(b, post.with_y(-32.567), post, 0.307, Mat::Wood, MOSS);
                tube(b, post - Y * 0.291, post + Y * 0.187, 0.397, Mat::Trim, dye);
            } else {
                let anchor = if at.z < HIGH.z { a } else { c };
                let end = anchor + side * s * 3.461 + Y * 8.521;
                let turn = wire.lerp(end, 0.13).with_y(edge.y + 3.551);
                let to = if at.x > 0. {
                    if (at.z - HIGH.z).abs() < 53. {
                        HIGH + side * s * 4.352 + Y * 4.411
                    } else if at.z < HIGH.z {
                        vec3(37., 24.466, 21.) + side * s * 3.223
                    } else {
                        vec3(37., 70.269, 245.) + side * s * 3.223
                    }
                } else {
                    vec3(-29., 48.443, 118.) + side * s * 3.223
                };
                bronze.strut(&[edge, turn, to], 0.069, 0.057, 7)
            }
            cast(b, Mat::Gold, edge, &bronze)
        }
        girder(
            b,
            at - side * 3.482 - Y * 0.342,
            at + side * 3.482 - Y * 0.342,
            0.184,
            0.144,
            Mat::Wood,
            LIME,
        )
    }
}
pub(super) fn inspection(b: &mut Builder, l: cable::Line) {
    let d = l.d;
    let v = Y.cross(d) * if l.key == NamesLift { -1. } else { 1. };
    let lip = l.a - d * 2.941;
    let base = lip - d * 0.164 - Y * 6.38;
    let foot = base + d * 4.694;
    sling(b, base, foot + d * 0.056, 3.432);
    let side = base + d * 2.085 + Y * 0.052;
    sling(b, side + v * 3.147, side + v * 7.531, 2.067);
    steps::ladder(b, lip + v * 5.472, d, lip.y - side.y);
    b.leg(Move::Walk, side + v * 4.112, side + v * 6.684);
    let end = l.c + d * 3.091 - Y * 6.416;
    if l.key != NamesLift {
        b.leg(Move::Ride, l.c, l.a);
        sling(b, foot, end, 3.289);
        tie(b, foot, end, d, 5, l.dye);
        return;
    }
    // The actual route changes pitch over the stone saddle. A one-way
    // drop stops an early dismount leading into the gallery of names.
    b.leg(Move::Ride, l.c, HIGH);
    b.leg(Move::Ride, HIGH, l.a);
    let knee = vec3(37., 20.268, 42.);
    let high = knee + Y * 4.961;
    let crown = HIGH - Y * 6.701;
    let finish = vec3(37., 59.158, 225.834);
    sling(b, foot, knee, 3.297);
    sling(b, high - Z * 0.117, crown, 3.341);
    sling(b, crown - Z * 0.064, finish, 3.277);
    solid(
        b,
        Mat::Wood,
        knee + Y * 2.318 + Z * 0.176,
        vec3(3.474, 2.526, 0.241),
        MOSS,
    );
    for s in [-1., 1.] {
        let support = knee + X * s * 2.997;
        tube(
            b,
            support.with_y(-32.314),
            support + Y * 4.761,
            0.281,
            Mat::Trim,
            MOSS,
        );
        let post = HIGH + X * s * 4.35 + Y * 4.671;
        girder(
            b,
            post - Y * 15.821,
            crown + X * s * 2.439 - Y * 0.344,
            0.271,
            0.296,
            Mat::Wood,
            LIME,
        );
    }
    tie(b, high, crown, d, 4, l.dye);
    tie(b, crown, finish, d, 6, l.dye)
}
