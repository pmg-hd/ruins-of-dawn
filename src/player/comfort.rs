//! What she wears against what the place does to her.
//!
//! Cold, heat and wet cloth cost strength: she runs out of breath sooner and takes longer to get it back. Nothing here hurts her, closes a
//! way or changes how far she jumps and how fast she runs, so that every expedition can be finished in anything. Good clothes, a fire, a
//! shadow or a dip in cool water make it easier.
use crate::{
    character::{Clothes, Outfit},
    world::exposure::Exposure,
};

/// Properties of an outfit. The field vest she starts with is the measure: 1 wherever a value multiplies something.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kit {
    /// 0..1: keeps the cold out.
    pub warm: f32,
    /// 0..1: lets heat go and keeps the sun off.
    pub airy: f32,
    /// 0..1: sheds rain. Nothing but rubber helps in a pool.
    pub shell: f32,
    /// 0..1: how much heavier it gets when it is soaked.
    pub heavy: f32,
    /// How fast it dries.
    pub dry: f32,
    /// How long she can sprint in it.
    pub stride: f32,
    /// Speed in the water, and how long a breath lasts there.
    pub swim: f32,
    pub breath: f32,
    /// Speed on vines and lattices.
    pub climb: f32,
    /// How long her fingers hold on to a wet edge that is slipping away.
    pub grip: f32,
}

impl Kit {
    pub fn of(clothes: Clothes) -> Self {
        let kit = |[warm, airy, shell, heavy, dry]: [f32; 5], [stride, swim, breath, climb, grip]: [f32; 5]| Self { warm, airy, shell, heavy, dry, stride, swim, breath, climb, grip };
        let mut k = match clothes.outfit {
            Outfit::Field => kit([0.34, 0.50, 0.20, 0.45, 1.0], [1.0, 1.0, 1.0, 1.0, 1.0]),
            Outfit::Expedition => kit([0.24, 0.62, 0.12, 0.35, 1.15], [1.0, 1.02, 1.0, 1.06, 1.05]),
            Outfit::Sport => kit([0.06, 0.92, 0.05, 0.30, 1.5], [1.06, 1.06, 1.0, 1.1, 1.0]),
            Outfit::Track => kit([0.38, 0.36, 0.22, 0.75, 0.8], [1.16, 0.94, 1.0, 1.0, 1.0]),
            Outfit::Casual => kit([0.36, 0.42, 0.10, 0.85, 0.6], [0.96, 0.92, 0.96, 0.96, 0.9]),
            Outfit::Winter => kit([0.88, 0.0, 0.60, 1.0, 0.55], [0.96, 0.85, 0.9, 0.92, 0.85]),
            Outfit::Rain => kit([0.50, 0.16, 1.0, 0.22, 1.4], [1.0, 0.92, 0.96, 0.98, 1.4]),
            Outfit::Dive => kit([0.58, 0.14, 0.92, 0.0, 1.8], [0.95, 1.16, 1.36, 0.97, 1.25]),
            Outfit::Reef => kit([0.10, 0.74, 0.85, 0.0, 2.2], [1.0, 1.2, 1.2, 1.02, 1.2]),
        };
        if clothes.outfit == Outfit::Winter && clothes.hat {
            k.warm += 0.08;
        }
        k
    }
}

impl Default for Kit {
    fn default() -> Self {
        Self::of(Clothes::default())
    }
}

/// Seconds until the full cold or heat of a place has reached her, and until she has shaken it off.
const ONSET: f32 = 34.0;
const RELIEF: f32 = 9.0;
/// Strain at which she says something about it.
const COMPLAINS: f32 = 0.42;

#[derive(Clone, Debug, Default)]
pub struct Comfort {
    pub kit: Kit,
    /// 0..1: water in her clothes.
    pub damp: f32,
    /// 0..1 each. Never both.
    pub chill: f32,
    pub swelter: f32,
    /// What she has already remarked on, one bit each.
    told: u8,
    quiet: f32,
}

impl Comfort {
    /// Cold and heat that this place would come to in the end, the way she is dressed and as wet as she is now.
    fn strain(&self, e: &Exposure) -> (f32, f32) {
        let k = &self.kit;
        // Water cools, and wind on wet cloth more so. In the desert that is a blessing.
        let evaporation = self.damp.max(e.water) * (0.2 + 0.035 * e.wind.min(5.0));
        let felt = e.warmth - evaporation;
        let chill = (-felt - k.warm).clamp(0.0, 1.0);
        let wrapped = 0.22 * (k.warm - 0.5).max(0.0) * f32::from(u8::from(felt > 0.0));
        (chill, (felt + wrapped - 0.14 - 0.66 * k.airy).clamp(0.0, 1.0))
    }

    pub fn update(&mut self, dt: f32, e: &Exposure) {
        let k = self.kit;
        let shower = 1.3 * e.rain * (1.0 - k.shell);
        let goal = e.water.max(shower.min(0.9));
        self.damp = if goal > self.damp {
            let rate = if e.water > self.damp { 2.5 } else { 0.05 };
            (self.damp + dt * rate).min(goal)
        } else {
            let air = 1.0 + 0.1 * e.wind.min(6.0) + 0.8 * e.warmth.max(0.0) + 5.0 * e.fire;
            (self.damp - dt * k.dry * air / 46.0).max(goal)
        };
        let (chill, swelter) = self.strain(e);
        for (now, goal) in [(&mut self.chill, chill), (&mut self.swelter, swelter)] {
            let step = (goal - *now).clamp(-dt / RELIEF, dt / ONSET);
            *now += step;
        }
        self.quiet = (self.quiet - dt).max(0.0);
    }

    /// Weight of the water she carries, 0..1.
    pub fn load(&self) -> f32 {
        self.damp * self.kit.heavy
    }
    /// How fast her strength goes, 1 = as usual.
    pub fn drain(&self) -> f32 {
        (1.0 + 0.6 * self.chill.max(self.swelter) + 0.45 * self.load()) / self.kit.stride
    }
    /// How fast it comes back.
    pub fn rest(&self) -> f32 {
        (1.0 - 0.45 * self.chill.max(self.swelter)) * (1.0 - 0.15 * self.load())
    }
    /// Numb fingers climb slowly.
    pub fn climb(&self) -> f32 {
        self.kit.climb * (1.0 - 0.14 * self.chill)
    }

    /// Puts into words what weighs on her, once for each thing and expedition. She never says what would help.
    pub fn remark(&mut self) -> Option<&'static str> {
        if self.quiet > 0.0 {
            return None;
        }
        let all = [(self.chill > COMPLAINS, "say.body_cold"), (self.swelter > COMPLAINS, "say.body_hot"), (self.load() > 0.62, "say.body_heavy")];
        let (k, (_, line)) = all.into_iter().enumerate().find(|(k, (on, _))| *on && self.told >> k & 1 == 0)?;
        self.told |= 1 << k;
        self.quiet = 60.0;
        Some(line)
    }

    /// Dry and rested, as after a fall. What she has said stays said.
    pub fn recover(&mut self) {
        (self.damp, self.chill, self.swelter) = (0.0, 0.0, 0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{chapter::Chapter, world::weather};

    fn dressed(outfit: Outfit) -> Comfort {
        Comfort { kit: Kit::of(Clothes { outfit, ..Default::default() }), ..Default::default() }
    }
    /// Ten minutes under the open sky of a chapter, with the share of them spent in the water. Returns the mean cost of a sprint.
    fn day(chapter: Chapter, outfit: Outfit, swims: f32) -> (f32, Comfort) {
        let mut c = dressed(outfit);
        let (mut cost, dt) = (0.0, 0.1);
        for n in 0..6000 {
            let time = n as f32 * dt;
            let sky = weather::forecast(weather::climate(chapter), time);
            let (air, sun) = weather::warmth(chapter);
            let wet = (time / 60.0).fract() < swims;
            let e = Exposure { warmth: air + sun * (1.0 - 0.8 * sky.cloud) - 0.12 * sky.rain - 0.16 * sky.snow, water: if wet { 1.0 } else { 0.0 }, rain: sky.rain, wind: 1.5 + 3.0 * sky.storm, fire: 0.0 };
            c.update(dt, &e);
            cost += c.drain() / c.rest() / 6000.0;
        }
        (cost, c)
    }

    #[test]
    fn no_outfit_closes_a_level() {
        for chapter in Chapter::ALL {
            for outfit in Outfit::ALL {
                for swims in [0.0, 0.3] {
                    let (_, c) = day(chapter, outfit, swims);
                    let worst = Comfort { damp: 1.0, chill: 1.0, ..c };
                    assert!(7.5 / worst.drain() > 3.4 && 3.0 / worst.rest() < 7.0, "{chapter:?} in {outfit:?}");
                    // The longest dive of any route takes 13 s with the vest.
                    assert!(32.0 * c.kit.breath * c.kit.swim > 24.0, "{outfit:?} drowns");
                }
            }
        }
    }

    #[test]
    fn what_she_wears_matters_and_no_outfit_suits_every_place() {
        let rank = |chapter, swims| {
            let mut all: Vec<_> = Outfit::ALL.into_iter().map(|o| (day(chapter, o, swims).0, o)).collect();
            all.sort_by(|a, b| a.0.total_cmp(&b.0));
            println!("{chapter:?}: {}", all.iter().map(|(c, o)| format!("{o:?} {c:.2}")).collect::<Vec<_>>().join(", "));
            assert!(all[8].0 > all[0].0 * 1.25, "{chapter:?}: it makes no difference");
            all
        };
        let place = |all: &[(f32, Outfit)], o| all.iter().position(|x| x.1 == o).unwrap();
        let snow = rank(Chapter::Pass, 0.0);
        assert!(place(&snow, Outfit::Winter) == 0 && place(&snow, Outfit::Reef) > 5);
        let dunes = rank(Chapter::Necropolis, 0.0);
        assert!(place(&dunes, Outfit::Sport) == 0 && place(&dunes, Outfit::Winter) == 8);
        let forest = rank(Chapter::Canopy, 0.0);
        assert!(place(&forest, Outfit::Rain) < 3 && place(&forest, Outfit::Casual) > 5);
        for c in Chapter::ALL { if c != Chapter::Prologue { rank(c, 0.15); } }
    }

    #[test]
    fn a_dip_cools_in_the_desert_and_a_fire_dries_in_the_snow() {
        let sun = Exposure { warmth: 0.8, wind: 2.0, ..Default::default() };
        let mut c = dressed(Outfit::Track);
        for _ in 0..60 * 60 { c.update(1.0 / 60.0, &sun) }
        let hot = c.swelter;
        assert!(hot > 0.35, "{hot}");
        for _ in 0..60 * 3 { c.update(1.0 / 60.0, &Exposure { water: 1.0, ..sun }) }
        for _ in 0..60 * 8 { c.update(1.0 / 60.0, &sun) }
        assert!(c.swelter < hot * 0.6 && c.damp > 0.5, "{} after {hot}", c.swelter);

        let snow = Exposure { warmth: -0.8, wind: 3.0, ..Default::default() };
        let mut c = dressed(Outfit::Casual);
        for _ in 0..30 { c.update(1.0 / 60.0, &Exposure { water: 1.0, ..snow }) }
        for _ in 0..60 * 50 { c.update(1.0 / 60.0, &snow) }
        let cold = c.chill;
        for _ in 0..60 * 12 { c.update(1.0 / 60.0, &Exposure { warmth: 0.1, fire: 0.9, ..snow }) }
        assert!(cold > 0.4 && c.chill == 0.0 && c.damp < 0.3, "{cold} to {}, {}", c.chill, c.damp);
    }

    #[test]
    fn she_speaks_of_each_hardship_once() {
        let mut c = dressed(Outfit::Reef);
        let snow = Exposure { warmth: -0.9, ..Default::default() };
        let mut said = vec![];
        for _ in 0..60 * 200 {
            c.update(1.0 / 60.0, &snow);
            said.extend(c.remark());
        }
        assert_eq!(said, ["say.body_cold"]);
    }
}
