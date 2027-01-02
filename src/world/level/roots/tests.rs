//! What must stay true of the city as a whole, whoever builds on it.
use super::*;

#[test]
fn every_camp_stands_on_its_floor() {
    for (k, (p, ..)) in CAMPS.into_iter().enumerate() {
        // These stand on buildings or on branches: a wheel, a tower, the ceiba and the archive.
        if matches!(k, 4 | 7 | 9 | 11..=13) { continue }
        let y = land::ground(p.x, p.z);
        assert!(y < p.y + 0.02 && y > p.y - 0.45, "camp {k}: ground {y}, floor {}", p.y);
    }
}
