//! Count down on the release and on the far jamb. Both hands use
//! simulation time, so a pause, a miss or a retry cannot desync them.
use super::super::{craft::fixtures::*, heights::Rotor};
use super::*;
use crate::world::puzzles::State;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const INK: Vec3 = vec3(0.074, 0.216, 0.304);
const SAND: Vec3 = vec3(0.947, 0.733, 0.417);
const ARC: f32 = PI * 1.5;

pub(in crate::world::level) fn seconds_left(state: &State) -> f32 {
    if state.has(Flag::ClockSun) {
        return CLOCK;
    }
    state
        .clocks
        .iter()
        .find(|(k, _)| *k == Flag::ClockRuns)
        .map_or(0., |(_, s)| s.clamp(0., CLOCK))
}

fn face(b: &mut Builder, at: Vec3, normal: Vec3, radius: f32) {
    let r = radius;
    // Concentric rings stand proud of the blue ceramic. Eleven divisions
    // between the two stops, the last four in a different firing.
    let mut stone = Buf {
        tint: INK,
        ..Default::default()
    };
    stone.tube(
        &[at - normal * 0.079, at + normal * 0.115],
        r * 1.039,
        r,
        36,
    );
    cast(b, Mat::Tiles, at, &stone);
    let dial = at + normal * 0.142;
    for (width, h) in [(0.972, 0.109), (0.739, 0.037), (0.282, 0.061)] {
        ring(b.buf(Mat::Gold, at), dial, normal, r * width, h, 36);
    }
    let radial = |tick: f32| Quat::from_axis_angle(normal, (tick / CLOCK - 0.5) * ARC) * Y;
    for i in 0..=(CLOCK as usize) {
        let d = radial(i as f32);
        let long = i == 0 || i == CLOCK as usize || i == 4;
        let p = dial + d * r * if long { 0.554 } else { 0.66 };
        rod(
            b,
            if i < 4 { Mat::Ember } else { Mat::Glow },
            p,
            dial + d * r * 0.876,
            if long { 0.081 } else { 0.044 },
            Vec3::ONE,
        );
        if long {
            let center = dial + d * r * 0.847;
            ring(
                b.buf(Mat::Trim, at),
                center + normal * 0.043,
                normal,
                0.126,
                0.031,
                10,
            );
        }
    }
    let hub = at + normal * 0.314;
    let start = radial(0.);
    let mut hand = Buf::default();
    hand.tube(&[-start * r * 0.28, start * r * 0.78], 0.108, 0.039, 8);
    ring(&mut hand, start * r * 0.574, normal, 0.159, 0.047, 12);
    hand.tube(&[-normal * 0.221, normal * 0.147], 0.243, 0.146, 12);
    let mut parts = Model::new();
    let col = b.mesh_hull(&hand, Surface::Stone);
    parts.insert(Mat::Gold, hand);
    ball(buf(&mut parts, Mat::Ember), start * r * 0.771, 0.098);
    let model = b.model(parts);
    b.level.rotors.push(Rotor {
        col,
        model,
        hub,
        axis: normal,
        drive: Flag::ClockRuns,
        speed: ARC / CLOCK,
    });
    lamp(b, at + normal * 1.833, vec3(1.214, 0.677, 0.298), 5.872);
}

pub(super) fn hall(b: &mut Builder) {
    face(b, vec3(27., 4.6, 23.), -Z, 1.936);
    face(b, vec3(50.081, 6.627, 13.), -X, 1.842);
    // The two beds of spikes have matching overhead chases. A cracked
    // tooth on alternate sides distinguishes their beats in silhouette.
    for (i, x) in [34.5, 40.].into_iter().enumerate() {
        for k in [-1., 1.] {
            let base = vec3(x, 0., 13. + 3.867 * k);
            let p = base + Y * 4.811;
            solid(
                b,
                Mat::Marble,
                base + Y * 2.372,
                vec3(0.664, 2.517, 0.253),
                SAND,
            );
            let tip = p - Z * k * 0.252;
            for j in -1..=1 {
                let t = tip + X * (j as f32 * 0.371);
                rod(b, Mat::Trim, t - Y * 4.562, t - Y * 0.113, 0.089, INK);
            }
            let mut arch = Buf {
                tint: if i == 0 { SAND } else { INK },
                ..Default::default()
            };
            let center = vec3(x, 4.728, 13.);
            let angle = if k < 0. { 0. } else { PI * 0.5 };
            arch.arch(
                Frame3::yaw(center, PI * 0.5),
                7.236,
                0.617,
                1.093,
                angle,
                angle + PI * 0.5,
            );
            cast(b, Mat::Marble, center, &arch);
            for height in [0.3, 3.151, 4.432] {
                let band = base + Y * height - Z * 0.199 * k;
                painted(
                    b,
                    Mat::Gold,
                    band,
                    vec3(0.719, 0.084, 0.174),
                    Vec3::ONE,
                    0.036,
                );
            }
        }
        for j in -4..=4 {
            let a = j as f32 * 0.261;
            let n = Y * a.cos() + Z * a.sin();
            let p = vec3(x, 4.728, 13.) + n * 3.917;
            let missing = j == if i == 0 { -2 } else { 2 };
            let end = p - n * if missing { 0.463 } else { 1.117 };
            rod(b, Mat::Gold, p, end, 0.142, Vec3::ONE);
            if !missing {
                ball(b.buf(Mat::Ember, end), end, 0.091);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_clock_uses_the_gate_timer_and_stays_at_the_final_stop() {
        let mut state = State::default();
        assert_eq!(seconds_left(&state), 0.);
        state.clocks.push((Flag::ClockRuns, 3.5));
        assert_eq!(seconds_left(&state), 3.5);
        state.clocks.clear();
        assert_eq!(seconds_left(&state), 0.);
        state.flags.insert(Flag::ClockSun);
        assert_eq!(seconds_left(&state), CLOCK);
    }
}
