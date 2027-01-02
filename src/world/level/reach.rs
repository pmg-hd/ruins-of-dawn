//! Everywhere she can get to with the real controls: running, jumping and climbing in every direction from every place she reaches.
//! She climbs whatever her hands find, so this is what tells whether a gate can be passed by without opening it.
//! `cargo test reach_ -- --ignored --nocapture`, a minute or two for each chapter.
use super::build::Flag;
use crate::{
    chapter::Chapter,
    player::{Player, RUN},
    types::*,
    world::{World, physics::Physics},
};
use std::collections::HashSet;
use std::f32::consts::PI;

const DT: f32 = 1.0 / 60.0;
const CELL: f32 = 0.8;
type Key = [i32; 3];
fn key(p: Vec3) -> Key {
    (p / vec3(CELL, 0.7, CELL)).round().as_ivec3().to_array()
}

struct Scout {
    w: World,
    ph: Physics,
    /// Where she fell out of the world.
    lost: Vec<(Vec3, Vec3)>,
    /// The place it is looking around from.
    at: Vec3,
    /// What she did since, to tell how she fell.
    log: Vec<(MoveState, Vec3)>,
}
impl Scout {
    fn new(chapter: Chapter, flags: &[Flag]) -> Self {
        let mut ph = Physics::new();
        let mut w = World::from_level(super::build(chapter), &mut ph);
        w.restore_deeds(0, flags, &mut ph);
        let at = w.checkpoints[0].pos;
        (0..200).for_each(|_| w.update(DT, &mut ph, at, 0, &mut vec![]));
        ph.step(DT);
        Self { w, ph, lost: vec![], at, log: vec![] }
    }
    fn step(&mut self, p: &mut Player, dir: Vec3, mv: Vec2, jump: bool) {
        let jump = Btn { held: true, pressed: jump, released: false };
        let i = Input { mv, jump, ..Default::default() };
        p.update(DT, &i, dir_yaw(dir), None, &mut self.w, &mut self.ph, &mut vec![]);
        self.log.push((p.state, p.pos));
    }
    fn stands(p: &Player) -> bool {
        p.on_ground() && matches!(p.state, MoveState::Ground | MoveState::Land | MoveState::HardLand)
    }
    /// Plays on in one direction until she stands again. Hanging, she goes on in all the ways there are.
    fn play(&mut self, mut p: Player, dir: Vec3, depth: u32, out: &mut Vec<Vec3>) {
        for _ in 0..260 {
            self.step(&mut p, dir, Vec2::Y, false);
            match p.state {
                MoveState::Dead => {
                    if p.pos.y < self.w.kill_y(p.pos) {
                        self.lost.push((self.at, p.pos));
                        if std::env::var("FALLS").is_ok() {
                            let log: Vec<_> = self.log.iter().rev().take(150).rev().step_by(4).map(|(s, p)| format!("{s:?}{p:.2}")).collect();
                            println!("FALL {:.2}: {}", self.at, log.join(" "));
                        }
                    }
                    return;
                }
                MoveState::LedgeHang | MoveState::LedgeSlip | MoveState::WallClimb | MoveState::PoleSwing if depth < 3 => {
                    return self.hang(p, depth, out);
                }
                _ if Self::stands(&p) => return out.push(p.pos),
                _ => {}
            }
        }
    }
    fn hang(&mut self, p: Player, depth: u32, out: &mut Vec<Vec3>) {
        for mv in [Vec2::Y, Vec2::X, -Vec2::X, -Vec2::Y] {
            let mut p = p.clone();
            let mut last = p.pos;
            for t in 1..700 {
                let face = yaw_dir(p.yaw);
                // Along the edge until it ends, and from there up or on to the next one.
                let stuck = t % 40 == 0 && std::mem::replace(&mut last, p.pos).distance(p.pos) < 0.05;
                let jump = t % 40 == 20 && (mv.x == 0.0 || stuck);
                self.step(&mut p, face, mv, jump || (stuck && mv.x != 0.0));
                if matches!(p.state, MoveState::Dead) {
                    break;
                }
                if matches!(p.state, MoveState::Fall | MoveState::Jump) {
                    self.play(p, face * if mv.y < 0.0 { -1.0 } else { 1.0 }, depth + 1, out);
                    break;
                }
                if Self::stands(&p) {
                    out.push(p.pos);
                    break;
                }
            }
        }
    }
    fn explore(&mut self, at: Vec3) -> Vec<Vec3> {
        self.at = at;
        self.log.clear();
        let mut out = vec![];
        let mut edge = false;
        let ways: Vec<Vec3> = (0..8).map(|k| yaw_dir(k as f32 * PI / 4.0)).collect();
        for d in &ways {
            let mut p = Player::new(at, dir_yaw(*d));
            p.vel = *d * RUN;
            for _ in 0..12 {
                self.step(&mut p, *d, Vec2::Y, false);
            }
            let flat = (p.pos - at).with_y(0.0).length();
            edge |= flat < 0.7 || !Self::stands(&p);
            if Self::stands(&p) { out.push(p.pos) } else { self.play(p, *d, 0, &mut out) }
        }
        if edge {
            for d in &ways {
                let mut p = Player::new(at, dir_yaw(*d));
                p.vel = *d * RUN;
                self.step(&mut p, *d, Vec2::Y, false);
                self.step(&mut p, *d, Vec2::Y, true);
                self.play(p, *d, 0, &mut out);
            }
        }
        out
    }
}

/// All the places within her reach from `seeds`, with only `flags` done. Whatever is beyond `stop` is noted but not walked on from.
fn reach(chapter: Chapter, flags: &[Flag], seeds: &[Vec3], stop: impl Fn(Vec3) -> bool) -> [Vec<(Vec3, Vec3)>; 2] {
    const WORKERS: usize = 4;
    let mut scouts: Vec<Scout> = std::thread::scope(|s| {
        let all: Vec<_> = (0..WORKERS).map(|_| s.spawn(|| Scout::new(chapter, flags))).collect();
        all.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut seen: HashSet<Key> = seeds.iter().map(|p| key(*p)).collect();
    let mut open = seeds.to_vec();
    let mut all: Vec<_> = seeds.iter().map(|p| (*p, *p)).collect();
    while !open.is_empty() {
        let next = std::sync::atomic::AtomicUsize::new(0);
        let found: Vec<(Vec3, Vec3)> = std::thread::scope(|s| {
            let (open, next) = (&open, &next);
            let work: Vec<_> = scouts
                .iter_mut()
                .map(|scout| {
                    s.spawn(move || {
                        let mut out = vec![];
                        while let Some(p) = open.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                            out.extend(scout.explore(*p).into_iter().map(|q| (*p, q)));
                        }
                        out
                    })
                })
                .collect();
            work.into_iter().flat_map(|h| h.join().unwrap()).collect()
        });
        open.clear();
        for (from, p) in found {
            if seen.insert(key(p)) {
                all.push((from, p));
                if !stop(p) {
                    open.push(p);
                }
            }
        }
    }
    [all, scouts.into_iter().flat_map(|s| s.lost).collect()]
}

/// Groups of places, for the report.
fn cells(places: &[(Vec3, Vec3)], size: f32) -> String {
    let mut c = std::collections::BTreeMap::<Key, (usize, Vec3, Vec3)>::new();
    for (from, p) in places {
        c.entry((*p / size).round().as_ivec3().to_array()).or_insert((0, *from, *p)).0 += 1;
    }
    c.values().take(60).map(|(n, a, b)| format!("  {b:.1} from {a:.1} and {} more\n", n - 1)).collect()
}

/// The shortest way to the first of the places that `there` takes.
fn way(places: &[(Vec3, Vec3)], there: impl Fn(Vec3) -> bool) -> Option<Vec<Vec3>> {
    let from: std::collections::HashMap<Key, Vec3> = places.iter().map(|(a, b)| (key(*b), *a)).collect();
    let mut at = places.iter().map(|p| p.1).find(|p| there(*p))?;
    let mut out = vec![at];
    while let Some(a) = from.get(&key(at)).filter(|a| key(**a) != key(at)) {
        at = *a;
        out.push(at);
    }
    out.reverse();
    Some(out)
}
fn tell(w: &[Vec3]) -> String {
    let steep = |k: usize| k == 0 || k + 1 == w.len() || (w[k].y - w[k - 1].y).abs() > 0.4 || w[k].distance(w[k - 1]) > 1.8;
    (0..w.len()).filter(|k| steep(*k)).map(|k| format!("{:.1}", w[k])).collect::<Vec<_>>().join(" > ")
}

/// For looking into it: `REACH="chapter|flag,flag|x,y,z|x0,y0,z0,x1,y1,z1;..."` tells the way from a place into each box.
#[test]
#[ignore = "a tool"]
fn reach_tool() {
    let q = std::env::var("REACH").expect("REACH");
    let mut q = q.split('|');
    let chapter = Chapter::from_code(q.next().unwrap()).unwrap();
    let names: Vec<_> = q.next().unwrap().split(',').collect();
    let flags: Vec<_> = Flag::ALL.into_iter().filter(|f| names.contains(&format!("{f:?}").as_str())).collect();
    let num = |s: &str| s.split(',').map(|v| v.trim().parse::<f32>().unwrap()).collect::<Vec<_>>();
    let seed = num(q.next().unwrap());
    let boxes: Vec<_> = q.next().unwrap().split(';').map(num).collect();
    let [r, lost] = reach(chapter, &flags, &[vec3(seed[0], seed[1], seed[2])], |_| false);
    println!("{} places", r.len());
    println!("falls out of the world: {}\n{}", lost.len(), cells(&lost, 8.0));
    for b in boxes {
        let inside = |p: Vec3| p.cmpgt(vec3(b[0], b[1], b[2])).all() && p.cmplt(vec3(b[3], b[4], b[5])).all();
        println!("{b:?}: {}\n", way(&r, inside).map_or("no way".into(), |w| tell(&w)));
    }
}

/// Shortcuts are welcome, but nobody gets past a gate that is still shut, and nobody climbs out of the world.
fn holds(chapter: Chapter, stages: &[(&str, &[Flag], Vec3, [Vec3; 2])]) {
    let mut faults = vec![];
    for (name, flags, seed, [lo, hi]) in stages {
        let beyond = |p: Vec3| p.cmpgt(*lo).all() && p.cmplt(*hi).all();
        let [places, lost] = reach(chapter, flags, &[*seed], beyond);
        println!("{name}: {} places", places.len());
        assert!(places.len() > 200, "{name}: she cannot leave the start");
        if let Some(w) = way(&places, beyond) {
            faults.push(format!("{name}: passed by {}", tell(&w)));
        }
        if !lost.is_empty() {
            faults.push(format!("{name}: falls out of the world\n{}", cells(&lost, 8.0)));
        }
    }
    assert!(faults.is_empty(), "\n{}", faults.join("\n"));
}

#[test]
#[ignore = "a minute"]
fn reach_stops_at_the_gates_of_the_desert() {
    use Flag::*;
    let all = [TilesOpen, ClockOpen, TilesSun, ClockSun, HighSun, RootsOpen, RootsWon, SeedTaken];
    let north = |z: f32| [vec3(-90.0, -5.0, z), vec3(90.0, 60.0, 300.0)];
    holds(
        Chapter::Court,
        &[
            ("court", &all[..0], vec3(0.0, 0.0, 5.0), north(46.5)),
            // A ledge cut into the seal and the top of the pennant
            // gallery are both within reach on the east terrace.
            ("terrace", &all[..0], vec3(22.8, 14.573, 6.4), north(46.5)),
            ("roots", &all[..7], vec3(0.0, 0.0, 66.0), north(86.0)),
            ("gorge", &all, vec3(0.0, 0.0, 90.0), north(153.0)),
        ],
    );
}
/// The bookcase is shut. Nobody gets into the cistern under the house from the garden, and whoever is down there finds the way up.
#[test]
#[ignore = "a minute"]
fn the_cistern_has_one_door() {
    use super::home::vault::{LANDING, QUAY};
    let under = |p: Vec3| p.cmpgt(vec3(-3.3, -12.7, -7.6)).all() && p.cmplt(vec3(30., -0.8, 10.3)).all();
    let [places, _] = reach(Chapter::Home, &[], &[vec3(0., 0., -5.7)], under);
    println!("house and garden: {} places", places.len());
    assert!(places.len() > 5000, "she cannot leave the house");
    if let Some(w) = way(&places, under) { panic!("a way in: {}", tell(&w)) }
    let top = |p: Vec3| p.distance(LANDING) < 0.9;
    let [places, lost] = reach(Chapter::Home, &[], &[QUAY], |p| top(p) || p.y > 0.3);
    println!("cistern: {} places", places.len());
    assert!(lost.is_empty(), "she falls out of the cistern\n{}", cells(&lost, 8.));
    assert!(way(&places, top).is_some(), "she cannot climb back to the library");
    if let Some(w) = way(&places, |p| p.y > 0.3) { panic!("another way out: {}", tell(&w)) }
}
// Narrow checks keep "having a shorter way back" distinct from
// "being able to solve the district from its exit".
#[test]
#[ignore = "port mechanisms"]
fn reach_stops_at_the_tide_gates_of_the_port() {
    use Flag::*;
    let check = |name: &str, flags: &[Flag], seed: Vec3, forbidden: fn(Vec3) -> bool, stop: fn(Vec3) -> bool| {
        let [places,lost] = reach(Chapter::Harbour, flags, &[seed], |p| forbidden(p)||stop(p));
        println!("{name}: {} places",places.len());
        assert!(places.len() > 7, "{name}: stuck at the start");
        if let Some(w)=way(&places,forbidden) {
            panic!("{name}: passed by {}", tell(&w));
        }
        assert!(lost.is_empty(), "{name}: falls out of the world\n{}", cells(&lost, 8.));
    };
    check("heron", &[], vec3(11.,0.,24.4),
        |p| p.z>28.98, |p|p.z<16.);
    check("harbour", &[QuayBird],vec3(-67.,7.,-27.2),
        |p|p.x > -62.4 && p.y>4.8 && (-30.1..-23.9).contains(&p.z)||p.z < -34.13,
        |p|p.x< -86.||p.z> -20.);
    check("hoist", &[BoatDocked],vec3(-38.,4.2,61.65),
        |p|p.z>64. && p.y>3.88, |p|p.z<56.||p.x> -33.||p.x< -43.);
    check("stair below the vane",&[BoatDocked,SailRaised],vec3(3.9,7.36,68.271),
        |p|p.z>70.91 && p.y>8., |p|p.z<54.||p.y<3.);
    check("pipes",&[TowerChain],vec3(78.,0.,94.),
        |p|p.z>98.18 && (74.0..82.).contains(&p.x) && p.z<105.9, |p|p.x<63.||p.z>108.||p.z<90.);
    check("basket",&[TowerChain,ChoirOpen],vec3(78.,17.6,100.71),
        |p|p.z<96.94 && p.y>15.9, |p|p.y<13.||p.z>107.);
    check("chain",&[StoreChain,TowerChain,ClockStopped,ArsenalOpen],vec3(3.4,0.,125.),
        |p|p.z>128.05,|p|p.x< -29.);
}
#[test]
#[ignore = "a minute"]
fn reach_stops_at_the_gates_of_the_port() {
    use Flag::*;
    let stages = [BoatDocked, TowerChain, StoreChain, PinTaken, ClockStopped, ArsenalOpen];
    let stage = |name: &str, n: usize, seeds: &[Vec3], forbidden: fn(Vec3) -> bool, bound: fn(Vec3) -> bool| {
        let [places, lost] = reach(Chapter::Harbour, &stages[..n], seeds, |p| forbidden(p) || bound(p));
        println!("{name}: {} places", places.len());
        assert!(places.len() > 100, "{name}: she cannot leave the start");
        if let Some(w) = way(&places, forbidden) {
            panic!("{name}: passed by {}", tell(&w));
        }
        assert!(lost.is_empty(), "{name}: falls out of the world\n{}", cells(&lost, 8.0));
    };
    stage(
        "customs, shed, pavilion",
        0,
        &[vec3(9., 0., 38.), vec3(-36.4, 0., 51.), vec3(-43., 0., 57.), vec3(-99., 4.2, 42.), vec3(-113., 4.4, 38.)],
        |p| p.z > 82.6 || p.z > 63.9 && p.y > 4.1 && p.x < 0.0 || p.x > 43.4 && p.x < 47.8 && p.y < 4.0 && (50.4..55.6).contains(&p.z),
        |_| false,
    );
    stage("loft", 1, &[vec3(-36., 9., 74.), vec3(0., 8.5, 73.), vec3(0., 0., 79.)], |p| p.z > 82.5, |p| p.z < 49.);
    stage("sluice", 2, &[vec3(26., 0., 86.), vec3(26., 0., 112.), vec3(78., 0., 95.)],
        |p| p.z > 122. || p.z < 81. || p.x > 98. || p.x < 12. && p.z > 95.7,
        |p| p.x < 12. && p.z < 90.);
    stage("nave", 2, &[vec3(0., 0., 86.), vec3(-8., 0., 111.)], |p| p.z > 82.6 && (p.x < -13. || p.z > 116.), |p| p.z < 81.);
    stage(
        "clock",
        3,
        &[vec3(-16., 4.7, 110.), vec3(-38., 4.7, 110.), vec3(-44., 0., 85.), vec3(-52., 4.7, 99.)],
        |p| p.z > 130.9 || p.z < 81. || p.x < -101.,
        |p| p.x > -11. && p.z < 115.,
    );
    stage("quay", 6, &[vec3(0., 0., 137.4)], |p| p.z > 152.8, |p| p.z < 129.);
}
#[test]
#[ignore = "two minutes"]
fn reach_stops_at_the_gates_of_the_prologue() {
    use Flag::*;
    let all = [ClearingWon, WestSeal, EastSeal, DoorOpen, AlcoveOpen, PuzzleSolved];
    let inside = |z: f32| [vec3(-9.5, 17.0, z), vec3(9.5, 60.0, 372.0)];
    holds(
        Chapter::Prologue,
        &[
            ("clearing", &all[..1], vec3(0.0, 18.1, 155.0), inside(203.0)),
            ("temple", &all[..4], vec3(0.0, 20.0, 210.0), inside(279.0)),
            ("guard", &all, vec3(0.0, 20.0, 281.4), inside(303.0)),
        ],
    );
}

#[test]
#[ignore = "searches both sides of the necropolis shortcuts"]
fn reach_stops_at_noon() {
    use Flag::*;
    // Approach each watch from the fighting floor. Ignore the matching
    // shortcut in the old map when looking up the portcullis.
    let level = super::build(Chapter::Necropolis);
    for post in &level.encounters {
        let center = ((post.zone.lo + post.zone.hi)*0.5).with_y(post.zone.lo.y+1.);
        let gate = level.gates.iter().find(|g| g.open_when == Some(post.won) && g.pos.distance(center)<15.).unwrap();
        let dir = (gate.pos-center).with_y(0.).normalize();
        let beyond = |p:Vec3| (p-gate.pos).dot(dir)>0.6;
        let [places, lost] = reach(Chapter::Necropolis,&[],&[center],|p| beyond(p) || (p-center).dot(dir)< -12.);
        assert!(places.len()>100 && lost.is_empty(), "{:?}",post.won);
        if let Some(path)=way(&places,beyond) {panic!("{:?} bypassed via {}",post.won,tell(&path));}
    }
    let stages = [SandStep,WadiWon,SphinxWon,DartOne,DartTwo,LotusWon,ZenithWon,Turned,Shadow,Balance,Drain,BasinWon,FloodWon,Lid,TerraceWon];
    let stage = |name: &str, n: usize, seeds: &[Vec3], blocked: fn(Vec3)->bool, end: fn(Vec3)->bool| {
        let [places, lost] = reach(Chapter::Necropolis, &stages[..n], seeds, |p| blocked(p) || end(p));
        println!("{name}: {} places", places.len());
        assert!(places.len() > 100);
        if let Some(w) = way(&places,blocked) {panic!("{name}: passed by {}",tell(&w))}
        assert!(lost.is_empty(),"{name}: falls into the void\n{}",cells(&lost,8.));
    };
    stage("sled",0,&[vec3(0.,8.,-48.)], |p| p.z> -40., |p| p.z< -52. || p.x.abs()>10.);
    stage("quarry",1,&[vec3(-78.,-3.,-10.)], |p| p.z> -4., |p| p.z< -14. || (p.x+78.).abs()>9.);
    stage("guardian",2,&[vec3(-39.,6.,58.)], |p| p.x> -32., |p| p.x< -43. || (p.z-58.).abs()>9.);
    stage("flood return",12,&[vec3(117.,6.,43.)], |p| p.x<110., |p| p.x>122. || (p.z-43.).abs()>9.);
    stage("eclipse",15,&[vec3(106.,32.,152.)], |p| p.z<145.8, |p| p.z>156. || (p.x-106.).abs()>8.);
    stage("court",1,&[vec3(0.,0.,26.)], |p| p.x>22.2 || p.z>50., |p| p.x < -20.);
    stage("jackals",3,&[vec3(0.,3.,57.)], |p| p.z>65.2, |p| p.x < -10. || p.z<47.);
    stage("second slit",4,&[vec3(0.,3.,66.)], |p| p.z>71.3, |p| p.z<54. || p.x < -10.);
    stage("lotus stair",5,&[vec3(22.,3.,74.)], |p| p.x>27. && p.z<84., |p| p.z>91. || p.x<18.);
    stage("needle",7,&[vec3(0.,3.,73.),vec3(22.,3.,74.),vec3(37.,8.,74.)],
        |p| p.x>12.1 && p.z<59. || p.x>49., |p| p.z<62. || p.z>87.);
    stage("scale",9,&[vec3(27.,0.,36.),vec3(37.,8.,54.)],
        |p| p.x>49. || p.z>49. && p.x>39. && p.y<7., |p| p.z>58. || p.x<17.);
    stage("well",10,&[vec3(52.,0.,36.),vec3(78.,0.,36.)], |p| p.z>47. || p.z<26. || p.x>85., |p| p.x<48.);
    stage("flood stair",11,&[vec3(78.,0.,36.)], |p| p.z>48. || p.x>85. && p.z>38., |p| p.z<24. || p.x<58.);
    stage("lids",13,&[vec3(72.,3.,61.)], |p| p.z>80. || p.x<59. || p.x>80.9 && p.y>6.8, |p| p.z<50.);
    // The terrace approach continues east at Z 76..88. Only the stair
    // inside the west wall and the landing beyond it belong to the barge.
    stage("barge stair",14,&[vec3(68.,3.,82.)], |p| p.z>86. && p.x<84. || p.z>89., |p| p.z<78. || p.x>90.);
}


#[test]
#[ignore = "runs the real controller around each observatory lock"]
fn reach_stops_at_the_orrery() {
    // Seed each bank separately. The player may drop into the ravine
    // or onto a lowered deck, but must not reach the opposite bank.
    let mut failures = Vec::new();
    for (name, center, along, width, rise) in [
        ("slit tower", vec3(-11.,32.,52.), -Vec3::X,6.,0.),
        ("lamp gallery",vec3(-41.,44.,104.), Vec3::X,6.,0.),
        ("star cage",vec3(11.,50.,104.), Vec3::X,5.8,0.),
        ("fold", vec3(-26.,23.,0.), Vec3::X, 6.4,0.),
        ("spring", vec3(78.,17.,0.), Vec3::X, 6.4,0.),
        ("mill", vec3(78.,24.,-72.), -Vec3::X, 4.8,0.),
        ("carriage", vec3(28.,28.,-72.), -Vec3::X, 5.,0.),
        ("meridian", vec3(0.,29.,26.), Vec3::Z, 6.4,0.),
        ("south shoulder", vec3(-26.,35.,32.), -Vec3::X, 3.4,0.),
        ("prisms", vec3(-52.,41.,78.), Vec3::Z, 6.4,0.),
        ("rail", vec3(52.,54.,81.), -Vec3::Z,5.32,0.),
        ("dawn", vec3(74.57,62.,52.), Vec3::X,5.5,0.),
        ("west grate",vec3(91.,14.,-56.82),-Vec3::Z,4.68,1.),
        ("east grate",vec3(117.,14.,-56.82),-Vec3::Z,4.68,1.),
    ] {
        let side=Vec3::Y.cross(along);
        let seed=center-along*if rise==0. {5.45}else{1.35};
        // The pump house dais lies south of the grates too. Climbing
        // onto its apron is legal. Reaching a stair tread is the bypass.
        let beyond=|p:Vec3| {
            if rise==0. { (p-center).dot(along)>4.85 && p.y>=center.y-1.4 }
            else { (p-center).dot(along)>1.1 && (p-center).dot(side).abs()<width*0.5+0.29 && p.y>center.y+0.46 }
        };
        let end=|p:Vec3| beyond(p) || (p-center).dot(side).abs()>width*0.5+3. ||
            (p-center).dot(along) < -8. || p.y<center.y-9.;
        let [places,_]=reach(Chapter::Orrery,&[],&[seed],end);
        println!("{name}: {} places",places.len());
        assert!(places.len()>15, "{name} is blocked on the near side");
        if let Some(w)=way(&places,beyond) { failures.push(format!("{name}: {}",tell(&w))); }
    }
    assert!(failures.is_empty(),"{}",failures.join("\n"));
}

/// Try both a running jump and the climbing state machine along the
/// exposed lip of each locked span. A lowered deck is a legal landing.
/// Crossing to the far bank from it while unpowered is a bypass.
fn closed_crossings(chapter: Chapter, spans: &[(&str, Vec3, Vec3, f32)]) {
    let mut errors = Vec::new();
    for &(name, lip, along, length) in spans {
        let side = Vec3::Y.cross(along);
        let seed = lip - along * 0.78;
        let across = |p: Vec3| (p - lip).dot(along) >= length - 0.37 && p.y > lip.y - 1.55;
        // The garden lies in open country: her way around could be a long one.
        let wide = if chapter == Chapter::Canopy { 17. } else { 5.33 };
        let end = |p: Vec3| {
            across(p) || (p - lip).dot(side).abs() > wide || (p - lip).dot(along) < -3.12 || p.y < lip.y - 9.5
        };
        let [places, _] = reach(chapter, &[], &[seed], end);
        println!("{name}: {} places", places.len());
        assert!(places.len() >= 10, "{name}: the near bank cannot be used");
        if let Some(path) = way(&places, across) {
            errors.push(format!("{name}: {}", tell(&path)));
        }
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

#[test]
#[ignore = "runs the real controller along each raised bank of the garden"]
fn reach_stops_at_the_garden() {
    use Vec3 as V;
    closed_crossings(Chapter::Canopy, &[
        ("lamp gate", vec3(0., 9., -173.), V::Z, 6.),
        ("weir", vec3(-96., 16., 20.), V::Z, 10.),
        ("mill lock", vec3(-96., 22., 114.), V::Z, 9.),
        ("cord gate", vec3(-96., 25.6, 180.), V::Z, 6.),
        ("reed fen", vec3(96., 8., 19.98), V::Z, 10.04),
        ("west race", vec3(-74., 26., 200.), V::X, 10.),
        ("east race", vec3(75., 24., 150.), -V::X, 10.),
        ("hollow fig", vec3(0., 16., 24.), V::Z, 8.89),
        ("greenhouse", vec3(0., 30., 117.08), V::Z, 8.85),
        ("hook gate", vec3(-4.4, 36.3, 258.), V::Z, 6.5),
        ("drum", vec3(21., 41., 290.), V::X, 10.),
        ("organ", vec3(48., 47., 271.), -V::Z, 11.2),
        ("crown gate", vec3(92., 48.5, 191.), -V::Z, 6.5),
    ]);
}

#[test]
#[ignore = "checks the two circuits and the high stair with the controller"]
fn reach_stops_at_the_choir(){
    use Vec3 as V;
    closed_crossings(Chapter::Pass, &[
        ("clapper", vec3(0.,14.,-32.), V::Z,12.),
        ("hearth", vec3(-64.,21.,23.), V::Z,12.),
        ("loom", vec3(64.,18.,13.), V::Z,10.),
        ("spring", vec3(-64.,29.,86.), V::Z,11.),
        ("salt hoist", vec3(-124.636,21.066,71.736), V::Z,12.),
        ("chimney", vec3(64.,24.,70.), V::Z,10.),
        ("snow counterweight", vec3(89.75,24.058,58.), V::X,12.),
        ("west balcony", vec3(-35.,21.,58.), -V::X,11.),
        ("east balcony", vec3(35.,24.,58.), V::X,11.),
        ("steam", vec3(-30.,32.,117.), -V::X,11.),
        ("wind", vec3(30.,32.,117.), V::X,11.),
        ("engine", vec3(-6.4,40.8,142.6), V::Z,11.),
        ("service stair", vec3(-64.,35.,142.), V::Z,12.),
        ("chimes", vec3(66.,55.,187.), V::Z,11.),
    ]);
}

// The dry crossings are checked from the accessible side of the lock.
// For the two return spurs a player first sees the opposite edge.
#[test]
#[ignore = "climb, jump and fall at every port bridge"]
fn reach_stops_at_the_harbour_locks() {
    use Vec3 as V;
    closed_crossings(Chapter::Lagoon, &[
        ("steam shutter", vec3(-112.,5.5,12.), V::Z,11.),
        ("towing line",vec3(-99.,16.,64.), V::X,11.),
        ("cistern",vec3(-18.,16.,64.),-V::X,11.),
        ("market ferry",vec3(22.,2.,0.), V::X,11.),
        ("school",vec3(59.,2.,88.), V::Z,11.),
        ("reserve",vec3(12.,8.,137.),-V::X,11.),
        ("customs stair",vec3(-42.,8.,104.),V::Z,11.),
        ("beacon stair",vec3(-42.,8.,161.),V::Z,11.),
        ("counterweight",vec3(-100.,8.,207.),V::X,11.),
        ("breakwater",vec3(-30.,19.,207.),V::X,11.),
    ]);
}

#[test]
#[ignore = "try jumping and mantling over every locked trestle"]
fn reach_stops_at_the_mine() {
    use Vec3 as V;
    closed_crossings(Chapter::Mine, &[
        ("weigh house", vec3(-42.,24.,0.), V::X,15.),
        ("sump", vec3(-68.,14.,75.), V::Z,12.),
        ("sorting yard",vec3(-55.,9.,123.), V::X,13.),
        ("washery",vec3(13.,18.,123.),V::X,11.),
        ("dispatch",vec3(0.,24.,-13.),-V::Z,14.),
        ("spillway", vec3(30.,25.,62.), V::X,11.),
        ("spillway back", vec3(41.,25.,62.), -V::X,11.),
        ("parallel trestle",vec3(60.15,23.5,-72.16),V::X,13.7),
        ("freight trestle",vec3(60.62,22.99,-62.),V::X,12.71),
        ("receiver",vec3(134.,16.,-49.), V::Z,12.),
        ("inspection hatch",vec3(70.,25.,0.), V::X,13.),
        ("jaw",vec3(126.,16.,13.),V::Z,11.),
        ("rear signals",vec3(108.,38.,66.),V::X,13.),
        ("steam valve",vec3(141.,38.,79.),V::Z,11.),
    ]);
}

#[test]
#[ignore = "try to jump, climb and vault past the closed grilles of the two houses"]
fn reach_stops_at_the_keep() {
    use Vec3 as V;
    closed_crossings(Chapter::Keep, &[
        ("guard table",vec3(-9.,19.,-60.24),V::Z,4.61),
        ("stag",vec3(-82.53,24.,0.),-V::X,5.48),
        ("rose",vec3(-132.7,31.,14.78),V::Z,5.74),
        ("west recall",vec3(-48.,24.,9.97),V::Z,6.07),
        ("boar",vec3(83.,24.,0.),V::X,6.08),
        ("racks",vec3(124.,20.,7.59),V::Z,5.91),
        ("belfry",vec3(108.96,32.,66.),-V::X,6.48),
        ("east recall",vec3(48.,24.,9.97),V::Z,6.07),
        ("high wall from the west",vec3(-3.26,32.6,-40.),V::X,6.48),
        ("high wall from the east",vec3(3.26,32.6,-40.),-V::X,6.48),
        ("arms of the lion",vec3(0.,24.,36.84),V::Z,6.3),
        ("first catch",vec3(0.,24.,64.09),V::Z,6.34),
        ("second catch",vec3(-6.,24.,78.11),V::Z,6.24),
        ("falcon",vec3(-15.33,41.,128.),-V::X,6.48),
    ]);
}

#[test]
#[ignore = "look for footholds beyond every unfired die or locked service crossing"]
fn reach_stops_at_the_island() {
    use Vec3 as V;
    closed_crossings(Chapter::Basalt, &[
        ("bellows",vec3(9.,14.,-54.),V::Z,12.),
        ("tide",vec3(80.,9.,-75.),V::X,10.4),
        ("tank",vec3(125.,17.,-34.),-V::X,12.),
        ("cascade from the mill",vec3(113.,17.,-34.),V::X,12.),
        ("hammer",vec3(87.,23.,0.),V::X,12.),
        ("delivery",vec3(137.,38.,20.),V::Z,11.68),
        ("inspection cable",vec3(78.97,23.,14.),V::Z,10.8),
        ("shed",vec3(68.,38.,72.),-V::X,12.),
        ("first pour",vec3(0.,24.,58.172),-V::Z,12.344),
        ("middle pour",vec3(0.,24.,42.172),-V::Z,12.344),
        ("last pour from the balcony",vec3(0.,24.,13.828),V::Z,12.344),
        ("three casts",vec3(-25.,24.,0.),-V::X,13.),
        ("screen",vec3(-76.1,24.,18.),V::Z,11.5),
        ("sea drive",vec3(-149.,44.,67.361),-V::X,11.83),
        ("cold siphon",vec3(-181.264,50.214,77.555),V::Z,12.221),
        ("hot siphon",vec3(-165.751,44.,89.793),-V::Z,12.217),
        ("steam",vec3(-144.02,44.,52.),-V::Z,11.71),
        ("brake",vec3(-135.,52.,-12.),-V::Z,11.56),
    ]);
}

#[test]
#[ignore = "try to cross each ward, the archive and the well gates from the closed side"]
fn reach_stops_at_the_city() {
    use Vec3 as V;
    closed_crossings(Chapter::Roots, &[
        ("dyers",vec3(84.,11.,-43.),V::X,8.),
        ("mill",vec3(136.35,5.,20.),V::Z,9.),
        ("spillway",vec3(108.,26.,67.),-V::X,8.),
        ("kites",vec3(-84.,27.,-43.),-V::X,8.),
        ("windward door",vec3(-134.,39.,-4.),-V::X,7.),
        ("rotor",vec3(-132.,45.,43.),V::X,8.),
        ("organ",vec3(-103.,54.,69.),V::X,8.),
        ("nursery",vec3(0.,32.,80.),V::Z,10.),
        ("upper garden",vec3(10.5,44.,154.),V::Z,8.),
        ("archive",vec3(0.,48.,208.),V::Z,8.),
        ("armillary",vec3(-26.5,48.,211.),-V::X,8.),
        ("names",vec3(28.,66.,255.),-V::X,8.),
        ("surface well",vec3(-45.,78.,267.),-V::X,8.),
    ]);
}
