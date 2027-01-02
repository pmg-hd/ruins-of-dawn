//! Uploads the level to the renderer and draws it every frame with coarse culling.
use super::{
    build::{Aabb, Area, Chunk, Level, Mat, Model},
    props,
    round::{self, Detail, Solids},
    sky,
};
use crate::{
    chapter::Chapter,
    gpu::Gpu,
    render::{
        Renderer,
        light::{self, Beam, Room, Rooms, Solid},
    },
    types::*,
    world::{
        UseKind, World, kit, puzzles,
        terrain::{GRASS_KINDS, Lawn, Waterfall, coarse_lawns, hash, plant_models, reed_models, strand_model},
    },
};
use std::{collections::BTreeMap, f32::consts::TAU};

struct Piece {
    mesh: MeshId,
    area: Area,
    center: Vec3,
    radius: f32,
}

#[derive(Default)]
struct Props {
    gem: MeshId,
    medkit: MeshId,
    secret: MeshId,
    block: MeshId,
    plate: [MeshId; 2],
    lever_base: MeshId,
    lever_arm: [MeshId; 2],
    shrine: MeshId,
    rune: MeshId,
    heart: MeshId,
    seed: MeshId,
    page: MeshId,
    waystone: [MeshId; 2],
    strand: MeshId,
}

#[derive(Default)]
pub struct Scene {
    pieces: Vec<Piece>,
    lawns: Vec<(Area, Lawn)>,
    plants: Vec<[MeshId; 2]>,
    pub(super) reeds: Vec<[MeshId; 2]>,
    models: Vec<MeshId>,
    pub(in crate::world) wares: Vec<MeshId>,
    pub(in crate::world) trinkets: Vec<MeshId>,
    props: Props,
    mats: BTreeMap<Mat, MatId>,
    /// How round the meshes are.
    detail: Option<Detail>,
}

fn mesh_data(m: &Model, mats: &BTreeMap<Mat, MatId>, detail: Option<&Detail>, solids: Option<&Solids>) -> MeshData {
    let mut d = MeshData::default();
    for (mat, b) in m.iter().filter(|(_, b)| !b.is_empty()) {
        let b = round::refine(*mat, b, detail, solids);
        let base = d.verts.len() as u32;
        d.parts.push(Part { start: d.indices.len() as u32, count: b.idx.len() as u32, mat: mats[mat] });
        d.verts.extend_from_slice(&b.verts);
        d.indices.extend(b.idx.iter().map(|i| i + base));
    }
    d
}

/// The static pieces one after the other. Making them rounder is work for several cores, a few pieces at a time to spare the memory.
fn each_chunk(chunks: &[&Chunk], mats: &BTreeMap<Mat, MatId>, detail: Option<&Detail>, solids: Option<&Solids>, mut done: impl FnMut(usize, MeshData)) {
    let cores = if detail.is_some() { std::thread::available_parallelism().map_or(1, |n| n.get().min(8)) } else { 1 };
    for (k, batch) in chunks.chunks(cores).enumerate() {
        let made: Vec<MeshData> = if cores == 1 {
            batch.iter().map(|c| mesh_data(&c.model, mats, detail, solids)).collect()
        } else {
            std::thread::scope(|s| {
                let work: Vec<_> = batch.iter().map(|c| s.spawn(|| mesh_data(&c.model, mats, detail, solids))).collect();
                work.into_iter().map(|w| w.join().expect("a mesh")).collect()
            })
        };
        made.into_iter().enumerate().for_each(|(i, m)| done(k * cores + i, m));
    }
}

impl Scene {
    /// Takes the static geometry out of `level`: after this only the renderer holds it.
    pub fn upload(gpu: &Gpu, r: &mut Renderer, level: &mut Level) -> Self {
        // The light takes about as long as reading the pictures.
        let rooms = rooms(level);
        let chapter = level.chapter;
        let (mats, solved) = std::thread::scope(|s| {
            let light = s.spawn(|| light::solve_all(&rooms));
            (kit::materials(gpu, r, chapter), light.join().expect("light in every room"))
        });
        r.set_rooms(Rooms::upload(gpu, &rooms, &solved));
        let detail = Detail::of(r.geometry());
        let solids = detail.map(|_| Solids::of(&level.colliders));
        let mut pieces = vec![];
        let chunks = std::mem::take(&mut level.chunks);
        let filled: Vec<&Chunk> = chunks.iter().filter(|c| extent(c).is_some()).collect();
        each_chunk(&filled, &mats, detail.as_ref(), solids.as_ref(), |k, mesh| {
            let c = filled[k];
            let b = extent(c).unwrap_or(Aabb::EMPTY);
            let (center, radius) = ((b.lo + b.hi) * 0.5, (b.hi - b.lo).length() * 0.5);
            pieces.push(Piece { mesh: r.add_mesh(gpu, &mesh), area: c.area, center, radius });
        });
        drop(filled);
        drop(chunks);
        // What moves about is made around its own origin, where the colliders say nothing.
        let mut add = |m: &Model| r.add_mesh(gpu, &mesh_data(m, &mats, detail.as_ref(), None));
        let plants: Vec<[MeshId; 2]> = plant_models().iter().map(|[near, far]| [add(near), add(far)]).collect();
        let reeds: Vec<[MeshId; 2]> = reed_models().iter().map(|[near, far]| [add(near), add(far)]).collect();
        let coarse: Vec<MeshId> = coarse_lawns().iter().map(&mut add).collect();
        let models: Vec<_> = std::mem::take(&mut level.models).iter().map(&mut add).collect();
        let wares: Vec<_> = std::mem::take(&mut level.wares.models).iter().map(&mut add).collect();
        let trinkets: Vec<_> = std::mem::take(&mut level.trinkets.models).iter().map(&mut add).collect();
        let props = Props {
            gem: add(&props::gem()),
            medkit: add(&props::medkit()),
            secret: add(&props::secret()),
            block: add(&props::block()),
            plate: [add(&props::plate(false)), add(&props::plate(true))],
            lever_base: add(&props::lever_base()),
            lever_arm: [add(&props::lever_arm(false)), add(&props::lever_arm(true))],
            shrine: add(&props::shrine()),
            rune: add(&props::rune()),
            heart: add(&props::heart()),
            seed: add(&props::seed()),
            page: add(&props::page()),
            waystone: [add(&props::waystone(false)), add(&props::waystone(true))],
            strand: add(&strand_model()),
        };
        let Props { gem, medkit, secret, plate, lever_base, lever_arm, shrine, rune, heart, seed, page, waystone, .. } = props;
        r.mark_furniture([gem, medkit, secret, lever_base, shrine, rune, heart, seed, page].into_iter().chain(plate).chain(lever_arm).chain(waystone));
        // `LAWN_GONE` and `REEDS_GONE` in `mesh.wgsl`.
        plants.iter().for_each(|[near, far]| r.set_sparse(*near, *far, 23.0));
        reeds.iter().for_each(|[near, far]| r.set_sparse(*near, *far, 15.0));
        plants.iter().zip(coarse).for_each(|([_, far], coarse)| r.set_coarse(*far, coarse, 30.0));
        // Gates and platforms.
        r.mark_furniture(models.iter().chain(&wares).chain(&trinkets).copied());
        Self { pieces, lawns: std::mem::take(&mut level.lawns), plants, reeds, models, wares, trinkets, props, mats, detail }
    }

    /// Makes the meshes again after the player has chosen another detail. The level is built anew for it: nobody keeps its triangles, and
    /// it comes out the same every time.
    pub fn refit(&mut self, gpu: &Gpu, r: &mut Renderer, chapter: Chapter) {
        let detail = Detail::of(r.geometry());
        if self.mats.is_empty() || detail == self.detail {
            return;
        }
        self.detail = detail;
        let mats = &self.mats;
        let level = super::build(chapter);
        let solids = detail.map(|_| Solids::of(&level.colliders));
        let filled: Vec<&Chunk> = level.chunks.iter().filter(|c| extent(c).is_some()).take(self.pieces.len()).collect();
        each_chunk(&filled, mats, detail.as_ref(), solids.as_ref(), |k, mesh| r.replace_mesh(gpu, self.pieces[k].mesh, &mesh));
        let mut renew = |id: MeshId, m: &Model| r.replace_mesh(gpu, id, &mesh_data(m, mats, detail.as_ref(), None));
        for (ids, models) in [(&self.models, &level.models), (&self.wares, &level.wares.models), (&self.trinkets, &level.trinkets.models)] {
            ids.iter().zip(models).for_each(|(id, m)| renew(*id, m));
        }
        let p = &self.props;
        for (id, m) in [
            (p.gem, props::gem()),
            (p.medkit, props::medkit()),
            (p.secret, props::secret()),
            (p.block, props::block()),
            (p.plate[0], props::plate(false)),
            (p.plate[1], props::plate(true)),
            (p.lever_base, props::lever_base()),
            (p.lever_arm[0], props::lever_arm(false)),
            (p.lever_arm[1], props::lever_arm(true)),
            (p.shrine, props::shrine()),
            (p.rune, props::rune()),
            (p.heart, props::heart()),
            (p.seed, props::seed()),
            (p.page, props::page()),
            (p.waystone[0], props::waystone(false)),
            (p.waystone[1], props::waystone(true)),
        ] {
            renew(id, &m);
        }
    }
}

/// Box around a chunk, unless it is empty.
fn extent(c: &Chunk) -> Option<Aabb> {
    let mut b = Aabb::EMPTY;
    c.model.values().flat_map(|g| &g.verts).for_each(|v| b.grow(v.pos.into()));
    (b.lo.x <= b.hi.x).then_some(b)
}

/// Parts of the level with their own ambient light, in the order of the journey.
fn rooms(level: &Level) -> Vec<Room<'_>> {
    let solids = |inside: bool| {
        // From inside a hall the walls around the temple are not there: its windows look at the sky.
        let near = move |c: &&Chunk| if inside { !matches!(c.area, Area::Shell | Area::Vista) } else { !c.area.indoors() && c.area != Area::Vista };
        let density = |m: Mat| match m {
            Mat::Shaft | Mat::Mist | Mat::Water | Mat::Streak | Mat::Fall | Mat::Glow => 0.0,
            Mat::Leaf | Mat::Vine | Mat::Grass | Mat::Sail => 0.4,
            _ => 1.0,
        };
        let parts = level.chunks.iter().filter(near).flat_map(|c| &c.model);
        parts.map(|(m, b)| Solid { verts: &b.verts, indices: &b.idx, density: density(*m) }).filter(|s| s.density > 0.0).collect::<Vec<_>>()
    };
    let room = |inside: bool, lo: Vec3, hi: Vec3| {
        let env = sky::environment(level.chapter, (lo + hi) * 0.5);
        let fires = level.fires.iter().map(|f| PointLight { pos: f.pos + Vec3::Y * 0.4, color: f.color * f.light, radius: 8.0 * f.size });
        let near = |p: Vec3, reach: f32| (p.clamp(lo, hi) - p).length() < reach;
        Room {
            open: !inside,
            solids: solids(inside),
            sun: (-env.sun_dir.normalize(), env.sun_color),
            lamps: level.lamps.iter().copied().chain(fires).filter(|l| near(l.pos, l.radius)).collect(),
            beams: level.shafts.iter().map(|&(from, to, w)| Beam { from, to, radius: w * 0.7 }).filter(|b| near((b.from + b.to) * 0.5, 0.0)).collect(),
            reach: if inside { 4.0 } else { 0.0 },
            ..Room::between(lo, hi)
        }
    };
    match level.chapter {
        Chapter::Orrery => return super::orrery::rooms(room),
        Chapter::Roots => return super::roots::rooms(room),
        Chapter::Basalt | Chapter::Lagoon | Chapter::Keep | Chapter::Mine | Chapter::Pass => return level.checkpoints.iter().map(|c| room(false, c.pos - vec3(19.,6.,19.), c.pos + vec3(19.,23.,19.))).collect(),
        Chapter::Canopy => return super::canopy::rooms(room),
        Chapter::Necropolis => return super::necropolis::rooms(room),
        Chapter::Court => return super::court::rooms(room),
        Chapter::Home => return super::home::rooms(room),
        Chapter::Harbour => return super::harbour::rooms(room),
        Chapter::Prologue => {}
    }
    // Glow of the air at the floor and under the ceiling, and daylight in the windows.
    let (dim, dark, day) = (vec3(0.67, 0.75, 1.0), vec3(0.11, 0.15, 0.31), vec3(4.0, 4.2, 4.8));
    let hall = |lo: Vec3, hi: Vec3, sky: Vec3, ends: [Vec3; 2]| Room { sky, ends, air: [dim, dark], ..room(true, lo, hi) };
    let mut relic = hall(vec3(-11.6, 42.0, 425.0), vec3(11.6, 63.0, 452.0), dim, [day * 0.3, dim]);
    // Many crystals in a narrow round room.
    relic.lamps.iter_mut().for_each(|l| l.color *= 0.5);
    // A long row of windows, but the braziers and the beams of light make the picture: dusk behind the columns sets them off.
    let mut nave = hall(vec3(-11.3, 17.0, 201.0), vec3(11.3, 37.0, 245.0), day * 0.4, [day * 0.1, dim]);
    nave.air[0] = dim * 0.3;
    vec![
        // Cliffs, up to the ruins and the clearing in front of the temple.
        room(false, vec3(-16.0, -5.0, -22.0), vec3(16.0, 13.0, 44.0)),
        room(false, vec3(-20.0, -6.0, 44.0), vec3(27.0, 27.0, 100.0)),
        room(false, vec3(-22.0, 2.0, 100.0), vec3(30.0, 33.0, 146.0)),
        room(false, vec3(-30.0, 12.0, 146.0), vec3(30.0, 45.0, 201.0)),
        // Nave, hall of the two blocks, guard hall, abyss, shaft.
        nave,
        hall(vec3(-16.2, 17.0, 245.0), vec3(23.0, 35.0, 277.0), day, [dim, dim]),
        hall(vec3(-12.3, 17.0, 277.0), vec3(12.3, 33.0, 301.0), dark, [dim, dim]),
        hall(vec3(-19.5, -18.0, 301.0), vec3(19.5, 46.0, 357.0), dark, [dim, dim]),
        hall(vec3(-10.5, 17.0, 357.0), vec3(13.8, 59.0, 380.0), day, [dim, day]),
        // Arena of the Colossus, and the relic.
        room(false, vec3(-27.0, 38.0, 380.0), vec3(27.0, 62.0, 425.0)),
        relic,
    ]
}

/// View cone that contains the whole screen, up to very wide aspects.
pub(super) struct Cone {
    eye: Vec3,
    dir: Vec3,
    sin: f32,
    cos: f32,
}
impl Cone {
    fn new(c: &Camera) -> Self {
        let half = ((c.fov_y * 0.5).tan() * 2.6).atan();
        Self { eye: c.eye, dir: (c.target - c.eye).normalize_or(Vec3::Z), sin: half.sin(), cos: half.cos() }
    }
    /// What an eye inside the temple sees of the outdoors, through the great door. None at the threshold, where nothing hides it.
    fn through_the_door(eye: Vec3) -> Option<Self> {
        let (v, radius) = (vec3(0.0, 24.0, 201.5) - eye, 6.0);
        let sin = radius / v.length();
        // Only the temple of the prologue has it.
        (216.0..376.0).contains(&eye.z).then(|| Self { eye, dir: v.normalize(), sin, cos: (1.0 - sin * sin).sqrt() })
    }
    pub(super) fn sees(&self, center: Vec3, radius: f32) -> bool {
        let v = center - self.eye;
        let along = v.dot(self.dir);
        let side = (v.length_squared() - along * along).max(0.0).sqrt();
        side * self.cos - along * self.sin < radius
    }
}

/// Things farther than this from the camera do not need to cast shadows off screen.
const SHADOW_REACH: f32 = 36.0;

impl World {
    pub(in crate::world) fn paint(&self, f: &mut Frame) {
        let cone = Cone::new(&f.camera);
        let eye = f.camera.eye;
        let door = Cone::through_the_door(eye);
        // A second view through the silver sees masonry behind Kaia.
        // Reuse the same draws, including objects outside the player frustum.
        f.mirror = self.level.instruments.as_ref().and_then(|i| i.reflection(&self.state.optics, eye))
            .or_else(|| self.level.stock.as_ref().and_then(|stock| stock.plant.reflection(eye)));
        let reflected = f.mirror.map(|m| {
            let n = m.rotation * -Vec3::Z;
            let eye = eye - 2. * n * (eye - m.center).dot(n);
            let v = m.center - eye;
            let sin = (m.radius * 1.415 / v.length()).min(1.);
            Cone { eye, dir: v.normalize(), sin, cos: (1. - sin * sin).sqrt() }
        });
        let visible = |p, r| cone.sees(p, r) || reflected.as_ref().is_some_and(|c| c.sees(p, r));
        let shut = (self.level.chapter == Chapter::Orrery).then(|| super::orrery::enclosure(eye, &self.state.flags)).flatten();
        let sunk = self.level.chapter == Chapter::Roots;
        let seen = |a: Area, center: Vec3, radius: f32| {
            if sunk && super::roots::hides(a, eye, center, radius, &self.state.flags) {
                return false;
            }
            if shut.is_some_and(|r| (center.clamp(r.lo, r.hi) - center).length() > radius) {
                return false;
            }
            if self.level.chapter == Chapter::Home && super::home::vault::hides(a, center, radius, eye, self.home.open) {
                return false;
            }
            let outdoors = matches!(a, Area::Cliffs | Area::Clearing | Area::Vista) && self.level.chapter == Chapter::Prologue;
            a.shows_from(eye) || outdoors && door.as_ref().is_some_and(|d| d.sees(center, radius))
        };
        let voyage = self.state.bells.voyage();
        if let Some(xf) = voyage {
            let centre = xf.transform_point3(super::harbour::SHIP);
            let bow = xf.transform_vector3(Vec3::X * 15.);
            f.wake = vec4(centre.x, centre.z, bow.x, bow.z);
        }
        for p in &self.scene.pieces {
            if let Some(transform) = voyage {
                match p.area {
                    Area::Canvas | Area::Aurora => {
                        f.draws.push(Draw::new(p.mesh, transform));
                        continue;
                    }
                    Area::Vista=>{},
                    _=>continue,
                }
            }
            let gap = (p.center - eye).length() - p.radius;
            let shades = match self.level.chapter {
                Chapter::Roots | Chapter::Basalt | Chapter::Orrery | Chapter::Lagoon | Chapter::Keep | Chapter::Mine | Chapter::Canopy | Chapter::Pass | Chapter::Necropolis => true,
                Chapter::Court => super::court::shades(p.area, eye),
                Chapter::Harbour => p.area.indoors() == super::harbour::inside(eye),
                Chapter::Home => super::home::shades(p.area, eye),
                Chapter::Prologue => true,
            };
            let near = gap < SHADOW_REACH && shades;
            if !seen(p.area, p.center, p.radius) || !(near || visible(p.center, p.radius)) {
                continue;
            }
            f.draws.push(Draw::new(p.mesh, Mat4::IDENTITY));
        }
        if let Some(ship)=voyage {
            // Offshore only. Keep each drawing in the same ship frame
            // used for Kaia and the wake, including roll and pitch.
            for r in &self.level.rigging {
                if let Some(local)=r.passage(&self.state.bells) {
                    f.draws.push(Draw::new(self.scene.models[r.model],ship*local));
                }
            }
            return;
        }
        self.paint_lawns(f, &seen, &cone);
        self.paint_thickets(f, &seen, &cone);
        // Room for the largest of them, the great door.
        let near = |p: Vec3, d: f32| (p - eye).length() < d && visible(p, 6.0);
        self.paint_machinery(f, &near);
        self.paint_items(f, &near);
        self.paint_lights(f);
        self.paint_air(f, &near);
        self.wreck.draw(f, &self.level, &self.scene, &self.dangle, &near);
        self.tumble.draw(f, &self.level, &self.scene, &near);
        self.dangle.draw(f, &self.level, &self.scene, &near);
    }

    fn paint_lawns(&self, f: &mut Frame, seen: &impl Fn(Area, Vec3, f32) -> bool, cone: &Cone) {
        /// Beyond this the thinner tufts take over, and further on there is only ground.
        const THIN: f32 = 24.0;
        const LAST: f32 = 85.0;
        let eye = f.camera.eye;
        for (area, lawn) in &self.scene.lawns {
            if !seen(*area, lawn.center, 9.5) || (lawn.center - eye).length() > LAST + 9.0 || !cone.sees(lawn.center, 9.5) {
                continue;
            }
            // Those pressed flat lie under a floor.
            for t in lawn.tufts.iter().filter(|t| t.xf.y_axis.y > 0.05) {
                let far = (t.xf.w_axis.truncate() - eye).length() > THIN;
                // Grass meshes are grey: the ramp ends at the colour of the ground.
                let tint = if t.kind < GRASS_KINDS { t.color.powf(2.2) * 1.45 } else { Vec3::ONE };
                f.draws.push(Draw { tint: tint.extend(1.0), ..Draw::new(self.scene.plants[t.kind][far as usize], t.xf) });
            }
        }
    }

    fn paint_machinery(&self, f: &mut Frame, near: &impl Fn(Vec3, f32) -> bool) {
        let (s, t) = (&self.scene, self.state.time);
        if self.level.stock.is_some() { self.state.traffic.exhaust(t, f); }
        if let Some(h) = self.level.house.as_deref() {
            h.animate(&self.home, t, |id, xf, tint| if near(xf.w_axis.truncate(), 60.) { f.draws.push(Draw { tint, ..Draw::new(s.models[id], xf) }) });
        }
        let mut put = |mesh: MeshId, at: Vec3, rot: Quat| f.draws.push(Draw::new(mesh, Mat4::from_rotation_translation(rot, at)));
        if let Some(h) = self.level.house.as_deref() {
            h.pose(&self.home, t, |id,p,q| if near(p, 54.) { put(s.models[id],p,q); });
        }
        if let Some((_, model)) = self.level.well {
            put(s.models[model], Vec3::Y * super::roots::water_offset(self.state.well_time), Quat::IDENTITY);
        }
        if let Some(stock) = &self.level.stock {
            stock.plant.draw(&self.state.traffic, t, &self.state.flags, |id,p,q| put(s.models[id],p,q));
            if let Some(m) = f.mirror { put(s.models[stock.plant.silver], m.center, m.rotation); }
            put(s.models[stock.cart], self.state.traffic.car(&self.state.flags), super::mine::heading());
            put(s.models[stock.tub], self.state.traffic.tub(), Quat::IDENTITY);
            put(s.models[stock.tub], self.state.traffic.empty(&self.state.flags), Quat::IDENTITY);
            for (i,cage) in stock.cages.iter().enumerate(){
                put(s.models[cage.model], self.state.traffic.platform(cage,i), Quat::IDENTITY);
            }
        }
        if let Some(wards) = &self.level.wards {
            wards.pose(&self.state.city,t,&self.state.flags,|id,p,q| put(s.models[id],p,q));
        }
        if let Some(molds) = &self.level.molds {
            molds.pose(&self.state.kiln, t, &self.state.flags, |id, p, q| put(s.models[id], p, q));
        }
        if let Some(d) = &self.level.drum {
            d.draw(&self.state.castle, self.state.bearing, &self.state.flags,t, |id,p,q| put(s.models[id],p,q));
        }
        if let Some(port) = &self.level.shoal {
            port.draw(&self.state.tide, t, &self.state.flags, |id, p, q| put(s.models[id], p, q));
        }
        if matches!(self.level.chapter, Chapter::Necropolis | Chapter::Pass | Chapter::Lagoon | Chapter::Mine | Chapter::Keep | Chapter::Roots | Chapter::Basalt) {
            let p = f.camera.eye;
            if let Some((i, b)) = self.level.pools.iter().enumerate().min_by(|(_,a), (_,b)| {
                let gap = |box_: &super::build::Aabb| p.distance_squared(p.clamp(box_.lo, box_.hi));
                gap(a).total_cmp(&gap(b))
            }) {
                f.waterline = Some((b.hi.y, b.hi.y + self.risen(i), vec4(b.lo.x,b.lo.z,b.hi.x,b.hi.z)));
            }
        }
        if let Some(loft) = &self.level.loft {
            loft.draw(&self.state.choir, t, &self.state.flags, |id,p,q| put(s.models[id],p,q));
        }
        if let Some(garden) = &self.level.garden {
            garden.draw(&self.state.rain, t, &self.state.flags, |id,p,q| put(s.models[id],p,q));
            if let Some(b) = self.level.pools.first() {
                f.waterline = Some((b.hi.y, b.hi.y, vec4(b.lo.x,b.lo.z,b.hi.x,b.hi.z)));
            }
        }
        if let Some(instruments) = &self.level.instruments {
            if let Some((id,_)) = self.level.well {
                let top = self.level.pools[id].hi.y;
                let bounds = self.level.pools[id];
                f.waterline = Some((top, top + super::roots::water_offset(self.state.well_time), vec4(bounds.lo.x,bounds.lo.z,bounds.hi.x,bounds.hi.z)));
            }
            if let Some(m) = f.mirror { put(s.models[instruments.silver], m.center, m.rotation); }
            instruments.pose(&self.state.optics, &self.state.flags, |id, p, q| put(s.models[id], p, q));
        }
        for rotor in &self.level.rotors {
            if near(rotor.hub, 210.) {
                put(s.models[rotor.model], rotor.hub, rotor.rotation(t,&self.state));
            }
        }
        for (g, open) in self.level.gates.iter().zip(&self.state.gates) {
            // The great door shows from the landing meadow.
            if near(g.pos, 230.0) {
                put(s.models[g.model], puzzles::gate_pos(g, *open), Quat::IDENTITY);
            }
        }
        for fig in &self.level.figures {
            if let Some((at, rot)) = fig.pose(&self.state.scales, &self.state.flags, t)
                && near(at, 88.) {
                put(s.models[fig.model], at, rot);
            }
        }
        for r in &self.level.rigging {
            if !r.at_sea() && near(r.at, 80.0) {
                let (at, rot) = r.pose(&self.state.bells, &self.state.flags, t);
                put(s.models[r.model], at, rot);
            }
        }
        for m in &self.level.movers {
            let at = self.state.platform(m);
            if near(at, 80.0) {
                put(s.models[m.model], at, Quat::IDENTITY);
            }
        }
        for (d, t0) in self.level.tiles.iter().zip(&self.state.tiles).filter(|(d, _)| near(d.pos, 60.0)) {
            if let Some(off) = puzzles::tile_offset(*t0, t) {
                put(s.models[d.model], d.pos + off, Quat::IDENTITY);
            }
        }
        for d in self.level.spikes.iter().filter(|d| near(d.pos, 50.0)) {
            let out = puzzles::spikes_out(d, t);
            if out > 0.0 {
                put(s.models[d.model], d.pos - Vec3::Y * super::court::SPIKES * (1.0 - out), Quat::IDENTITY);
            }
        }
        for b in self.blocks.iter().filter(|b| near(b.pos, 60.0)) {
            put(s.props.block, b.pos, Quat::IDENTITY);
        }
        for (p, down) in self.level.plates.iter().zip(&self.state.plates).filter(|(p, _)| near(p.pos, 60.0)) {
            put(s.props.plate[*down as usize], p.pos - Vec3::Y * if *down { 0.045 } else { 0.0 }, Quat::IDENTITY);
        }
        for c in &self.level.conduits {
            // Emblems and their beams show from afar.
            if (c.path.is_empty() && self.env.indoor < 0.9) || near(c.at, 70.0) {
                put(s.models[c.models[self.state.powered(c.power) as usize]], Vec3::ZERO, Quat::IDENTITY);
            }
        }
        for (u, angle) in self.levers().filter(|(u, _)| near(u.pos, 60.0)) {
            let rot = Quat::from_rotation_y(dir_yaw(u.facing));
            put(s.props.lever_base, u.pos, rot);
            let swing = Quat::from_rotation_x(-0.6 + angle * 1.2);
            put(s.props.lever_arm[u.enabled as usize], u.pos + Vec3::Y * 0.92, rot * swing);
        }
        for u in self.usables.iter().filter(|u| near(u.pos, 70.0)) {
            let bob = Vec3::Y * (t * 1.6).sin() * 0.06;
            match u.kind {
                UseKind::Shrine => {
                    put(s.props.shrine, u.pos, Quat::IDENTITY);
                    put(s.props.rune, u.pos + Vec3::Y * 1.4 + bob, Quat::from_rotation_y(t * 0.9));
                }
                UseKind::Relic if self.level.chapter == Chapter::Court => {
                    // Back in the ground, where it shines.
                    if self.state.has(super::build::Flag::RelicTaken) {
                        put(s.props.seed, u.pos - u.facing * 1.0 + Vec3::Y * 1.25, Quat::from_rotation_y(t * 0.4));
                    }
                }
                UseKind::Seed => {
                    if !self.state.has(super::build::Flag::SeedTaken) {
                        put(s.props.seed, u.pos - u.facing * 1.0 + Vec3::Y * 1.65 + bob, Quat::from_rotation_y(t * 0.4));
                    }
                }
                UseKind::Relic
                    if !self.state.has(super::build::Flag::RelicTaken)
                        && (!self.state.has(super::build::Flag::ThirdPage) || self.state.bells.reading()) =>
                {
                    let port = self.level.chapter == Chapter::Harbour;
                    let at = u.pos - u.facing * 1.0 + Vec3::Y * if port { 1.55 } else { 1.95 } + bob;
                    let (mesh, turn) = if port {
                        (s.props.page, dir_yaw(u.facing) + (t * 0.8).sin() * if self.state.bells.reading() { 0.1 } else { 0.5 })
                    } else {
                        (s.props.heart, t * 0.6)
                    };
                    put(mesh, at, Quat::from_rotation_y(turn));
                }
                _ => {}
            }
        }
        if matches!(self.level.chapter,Chapter::Home | Chapter::Roots | Chapter::Basalt | Chapter::Orrery | Chapter::Lagoon | Chapter::Keep | Chapter::Mine | Chapter::Canopy | Chapter::Pass) { return; }
        for c in self.checkpoints.iter().filter(|c| near(c.pos, 70.0)) {
            let lit = if self.level.chapter.open() { self.state.known.contains(&c.id) } else { c.id <= self.state.checkpoint };
            let side = yaw_dir(c.yaw + std::f32::consts::FRAC_PI_2);
            // Keep the second wharf marker out of the captain's charge lane.
            // The safe restart still faces straight down the gangway.
            let offset = if self.level.chapter == Chapter::Harbour && c.id == 9 { 11.0 } else { 2.7 };
            put(s.props.waystone[lit as usize], c.pos + side * offset + yaw_dir(c.yaw) * 1.6, Quat::from_rotation_y(c.yaw));
        }
        if self.state.has(super::Flag::RelicTaken) {
            for &(id, tip) in &self.level.tree_crowns {
                if let Some(pose) = self.state.bloom.crown(tip) {
                    f.draws.push(Draw::new(s.models[id], pose));
                }
            }
        }
    }

    fn levers(&self) -> impl Iterator<Item = (&crate::world::Usable, f32)> {
        let angle = |id: u32| self.level.levers.iter().position(|l| l.usable == id).map_or(0.0, |k| self.state.levers[k]);
        self.usables.iter().filter(|u| u.kind == UseKind::Lever).map(move |u| (u, angle(u.id)))
    }

    fn paint_items(&self, f: &mut Frame, near: &impl Fn(Vec3, f32) -> bool) {
        let t = self.state.time;
        for (k, (i, taken)) in self.level.items.iter().zip(&self.state.taken).enumerate() {
            if *taken || !near(i.pos, 70.0) || self.level.item_locks.get(&k).is_some_and(|flag| !self.state.has(*flag)) {
                continue;
            }
            let phase = k as f32 * 0.7;
            let (mesh, glint) = match i.kind {
                Pickup::Gem => (self.scene.props.gem, vec3(0.4, 1.0, 1.0)),
                Pickup::Medkit | Pickup::Loads | Pickup::Blunderbuss => (self.scene.props.medkit, vec3(0.6, 1.0, 0.7)),
                Pickup::Secret => (self.scene.props.secret, vec3(1.0, 0.85, 0.45)),
            };
            let at = i.pos + Vec3::Y * (t * 2.0 + phase).sin() * 0.07;
            f.draws.push(Draw::new(mesh, Mat4::from_rotation_translation(Quat::from_rotation_y(t * 1.4 + phase), at)));
            let pulse = 0.5 + 0.5 * (t * 2.6 + phase * 2.0).sin();
            let size = if i.kind == Pickup::Gem { 0.42 } else { 0.95 };
            f.particles.push(glow(at, size, glint, 0.16 + 0.14 * pulse));
        }
    }

    fn paint_lights(&self, f: &mut Frame) {
        // In her house some of them can be switched off.
        let (house, visit) = (self.level.house.as_deref(), &self.home);
        let out = |k: usize| house.is_some_and(|h| h.lamp_out(visit, k));
        let doused = |k: usize| house.is_some_and(|h| h.fire_out(visit, k));
        let all = &mut f.lamps;
        all.extend(self.level.lamps.iter().enumerate().filter(|(k, _)| !out(*k)).map(|(_, l)| *l));
        self.state.kiln.lights(all);
        self.state.bloom.lights(all);
        if self.level.wards.is_some() { self.state.city.lights(all, &self.state.flags); }
        for (k, fire) in self.level.fires.iter().enumerate().filter(|(k, _)| !doused(*k)) {
            all.push(PointLight { pos: fire.pos + Vec3::Y * 0.4, color: fire.color * fire.light * flicker(f.time, k), radius: 8.0 * fire.size });
        }
        if self.level.chapter == Chapter::Home { super::home::vault::part(all, f.camera.eye, self.home.open); }
    }

    /// Fire, spray, dust in the light and drifting leaves. Positions are functions of time: nothing to simulate.
    fn paint_air(&self, f: &mut Frame, near: &impl Fn(Vec3, f32) -> bool) {
        let t = f.time;
        let doused = |k: usize| self.level.house.as_ref().is_some_and(|h| h.fire_out(&self.home, k));
        for (k, fire) in self.level.fires.iter().enumerate().filter(|(k, fire)| near(fire.pos, 55.0) && !doused(*k)) {
            flame(&mut f.particles, fire.pos, fire.size, fire.color, t + k as f32 * 3.1);
        }
        let eye = f.camera.eye;
        if let Some(house) = &self.level.house { house.smoke(&self.home, t, &mut f.particles); }
        self.state.bloom.air(f);
        if self.level.chapter==Chapter::Necropolis { self.state.scales.wake(f); }
        if let Some(wards) = &self.level.wards {
            self.state.city.air(f, &self.state.flags);
            wards.flow(&self.state.city, t, &self.state.flags, |id, xf, w| {
                if near(w.top, 90.) {
                    f.draws.push(Draw::new(self.scene.models[id], xf));
                    spray(&mut f.particles, &w, t, eye);
                }
            });
        }
        if self.level.chapter == Chapter::Basalt { self.state.kiln.smoke(f, self.state.has(super::Flag::SprayShield)); }
        if self.level.chapter==Chapter::Canopy && self.state.has(super::Flag::BronzeSeed) {
            super::canopy::rain(f, &self.state.rain);
        } else if self.level.chapter==Chapter::Pass {
            super::pass::weather(f,&self.state.flags,&self.state.choir);
        }
        for w in self.level.waterfalls.iter().filter(|w| self.env.indoor < 0.9 && (w.top - eye).length() < 190.0) {
            self.strands(&mut f.draws, w, t);
            spray(&mut f.particles, w, t, eye);
        }
        for c in self.level.conduits.iter().filter(|c| !c.path.is_empty() && self.state.powered(c.power) && near(c.at, 60.0)) {
            for i in 0..8 {
                let p = along(&c.path, (t * 0.22 + i as f32 / 8.0).fract());
                f.particles.push(glow(p + Vec3::Y * 0.06, 0.3, vec3(0.5, 1.0, 1.0), 0.8));
            }
        }
        for (k, (top, floor, w)) in self.level.shafts.iter().enumerate().filter(|(_, s)| near(s.1, 45.0)) {
            for i in 0..14 {
                let h = |s: i32| hash(i, k as i32, s);
                let along = (h(1) + t * (0.008 + h(2) * 0.012)).fract();
                let drift = vec3((t * 0.3 + h(3) * 9.0).sin(), (t * 0.23 + h(4) * 9.0).sin(), (t * 0.27 + h(5) * 9.0).cos());
                let p = top.lerp(*floor, along) + drift * w * 0.32;
                f.particles.push(glow(p, 0.05 + h(6) * 0.05, vec3(0.8, 0.95, 1.0), 0.5));
            }
        }
        if self.env.indoor < 0.5 {
            self.drifting_leaves(f, t);
        }
    }

    /// White strands sliding down the sheet, faster the lower they are.
    fn strands(&self, out: &mut Vec<Draw>, w: &Waterfall, t: f32) {
        let yaw = Quat::from_rotation_y(dir_yaw(w.out));
        let n = (w.width * 2.6) as i32;
        for i in 0..n {
            let h = |s: i32| hash(i, w.top.z as i32, s);
            let life = (t * (0.24 + 0.1 * h(1)) + h(2)).fract();
            let (u, fall) = ((i as f32 + h(3)) / n as f32 - 0.5, life * life * 0.4 + life * 0.6);
            let a = w.point(u, 0.06 + fall * 0.86);
            let long = 3.0 + 9.0 * fall;
            let scale = vec3((0.5 + h(4) * 0.7) * (1.0 + fall), long, 1.0);
            let alpha = (life * 6.0).min(1.0) * (1.0 - life).powf(0.6);
            let xf = Mat4::from_scale_rotation_translation(scale, yaw, a + w.out * (0.12 + h(5) * 0.2));
            out.push(Draw { tint: vec4(1.0, 1.0, 1.0, alpha), ..Draw::new(self.scene.props.strand, xf) });
        }
    }

    /// Petals carried by the wind in a box that follows the camera.
    fn drifting_leaves(&self, f: &mut Frame, t: f32) {
        const SIDE: f32 = 26.0;
        let eye = f.camera.eye;
        let flow = vec3(1.5, -0.42, 0.6) * t;
        for i in 0..42 {
            let h = |s: i32| hash(i, 77, s);
            let raw = vec3(h(1), h(2), h(3)) * SIDE + flow + vec3(0.0, (t * 0.8 + h(4) * TAU).sin() * 0.5, 0.0);
            let p = eye + (raw - eye).map(|v| v.rem_euclid(SIDE)) - Vec3::splat(SIDE * 0.5);
            let fade = 1.0 - ((p - eye).length() / (SIDE * 0.5)).powi(4).min(1.0);
            let color = if i % 3 == 0 { vec3(1.0, 0.82, 0.88) } else { vec3(0.78, 0.92, 0.5) };
            let mut leaf = glow(p, 0.05 + h(5) * 0.04, color, fade * 0.9);
            (leaf.sprite, leaf.additive, leaf.rot) = (Sprite::Leaf, false, t * (1.0 + h(6)) + h(7) * TAU);
            f.particles.push(leaf);
        }
    }
}

/// Point at the fraction `t` of a polyline.
fn along(path: &[Vec3], t: f32) -> Vec3 {
    let total: f32 = path.windows(2).map(|p| p[0].distance(p[1])).sum();
    let mut left = t * total;
    for p in path.windows(2) {
        let len = p[0].distance(p[1]);
        if left <= len {
            return p[0].lerp(p[1], left / len.max(1e-3));
        }
        left -= len;
    }
    path[path.len() - 1]
}

fn glow(pos: Vec3, size: f32, color: Vec3, alpha: f32) -> Particle {
    Particle { pos, size, rot: 0.0, color: color.extend(alpha), sprite: Sprite::Soft, additive: true, stretch: Vec3::ZERO }
}

fn flicker(t: f32, k: usize) -> f32 {
    let p = k as f32 * 2.3;
    0.9 + 0.07 * (t * 9.0 + p).sin() + 0.05 * (t * 23.0 + p * 1.7).sin()
}

fn flame(out: &mut Vec<Particle>, at: Vec3, size: f32, color: Vec3, t: f32) {
    out.push(glow(at + Vec3::Y * 0.25 * size, 1.5 * size, color, 0.2 * flicker(t, 0)));
    for i in 0..9 {
        let h = |s: i32| hash(i, 31, s);
        let life = (t * (0.9 + h(1) * 0.5) + h(2)).fract();
        let sway = vec3((t * 5.0 + h(3) * 9.0).sin(), 0.0, (t * 4.3 + h(4) * 9.0).cos()) * 0.07 * life;
        let ring = vec3((h(5) * TAU).sin(), 0.0, (h(5) * TAU).cos()) * 0.24 * (1.0 - life);
        let p = at + (ring + sway + Vec3::Y * life * 0.95) * size;
        let hot = color.lerp(Vec3::ONE, (0.55 - life).max(0.0) * 0.8);
        out.push(glow(p, (0.34 - 0.26 * life) * size, hot, (1.0 - life) * 0.75));
    }
    let life = (t * 0.6).fract();
    let mut spark = glow(at + vec3((t * 3.0).sin() * 0.2, 0.3 + life * 1.8, (t * 2.6).cos() * 0.2) * size, 0.05, color, 1.0 - life);
    spark.sprite = Sprite::Spark;
    out.push(spark);
}

fn spray(out: &mut Vec<Particle>, w: &Waterfall, t: f32, eye: Vec3) {
    let distance = w.impact(0.0).distance(eye);
    for i in 0..9 {
        let h = |s: i32| hash(i, 53, s);
        let life = (t * (0.48 + h(4) * 0.26) + h(1)).fract();
        let foot = w.impact((i as f32 + h(3)) / 9.0 - 0.5);
        let p = foot + w.out * (life * 0.6 + h(2) * 0.22) + Vec3::Y * (life * 0.97 - 0.10);
        let size = (0.28 + life * 0.64) * (1.0 + (distance * 0.05).min(1.4));
        let mut puff = glow(p, size, vec3(0.92, 0.98, 1.0), (1.0 - life) * life * 1.07);
        (puff.sprite, puff.additive) = (Sprite::Smoke, false);
        out.push(puff);
    }
    // Short arcs of spray close to the player, falling back into the pool.
    let fade = ((16.0 - distance) / 6.0).clamp(0.0, 1.0);
    if fade <= 0.0 { return }
    for i in 0..24 {
        let h = |s: i32| hash(i, 71, s);
        let speed = 1.65 + h(1) * 1.85;
        let flight = 2.0 * speed / 9.81;
        let age = (t / flight + h(2)).fract() * flight;
        let drift = w.out * (0.25 + 1.15 * h(4)) + Vec3::Y.cross(w.out) * (h(5) - 0.5);
        let pos = w.impact(h(3) - 0.5) + (drift + Vec3::Y * (speed - 4.905 * age)) * age;
        let mut drop = glow(pos, 0.012 + 0.009 * h(6), vec3(0.82, 0.96, 1.0), 0.74 * fade);
        drop.sprite = Sprite::Spark;
        drop.stretch = (drift + Vec3::Y * (speed - 9.81 * age)) * 0.019;
        out.push(drop);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever is reachable needs the light of a room: the boxes have to grow with the level.
    #[test]
    fn rooms_cover_the_way() {
        let level = crate::world::level::build(Default::default());
        let rooms = rooms(&level);
        assert!(rooms.windows(2).all(|r| r[0].hi.z > r[1].lo.z && r[0].lo.z < r[1].lo.z), "rooms follow each other without gaps");
        for c in &level.checkpoints {
            let p = c.pos + Vec3::Y;
            assert!(rooms.iter().any(|r| p.clamp(r.lo, r.hi) == p), "checkpoint {} lies outside of every room", c.id);
        }
    }
}
