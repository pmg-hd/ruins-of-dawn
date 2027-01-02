//! Level: geometry, collision, ledges, interactive objects and environment.
pub mod breakables;
mod dangle;
pub mod exposure;
mod fauna;
pub mod kit;
pub mod level;
pub mod loose;
pub mod marks;
pub mod physics;
mod puzzles;
pub mod terrain;
mod water;
pub mod weather;
use crate::{chapter::Chapter, gpu::Gpu, render::Renderer, types::*};
use level::build::{Flag, Level, Shape};
use physics::{ColId, Physics};

/// Grabbable edge from `a` to `b`. `normal` points out of the wall, towards whoever hangs.
#[derive(Clone, Copy, Debug)]
pub struct Ledge {
    pub a: Vec3,
    pub b: Vec3,
    pub normal: Vec3,
    /// She can climb on top.
    pub top: bool,
    /// She slips when grabbing it and the player must react.
    pub slippery: bool,
    pub col: Option<ColId>,
}
/// Climbable surface (vines): centre, half width along `right`, half height.
#[derive(Clone, Copy, Debug)]
pub struct ClimbWall {
    pub center: Vec3,
    pub normal: Vec3,
    pub half_w: f32,
    pub half_h: f32,
    pub top_exit: bool,
}
#[derive(Clone, Copy, Debug)]
pub struct GrapplePoint {
    pub pos: Vec3,
    pub rope: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct Pole {
    pub a: Vec3,
    pub b: Vec3,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UseKind {
    Lever,
    Chest,
    Shrine,
    /// Optional, repeatable translation of an inscription in the scene.
    Inscription(&'static str),
    Port(level::harbour::Control),
    Tomb(level::necropolis::Control),
    Device(level::heights::Device),
    Relic,
    /// Taken along, to be planted where the relic of the chapter belongs.
    Seed,
}
#[derive(Clone, Copy, Debug)]
pub struct Usable {
    pub id: u32,
    pub kind: UseKind,
    pub pos: Vec3,
    pub facing: Vec3,
    pub enabled: bool,
}
/// Pushable block resting on the floor. `pos` is its centre.
#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub id: u32,
    pub pos: Vec3,
    pub half: Vec3,
    pub col: ColId,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpawnKind {
    Sentinel,
    Archer,
    Brute,
    Colossus,
    /// Clockwork bird of the observatory.
    Simurgh,
    /// Smugglers of the harbour: club, pistol, and their captain with both sabre and pistol.
    Thug,
    Gunner,
    Captain,
    /// Guard dog.
    Hound,
    /// Stone cub of the jaguar: comes in groups and leaps at her flanks.
    Cub,
    /// Painted guardian of the buried city, with club, round shield and the mask of a jaguar or an eagle.
    Warrior,
    /// Lean and quick, with a blade in each hand: circles, jumps out of the line of fire and comes in from behind.
    Stalker,
    /// As big as a dog. Hangs from the roof in plain sight until its zone calls it, or until somebody shoots at it.
    Spider,
    /// The Jaguar of the Well. Its arena is `Level::boss`, the pillars that it can bring down `Level::pillars`.
    Jaguar,
}
#[derive(Clone, Copy, Debug)]
pub struct Spawn {
    pub kind: SpawnKind,
    pub pos: Vec3,
    pub yaw: f32,
    /// Activated by `Event::Trigger(zone)`.
    pub zone: u32,
}
/// Duty of a guardian that is on its feet before any fight. The others wait as a heap of stones for their ambush.
#[derive(Clone, Copy, Debug)]
pub enum Watch {
    /// Walks to and fro between two places.
    Round(Vec3, Vec3),
    /// Stays where it is and looks towards one place and then the other.
    Post(Vec3, Vec3),
}
#[derive(Clone, Copy, Debug)]
pub struct Checkpoint {
    pub id: u32,
    pub pos: Vec3,
    pub yaw: f32,
}
/// Optional fixed framing inside a zone.
#[derive(Clone, Copy, Debug)]
pub struct CameraHint {
    pub min: Vec3,
    pub max: Vec3,
    pub dir: Vec3,
    pub dist: f32,
    pub fov: f32,
}

#[derive(Default)]
pub struct World {
    pub ledges: Vec<Ledge>,
    pub walls: Vec<ClimbWall>,
    pub grapples: Vec<GrapplePoint>,
    pub poles: Vec<Pole>,
    pub usables: Vec<Usable>,
    pub blocks: Vec<Block>,
    pub spawns: Vec<Spawn>,
    /// Index in `spawns` and duty of the guardians on watch.
    pub watches: Vec<(usize, Watch)>,
    pub checkpoints: Vec<Checkpoint>,
    pub camera_hints: Vec<CameraHint>,
    pub env: Environment,
    pub wind: Vec3,
    /// Wind strong enough to push her, metres per second. Only some places have it.
    pub gale: Vec3,
    pub weather: weather::Weather,
    /// What the weather does to her where she stands.
    pub exposure: exposure::Exposure,
    sunlit: exposure::Sunlit,
    /// Her flashlight while it is on.
    pub torch: Option<Torch>,
    /// i18n key.
    pub objective: &'static str,
    pub boss_center: Vec3,
    pub boss_radius: f32,
    /// Feet of the pillars that the boss can bring down. Their stone stands as long as `set_rubble` does not say otherwise.
    pub pillars: Vec<Vec3>,
    pillar_cols: Vec<ColId>,
    /// Kaia, as of this step.
    pub guest: Presence,
    /// Everybody else who walks into things.
    pub crowd: Vec<loose::Walker>,
    pub(crate) home: level::home::Visit,
    level: Level,
    slopes: Vec<ColId>,
    cols: Vec<ColId>,
    state: puzzles::State,
    scene: level::scene::Scene,
    fauna: fauna::Fauna,
    cover: level::cover::Cover,
    wreck: breakables::Wreck,
    dangle: dangle::Dangle,
    tumble: loose::Tumble,
    water: water::Water,
}

fn closest(places: impl Iterator<Item = Vec3>, to: Vec3) -> Option<Vec3> {
    places.min_by(|a, b| a.distance_squared(to).total_cmp(&b.distance_squared(to)))
}

impl World {
    pub fn new(gpu: &Gpu, r: &mut Renderer, ph: &mut Physics, chapter: Chapter) -> Self {
        Self::with_level(gpu, r, ph, level::build(chapter))
    }
    pub fn with_level(gpu: &Gpu, r: &mut Renderer, ph: &mut Physics, level: Level) -> Self {
        // Uploading takes the lawns out of the level, and the animals choose their homes among the flowers.
        let mut w = Self::from_level(level, ph);
        w.scene = level::scene::Scene::upload(gpu, r, &mut w.level);
        w.fauna.upload(gpu, r);
        w.tumble.allow(r.loose());
        w
    }

    /// Brings the scenery to the detail the renderer asks for. Takes as long as loading the meshes, and nothing if they have it already.
    pub fn refit(&mut self, gpu: &Gpu, r: &mut Renderer) {
        self.tumble.allow(r.loose());
        self.scene.refit(gpu, r, self.level.chapter);
    }

    /// World without graphics, enough for the simulation and the tests.
    pub fn from_level(level: Level, ph: &mut Physics) -> Self {
        let cols: Vec<ColId> = level
            .colliders
            .iter()
            .map(|c| match &c.shape {
                Shape::Box { center, half, rot } => ph.add_box(*center, *half, *rot, c.surface),
                Shape::Mesh { verts, idx } => ph.add_mesh(verts, idx, c.surface),
            })
            .collect();
        // The streams of the garden run between the patrols. Nobody there can swim but her.
        if level.chapter == Chapter::Canopy {
            ph.lakes = level.pools.iter().map(|l| (l.lo, l.hi)).collect();
        }
        let real = |l: &Ledge| Ledge { col: l.col.map(|c| cols[c.0 as usize]), ..*l };
        let block = |(k, d): (usize, &level::build::BlockDef)| Block { id: k as u32, pos: d.home, half: d.half, col: cols[d.col] };
        let mut w = Self {
            slopes: level.slopes.iter().map(|k| cols[*k]).collect(),
            ledges: level.ledges.iter().map(real).collect(),
            walls: level.walls.clone(),
            grapples: level.grapples.clone(),
            poles: level.poles.clone(),
            usables: level.usables.clone(),
            blocks: level.blocks.iter().enumerate().map(block).collect(),
            spawns: level.spawns.clone(),
            watches: level.watches.clone(),
            checkpoints: level.checkpoints.clone(),
            camera_hints: level.camera_hints.clone(),
            boss_center: level.boss.0,
            boss_radius: level.boss.1,
            pillar_cols: level.pillars.iter().map(|at| {
                crate::enemies::pillar::foot(*at, ph);
                crate::enemies::pillar::solid(*at, ph)
            }).collect(),
            pillars: level.pillars.clone(),
            state: puzzles::State::new(&level),
            water: water::Water::new(&level),
            fauna: fauna::Fauna::new(&level, ph),
            wreck: breakables::Wreck::new(&level),
            dangle: dangle::Dangle::new(&level),
            tumble: loose::Tumble::new(&level),
            level,
            cols,
            ..Default::default()
        };
        w.rewind(0, ph);
        w
    }

    /// Moves doors and platforms, detects zones, plates, gems and falls; reacts to `events` and appends its own.
    pub fn update(&mut self, dt: f32, ph: &mut Physics, player: Vec3, enemies_alive: usize, events: &mut Vec<Event>) {
        self.tick(dt, ph, player, enemies_alive, events);
        if let Some(house) = self.level.house.as_deref() {
            self.home.tick(dt, house, ph, &self.cols);
        }
        self.cover.update(dt, &self.guest, &self.level.thickets, events);
        let breeze = fauna::Breeze { wind: self.weather.air.wind, way: self.weather.air.drift };
        self.fauna.update(dt, &self.guest, breeze, ph, events);
        self.dangle.update(dt, &self.level, &self.guest, &self.weather.air, ph, events);
        self.wreck.update(dt, &self.level, self.guest.pos, ph, events);
        self.tumble(ph, events);
    }
    /// A step of the loose things.
    fn tumble(&mut self, ph: &Physics, events: &mut Vec<Event>) {
        if self.level.loose.is_empty() {
            return;
        }
        let mut tumble = std::mem::take(&mut self.tumble);
        let depth = self.kill_y(self.guest.pos);
        let water = |p: Vec3| self.swim_surface(p).or_else(|| self.water.surface(p, &self.state));
        tumble.update(&self.level, &self.guest, &self.crowd, depth, water, ph, events);
        tumble.breaks(&self.level, &mut self.wreck, self.guest.pos, events);
        self.tumble = tumble;
    }
    /// Lets this step's shots, kicks and blasts throw the loose things about. Returns what fell out of those that broke.
    pub fn stir(&mut self, rush: breakables::Rush, strike: impl Fn(Vec3, f32) -> Option<Vec3>, shots: &[loose::Flight], events: &mut Vec<Event>) -> Vec<(Pickup, Vec3)> {
        let loot = self.tumble.stir(&self.level, rush, strike, shots, events);
        self.tumble.breaks(&self.level, &mut self.wreck, rush.feet, events);
        loot
    }
    /// Where a look from `eye` meets something loose, from `skip` metres on.
    pub fn loose_sight(&self, eye: Vec3, way: Vec3, skip: f32) -> Option<Vec3> {
        self.tumble.sight(eye, way, skip, 45.0)
    }
    /// Guardians that something has just flown into.
    pub fn bumps(&self) -> &[loose::Bump] {
        self.tumble.bumps()
    }
    /// Lets the animals notice what made noise in this step, and the tall grass open where others rustle.
    pub fn hear(&mut self, events: &[Event]) {
        self.cover.hear(events, self.guest.pos);
        self.fauna.hear(events);
    }
    /// Keeps the stone of the pillars in step with the fight: one bit for each that fell. Every step, so that a new attempt finds them whole.
    pub fn set_rubble(&self, fallen: u32, ph: &mut Physics) {
        for (k, col) in self.pillar_cols.iter().enumerate() {
            ph.set_enabled(*col, fallen >> k & 1 == 0);
        }
    }
    /// Breaks the pots and crates that something has hit in this step. Returns what was in them.
    pub fn smash(&mut self, rush: breakables::Rush, strike: impl Fn(Vec3, f32) -> Option<Vec3>, ph: &mut Physics, events: &mut Vec<Event>) -> Vec<(Pickup, Vec3)> {
        self.beat_marks(rush, &strike, events);
        self.wreck.smash(&self.level, &self.cols, &self.dangle, rush, strike, ph, events)
    }
    /// What can be shot to pieces around a place, with its radius.
    pub fn breakables_near(&self, p: Vec3, reach: f32) -> Vec<(Vec3, f32)> {
        self.wreck.around(&self.level, p, reach)
    }
    pub fn use_item(&mut self, id: u32, events: &mut Vec<Event>) {
        self.activate(id, events);
    }
    /// Returns how far it really moved (it collides with walls and other blocks).
    pub fn push_block(&mut self, id: u32, delta: Vec3, ph: &mut Physics) -> Vec3 {
        self.slide_block(id, delta, ph)
    }
    /// Height and normal of the floor that a foot near `p` is seen on.
    pub fn floor_near(&self, p: Vec3, ph: &Physics) -> Option<(f32, Vec3)> {
        let (y, normal) = ph.ground_near(p)?;
        let tread = self.level.flights.iter().find_map(|f| f.tread(p.with_y(y)));
        Some(tread.map_or((y, normal), |y| (y, Vec3::Y)))
    }
    /// Bare hillside: nothing to hold on to.
    pub fn hillside(&self, col: ColId) -> bool {
        self.slopes.contains(&col)
    }
    pub fn kill_y(&self, pos: Vec3) -> f32 {
        level::sky::kill_height(self.level.chapter, pos)
    }
    /// Restores the world state for that checkpoint.
    pub fn restore(&mut self, checkpoint: u32, ph: &mut Physics) {
        self.cover = Default::default();
        self.wreck.restore(&self.level, &self.cols, ph);
        self.tumble.restore(&self.level);
        self.rewind(checkpoint, ph);
    }
    /// Forgets everything that happened; `restore` places the pieces again.
    pub fn renew(&mut self) {
        self.state = puzzles::State::new(&self.level);
        self.wreck = breakables::Wreck::new(&self.level);
        self.tumble.renew(&self.level);
    }
    /// Items already collected, to save a run.
    /// Supplies that are still where the level put them.
    #[cfg(test)]
    pub(crate) fn medkits(&self) -> Vec<Vec3> {
        self.level.items.iter().zip(&self.state.taken).filter(|(i, taken)| i.kind == Pickup::Medkit && !**taken).map(|(i, _)| i.pos).collect()
    }
    pub fn taken(&self) -> Vec<u32> {
        (0..).zip(&self.state.taken).filter(|(_, taken)| **taken).map(|(id, _)| id).collect()
    }
    pub fn set_taken(&mut self, ids: &[u32]) {
        for (id, taken) in (0..).zip(&mut self.state.taken) {
            *taken = ids.contains(&id);
        }
    }
    pub fn chapter(&self) -> Chapter {
        self.level.chapter
    }
    /// What has been achieved and the checkpoint does not tell, to save a run.
    pub fn visited(&self) -> Vec<u32> {
        if self.chapter().open() { self.state.known.iter().copied().collect() } else { Vec::new() }
    }
    pub fn remember(&mut self, visited: &[u32]) {
        self.state.known.extend(visited.iter().copied().filter(|id| self.checkpoints.iter().any(|c| c.id == *id)));
    }
    pub fn current_checkpoint(&self) -> u32 {
        self.state.checkpoint
    }
    pub fn deeds(&self) -> Vec<Flag> {
        self.state.flags.iter().copied().filter(|f| f.outlives_a_fall()).collect()
    }
    /// Goes on from a checkpoint with only those things done.
    pub fn restore_deeds(&mut self, checkpoint: u32, deeds: &[Flag], ph: &mut Physics) {
        self.state.checkpoint = checkpoint;
        self.state.flags = deeds.iter().copied().collect();
        self.restore(checkpoint, ph);
    }
    /// Every deed of an open chapter done, to look at the level as a whole.
    #[cfg(test)]
    pub fn open_everything(&mut self, ph: &mut Physics) {
        if !self.level.chapter.open() {
            return;
        }
        let all: Vec<_> = Flag::of(self.level.chapter).filter(|f| f.outlives_a_fall() || *f == Flag::ClockRuns).collect();
        self.restore_deeds(self.state.checkpoint, &all, ph);
        // The clockwork only starts once time goes by.
        let at = self.checkpoints[self.state.checkpoint as usize].pos;
        (0..200).for_each(|_| self.update(1.0 / 60.0, ph, at, 0, &mut vec![]));
    }
    /// Whether tall grass grows within `gap` metres.
    pub fn grass_near(&self, p: Vec3, gap: f32) -> bool {
        self.level.thickets.iter().any(|t| t.1.near(p, gap))
    }
    /// Zones whose fight is over for good, or those of the others.
    pub fn fights(&self, won: bool) -> Vec<u32> {
        let mut zones: Vec<_> = self.level.encounters.iter().filter(|e| self.state.has(e.won) == won).flat_map(|e| e.waves.iter().copied()).collect();
        // The advance guard is free to patrol independently until the captain falls.
        if won && self.level.chapter == Chapter::Harbour && self.state.has(Flag::WharfWon) {
            zones.push(30);
        }
        zones
    }
    /// Zones of all the fights that something waits for.
    pub fn fight_zones(&self) -> Vec<u32> {
        self.level.encounters.iter().flat_map(|e| e.waves.iter().copied()).collect()
    }
    pub fn secrets(&self) -> u32 {
        self.level.items.iter().filter(|i| i.kind == Pickup::Secret).count() as u32
    }

    /// What she must not leap into: beds of spikes, and water over her depth.
    pub fn perils(&self, p: Vec3, reach: f32) -> Vec<crate::combat::Peril> {
        let spikes = self.level.spikes.iter().map(|d| (d.pos - vec3(d.half.x, 0.2, d.half.y), d.pos + vec3(d.half.x, 0.7, d.half.y)));
        let pools = self.level.pools.iter().filter(|b| b.hi.y - b.lo.y > 0.9).map(|b| (b.lo, b.hi - Vec3::Y * 0.7));
        let grow = Vec3::splat(0.2).with_y(0.0);
        let near = |(lo, hi): &(Vec3, Vec3)| p.clamp(*lo, *hi).distance_squared(p) < reach * reach;
        spikes.chain(pools).filter(near).map(|(lo, hi)| crate::combat::Peril { lo: lo - grow, hi: hi + grow }).collect()
    }

    /// How far the water of a pool stands above the height it was built at, by its number in `Level::pools`.
    fn risen(&self, pool: usize) -> f32 {
        if self.level.well.is_some_and(|(id, _)| id == pool) {
            level::roots::water_offset(self.state.well_time)
        } else {
            self.level.wards.as_ref().map_or(0.0, |w| w.swell(&self.state.city, pool))
        }
    }
    /// Only surveyed deep water affects locomotion. Shallow canals remain walkable.
    pub fn swim_surface(&self, p: Vec3) -> Option<f32> {
        self.level.pools.iter().enumerate().filter(|(_,b)| b.has(p)).find_map(|(k,b)| {
            let offset = self.risen(k);
            (p.y <= b.hi.y + offset).then_some(b.hi.y + offset)
        })
    }

    pub(crate) fn start_visit(&mut self, visit: level::home::Visit, ph:&mut Physics) {
        if let Some(house) = self.level.house.as_deref() {
            self.home = visit;
            house.close(ph, &self.cols);
        }
    }
    /// Her bed in the house: its middle, and where its foot points.
    pub(crate) fn bed(&self) -> Option<(Vec3, f32)> {
        self.level.house.as_deref()?.bed
    }
    pub fn on_watch(&self)->bool {self.state.bells.on_watch()}
    pub fn helm(&self) -> Option<(Vec3, Quat, f32)> {
        self.state.bells.helm()
    }
    pub fn cutaway(&self)->bool { self.state.bloom.active() || self.state.bells.showing() || self.state.scales.showing() || self.state.optics.looking() || self.state.rain.looking() || self.state.choir.looking() || self.state.tide.looking() || self.state.traffic.looking() || self.state.castle.looking() || self.state.kiln.looking() || self.state.city.looking() }
    pub fn passage(&self)->Option<Mat4> { self.state.bells.voyage().or_else(|| self.state.optics.passage()).or_else(|| self.state.rain.passage()).or_else(|| self.state.traffic.passage()).or_else(|| self.state.kiln.passage()).or_else(|| self.state.city.passage()) }
    pub fn direct_view(&self, camera:&mut Camera, reduced_motion:bool) {
        self.state.bells.view(camera,reduced_motion);
        self.state.scales.view(camera, reduced_motion);
        self.state.optics.view(camera, reduced_motion);
        self.state.rain.view(camera, reduced_motion);
        self.state.choir.view(camera, reduced_motion);
        self.state.tide.view(camera, reduced_motion);
        self.state.traffic.view(camera, reduced_motion);
        self.state.castle.view(camera, reduced_motion);
        self.state.kiln.view(camera, reduced_motion);
        self.state.city.view(camera, reduced_motion);
        self.state.bloom.view(camera, reduced_motion);
    }
    pub fn steering(&mut self, i:&Input) -> bool {
        if self.state.bloom.steer(i) { return true; }
        self.state.bells.steer(i);
        self.state.optics.release(i);
        self.state.city.steer(i) || self.state.kiln.steer(i) || self.state.castle.steer(i) || self.state.traffic.steer(i) || self.state.tide.steer(i) || self.state.choir.steer(i) || self.state.rain.steer(i) || self.state.bells.sailing() || self.state.optics.passage().is_some() || self.state.scales.steer(i)
    }
    pub fn achieved(&self, flag: Flag) -> bool {
        self.state.has(flag)
    }

    pub fn aboard(&mut self, armed: bool, events: &mut Vec<Event>) {
        if armed && self.state.has(Flag::WharfWon) && self.state.flags.insert(Flag::ShipReady) {
            events.push(Event::Progress(self.state.checkpoint));
        }
    }

    /// Skip skinning the water probes on dry ground, even while drying off.
    pub fn water_contact(&self, feet: Vec3) -> Option<impl Fn(Vec3) -> f32 + '_> {
        let (near, soak) = (self.water.nearby(feet, &self.level.waterfalls), self.weather.soak);
        (near || soak > 0.02).then_some(move |p: Vec3| {
            // Rain reaches her head and shoulders first.
            let rain = soak * (0.45 + 0.55 * terrain::smooth(0.2, 1.3, p.y - feet.y));
            if near { self.water.contact(p, &self.state, &self.level.waterfalls).max(rain) } else { rain }
        })
    }

    /// Ripple origin just above the surface over a submerged foot.
    pub fn splash(&self, p: Vec3) -> Option<Vec3> {
        self.water.surface(p, &self.state).filter(|&y| y >= p.y).map(|y| p.with_y(y + 0.018))
    }

    /// Closest point of falling water, for the sound.
    pub fn water_near(&self, ear: Vec3) -> Option<Vec3> {
        let falls = self.level.waterfalls.iter().map(|w| {
            let (top, foot) = (w.point(0.0, 0.0), w.impact(0.0));
            let k = (ear - top).dot(foot - top) / (foot - top).length_squared().max(1e-3);
            top.lerp(foot, k.clamp(0.0, 1.0))
        });
        // A tap that runs in her house counts as well.
        let taps = self.level.house.iter().flat_map(|h| h.running(&self.home));
        closest(falls.chain(taps), ear)
    }

    /// Closest burning brazier, for the sound.
    pub fn fire_near(&self, ear: Vec3) -> Option<Vec3> {
        let burns = |k: &usize| !self.level.house.as_ref().is_some_and(|h| h.fire_out(&self.home, *k));
        let same_floor = |p: &Vec3| self.chapter() != Chapter::Home || level::home::vault::heard(*p, ear);
        closest(self.level.fires.iter().enumerate().filter(|(k, _)| burns(k)).map(|(_, f)| f.pos).filter(same_floor), ear)
    }

    /// How well plants hide Kaia: 0 = in plain sight, 1 = out of sight.
    pub fn cover(&self) -> f32 {
        self.cover.value
    }

    pub fn draw(&self, f: &mut Frame) {
        if let Some(y) = self.swim_surface(f.camera.eye) {
            let k = ((y - f.camera.eye.y) * 2.5).clamp(0., 1.);
            f.immersion = k;
            f.env.fog_color = f.env.fog_color.lerp(vec3(0.07, 0.39, 0.46), k);
            f.env.fog_density += 0.073 * k;
            f.env.ambient = f.env.ambient.lerp(vec3(0.50, 0.86, 0.98), k);
        }
        self.state.optics.dawn(&mut f.env);
        self.weather.paint(&mut f.env);
        f.air = self.weather.air.clone();
        f.torch = self.torch;
        self.paint(f);
        self.draw_marks(f);
        self.fauna.draw(f);
    }
}
