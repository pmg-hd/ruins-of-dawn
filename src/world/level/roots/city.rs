//! Hands everything that goes on in the city to the part it belongs to.
use super::*;

/// Something that moves: what is drawn and what is solid share one pose.
#[derive(Default, Clone, Copy, Debug)]
pub(super) struct Piece {
    pub model: Option<usize>,
    pub col: Option<usize>,
}
impl Piece {
    /// Drawn and solid. The model lies around the origin.
    pub(super) fn solid(b: &mut Builder, m: Model, surface: Surface) -> Self {
        let mut hull = Buf::default();
        m.values().for_each(|g| hull.append(g, Mat4::IDENTITY));
        Self { col: Some(b.mesh_hull(&hull, surface)), model: Some(b.model(m)) }
    }
    /// Drawn only.
    pub(super) fn shown(b: &mut Builder, m: Model) -> Self {
        Self { model: Some(b.model(m)), col: None }
    }
}
/// Somebody uses a control.
pub(super) struct Act<'a> {
    pub key: Flag,
    /// Where the control is.
    pub at: Vec3,
    pub flags: &'a mut Keys,
    pub ev: &'a mut Vec<Event>,
    pub look: &'a mut Look,
}
impl Act<'_> {
    /// The control gives way a little and springs back.
    pub(super) fn refuse(&mut self) -> bool {
        self.ev.push(Event::Sfx(Sfx::BlockPush, self.at));
        self.ev.push(Event::Burst(Burst::Dust, self.at + Y * 1.2, Y));
        self.ev.push(Event::Rumble(0.14, 0.16));
        false
    }
    /// The work of this control is done for good.
    pub(super) fn done(&mut self) -> bool {
        self.flags.insert(self.key);
        self.ev.push(Event::Sfx(Sfx::Lever, self.at));
        self.ev.push(Event::Rumble(0.16, 0.24));
        true
    }
}
/// A view of what a control has just set going. Any movement of hers ends it.
#[derive(Default, Clone, Debug)]
pub(super) struct Look {
    hold: f32,
    camera: Camera,
}
impl Look {
    pub(super) fn show(&mut self, eye: Vec3, target: Vec3, seconds: f32) {
        self.hold = seconds;
        self.camera = Camera { eye, target, fov_y: 0.9, ..Default::default() };
    }
}
/// One moment of the world around her.
pub(super) struct Now<'a> {
    pub time: f32,
    pub dt: f32,
    pub player: Vec3,
    pub flags: &'a mut Keys,
    pub ev: &'a mut Vec<Event>,
    /// For what begins without a control: a mark that has been shot, water that arrives.
    pub look: &'a mut Look,
}

/// One part of the city. What it leaves out behaves like a plain lever.
pub(super) trait Part: Default + Clone + std::fmt::Debug {
    /// Models and colliders that it moves.
    type Works: Default;
    const GROUND: Quarter;
    /// Where she may wake up again in this part.
    const CAMPS: &'static [Camp];
    /// Controls that `operate` of this part answers.
    const KEYS: &'static [Flag];
    /// What has to stop her while nothing is done yet: a name, a point on the last edge she can stand on, the way across and how many
    /// metres of it. Checked by `reach_stops_at_the_city`.
    #[cfg(test)]
    const LOCKS: &'static [(&'static str, Vec3, Vec3, f32)] = &[];
    fn build(b: &mut Builder) -> Self::Works;
    /// After loading or a fall: everything as the saved deeds say.
    fn reset(&mut self, _f: &Keys) {}
    /// Whether a control can be used now, apart from what its `Device` asks for.
    fn ready(&self, _key: Flag, _at: Vec3, _f: &Keys) -> bool { true }
    /// True if something has changed that is worth saving.
    fn operate(&mut self, a: &mut Act) -> bool { a.done() }
    fn tick(&mut self, _now: &mut Now) {}
    /// Calls `put` for everything that moves, with the same pose for what is seen and what is solid.
    fn pose(&self, _w: &Self::Works, _time: f32, _f: &Keys, _put: &mut dyn FnMut(Piece, Vec3, Quat)) {}
    /// Place of a mover of this part that does not simply follow the clock.
    fn ride(&self, _m: &Mover) -> Option<Vec3> { None }
    /// Bars that move: calls `put` with the number of each one in `Level::poles` and where it is now.
    fn bars(&self, _w: &Self::Works, _put: &mut dyn FnMut(usize, Pole)) {}
    /// How far the water of a pool of this part stands from the height it was built at, by its number in `Level::pools`. A pool is built
    /// full, at the highest it ever reaches, so this is 0 or negative.
    fn swell(&self, _w: &Self::Works, _pool: usize) -> f32 { 0. }
    /// The goal at one of the camps of this part, never the way to it.
    fn objective(_camp: u32, _f: &Keys) -> Option<&'static str> { None }
    fn lights(&self, _all: &mut Vec<PointLight>, _f: &Keys) {}
    /// Light and air at a place of this part, changed from the daylight of the level: a cave, an evening.
    fn sky(&self, _env: &mut Environment, _at: Vec3, _f: &Keys) {}
    /// Gusts that push her at a place.
    fn gale(_at: Vec3, _time: f32, _f: &Keys) -> Vec3 { Vec3::ZERO }
    /// What moves hair, cloth and leaves there on top of the breeze, also where she stands safely.
    fn gust(at: Vec3, time: f32, f: &Keys) -> Vec3 { Self::gale(at, time, f) }
    /// The gust that she waits for has just died down: a replay runs now.
    #[cfg(test)]
    fn lull(at: Vec3, time: f32, f: &Keys) -> bool { Self::gale(at, time, f) == Vec3::ZERO && Self::gale(at, time - 0.3, f) != Vec3::ZERO }
    /// Whether land or walls stand between an eye and something within `radius` of `center`, so that nobody needs to draw it. Parts
    /// tell their own pieces by `Area::Ward` and `Area::Hall`, ten numbers for each: 0 arrival, 10 street, 20 water, 30 wind, 40 garden,
    /// 50 archive.
    fn hides(_area: Area, _eye: Vec3, _center: Vec3, _radius: f32, _f: &Keys) -> bool { false }
    /// Water, dust and light in the air.
    fn air(&self, _frame: &mut Frame, _f: &Keys) {}
    /// Falls that run only now. `emit` takes them as `terrain::Waterfall` with the model of one strand.
    fn falls(&self, _w: &Self::Works, _time: f32, _f: &Keys, _emit: &mut dyn FnMut(usize, Mat4, terrain::Waterfall)) {}
}

macro_rules! parts {
    ($($name:ident: $part:ty),*) => {
        #[derive(Default, Clone, Debug)]
        pub struct City {
            look: Look,
            $(pub(super) $name: $part,)*
        }
        #[derive(Default)]
        pub struct Wards { $($name: <$part as Part>::Works,)* }
        pub(super) fn build(b: &mut Builder) -> Wards {
            Wards { $($name: raise::<$part>(b, stringify!($name)),)* }
        }
        pub(super) fn camps() -> Vec<Camp> {
            let mut all: Vec<Camp> = [$(<$part as Part>::CAMPS),*].into_iter().flatten().copied().collect();
            all.sort_by_key(|c| c.id);
            all
        }
        #[cfg(test)]
        pub(in crate::world::level) fn locks() -> Vec<(&'static str, Vec3, Vec3, f32)> { [$(<$part as Part>::LOCKS),*].concat() }
        pub(in crate::world::level) fn hides(area: Area, eye: Vec3, center: Vec3, radius: f32, f: &Keys) -> bool {
            false $(|| <$part as Part>::hides(area, eye, center, radius, f))*
        }
        pub(crate) fn gale(at: Vec3, time: f32, f: &Keys) -> Vec3 { Vec3::ZERO $(+ <$part as Part>::gale(at, time, f))* }
        pub(crate) fn gust(at: Vec3, time: f32, f: &Keys) -> Vec3 { Vec3::ZERO $(+ <$part as Part>::gust(at, time, f))* }
        #[cfg(test)]
        pub(crate) fn lull(at: Vec3, time: f32, f: &Keys) -> bool { false $(|| <$part as Part>::lull(at, time, f))* }
        /// The part she is in speaks first. Everywhere else the forum counts the streams.
        pub(crate) fn objective(f: &Keys, camp: u32) -> &'static str {
            None
                $(.or_else(|| <$part as Part>::CAMPS.iter().find(|c| c.id == camp).and_then(|_| <$part as Part>::objective(camp, f))))*
                .or_else(|| archive::Archive::objective(camp, f))
                .unwrap_or("objective.roots")
        }
        impl City {
            pub(crate) fn reset(&mut self, f: &Keys) {
                *self = Self::default();
                $(self.$name.reset(f);)*
            }
            pub(crate) fn ready(&self, d: Device, p: Vec3, f: &Keys) -> bool {
                let Some(key) = d.sets else { return d.ready(f) };
                $(if <$part as Part>::KEYS.contains(&key) { return d.ready(f) && self.$name.ready(key, p, f) })*
                d.ready(f)
            }
            pub(crate) fn operate(&mut self, d: Device, p: Vec3, f: &mut Keys, ev: &mut Vec<Event>) -> bool {
                if !self.ready(d, p, f) { return false }
                let Some(key) = d.sets else {
                    ev.push(Event::RelicTaken);
                    return false;
                };
                let mut a = Act { key, at: p, flags: f, ev, look: &mut self.look };
                $(if <$part as Part>::KEYS.contains(&key) { return self.$name.operate(&mut a) })*
                a.done()
            }
            pub(crate) fn tick(&mut self, time: f32, dt: f32, player: Vec3, f: &mut Keys, ev: &mut Vec<Event>) {
                self.look.hold = (self.look.hold - dt).max(0.);
                let mut now = Now { time, dt, player, flags: f, ev, look: &mut self.look };
                $(self.$name.tick(&mut now);)*
            }
            pub(crate) fn position(&self, m: &Mover) -> Option<Vec3> { None$(.or_else(|| self.$name.ride(m)))* }
            pub(crate) fn lights(&self, all: &mut Vec<PointLight>, f: &Keys) { $(self.$name.lights(all, f);)* }
            pub(crate) fn sky(&self, env: &mut Environment, at: Vec3, f: &Keys) { $(self.$name.sky(env, at, f);)* }
            pub(crate) fn air(&self, frame: &mut Frame, f: &Keys) { $(self.$name.air(frame, f);)* }
        }
        impl Wards {
            fn each(&self, s: &City, t: f32, f: &Keys, put: &mut dyn FnMut(Piece, Vec3, Quat)) { $(s.$name.pose(&self.$name, t, f, put);)* }
            pub(crate) fn bars(&self, s: &City, mut put: impl FnMut(usize, Pole)) { $(s.$name.bars(&self.$name, &mut put);)* }
            pub(crate) fn swell(&self, s: &City, pool: usize) -> f32 { 0. $(+ s.$name.swell(&self.$name, pool))* }
            pub(crate) fn flow(&self, s: &City, t: f32, f: &Keys, mut emit: impl FnMut(usize, Mat4, terrain::Waterfall)) { $(s.$name.falls(&self.$name, t, f, &mut emit);)* }
        }
    };
}
/// Builds one part. In a test `WEIGH=1` prints how many triangles it has put into the level and into its models.
fn raise<P: Part>(b: &mut Builder, _name: &str) -> P::Works {
    #[cfg(test)]
    let before = b.weight();
    let works = P::build(b);
    #[cfg(test)]
    if std::env::var_os("WEIGH").is_some() {
        let now = b.weight();
        println!("{_name:8} {:8} in place {:8} in models", now[0] - before[0], now[1] - before[1]);
    }
    works
}
parts!(arrival: arrival::Arrival, street: street::Street, water: water::Water, wind: wind::Wind, garden: garden::Garden, archive: archive::Archive);

impl Wards {
    pub(crate) fn pose(&self, s: &City, t: f32, f: &Keys, mut put: impl FnMut(usize, Vec3, Quat)) {
        self.each(s, t, f, &mut |piece, p, q| if let Some(m) = piece.model { put(m, p, q) });
    }
    pub(crate) fn collision(&self, s: &City, t: f32, f: &Keys, mut put: impl FnMut(usize, Vec3, Quat)) {
        self.each(s, t, f, &mut |piece, p, q| if let Some(c) = piece.col { put(c, p, q) });
    }
}
impl City {
    pub(crate) fn looking(&self) -> bool { self.look.hold > 0. }
    pub(crate) fn steer(&mut self, i: &Input) -> bool {
        if i.mv.length_squared() > 0.03 || i.look.length_squared() > 1e-4 || i.jump.pressed { self.look.hold = 0. }
        false
    }
    pub(crate) fn view(&self, c: &mut Camera, _reduced: bool) {
        if self.looking() { *c = self.look.camera }
    }
    pub(crate) fn passage(&self) -> Option<Mat4> { None }
}
