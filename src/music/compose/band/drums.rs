//! Drums, rattles and metal without a pitch. The key of a hit picks the stroke.
use super::{
    Note,
    graph::{band, chain, decay, env, gain, high, low, mix, mode, mul, noise, peak, puff, strike},
    tone::{self, Partial, cents, drift, fade, partial, place, ring, rise, sum},
};
use tono_core::dsl::{Curve, Modulator, Node, NoiseColor};

use super::SWELL_SECS;

/// Modes of a round skin with air behind it: ratio, level and share of the ring.
const SKIN: [(f32, f32, f32); 8] = [
    (1.0, 1.0, 1.0),
    (1.593, 0.55, 0.62),
    (2.136, 0.40, 0.45),
    (2.296, 0.30, 0.42),
    (2.653, 0.24, 0.32),
    (2.918, 0.18, 0.28),
    (3.50, 0.13, 0.20),
    (4.06, 0.10, 0.16),
];

impl Note {
    /// A skin drum: membrane modes, a short pitch drop, and the slap that carries it on small speakers.
    pub fn drum(&mut self, f0: f32, ring: f32, slap: f32, stick: f32) -> Node {
        let v = self.vel;
        let f0 = f0 * cents(22.0 * self.luck.either());
        const SKIN: [(f32, f32, f32); 9] = [
            (1.0, 0.8, 1.0),
            (1.593, 0.42, 0.60),
            (2.136, 0.30, 0.45),
            (2.296, 0.24, 0.42),
            (2.653, 0.18, 0.32),
            (2.918, 0.15, 0.28),
            (3.50, 0.12, 0.20),
            (4.06, 0.10, 0.16),
            (4.90, 0.08, 0.12),
        ];
        let skin = SKIN.map(|(r, g, t)| mode(f0 * r * cents(9.0 * self.luck.either()), 0.42 * g * if r > 1.0 { 0.8 + 1.2 * v } else { 1.0 }, ring * t));
        let drop = Modulator::Slide { from: f0 * 1.55, to: f0, secs: 0.07, curve: Curve::Exp };
        let thump = chain([Node::Sine { freq: drop.into() }, decay(ring * 0.55), gain(0.42 + 0.12 * v)]);
        let hand = puff(f0.max(110.0) * 5.0, 0.5, 0.12, slap * (0.8 + 1.7 * v));
        let click = strike(vec![mode(stick, slap * 0.30 * v, 0.022), mode(stick * 0.61, slap * 0.40 * v, 0.035), mode(stick * 0.33, slap * 0.35 * v, 0.05)]);
        // A little saturation gives low drums overtones that a phone can play.
        let head = chain([mix([strike(skin.to_vec()), thump]), Node::Drive { amount: 1.7.into(), shape: Default::default(), aa: None }]);
        chain([mix([head, hand, click]), low(1_800.0 + 7_500.0 * v, 0.6), gain(0.55)])
    }

    /// Seeds thrown forward and back.
    pub fn shaker(&mut self) -> Node {
        let grain = mul([noise(NoiseColor::White), env(0.014, 0.07, 0.0, 0.0), env(0.014, 0.07, 0.0, 0.0)]);
        chain([grain, high(4_200.0, 0.8), peak(7_400.0 + 600.0 * self.luck.either(), 1.2, 6.0), low(13_000.0, 0.6), gain(0.5)])
    }

    /// A muffled heartbeat, with enough body above 100 Hz to be heard on a phone.
    pub fn heart(&mut self) -> Node {
        let drop = Modulator::Slide { from: 96.0, to: 52.0, secs: 0.06, curve: Curve::Exp };
        let tone = chain([Node::Sine { freq: drop.into() }, decay(0.42), gain(0.6)]);
        let chest = chain([noise(NoiseColor::Brown), band(135.0, 0.9), decay(0.12), gain(0.8)]);
        let knock = strike(vec![mode(176.0, 0.10, 0.12), mode(262.0, 0.06, 0.09), mode(391.0, 0.035, 0.06)]);
        chain([mix([tone, chest, knock]), gain(0.8)])
    }

    /// A plate with 64 unrelated modes between two frequencies.
    pub fn metal(&mut self, from: f32, to: f32, ring: f32, wash: f32) -> Node {
        let span = to / from;
        let mut modes = vec![];
        for i in 0..64 {
            let x = (i as f32 + self.luck.unit()) / 64.0;
            modes.push(mode(from * span.powf(x), 0.05 * (0.4 + 0.6 * self.luck.unit()) * (1.0 - 0.5 * x), ring * (1.1 - 0.75 * x)));
        }
        let hit = chain([noise(NoiseColor::White), decay(0.05), gain(0.9)]);
        let plate = chain([hit, Node::Modal { modes, mix: 1.0 }]);
        let air = chain([noise(NoiseColor::White), high(3_800.0, 0.7), low(11_500.0, 0.6), decay(ring * 0.8), gain(0.07 * wash)]);
        chain([mix([plate, air]), low(1_500.0 + 10_000.0 * self.vel, 0.6), gain(0.5)])
    }

    pub fn swell(&mut self) -> Node {
        let grow = || env(SWELL_SECS, 0.0, 1.0, 0.25);
        let bright = Modulator::Slide { from: 1_800.0, to: 11_000.0, secs: SWELL_SECS, curve: Curve::Exp };
        let wash = chain([noise(NoiseColor::White), high(2_400.0, 0.7), peak(5_200.0, 0.8, 3.0), low(bright, 0.6), gain(0.3)]);
        mul([wash, grow(), grow(), grow()])
    }

    /// A skin hit by a hand: `over` is the weight of everything above the lowest mode, `drop` how far the pitch falls, in cents.
    fn skin(&mut self, f0: f32, secs: f32, over: f32, drop: f32) -> Vec<f32> {
        let f0 = f0 * cents(18.0 * self.luck.either());
        let modes = SKIN.map(|(ratio, level, share)| {
            let level = if ratio > 1.0 { level * over * (1.0 + 0.25 * self.luck.either()) } else { level };
            partial(f0 * ratio * cents(9.0 * self.luck.either()), 0.34 * level, secs * share)
        });
        let skin = ring(self.secs, &modes, |t| drop * (-t / 0.03).exp(), (9.0, 1.0));
        // Loud skins do not stay linear. That gives low drums the overtones that a phone can play.
        tone::shape(skin.into_iter().map(|x| (1.6 * x).tanh() / 1.6).collect(), |t| rise(t, 0.0012))
    }

    /// Small brass discs that meet `hits` times within `spread` seconds.
    fn discs(&mut self, hits: usize, spread: f32, level: f32) -> Vec<f32> {
        let mut out = vec![];
        for i in 0..hits {
            let at = spread * (i as f32 + self.luck.unit()) / hits as f32;
            let weight = level * (0.5 + 0.5 * self.luck.unit());
            let modes: Vec<Partial> = (0..9)
                .map(|m| {
                    let hz = 3_900.0 * (1.0 + 0.19 * m as f32) * cents(160.0 * self.luck.either());
                    partial(hz, weight * self.luck.either(), 0.05 + 0.20 * self.luck.unit())
                })
                .collect();
            place(&mut out, at, &ring(0.3, &modes, |_| 0.0, (9.0, 1.0)));
        }
        out
    }

    /// Goblet drum and tambourine in one pair of hands. 60 deep middle, 61 bright edge, 62 the softer edge of the other hand, 63 flat slap,
    /// 64 jingles alone, 65 a shake of half a second.
    pub fn hand_drum(&mut self) -> Vec<f32> {
        let v = self.vel;
        let secs = self.secs;
        match self.key {
            ..=60 => {
                let palm = tone::click(secs, &mut self.luck, 340.0, 0.7, 0.05, 0.20 + 0.25 * v);
                sum([self.skin(94.0, 0.50, 0.45 + 0.35 * v, 190.0), palm, self.discs(2, 0.02, 0.012 * v)])
            }
            61 | 62 => {
                let other = if self.key == 62 { 0.6 } else { 1.0 };
                let shell = [(392.0, 0.20, 0.13), (610.0, -0.22, 0.10), (905.0, 0.16, 0.07), (1_340.0, -0.13, 0.05), (1_960.0, 0.09, 0.035)];
                let tilt = 1.0 + 0.05 * self.luck.either() - if self.key == 62 { 0.06 } else { 0.0 };
                let shell = shell.map(|(f, level, secs)| partial(f * tilt, level * (0.5 + 0.7 * v), secs));
                let nail = tone::click(secs, &mut self.luck, 3_300.0, 0.7, 0.02, 0.28 * v * other);
                sum([ring(secs, &shell, |_| 0.0, (9.0, 1.0)), nail, self.discs(3, 0.015, 0.022 * v * other)])
            }
            63 => {
                let flat = tone::click(secs, &mut self.luck, 1_250.0, 0.6, 0.075, 0.55 * (0.4 + v));
                let edge = tone::click(secs, &mut self.luck, 3_000.0, 0.9, 0.035, 0.25 * v);
                sum([self.skin(182.0, 0.10, 0.8, 120.0), flat, edge, self.discs(3, 0.012, 0.018 * v)])
            }
            64 => self.discs(6, 0.03, 0.05 * (0.5 + v)),
            _ => {
                let shake = self.discs(22, 0.45, 0.035 * (0.5 + v));
                tone::shape(shake, |t| 0.5 + 0.5 * (std::f32::consts::TAU * 6.5 * t).cos().abs())
            }
        }
    }

    /// Frame as wide as an arm, struck with the fist or a soft beater. 60 middle, 61 edge, 62 middle with the gut string that buzzes on the skin.
    pub fn big_frame(&mut self) -> Vec<f32> {
        let (v, secs) = (self.vel, self.secs);
        if self.key == 61 {
            let wood = [(310.0, 0.14, 0.09), (545.0, -0.12, 0.06), (1_080.0, 0.07, 0.035)]
                .map(|(f, level, secs)| partial(f * cents(30.0 * self.luck.either()), level, secs));
            let finger = tone::click(secs, &mut self.luck, 2_100.0, 0.6, 0.03, 0.22 * (0.3 + v));
            return sum([self.skin(126.0, 0.32, 1.0, 40.0), ring(secs.min(0.2), &wood, |_| 0.0, (9.0, 1.0)), finger]);
        }
        let skin = self.skin(61.0, 1.35, 1.1 + 0.6 * v, 260.0);
        let beater = tone::click(secs, &mut self.luck, 230.0, 0.6, 0.09, 0.35 + 0.35 * v);
        let dust = tone::click(secs, &mut self.luck, 1_500.0, 0.5, 0.03, 0.10 * v);
        if self.key != 62 {
            return sum([skin, beater, dust]);
        }
        let gut = tone::hiss(secs, &mut self.luck);
        let gut = sum([tone::band(&gut, 2.0, |_| 1_050.0), tone::shape(tone::band(&gut, 1.5, |_| 2_300.0), |_| 0.7)]);
        // The string only touches the skin when it comes up.
        let gut =
            tone::shape(gut, |t| 0.17 * (0.3 + v) * rise(t, 0.006) * fade(t, 0.75) * (0.15 + 0.85 * (std::f32::consts::TAU * 61.0 * t).sin().max(0.0).powi(2)));
        sum([skin, beater, dust, gut])
    }

    /// Rope-tensioned drum with gut snares. 60 open stroke, 61 stick on the rim, 62 flam, 63 short roll, 64 without snares.
    pub fn field_drum(&mut self) -> Vec<f32> {
        let v = self.vel;
        match self.key {
            61 => {
                let wood = [(840.0, 0.28, 0.07), (1_420.0, -0.22, 0.05), (2_350.0, 0.13, 0.03)]
                    .map(|(f, level, secs)| partial(f * cents(25.0 * self.luck.either()), level, secs));
                sum([ring(self.secs, &wood, |_| 0.0, (9.0, 1.0)), tone::click(self.secs, &mut self.luck, 2_800.0, 0.8, 0.012, 0.25 * v)])
            }
            62 => {
                let mut out = self.stroke(v * 0.45, true);
                place(&mut out, 0.030 + 0.008 * self.luck.unit(), &self.stroke(v, true));
                out
            }
            63 => {
                let mut out = vec![];
                let (mut at, mut i) = (0.0, 0);
                while at < 0.42 {
                    let level = v * (0.35 + 0.5 * at / 0.42) * (1.0 + 0.15 * self.luck.either());
                    place(&mut out, at, &self.stroke(level, true));
                    at += if i % 2 == 0 { 0.024 } else { 0.034 } * (1.0 + 0.12 * self.luck.either());
                    i += 1;
                }
                tone::shape(out, |_| 0.7)
            }
            _ => self.stroke(v, self.key != 64),
        }
    }

    fn stroke(&mut self, v: f32, snares: bool) -> Vec<f32> {
        let f0 = if snares { 172.0 } else { 148.0 };
        let skin = self.skin(f0, if snares { 0.24 } else { 0.42 }, 0.6 + 0.5 * v, 110.0);
        let stick = tone::click(self.secs, &mut self.luck, 2_300.0, 0.7, 0.014, 0.35 * v);
        let level = if snares { 0.26 * (0.25 + v) } else { 0.02 };
        let gut = tone::hiss(self.secs, &mut self.luck);
        let gut = sum([tone::band(&gut, 0.8, |_| 2_100.0), tone::band(&gut, 0.7, |_| 4_300.0)]);
        let gut = tone::shape(gut, |t| level * rise(t - 0.0015, 0.003) * (0.75 * fade(t, 0.15) + 0.25 * fade(t, 0.34)));
        tone::shape(sum([skin, stick, gut]), |_| 0.6 + 0.4 * v)
    }

    /// Dry seeds and nut shells on a string, around an ankle or in a gourd. 60 thrown forward, 61 falling back, 62 trembling for a while.
    pub fn seed_rattle(&mut self) -> Vec<f32> {
        let (v, key, seed) = (self.vel, self.key, self.luck.next());
        let flow = move |t: f32| match key {
            ..=60 => 1.0 * rise(t, 0.022) * fade((t - 0.022).max(0.0), 0.15),
            61 => 0.55 * rise(t, 0.045) * fade((t - 0.045).max(0.0), 0.13),
            _ => 0.5 * rise(t, 0.08) * (1.0 - rise(t - 0.35, 0.30)) * (0.55 + 0.45 * drift(seed, t * 24.0)),
        };
        let back = if key == 61 { 1.13 } else { 1.0 };
        let shells = [(1_450.0, 7.0, 0.9), (2_150.0, 9.0, 1.0), (3_100.0, 9.0, 0.8), (4_500.0, 8.0, 0.5), (6_800.0, 5.0, 0.25)].map(|(hz, q, level)| {
            let hz = hz * back * cents(60.0 * self.luck.either());
            let seeds = tone::grains(self.secs, &mut self.luck, |t| 1_100.0 * flow(t) * (0.5 + 0.6 * v));
            tone::shape(tone::band(&seeds, q, |_| hz), |_| 3.2 * level)
        });
        let gourd = tone::hiss(self.secs, &mut self.luck);
        let gourd = tone::shape(tone::band(&gourd, 2.5, |_| 950.0), |t| 0.05 * flow(t));
        sum(shells.into_iter().chain([gourd]))
    }

    /// Small stones in a long tube full of thorns. 60 three seconds from one end to the other, 61 a short tilt.
    pub fn rain_stick(&mut self) -> Vec<f32> {
        let (v, short, seed) = (self.vel, self.key == 61, self.luck.next());
        let length = if short { 0.9 } else { 2.9 };
        let flow = move |t: f32| {
            let x = (t / length).min(1.0);
            rise(x, 0.22) * (1.0 - x).powf(1.3) * (1.0 + 0.45 * drift(seed, t * 7.0))
        };
        let drops = [(1_150.0, 14.0, 0.9), (1_750.0, 16.0, 1.0), (2_500.0, 16.0, 0.9), (3_700.0, 14.0, 0.6), (5_500.0, 9.0, 0.35)].map(|(hz, q, level)| {
            let drops = tone::grains(self.secs, &mut self.luck, |t| 330.0 * flow(t));
            // What falls far lands low.
            tone::shape(tone::band(&drops, q, move |t| hz * (1.12 - 0.22 * (t / length).min(1.0))), |t| {
                5.0 * level * (0.5 + 0.5 * v) * (1.0 - rise(t - length, 0.15))
            })
        });
        sum(drops)
    }

    /// Iron. 60 hammer on the anvil, 61 its light rebound, 62 a dull plate, 63 a handful of chain.
    pub fn anvil(&mut self) -> Vec<f32> {
        let v = self.vel;
        let iron = |note: &mut Self, modes: &[(f32, f32, f32)], level: f32, secs: f32| {
            let modes: Vec<Partial> = modes
                .iter()
                .flat_map(|&(hz, l, s)| {
                    let (hz, l) = (hz * cents(6.0 * note.luck.either()), l * level * (1.0 + 0.25 * note.luck.either()));
                    [partial(hz, l, s * secs), partial(hz + 1.4, 0.5 * l, s * secs)]
                })
                .collect();
            tone::shape(ring(note.secs, &modes, |_| 0.0, (9.0, 1.0)), |t| rise(t, 0.0006))
        };
        const ANVIL: [(f32, f32, f32); 9] = [
            (417.0, 0.10, 0.30),
            (690.0, 0.15, 0.60),
            (1_132.0, 0.20, 1.10),
            (1_585.0, 0.15, 0.95),
            (2_360.0, 0.11, 0.75),
            (3_270.0, 0.08, 0.55),
            (4_480.0, 0.07, 0.38),
            (6_050.0, 0.05, 0.25),
            (7_900.0, 0.03, 0.15),
        ];
        const PLATE: [(f32, f32, f32); 7] = [
            (172.0, 0.20, 0.30),
            (308.0, 0.22, 0.34),
            (471.0, 0.17, 0.30),
            (655.0, 0.14, 0.24),
            (1_020.0, 0.09, 0.16),
            (1_640.0, 0.06, 0.10),
            (2_700.0, 0.03, 0.06),
        ];
        match self.key {
            62 => {
                let dirt = tone::click(self.secs, &mut self.luck, 800.0, 0.6, 0.06, 0.25 * (0.3 + v));
                sum([iron(self, &PLATE, 0.5 + 0.6 * v, 1.0), dirt])
            }
            63 => {
                let mut out = vec![];
                for i in 0..9 {
                    let at = 0.32 * (i as f32 + self.luck.unit()) / 9.0;
                    let pitch = cents(420.0 * self.luck.either());
                    let link = [(1_290.0, 0.06, 0.08), (2_180.0, 0.06, 0.07), (3_420.0, 0.05, 0.05), (5_300.0, 0.03, 0.04)]
                        .map(|(f, l, s)| (f * pitch, l * (0.4 + 0.6 * v), s));
                    place(&mut out, at, &iron(self, &link, 1.0 - 0.07 * i as f32, 1.0));
                }
                out
            }
            light => {
                let light = if light == 61 { 0.45 } else { 1.0 };
                let blow = tone::click(self.secs, &mut self.luck, 1_500.0, 0.6, 0.02, 0.35 * v * light);
                sum([iron(self, &ANVIL, light * (0.45 + 0.55 * v), 0.55 + 0.45 * light), blow])
            }
        }
    }

    /// Wire brushes on a snare drum. 60 tap, 61 a short sweep, 62 accent with the skin behind it, 63 a slow circle.
    pub fn brushes(&mut self) -> Vec<f32> {
        let (v, key) = (self.vel, self.key);
        let wires = tone::hiss(self.secs, &mut self.luck);
        // A handful of wires does not land or run evenly.
        let uneven = tone::low(&tone::hiss(self.secs, &mut self.luck), 0.7, |_| 90.0);
        let wires: Vec<f32> = wires.iter().zip(&uneven).map(|(w, u)| w * (0.7 + 5.0 * u.abs())).collect();
        let (from, to, length) = match key {
            61 => (2_600.0, 4_300.0, 0.30),
            63 => (2_200.0, 3_300.0, 0.62),
            _ => (3_400.0, 2_900.0, 0.11),
        };
        let sweep = tone::band(&wires, 0.55, move |t| from + (to - from) * rise(t, length));
        let sweep = tone::low(&tone::high(&sweep, 0.7, |_| 900.0), 0.6, |_| 6_500.0);
        let sweep = tone::shape(sweep, move |t| match key {
            61 | 63 => 0.15 * (0.4 + 0.6 * v) * (std::f32::consts::PI * (t / length).clamp(0.0, 1.0).powf(0.75)).sin().max(0.0).powf(1.2),
            _ => (0.18 + 0.20 * v) * rise(t, 0.003) * fade(t, if key == 62 { 0.16 } else { length }),
        });
        match key {
            61 | 63 => sweep,
            62 => sum([sweep, self.skin(186.0, 0.16, 0.7, 60.0)]),
            _ => sum([sweep, tone::shape(self.skin(196.0, 0.09, 0.6, 30.0), |_| 0.28)]),
        }
    }
}
