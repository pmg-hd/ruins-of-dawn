//! Partial answers are saved as deeds, poses are reconstructed from them.
use super::*;

const JARS: [Flag; 3] = [JarOne, JarTwo, JarThree];
const DARTS: [Flag; 2] = [DartOne, DartTwo];
fn weight(f: &BTreeSet<Flag>) -> usize {
    JARS.iter().enumerate().filter(|(_, j)| f.contains(j)).map(|(k, _)| k + 1).sum()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    Hoist(usize),
    Dial(usize),
    Prop,
    Shutter,
    Rotate,
    Push,
    Brick,
    Jar(usize),
    Reset,
    DrainChain,
    Pin(usize),
    Take,
    Rest,
    Leave,
}
impl Control {
    pub fn prompt(self) -> &'static str {
        match self {
            Self::Dial(i) => ["prompt.inner_moon","prompt.blue_moon","prompt.outer_moon"][i],
            Self::Hoist(_) => "prompt.noon_crane",
            Self::Prop => "prompt.brick",
            Self::Shutter => "prompt.turn_tip",
            Self::Rotate => "prompt.turn_tip",
            Self::Push => "prompt.push_tip",
            Self::Brick => "prompt.brick",
            Self::Jar(k) => ["prompt.jar1", "prompt.jar2", "prompt.jar3"][k],
            Self::Reset => "prompt.clear_pan",
            Self::DrainChain => "prompt.drain",
            Self::Pin(_) => "prompt.test_pin",
            Self::Take => "prompt.oar",
            Self::Rest => "prompt.rest_oar",
            Self::Leave => "prompt.leave_barge",
        }
    }
    pub fn ready(self, f: &BTreeSet<Flag>) -> bool {
        let has = |flag| f.contains(&flag);
        match self {
            Self::Dial(_) => has(Lid) && !has(PyramidWon),
            Self::Hoist(_) => !has(WadiWon),
            Self::Prop => !has(SledFree),
            Self::Shutter => has(Shadow) && !has(RayAligned),
            Self::Rotate | Self::Push => !has(Shadow),
            Self::Brick => !has(Niche),
            Self::Jar(_) | Self::Reset => has(Shadow) && !has(Balance),
            Self::DrainChain => has(Balance) && !has(Drain),
            Self::Pin(k) => has(Drain) && (k != 0 || !has(Lid)),
            Self::Take => has(Lid) && !has(Oar),
            Self::Rest => has(Oar) && !has(OarRested),
            Self::Leave => has(OarRested),
        }
    }
    pub fn use_at(self, s: &mut Scales, f: &mut BTreeSet<Flag>, at: Vec3, ev: &mut Vec<Event>) {
        if !self.ready(f) {
            return;
        }
        let toggle = |f: &mut BTreeSet<Flag>, flag| {
            if !f.remove(&flag) {
                f.insert(flag);
            }
        };
        let mut sound = Sfx::Lever;
        match self {
            Self::Dial(i) => {
                s.show(Shot::Dial);
                if s.dial.spin(i,f) {sound=Sfx::Bell;}
            }
            Self::Hoist(i) => {
                s.show(Shot::Yard);
                sound=if s.hoist.use_post(i) { Sfx::Lever } else { Sfx::BlockPush };
                s.hoist.save(f);
                if s.hoist.solved(){
                    f.insert(WadiWon);
                    sound=Sfx::Bell;
                }
            }
            Self::Prop => { f.insert(SledFree); sound = Sfx::BlockPush; }
            Self::Shutter => { f.insert(RayAligned); }
            Self::Rotate => {
                toggle(f, Turned);
                s.show(Shot::Match);
            }
            Self::Push if f.contains(&Turned) => {
                f.insert(Shadow);
                s.show(Shot::Shadow);
                ev.push(Event::Say("say.noon_shadow"));
            }
            Self::Push => {
                s.show(Shot::Match);
                sound = Sfx::BlockPush;
            }
            Self::Brick => {
                f.insert(Niche);
                sound = Sfx::BlockPush;
            }
            Self::Jar(k) => {
                toggle(f, JARS[k]);
                if weight(f) == 4 {
                    f.insert(Balance);
                    sound = Sfx::Bell;
                    ev.push(Event::Say("say.noon_balance"));
                }
                s.show(Shot::Weigh);
            }
            Self::Reset => {
                for flag in JARS {
                    f.remove(&flag);
                }
                s.show(Shot::Weigh);
            }
            Self::DrainChain => {
                f.insert(Drain);
                s.show(Shot::Rise);
            }
            Self::Pin(k) => {
                if s.tread[k] < 0.45 {
                    return;
                }
                if k == 0 {
                    f.insert(Lid);
                    ev.push(Event::Say("say.noon_lid"));
                    s.show(Shot::Lid);
                    sound = Sfx::Bell;
                } else {
                    if k == 2 {
                        f.insert(SandBank);
                    }
                    s.spill[k] = 2.8;
                    sound = Sfx::BlockPush;
                }
            }
            Self::Take => {
                f.insert(Oar);
                sound = Sfx::Relic;
                ev.push(Event::Say("say.noon_oar"));
                ev.push(Event::Burst(Burst::Heal, at + Y, Y));
            }
            Self::Rest => {
                f.insert(OarRested);
                s.show(Shot::Prow);
            }
            Self::Leave => {
                sound=Sfx::GrappleRelease;
                s.show(Shot::Sail);
                ev.push(Event::Say("say.noon_leave"));
            }
        }
        ev.push(Event::Sfx(sound, at));
        ev.push(Event::Rumble(0.24, 0.14));
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Shot {
    Span(usize),
    Dial,
    Yard,
    Match,
    Shadow,
    Weigh,
    Rise,
    Compare,
    Lid,
    Prow,
    Sail,
}
#[derive(Default, Clone, Debug)]
pub struct Scales {
    hoist: crane::Hoist,
    dial: eclipse::Dial,
    departed: bool,
    spool: [f32; 2],
    pending_span: Option<usize>,
    flood: [f32; 2],
    shot: Option<(Shot, f32)>,
    jars: [f32; 3],
    turn: f32,
    carry: f32,
    tread: [f32; 3],
    raised: f32,
    on_plate: f32,
    spill: [f32; 3],
    dart_hit: [bool; 2],
    impact: [f32; 2],
}
pub fn tread(k: usize) -> Vec3 {
    vec3(68. + 4. * k as f32, 3., 72.)
}
impl Scales {
    pub fn reset(&mut self, f: &BTreeSet<Flag>) {
        *self = Self {
            spool: journey::WEIGHTS.map(|k| f.contains(&k) as u8 as f32),
            flood: [f.contains(&FloodWon) as u8 as f32; 2],
            hoist: crane::Hoist::load(f),
            dial:eclipse::Dial::load(f),
            jars: JARS.map(|flag| f.contains(&flag) as u8 as f32),
            turn: f.contains(&Turned) as u8 as f32,
            raised: f.contains(&Lid) as u8 as f32,
            carry: f.contains(&Shadow) as u8 as f32,
            ..Default::default()
        };
    }
    fn show(&mut self, what: Shot) {
        self.shot = Some((what, 0.));
    }
    fn flight(&self) -> Option<f32> {
        if let Some((Shot::Sail,t))=self.shot {Some(t)} else if self.departed {Some(barque::DURATION)} else {None}
    }
    // The mesh carries her through physics. Applying a second transform
    // in the camera would send her above the sail.
    pub fn wake(&self,f:&mut Frame) {
        if let Some(t)=self.flight(){barque::pollen(f,t);}
    }
    pub fn showing(&self) -> bool {
        self.shot.is_some()
    }
    pub fn steer(&mut self, i: &Input) -> bool {
        // Wait for Kaia to stand on the stone. A runner crossing the
        // edge gets the sound and moving winch without a one-frame cut.
        if let Some(leaf) = self.pending_span {
            if i.look.length() > 0.01 || i.jump.pressed || i.fire.pressed || i.aim.held {
                self.pending_span = None;
            } else if self.shot.is_none() && i.mv.length() <= 0.1 {
                self.pending_span = None;
                self.show(Shot::Span(leaf));
            }
        }
        if let Some((kind, t)) = self.shot {
            if kind == Shot::Sail {
                if i.interact.pressed && t > 0.65 {
                    self.shot = Some((kind, barque::DURATION));
                }
                return true;
            }
            if i.mv.length() > 0.1 || i.look.length() > 0.01 || i.jump.pressed || i.fire.pressed || i.aim.held || t > 0.3 && i.interact.pressed {
                self.shot = None;
            }
        }
        false
    }
    pub fn view(&self, cam: &mut Camera, still: bool) {
        let Some((kind, t)) = self.shot else { return };
        let d = if still { 0. } else { t };
        let (eye, at, fov) = match kind {
            Shot::Span(i) => {
                let span = journey::BRIDGE + X * (6.5 + i as f32 * 13.);
                (vec3(9.25,27.74,163.), span - Y * (2.37 - d.min(1.65)), 1.24)
            }
            Shot::Dial => (vec3(103.5,37.42,151.7),vec3(103.5,39.25,168.),0.89),
            Shot::Yard => (vec3(-69., 2.97, -13.2), vec3(-69., 1.46, -28.), 0.88),
            Shot::Match => (vec3(39., 11., 72.), vec3(40., 9.6, 77.), 0.85),
            Shot::Shadow if t < 1.4 => (vec3(37., 13., 69.), vec3(39. + d, 10., 77.), 0.92),
            Shot::Shadow => (vec3(6.4, 5.67, 32.1), vec3(6.35, 0., 34.95), 1.23),
            Shot::Weigh => (vec3(33.7, 4.6, 29.), vec3(36., 3.15, 39.), 0.82),
            Shot::Rise => (vec3(77.66, 5.48, 38.3), vec3(73., -0.17, 43.47), 0.98),
            Shot::Compare => (vec3(72., 6.43, 66.), vec3(72., 5.76, 74.), 0.91),
            Shot::Lid => (vec3(72., 6., 68.), vec3(68., 5., 78.), 0.84),
            Shot::Prow => (vec3(67.3, 7., 96.), vec3(72., 6., 98.), 0.89),
            Shot::Sail => barque::view(t,still),
        };
        (cam.eye, cam.target, cam.fov_y) = (eye, at, fov);
    }
    fn load(&self) -> f32 {
        self.jars[0] + 2. * self.jars[1] + 3. * self.jars[2]
    }
}

fn dart(k: usize, t: f32) -> f32 {
    ((t + k as f32 * 0.92) / 2.35).fract() * 34. - 9.
}
pub fn slit(k: usize) -> f32 {
    62. + 6. * k as f32
}
fn ray(k: usize, x: f32) -> Vec3 {
    vec3(-x, 3.82, slit(k))
}

impl World {
    pub(crate) fn weigh(&mut self, dt: f32, p: Vec3, ev: &mut Vec<Event>) {
        let (s, f, t) = (&mut self.state.scales, &mut self.state.flags, self.state.time);
        s.hoist.tick(dt);
        s.dial.advance(dt);
        let chase = |v: &mut f32, on: bool, speed: f32| {
            *v = (*v + if on { dt * speed } else { -dt * speed }).clamp(0., 1.);
        };
        if let Some((kind, elapsed)) = &mut s.shot {
            *elapsed += dt;
            let duration = match kind {
                Shot::Sail => {
                    for (at,sound) in [(0.82,Sfx::Rustle),(2.16,Sfx::Lever),(3.82,Sfx::Bell),(5.32,Sfx::Flutter),(7.46,Sfx::Flutter)] {
                        if *elapsed>=at && *elapsed-dt<at {
                            ev.push(Event::Sfx(sound,barque::transform(*elapsed).0));
                        }
                    }
                    barque::DURATION
                },
                Shot::Shadow => 4.2,
                Shot::Weigh => 1.65,
                _ => 2.25,
            };
            if *elapsed >= duration {
                if *kind == Shot::Sail {
                    s.departed=true;
                    ev.push(Event::RelicTaken);
                }
                s.shot = None;
            }
        }
        let pans = ballast::loads(p, &self.blocks, f, ev);
        for (arm, down) in s.flood.iter_mut().zip(pans) {
            if down && *arm == 0. { ev.push(Event::Sfx(Sfx::PlateDown,p)); }
            chase(arm, down, 1.72);
        }
        for &(at, flag) in &journey::TREADLES {
            if (p-at).abs().cmple(vec3(1.34,0.26,1.3)).all() && f.insert(flag) {
                if let Some(i) = journey::WEIGHTS.iter().position(|k| *k == flag) {
                    s.pending_span = Some(i);
                }
                ev.push(Event::Sfx(Sfx::BlockPush, at));
                ev.push(Event::Burst(Burst::Dust, at, Y));
            }
        }
        if let Some(i) = s.pending_span {
            let distance = (p - journey::PADS[i]).abs();
            if distance.max_element() > 1.44 || distance.y > 0.33 {
                s.pending_span = None;
            }
        }
        if p.z > 9. && f.insert(SandStep) {
            ev.push(Event::Burst(Burst::Dust, vec3(2., 1.5, 13.), -Y));
            ev.push(Event::Sfx(Sfx::BlockPush, p));
        }
        for (i,key) in journey::WEIGHTS.iter().enumerate() {
            chase(&mut s.spool[i],f.contains(key),1./1.65);
        }
        chase(&mut s.turn, f.contains(&Turned), 1.1);
        chase(&mut s.raised, f.contains(&Lid), 0.68);
        chase(&mut s.carry, f.contains(&Shadow), 0.71);
        let mut testing = false;
        for (k, jar) in JARS.iter().enumerate() {
            chase(&mut s.jars[k], f.contains(jar), 1.35);
            let down = (p - tread(k)).abs().cmple(vec3(1.09, 0.3, 1.35)).all();
            testing |= down && !f.contains(&Lid);
            if down && s.tread[k] == 0. {
                ev.push(Event::Sfx(Sfx::Lever, p));
            }
            chase(&mut s.tread[k], down, if down { 3. } else { 0.75 });
            if s.spill[k] > 0. {
                s.spill[k] -= dt;
                if (s.spill[k] * 10.).fract() < dt * 10. {
                    ev.push(Event::Burst(Burst::Dust, tread(k) + Z * 3. + Y * 1.4, -Y * 3.));
                }
            }
        }
        // When she pauses on a treadle, compare all three against the lintel.
        // Do not take the view back after the player has turned away.
        if testing {
            let delay = 0.52;
            if s.on_plate < delay {
                if self.guest.vel.length_squared() < 0.04 {
                    s.on_plate += dt;
                    if s.shot.is_none() && s.on_plate >= delay {
                        s.show(Shot::Compare);
                    }
                } else {
                    s.on_plate = 0.;
                }
            }
        } else {
            s.on_plate = 0.;
        }
        for (k, flag) in DARTS.into_iter().enumerate() {
            let b = &self.blocks[k];
            if !f.contains(&flag) && (b.pos.x + 2.5).abs() < 0.22 {
                f.insert(flag);
                ev.push(Event::Sfx(Sfx::Lever, b.pos));
            }
            if f.contains(&flag) {
                continue;
            }
            let x = dart(k, t);
            if x < -8.5 {
                s.dart_hit[k] = false;
            }
            if !(54.0..76.).contains(&p.z) || p.x.abs() > 12. {
                continue;
            }
            let at = ray(k, x);
            if x < -8.6 && dart(k, t - dt) > x {
                ev.push(Event::Sfx(Sfx::Spikes, at));
            }
            s.impact[k] = b.pos.x + b.half.x;
            if at.x < s.impact[k] {
                if at.x > s.impact[k] - 15. * dt {
                    ev.push(Event::Burst(Burst::Dust, at, X));
                }
                continue;
            }
            if !s.dart_hit[k] && (at - p - Y * 0.82).abs().cmple(vec3(0.4, 0.77, 0.32)).all() {
                ev.push(Event::HurtPlayer { amount: 0.09, from: at + X, melee: None });
                s.dart_hit[k] = true;
            }
        }
        self.objective = if f.contains(&OarRested) {
            "objective.sailcloth"
        } else if f.contains(&Oar) {
            "objective.prow"
        } else if f.contains(&Lid) && !f.contains(&PyramidWon) {
            if p.y>=31. && p.x<121. { "objective.eclipse" } else { "objective.pyramid" }
        } else if f.contains(&Lid) {
            "objective.oar"
        } else if f.contains(&Drain) && !f.contains(&FloodWon) {
            "objective.cistern"
        } else if f.contains(&Drain) {
            "objective.lid"
        } else if f.contains(&Balance) {
            "objective.drain"
        } else if f.contains(&Shadow) {
            "objective.weigh"
        } else if !f.contains(&SledFree) {
            "objective.noon_sled"
        } else if !f.contains(&WadiWon) && p.x < -36. && p.z < -5. {
            "objective.noon_silhouette"
        } else if !f.contains(&WadiWon) {
            "objective.wadi"
        } else if !f.contains(&SphinxWon) {
            "objective.noon_paws"
        } else if !f.contains(&DartTwo) {
            "objective.noon_darts"
        } else if f.contains(&LotusWon) && p.z > 143. && p.x < 16. && !journey::WEIGHTS.iter().all(|k|f.contains(k)) {
            "objective.lilies"
        } else if f.contains(&DartTwo) && !f.contains(&ZenithWon) {
            "objective.lotus"
        } else {
            "objective.needle"
        };
    }
}

#[derive(Clone, Copy)]
pub enum Motion {
    Course(usize),
    Orbit(usize),
    Barge,
    Wing(usize),
    Hand(usize),
    Ram(usize),
    Spool(usize),
    Plummet(usize),
    Fish(usize, bool),
    Cap(usize),
    Shade,
    Pan,
    Beam,
    Jar(usize),
    Vent,
    Grille,
    Lid(usize),
    Pedal(usize),
    Dart(usize),
    Oar,
    Sand(usize),
    Ripple(usize),
}
pub struct Figure {
    pub model: usize,
    pub origin: Vec3,
    pub motion: Motion,
    pub col: Option<usize>,
}
impl Figure {
    pub fn collider(&self, s: &Scales, flags: &BTreeSet<Flag>, time: f32) -> Option<(usize, Vec3, Quat)> {
        let col = self.col?;
        let (at, rot) = self.pose(s, flags, time)?;
        let offset = if matches!(self.motion, Motion::Cap(_)) { Y * 0.835 } else { Vec3::ZERO };
        Some((col, at + offset, rot))
    }
    pub fn pose(&self, s: &Scales, flags: &BTreeSet<Flag>, time: f32) -> Option<(Vec3, Quat)> {
        let mut at = self.origin;
        let mut rot = Quat::IDENTITY;
        let tilt = (s.load() - 4.) * 0.16;
        match self.motion {
            Motion::Fish(i,tail) => {let (p,q)=floodplain::swim(i,time,tail); at+=p;rot=q;}
            Motion::Plummet(i) => at += Y * (s.flood[i] * 3.22),
            Motion::Spool(i) => rot=Quat::from_rotation_x(PI * 1.5 * s.spool[i]),
            Motion::Ram(k) => at += s.hoist.ram(k),
            Motion::Barge => return Some(barque::transform(s.flight().unwrap_or(0.))),
            Motion::Wing(i) => return Some(barque::rib(s.flight().unwrap_or(0.),i)),
            Motion::Orbit(i) => rot=s.dial.pose(i),
            Motion::Hand(i) => rot=s.dial.handle(i),
            Motion::Course(k) => at += s.hoist.offset(k),
            Motion::Cap(_) => {
                at.x += s.carry * 3.;
                rot = Quat::from_rotation_y((1. - s.turn) * PI);
            }
            Motion::Shade => {
                let a = match s.shot {
                    Some((Shot::Shadow, t)) => ((t - 1.4) / 1.35).clamp(0., 1.),
                    _ => s.carry,
                };
                if a <= 0. {
                    return None;
                }
                rot = Quat::from_rotation_y(0.48 * (1. - a));
            }
            Motion::Pan => at.y -= tilt,
            Motion::Beam => rot = Quat::from_rotation_x(-tilt / 2.6),
            Motion::Jar(k) => {
                let a = s.jars[k];
                at.z += a * 3.;
                at.y += a * (0.19 - tilt) + a * (1. - a) * 4.8;
            }
            Motion::Vent => at.y += (-tilt).max(0.) * 2.,
            Motion::Grille => at.x += tilt.max(0.) * 3.,
            Motion::Lid(k) => {
                let lift = if k == 0 { s.raised } else { 0. };
                at.y += 5.5 * lift + (1. - lift) * s.tread[k] * [2.8, 1.45, 0.62][k];
            }
            Motion::Pedal(k) => at.y -= 0.074 * s.tread[k],
            Motion::Dart(k) => {
                if flags.contains(&DARTS[k]) {
                    return None;
                }
                at = ray(k, dart(k, time));
                if at.x < s.impact[k] {
                    return None;
                }
            }
            Motion::Oar => {
                if flags.contains(&OarRested) {
                    at = vec3(72., 6.1, 98.);
                    rot = Quat::from_rotation_z(PI * 0.5);
                } else if flags.contains(&Oar) {
                    return None;
                }
            }
            Motion::Sand(k) => {
                if s.spill[k] <= 0. {
                    return None;
                }
                at.y += (time * 4.).fract() * 0.3;
            }
            Motion::Ripple(k) => {
                if !flags.contains(&Shadow) {
                    return None;
                }
                at.y += 0.045 * (time * 4. + k as f32).sin();
            }
        }
        Some((at, rot))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{level, physics::Physics};

    fn press(w: &mut World, c: Control) -> Vec<Event> {
        let id = w.usables.iter().find(|u| u.kind == UseKind::Tomb(c)).unwrap().id;
        let mut ev = vec![];
        w.use_item(id, &mut ev);
        ev
    }

    #[test]
    fn loading_with_a_pending_move_keeps_both_the_puzzle_and_its_gate(){
        let mut ph=Physics::new();
        let mut w=World::from_level(level::build(Chapter::Necropolis),&mut ph);
        let yard=vec3(-48.,-3.,-17.);
        w.restore_deeds(8,&[SledFree,SandStep],&mut ph);
        for (i,k) in [0,2,0,2,1,2,1,0,2,1,0,1,2,0,2].into_iter().enumerate(){
            press(&mut w,Control::Hoist(k));
            w.restore_deeds(8,&w.deeds(),&mut ph);
            for _ in 0..3 {w.update(1./60.,&mut ph,yard,0,&mut vec![]);}
            assert_eq!(w.achieved(WadiWon),i==14);
        }
        w.restore_deeds(15,&[Lid,TerraceWon],&mut ph);
        let summit=vec3(111.,32.,152.);
        for (i,k) in [2,2,2,2,1,1,0].into_iter().enumerate(){
            press(&mut w,Control::Dial(k));
            w.restore_deeds(15,&w.deeds(),&mut ph);
            for _ in 0..3 {w.update(1./60.,&mut ph,summit,0,&mut vec![]);}
            assert_eq!(w.achieved(PyramidWon),i==6);
        }
        assert!(!w.achieved(Oar));
    }

    #[test]
    fn the_scribe_shutter_needs_a_shadow_and_stays_open() {
        let mut ph = Physics::new();
        let mut w = World::from_level(level::build(Chapter::Necropolis), &mut ph);
        w.restore_deeds(1, &[], &mut ph);
        assert!(press(&mut w, Control::Shutter).is_empty());
        press(&mut w, Control::Prop);
        w.restore_deeds(1, &[SledFree, Shadow], &mut ph);
        press(&mut w, Control::Shutter);
        w.restore_deeds(1, &w.deeds(), &mut ph);
        assert!(w.achieved(SledFree) && w.achieved(RayAligned));
    }

    #[test]
    fn lotus_halves_can_be_latched_in_either_order_across_a_save() {
        let mut ph = Physics::new();
        let mut w = World::from_level(level::build(Chapter::Necropolis), &mut ph);
        for first in [0,1] {
            w.restore_deeds(3, &[DartOne,DartTwo,LotusWon], &mut ph);
            for k in [first, 1-first] {
                w.update(1./60., &mut ph, journey::PADS[k], 0, &mut vec![]);
                w.restore_deeds(3, &w.deeds(), &mut ph);
                ph.step(1./60.);
                for (i,dx) in [6.5,19.5].into_iter().enumerate() {
                    let h = ph.ray(journey::BRIDGE+X*dx+Y, -Y, 6.).unwrap();
                    let raised = k != first || i == first;
                    assert_eq!(w.achieved(journey::WEIGHTS[i]),raised);
                    assert_eq!(h.point.y>journey::BRIDGE.y-0.1,raised);
                }
            }
        }
    }

    #[test]
    fn feet_land_on_the_moving_stone_and_not_on_the_air_below_it() {
        let mut ph = Physics::new();
        let mut w = World::from_level(level::build(Chapter::Necropolis), &mut ph);
        for k in 0..3 {
            w.restore_deeds(6, &[Shadow, Balance, Drain], &mut ph);
            let mut rider = tread(k) + Z * 3.3 + Y * (2.86 + k as f32 * 0.23);
            ph.step(1. / 60.);
            for frame in 0..32 {
                w.update(1. / 60., &mut ph, tread(k), 0, &mut vec![]);
                ph.step(1. / 60.);
                let depression = ((frame + 1) as f32 / 20.).min(1.);
                let pedal = tread(k) + Y * (0.178 - depression * 0.074);
                let lid = tread(k) + Z * 3.3 + Y * (2.86 + k as f32 * 0.23 + depression * [2.8, 1.45, 0.62][k]);
                let ride = ph.move_capsule(rider, crate::player::RADIUS, crate::player::HEIGHT, Vec3::ZERO, true);
                assert!(ride.grounded && (ride.pos.y - lid.y).abs() < 0.05, "{k} {frame} {ride:?}");
                rider = ride.pos;
                for top in [pedal, lid] {
                    let stone = ph.ray(top + Y, -Y, 1.2).unwrap();
                    assert!((stone.point.y - top.y).abs() < 0.01, "{k} {frame} {top:?} {stone:?}");
                    let feet = ph.move_capsule(top + Y * 0.45, 0.3, 1.7, -Y, false);
                    assert!(feet.grounded && (feet.pos.y - top.y).abs() < 0.05);
                }
            }
        }
    }

    #[test]
    fn every_load_survives_restoring_and_removing_a_jar() {
        let mut ph = Physics::new();
        let mut w = World::from_level(level::build(Chapter::Necropolis), &mut ph);
        let saved = [Shadow, Turned, DartOne, DartTwo];
        for a in 0..3 {
            for b in 0..3 {
                w.restore_deeds(4, &saved, &mut ph);
                for k in [a, b] {
                    let ev = press(&mut w, Control::Jar(k));
                    assert!(ev.iter().any(|e| matches!(e, Event::Progress(4))));
                }
                let value = if a == b { 0 } else { a + b + 2 };
                let deeds = w.deeds();
                w.renew();
                w.restore_deeds(4, &deeds, &mut ph);
                assert_eq!(w.state.scales.load(), value as f32);
                assert_eq!(w.achieved(Balance), value == 4);
                if value == 4 {
                    assert!(press(&mut w, Control::Reset).is_empty());
                    continue;
                }
                let ev = press(&mut w, Control::Jar(a));
                assert!(ev.iter().any(|e| matches!(e, Event::Progress(4))));
                w.restore(4, &mut ph);
                assert_eq!(w.state.scales.load(), (b + 1) as f32);
                press(&mut w, Control::Reset);
                w.restore(4, &mut ph);
                assert_eq!(w.state.scales.load(), 0.);
                assert!(!w.achieved(Balance));
            }
        }
    }

    #[test]
    fn lid_never_locks_out_the_sand_bank_and_an_oar_is_not_a_clear() {
        let mut ph = Physics::new();
        let mut w = World::from_level(level::build(Chapter::Necropolis), &mut ph);
        for k in [0, 1, 2, 3, 4, 5, 6, 7] {
            w.restore_deeds(k, &[], &mut ph);
            for c in [Control::DrainChain, Control::Jar(0), Control::Pin(0), Control::Take, Control::Rest, Control::Leave] {
                assert!(press(&mut w, c).is_empty());
            }
        }
        w.restore_deeds(6, &[Shadow, JarOne, JarThree, Balance, Drain], &mut ph);
        press(&mut w, Control::Pin(0));
        assert!(!w.achieved(Lid));
        w.guest.vel = X;
        for _ in 0..60 {
            w.update(1. / 60., &mut ph, tread(1), 0, &mut vec![]);
        }
        assert!(!w.state.scales.showing());
        w.guest.vel = Vec3::ZERO;
        for _ in 0..48 {
            w.update(1. / 60., &mut ph, tread(1), 0, &mut vec![]);
        }
        assert!(matches!(w.state.scales.shot, Some((Shot::Compare, _))));
        w.state.scales.steer(&Input { look: Vec2::X, ..Default::default() });
        for _ in 0..60 {
            w.update(1. / 60., &mut ph, tread(1), 0, &mut vec![]);
        }
        assert!(!w.state.scales.showing());
        for k in [0, 2] {
            for _ in 0..60 {
                w.update(1. / 60., &mut ph, tread(k), 0, &mut vec![]);
            }
            press(&mut w, Control::Pin(k));
            w.restore(6, &mut ph);
        }
        assert!(w.achieved(Lid) && w.achieved(SandBank) && w.state.scales.load() == 4.);
        assert!(!press(&mut w, Control::Take).iter().any(|e| matches!(e, Event::RelicTaken)));
        assert!(press(&mut w, Control::Leave).is_empty());
        press(&mut w, Control::Rest);
        w.restore_deeds(7, &w.deeds(), &mut ph);
        assert!(w.achieved(Oar) && w.achieved(OarRested));
        assert!(press(&mut w, Control::Take).is_empty());
        let mut ev = press(&mut w, Control::Leave);
        for _ in 0..790 {
            w.update(1. / 60., &mut ph, vec3(72., 7., 119.), 0, &mut ev);
        }
        assert_eq!(ev.iter().filter(|e| matches!(e, Event::RelicTaken)).count(), 1);
    }
}
