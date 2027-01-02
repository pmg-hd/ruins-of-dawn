//! What must stay true of the city as a whole, whoever builds on it.
use super::*;

#[test]
fn every_camp_stands_on_its_floor() {
    for (k, c) in city::camps().iter().enumerate() {
        assert_eq!(c.id as usize, k, "every number is given once");
        let p = c.pos;
        // These stand on buildings or on branches: a wheel, a tower, the ceiba and the archive.
        if matches!(k, 4 | 7 | 9 | 11..=13) { continue }
        let y = land::ground(p.x, p.z);
        assert!(y < p.y + 0.02 && y > p.y - 0.45, "camp {k}: ground {y}, floor {}", p.y);
    }
}

/// The renderer looks a place up by its depth: whatever is out of order takes the light of somewhere else.
#[test]
fn the_rooms_of_light_follow_each_other() {
    use crate::render::light::{MAX_INNER, MAX_ROOMS, Room};
    let all = rooms(|inside, lo, hi| Room { open: !inside, ..Room::between(lo, hi) });
    let (inner, line): (Vec<&Room>, Vec<&Room>) = all.iter().partition(|r| r.inner);
    assert!(inner.len() <= MAX_INNER && all.len() + inner.len() <= MAX_ROOMS);
    assert!(line.windows(2).all(|r| r[0].lo.z <= r[1].lo.z));
    assert!(all.iter().skip_while(|r| !r.inner).all(|r| r.inner));
}
