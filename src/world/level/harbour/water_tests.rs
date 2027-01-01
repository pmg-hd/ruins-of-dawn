//! Check the width of the swim lanes, including approaches beside the authored route.
use crate::{
    chapter::Chapter,
    game::STEP,
    player::Player,
    types::*,
    world::{
        World,
        level::{self, build::Flag},
        physics::Physics,
    },
};

fn port() -> (World, Physics) {
    let mut ph = Physics::new();
    let w = World::from_level(level::build(Chapter::Harbour), &mut ph);
    (w, ph)
}

fn advance(p: &mut Player, i: &Input, w: &mut World, ph: &mut Physics) {
    let mut events = Vec::new();
    w.update(STEP, ph, p.pos, 0, &mut events);
    ph.step(STEP);
    p.update(STEP, i, p.yaw, None, w, ph, &mut events);
}

#[test]
fn the_market_ladder_can_be_taken_from_above() {
    let (mut w, mut ph) = port();
    let mut p = Player::new(vec3(-26.48, 9., 74.), dir_yaw(Vec3::X));
    let mut input = Input::default();
    for _ in 0..4 { advance(&mut p, &input, &mut w, &mut ph); }
    assert!(p.on_ground(), "{:?}", p.pos);
    input.slide.pressed = true;
    for _ in 0..42 {
        advance(&mut p, &input, &mut w, &mut ph);
        input.consume();
    }
    assert_eq!(p.state, MoveState::WallClimb, "{:?}", p.pos);
    input.mv = -Vec2::Y;
    for _ in 0..100 {
        advance(&mut p, &input, &mut w, &mut ph);
        if p.on_ground() { break }
    }
    assert!(p.on_ground() && (p.pos.y - 5.1).abs() < 0.05, "{:?} {:?}", p.pos, p.state);
}

#[test]
fn customs_arch_is_clear_both_ways_across_the_towline() {
    let (mut w, mut ph) = port();
    let mut dive = Input { mv: Vec2::Y, ..Default::default() };
    dive.crouch.held = true;
    for dir in [-1.0, 1.0] {
        // A post at x=-27.2 used to bisect the underwater opening.
        for lane in 0..=6 {
            let z = 51.5 + lane as f32 * 0.5;
            w.restore(2, &mut ph);
            let mut p = Player::new(vec3(-26.5 - dir * 3.0, -3.45, z), dir_yaw(Vec3::X * dir));
            for _ in 0..130 {
                advance(&mut p, &dive, &mut w, &mut ph);
            }
            assert_eq!(p.state, MoveState::Swim, "lane {z}, direction {dir}");
            assert!((p.pos.x + 26.5) * dir > 3.0, "blocked at {:?}", p.pos);
        }
    }
}

#[test]
fn the_shed_checkpoint_has_a_clear_return_dive() {
    let (mut w, mut ph) = port();
    w.restore(3, &mut ph);
    let mut p = Player::new(w.checkpoints[3].pos, dir_yaw(Vec3::X));
    let mut input = Input { mv: Vec2::Y, ..Default::default() };
    let mut crossed = false;
    for _ in 0..470 {
        input.crouch.held = p.state == MoveState::Swim && p.pos.x < -23.3;
        input.jump.pressed = !input.jump.held && p.pos.x > -20.4;
        input.jump.held = p.pos.x > -20.4;
        advance(&mut p, &input, &mut w, &mut ph);
        crossed |= p.pos.x > -26. && p.pos.y < -1.35 && p.state == MoveState::Swim;
        if p.pos.x > -18. && p.on_ground() {
            assert!(crossed && p.hp == 1.);
            return;
        }
    }
    panic!("return from the shed stopped at {:?} {:?}", p.pos, p.state);
}

#[test]
fn the_submerged_clapper_can_be_released_from_both_sides() {
    let (mut w, mut ph) = port();
    for dx in [-1.1, 0.0, 1.1] {
        let deeds = [Flag::BoatDocked, Flag::TowerChain];
        w.restore_deeds(5, &deeds, &mut ph);
        let mut p = Player::new(vec3(dx, -4.5, 110.45), 0.0);
        let mut dive = Input::default();
        dive.crouch.held = true;
        for _ in 0..15 {
            advance(&mut p, &dive, &mut w, &mut ph);
        }
        assert_eq!(p.prompt, Some("prompt.clapper"), "approach {dx}");
        assert!(!w.achieved(Flag::StoreChain));
        dive.interact.pressed = true;
        dive.interact.held = true;
        advance(&mut p, &dive, &mut w, &mut ph);
        assert!(w.achieved(Flag::StoreChain));
        assert_eq!(p.state, MoveState::Swim);
    }
}

#[test]
fn the_canopy_follows_the_pin_and_the_gate_follows_the_sail() {
    let (mut w, mut ph) = port();
    for docked in [true, false, true] {
        w.restore_deeds(3, if docked { &[Flag::BoatDocked] } else { &[] }, &mut ph);
        ph.step(STEP);
        for x in [-31.5, -38.0] {
            let canopy = ph.ray(vec3(x, 3., 56.6), -Vec3::Y, 1.6);
            assert_eq!(canopy.is_some(), (x == -38.) == docked);
        }
        assert!(ph.ray(vec3(-38., 5.4, 62.), Vec3::Z, 3.).is_some());
        if docked {
            w.restore_deeds(3, &[Flag::BoatDocked, Flag::SailRaised], &mut ph);
            ph.step(STEP);
            assert!(ph.ray(vec3(-38., 5.4, 62.), Vec3::Z, 3.).is_none());
        }
    }
}

#[test]
fn surface_for_air_or_restart_on_dry_land() {
    let (mut w, mut ph) = port();
    let deeds = [Flag::BoatDocked, Flag::TowerChain];
    w.restore_deeds(5, &deeds, &mut ph);
    let mut p = Player::new(vec3(0., -1.58, 99.6), 0.);
    let mut dive = Input::default();
    dive.crouch.held = true;
    for _ in 0..60 * 30 {
        advance(&mut p, &dive, &mut w, &mut ph);
    }
    assert!(p.air < 0.1 && p.hp == 1.);
    for _ in 0..60 * 4 {
        advance(&mut p, &Input::default(), &mut w, &mut ph);
    }
    assert_eq!((p.air, p.hp), (1., 1.));
    for _ in 0..60 * 39 {
        advance(&mut p, &dive, &mut w, &mut ph);
    }
    assert_eq!(p.state, MoveState::Dead);
    let c = w.checkpoints[5];
    w.restore(c.id, &mut ph);
    p.respawn(c.pos, c.yaw);
    for _ in 0..30 {
        advance(&mut p, &Input::default(), &mut w, &mut ph);
    }
    assert_eq!(p.state, MoveState::Ground);
    assert_eq!((p.air, p.hp), (1., 1.));
    assert!(deeds.into_iter().all(|f| w.achieved(f)));
    assert!(!w.achieved(Flag::StoreChain));
}

#[test]
fn both_foundry_drums_survive_a_restart_in_either_order() {
    use Flag::*;
    let (mut w, mut ph) = port();
    for order in [[CraneWest, CraneEast], [CraneEast, CraneWest]] {
        w.renew();
        w.restore_deeds(12, &[BoatDocked,TowerChain,StoreChain], &mut ph);
        for (i,flag) in order.into_iter().enumerate() {
            let id = w.level.levers.iter().find(|l| l.sets == flag).unwrap().usable;
            w.use_item(id, &mut vec![]);
            let saved = w.deeds();
            w.renew();
            w.restore_deeds(12, &saved, &mut ph);
            for _ in 0..200 {
                w.update(STEP, &mut ph, vec3(-52.,4.7,99.),0,&mut vec![]);
                ph.step(STEP);
            }
            assert!(w.achieved(flag) && w.achieved(SluiceOpen));
            assert_eq!(w.achieved(FoundryOpen), i == 1);
            assert_eq!(ph.ray(vec3(-99.,6.,99.),-Vec3::X,3.).is_none(), i == 1);
            assert!(!w.achieved(ArsenalOpen));
        }
    }
}

#[test]
fn both_vaults_are_swimmable_and_the_bell_grille_follows_the_drum() {
    use Flag::*;
    let (mut w, mut ph) = port();
    for open in [false,true] {
        let mut deeds = vec![BoatDocked,TowerChain];
        if open { deeds.push(SluiceOpen); }
        w.restore_deeds(5, &deeds, &mut ph);
        ph.step(STEP);
        assert_eq!(ph.ray(vec3(0.,-3.,93.),Vec3::Z,5.).is_none(),open);
        assert_eq!(ph.ray(vec3(33.,1.,86.),Vec3::X,4.).is_none(),open);
    }
    let mut input = Input { mv: Vec2::Y, ..Default::default() };
    input.crouch.held = true;
    for dir in [-1.,1.] {
        for x in [24.,26.,28.] {
            let mut p = Player::new(vec3(x,-3.68,100.-8.*dir),dir_yaw(Vec3::Z*dir));
            for _ in 0..320 {
                advance(&mut p,&input,&mut w,&mut ph);
                if (p.pos.z-100.)*dir>7. {break}
            }
            assert!((p.pos.z-100.)*dir>7. && p.air>0.75, "{:?}",p.pos);
        }
    }
}

// The four air stops are persistent. Older saves may have passed the
// belfry before it was possible to enter the reed shop at all.
#[test]
fn a_restored_air_supply_opens_both_ends_of_the_shop_without_a_legacy_lockout() {
    use Flag::*;
    let (mut w, mut ph) = port();
    for extra in [
        &[][..],
        &[LungOne],
        &[LungOne,LungTwo],
        &[LungOne,LungTwo,LungThree],
        &[ChoirOpen],
        &[SluiceOpen],
        &[StoreChain],
    ] {
        w.renew();
        let mut flags = vec![BoatDocked,TowerChain];
        flags.extend_from_slice(extra);
        w.restore_deeds(5,&flags,&mut ph);
        for _ in 0..207 {
            w.update(STEP,&mut ph,vec3(0.,0.,86.),0,&mut Vec::new());
            ph.step(STEP);
        }
        let intake = !extra.is_empty();
        assert_eq!(w.achieved(LungOne),intake,"{extra:?}");
        assert_eq!(ph.ray(vec3(53.57,6.33,100.5),Vec3::NEG_Y,1.27).is_some(),intake);
        assert_eq!(ph.ray(vec3(61.72,1.12,99.05),Vec3::X,2.1).is_none(),intake);
        assert!(ph.ray(vec3(30.,1.18,100.),Vec3::X,3.74).is_none());
        assert!(ph.ray(vec3(37.94,1.18,112.),Vec3::NEG_Z,4.3).is_none());
        assert_eq!(w.achieved(ChoirOpen),extra.iter().any(|flag|matches!(flag, ChoirOpen|SluiceOpen|StoreChain)));
    }
}
#[test]
fn a_restored_pin_lowers_the_screen_and_keeps_a_floor_passage() {
    use Flag::*;
    let (mut w, mut ph) = port();
    for removed in [false,true] {
        let mut flags=vec![BoatDocked,TowerChain,StoreChain,CraneEast,CraneWest];
        if removed {flags.push(PinTaken)}
        w.renew();
        w.restore_deeds(12,&flags,&mut ph);
        ph.step(STEP);
        let a=vec3(-72.391,6.563,99.19);
        assert_eq!(ph.ray(a,Vec3::X,3.).is_some(),removed);
        assert!(ph.ray(a-Vec3::Y*0.68,Vec3::X,3.).is_none());
        assert!(ph.ray(a.with_z(95.32),Vec3::X,3.).is_none());
    }
}
