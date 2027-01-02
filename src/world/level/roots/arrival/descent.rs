//! The way down the northern wall, from east to west: the broken stair, the ledges on the old retaining wall, the swing through the
//! spray, the steps, the two beams and the place to rest. Under every jump there is a lower shelf that leads on.
use super::{super::kit::*, crag::*, *};

const STAIR: f32 = -134.9;
/// The swing: her line through the air and the middle of the fall behind it.
const FLIGHT: f32 = -128.6;
const FALL: f32 = -20.5;
/// Floor of the gallery that the fall runs over, and of the place to rest.
const GALLERY: f32 = 52.6;
const REST: f32 = tunnel::TOP;

/// Timber that grows out of the rock.
fn beam(b: &mut Builder, a: Vec3, c: Vec3, r: f32) {
    trunk(b, &[(a, r * 1.25), (a.lerp(c, 0.5) + Y * 0.05, r), (c, r * 0.8)], 0.06, false);
}

pub(super) fn build(b: &mut Builder) {
    // ---------- The broken stair ----------
    shelf(b, &[vec3(12.9, 63.4, -133.2), vec3(5.9, 60.2, -133.1)], 4., 1);
    let (head, foot) = (vec3(12.5, 64., STAIR), vec3(12.5 - stair_run(3.3), 60.7, STAIR));
    stairway(b, head, foot, 2.5, &Stairs::new(Cheek::Plain, 0.45, 51));
    shelf(b, &[vec3(foot.x + 0.35, 60.7, -133.), vec3(3.5, 60.7, -132.8)], 3.4, 2);
    b.go(Move::Walk, head);
    b.go(Move::Walk, foot);
    b.go(Move::Walk, vec3(3.85, 60.7, -134.));
    shelf(b, &[vec3(1.1, 60.3, -132.4), vec3(0., 60.3, -130.3), vec3(-2.3, 60.3, -129.9)], 3.4, 3);
    b.go(Move::Jump, vec3(0.7, 60.3, -133.4));

    // ---------- Ledges on the retaining wall ----------
    const PANEL: f32 = -131.9;
    let first = b.level.colliders.len();
    wall(b, vec2(-0.5, PANEL - 0.8), vec2(-11.2, PANEL - 0.8), 55.6, 65.9, &Wall { thick: 1.6, course: 0.62, seed: 52, moss: 1., ..Wall::default() });
    // One plain block to touch, so that no joint of the masonry catches her on the way along.
    b.level.colliders.truncate(first);
    b.level.colliders.push(crate::world::level::build::Collider {
        shape: crate::world::level::build::Shape::Box { center: vec3(-5.85, 60.75, PANEL - 0.8), half: vec3(5.35, 5.15, 0.8), rot: Quat::IDENTITY },
        surface: Surface::Stone,
    });
    let n = Z;
    b.shelf(vec3(-0.9, 62.4, PANEL + 0.3), vec3(-4.9, 62.4, PANEL + 0.3), n, false);
    b.shelf(vec3(-6., 61.2, PANEL + 0.3), vec3(-9.7, 61.2, PANEL + 0.3), n, false);
    b.go(Move::Walk, vec3(0.35, 60.3, -131.5));
    b.go(Move::Walk, vec3(-1.5, 60.3, -130.9));
    b.go(Move::Grab, vec3(-1.5, 62.4, PANEL + 0.3));
    b.go(Move::Shimmy, vec3(-4.6, 62.4, PANEL + 0.3));
    b.go(Move::Hop, vec3(-6.3, 61.2, PANEL + 0.3));
    b.go(Move::Shimmy, vec3(-9.3, 61.2, PANEL + 0.3));
    shelf(b, &[vec3(5.2, 55.2, -131.6), vec3(1., 55.2, -129.6), vec3(-8.9, 55.2, -128.4)], 3., 4);
    shelf(b, &[vec3(-8.2, 58., -129.), vec3(-12., 58., -127.6), vec3(-15.5, 58., -127.)], 3.6, 5);
    b.ledge(vec3(-8.2, 58., -129.2), vec3(-8.2, 58., -131.), X, true);
    b.go(Move::Drop, vec3(-9.4, 58., -130.6));

    // ---------- The swing through the spray ----------
    let ring = vec3(FALL, 65.4, FLIGHT);
    trunk(b, &[(vec3(FALL - 3.6, 63.4, -138.), 0.62), (vec3(FALL - 3., 65.4, -135.6), 0.5), (vec3(FALL - 1.4, 67.2, -131.6), 0.38), (vec3(FALL, 67.7, FLIGHT), 0.3), (vec3(FALL + 1.6, 67.6, -125.8), 0.14)], 0.06, false);
    b.grapple_facing(ring, 5.5, ring + Y * 2.1, X);
    terrain::waterfall(b, vec3(FALL, 64.3, -133.5), Z, 4., 11.8, 3.1);
    b.go(Move::Walk, vec3(-15.1, 58., FLIGHT));
    b.go(Move::Swing, ring);
    shelf(b, &[vec3(-25.5, 57.6, -126.8), vec3(-28., 57.6, -126.8), vec3(-31., 57.6, -128.)], 2.6, 6);
    b.go(Move::Swing, vec3(-26.6, 57.6, FLIGHT));
    // The gallery under it catches whoever lets go too early. The water crosses it and falls on.
    shelf(b, &[vec3(-14.6, GALLERY, -127.4), vec3(-18., GALLERY, -126.2), vec3(-23., GALLERY, -125.9), vec3(-30., GALLERY, -126.6), vec3(-37., GALLERY, -127.4)], 3.4, 7);
    b.vines(vec3(-15.56, 55.35, -129.3), -X, 0.9, 2.65, true);
    b.solid(Mat::Stone, vec3(-15.5, GALLERY - 0.4, -131.5), vec3(-14.6, 57.94, -128.2));
    terrain::waterfall(b, vec3(FALL, GALLERY + 0.1, -126.1), Z, 3.6, GALLERY - LAKE, 3.2);

    // ---------- Down the steps ----------
    shelf(b, &[vec3(-30.9, 55.1, -127.), vec3(-33.6, 55.1, -127.3)], 2.5, 8);
    b.go(Move::Walk, vec3(-30.6, 57.6, -130.));
    b.go(Move::Drop, vec3(-32.2, 55.1, -130.));
    b.go(Move::Walk, vec3(-33.3, 55.1, -130.));
    b.go(Move::Drop, vec3(-34.9, GALLERY, -130.));

    // ---------- The beams ----------
    let (from, d) = (vec3(-37., GALLERY, -129.4), vec3(-0.951, 0., 0.309));
    b.go(Move::Walk, from - d * 0.3);
    let side = d.cross(Y);
    for (out, y) in [(3.35, GALLERY + 2.6), (7.3, GALLERY + 2.74)] {
        let at = (from + d * out).with_y(y);
        // The longer end goes into the rock.
        let s = if side.z < 0. { side } else { -side };
        let root = at + s * ((at.z - face(at.x, y)) / -s.z + 0.9);
        beam(b, root - Y * 0.5, at + s * 1.45 - Y * 0.05, 0.24);
        b.pole(at + s * 1.5, at - s * 1.3);
        b.go(Move::Pole, at);
    }
    shelf(b, &[vec3(-37.1, 48.4, -127.9), vec3(-42., 48.4, -125.4), vec3(-46.9, 48.4, -123.8)], 2.8, 9);
    shelf(b, &[vec3(-46.6, REST, -124.4), vec3(-50., REST, -121.8), vec3(-54., REST, -119.4), vec3(-57.2, REST, -118.6)], 3.6, 10);
    b.ledge(vec3(-46.6, REST, -124.7), vec3(-46.6, REST, -128.6), X, true);
    b.go(Move::Pole, (from + d * 10.9).with_y(REST));
    b.go(Move::Walk, vec3(-49.4, REST, -124.2));
}

/// The ledge behind the lower fall and the vines down to the court. Comes after the tunnel.
pub(super) fn foot(b: &mut Builder) {
    const OUT: f32 = tunnel::OUT;
    shelf(b, &[vec3(-10.8, OUT, -126.6), vec3(-12., OUT, -125.9), vec3(-17., OUT, -125.9), vec3(-24., OUT, -126.2), vec3(-28., OUT, -127.)], 3., 11);
    wall(b, vec2(-11.8, -126.75), vec2(-16.2, -126.75), COURT, OUT - 0.06, &Wall { thick: 1.6, course: 0.6, top: Top::Plain, seed: 53, moss: 1., ..Wall::default() });
    let half = (OUT - COURT) * 0.5 - 0.2;
    b.vines(vec3(-14., OUT - half, -125.88), Z, 1.1, half, true);
    b.go(Move::Walk, vec3(EXIT_X, OUT, -128.4));
    b.go(Move::Walk, vec3(-14., OUT, -126.6));
}
const EXIT_X: f32 = tunnel::EXIT;
