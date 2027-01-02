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
    /// Shows what has just been set going from afar, not by a control.
    pub look: &'a mut Look,
}

/// One part of the city. What it leaves out behaves like a plain lever.
pub(super) trait Part: Default + Clone + std::fmt::Debug {
    /// Models and colliders that it moves.
    type Works: Default;
    const GROUND: Quarter;
    /// Controls that `operate` of this part answers.
    const KEYS: &'static [Flag];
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
    /// How much higher than it was built one of the pools of this part stands now. `pool` counts through `Level::pools`.
    fn swell(&self, _w: &Self::Works, _pool: usize) -> f32 { 0. }
    /// What she should do next here, if anything.
    fn objective(_f: &Keys) -> Option<&'static str> { None }
    fn lights(&self, _all: &mut Vec<PointLight>, _f: &Keys) {}
    /// The hour and the weather at the place where she stands. The world blends over to it slowly.
    fn sky(&self, _env: &mut Environment, _player: Vec3, _f: &Keys) {}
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
            Wards { $($name: <$part as Part>::build(b),)* }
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
            pub(crate) fn sky(&self, env: &mut Environment, p: Vec3, f: &Keys) { $(self.$name.sky(env, p, f);)* }
            pub(crate) fn air(&self, frame: &mut Frame, f: &Keys) { $(self.$name.air(frame, f);)* }
        }
        impl Wards {
            fn each(&self, s: &City, t: f32, f: &Keys, put: &mut dyn FnMut(Piece, Vec3, Quat)) { $(s.$name.pose(&self.$name, t, f, put);)* }
            /// How far the water of a pool has risen over the height it was built at.
            pub(crate) fn swell(&self, s: &City, pool: usize) -> f32 { 0.$( + s.$name.swell(&self.$name, pool))* }
            pub(crate) fn flow(&self, s: &City, t: f32, f: &Keys, mut emit: impl FnMut(usize, Mat4, terrain::Waterfall)) { $(s.$name.falls(&self.$name, t, f, &mut emit);)* }
        }
    };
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
/// The quarter she is in speaks first. Everywhere else the forum counts the streams.
pub(crate) fn objective(f: &Keys, cp: u32) -> &'static str {
    match cp {
        0 => Some("objective.roots_descend"),
        14 => arrival::Arrival::objective(f),
        2..=4 => water::Water::objective(f),
        5..=7 | 15 => wind::Wind::objective(f),
        8 | 9 => garden::Garden::objective(f),
        _ => None,
    }
    .or_else(|| archive::Archive::objective(f))
    .unwrap_or("objective.roots")
}
