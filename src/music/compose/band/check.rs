use super::*;
/// Prints a fingerprint of every instrument, to see which ones a change touched.
#[test]
#[ignore = "prints fingerprints"]
fn digest() {
    use std::hash::{DefaultHasher, Hasher};
    for inst in Inst::ALL {
        let mut h = DefaultHasher::new();
        for (i, key) in [36u8, 48, 55, 60, 61, 74, 88].into_iter().enumerate() {
            for (held, vel) in [(0.2, 0.3), (0.9, 0.7), (2.1, 0.95)] {
                for x in play(inst, key, held, vel, 11 + i as u64) {
                    h.write_u32(x.to_bits());
                }
            }
        }
        println!("{inst:?} {:016x}", h.finish());
    }
}
// TEMP
#[test]
#[ignore]
fn probe() {
    let dir = std::env::var("PROBE").unwrap();
    let only = std::env::var("ONLY").unwrap_or_default();
    for inst in &Inst::ALL[26..] {
        if !only.is_empty() && !only.split(',').any(|o| o == format!("{inst:?}")) { continue; }
        let h = inst.habits();
        let mut keys: Vec<u8> = if h.drum { (h.range.0..=h.range.1).collect() } else { let mut k = vec![h.range.0, h.range.1]; k.extend(h.reference); k };
        keys.sort(); keys.dedup();
        for key in keys { for vel in [35, 70, 95] {
            let x = play(*inst, key, 1.5, vel as f32 / 100.0, 5);
            std::fs::write(format!("{dir}/{inst:?}_{key}_{vel}.f32"), x.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
        } }
    }
}
