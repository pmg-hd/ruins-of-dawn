//! The eight districts, in walking order. Gates move the same mesh and
//! collider. Stair returns stay in the same space as the failed crossing.
use super::*;

pub fn approach(b: &mut Builder) {
    tile(b, (-12., 12.), (-6., 3.), 4.);
    // The approach now extends south through the saddle.
    for x in [(-14., -12.), (12., 14.)] {
        wall(b, x, (-6., 21.), 14.3);
    }
    // Wind cut. A fine sand ramp and a stepped return beside it.
    let slope = -(4.0_f32 / 16.).atan();
    let pose = Frame3 { at: vec3(-2., 1.515, 10.88), rot: Quat::from_rotation_x(-slope) };
    b.buf(Mat::Rock, pose.at).bevel_box(pose, vec3(10., 0.5, 8.26), 0.);
    b.hull_at(pose, vec3(10., 0.5, 8.26), Surface::Stone);
    tile(b, (-12., 8.), (3., 21.), 0.);
    stair(b, vec3(10., 4., 3.), vec3(10., 0., 19.), 4.);
    tile(b, (8., 12.), (19., 21.), 0.);
    for side in [-1., 1.] {
        for i in 0..6 {
            let k = i as f32;
            let p = vec3(side * (12.63 + 0.45 * (k * 3.).cos()), -0.4, k * 4. - 1.);
            let h = 10. + (i as f32 * 4.).sin() * 2.;
            let mut rock = super::super::shapes::Buf::default();
            rock.lathe(Frame3::at(p), &[(3.4, 0.), (2.6, h * 0.6), (2., h), (0., h)], 8, false);
            let id = b.mesh_hull(&rock, Surface::Stone);
            b.level.slopes.push(id);
            b.buf(Mat::Rock, p).append(&rock, Mat4::IDENTITY);
        }
    }
    camp(b, vec3(0., 4., 0.), Z, None);
    b.near(vec3(0., 3., 5.), 4., Action::Say("say.noon_arrive"));
    for x in [-4.5, 4.5] {
        palm(b, vec3(x, 1., 13.), 7.8);
    }
    tint(b, vec3(0., 8.8, 13.), vec3(5.7, 0.43, 0.87), LAPIS);
    disk(b, vec3(0., 8.83, 12.07), -Z, 0.82);
    rod(b, vec3(-2., 6., 13.), vec3(2., 6., 13.), 0.1, BRASS);
    for side in [-1., 1.] {
        let base = vec3(2. * side, 2., 13.);
        slab(b, base, vec3(0.94, 0.21, 0.87), -Y * side * 0.85, SandStep);
        for z in [-0.72, 0.72] {
            rod(b, base + Z * z - Y * 0.82, base.with_y(6.) + Z * z, 0.115, BRASS);
            b.hull(base + vec3(-0.07, -0.8, z - 0.07), base + vec3(0.07, 4., z + 0.07), Surface::Wood);
        }
    }
    rod(b, vec3(2., 8.6, 13.), vec3(2., 1.34, 13.), 0.064, SAND);
    tint(b, vec3(2., 4.92, 13.), vec3(0.118, 3.64, 0.12), SAND);
    b.hull(vec3(1.88, 1.14, 12.87), vec3(2.12, 8.6, 13.13), Surface::Stone);
    b.gems(vec3(0., 4.2, 4.), vec3(0., 1.1, 17.), 5, 0.);
    tile(b, (-12., 12.), (21., 48.), 0.);
    b.footprints.pop(); // Turf grows through the joints in this court.
    wall(b, (-14., -12.), (21., 31.), 15.);
    wall(b, (-14., -12.), (37., 49.), 15.);
    tile(b, (-14., -12.), (31., 37.), 0.);
    door(b, vec3(0., 0., 48.28), true, 8., 9., SphinxWon);
    wall(b, (12., 14.), (21., 33.), 15.3);
    wall(b, (12., 14.), (39., 40.), 15.1);
    wall(b, (12., 14.), (45., 48.), 15.5);
    wall(b, (-12., -4.), (48., 50.), 15.2);
    wall(b, (4., 12.), (48., 50.), 15.2);
    b.solid(Mat::Stone, vec3(-4., 9., 48.), vec3(4., 15.1, 50.));
    for x in [-6., 10.9] {
        for z in [24., 30.2, 42.3, 46.] {
            if x > 0. && z == 42.3 {
                continue;
            }
            palm(b, vec3(x, 0., z), 10.6);
        }
    }
    let p = vec3(5.9, 6.1, 34.);
    for k in 0..10 {
        let dz = (k as f32 * 2.7).cos().abs();
        tint(b, p + X * (k as f32 * 0.83 - 3.8) + Z * dz, vec3(0.419, 0.04, 4.3 - dz), if k % 3 == 0 { CLAY } else { SAND });
    }
    for x in [1.45, 10.6] {
        for z in [29.55, 38.55] {
            rod(b, vec3(x, 0., z), vec3(x, 6.42, z), 0.084, BRASS);
            b.hull(vec3(x - 0.1, 0., z - 0.1), vec3(x + 0.1, 6.45, z + 0.1), Surface::Wood);
        }
    }
    for (k, x) in [3.5, 7.5].into_iter().enumerate() {
        prop(b, vec3(x, 0., 33.3), vec3(0.52, 0.045, 0.17), SAND, Motion::Ripple(k));
    }
    for z in [26., 38.] {
        let bed = Island {
            discs: vec![(vec3(-8.8, 0.14, z), 3.)],
            thickets: vec![(vec2(-8.7, z), 2.0)],
            bumps: 0.05,
            depth: 0.7,
            grass: 0.55,
            seed: 26.,
            ..Default::default()
        };
        b.grove(&bed, &[(-10., z + 1.9, 1.1)], 0.);
        super::super::cliffs::finish_island(b, &bed, 2);
    }
    camp(b, vec3(0., 0., 26.), Z, None);
    b.near(vec3(0., 0., 33.), 4., Action::Say("say.noon_court"));
    // The groove count reads on every preset. Four raised rivets repeat on the pan.
    for k in 0..4 {
        let x = 5.3 + k as f32 * 1.5;
        tint(b, vec3(x, 0.032, 36.), vec3(0.07, 0.03, 2.6), LAPIS);
        for j in 0..=k {
            stud(b, vec3(x + (j as f32 - k as f32 * 0.5) * 0.32, 0.02, 32.92), Y, 0.136);
        }
    }
    // The tip sweeps the grooves even with dynamic shadows disabled.
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Cloth);
    g.tint = INK * 0.52;
    g.surface(1, 1, |u, v| vec3(u * 7.5, 0., (0.5 - v) * (1.38 - u * 1.37)));
    figure(b, m, vec3(2.3, 0.088, 36.), Motion::Shade);
    let foot = vec3(2.3, 0., 36.);
    b.solid(Mat::Marble, foot - vec3(0.5, 0., 0.5), foot + vec3(0.5, 0.42, 0.5));
    b.hull(foot - vec3(0.28, 0., 0.28), foot + vec3(0.28, 3.6, 0.28), Surface::Stone);
    b.buf(Mat::Gold, foot).lathe(Frame3::yaw(foot, PI / 4.), &[(0.46, 0.4), (0.26, 3.12), (0., 3.66)], 4, false);
    // The scale door and its feather.
    tile(b, (12., 24.), (33., 39.), 0.);
    wall(b, (14., 23.), (31., 33.), 13.5);
    wall(b, (14., 23.), (39., 40.), 13.8);
    b.solid(Mat::Stone, vec3(12., 6., 33.), vec3(14., 15., 39.));
    slab(b, vec3(23., 3.14, 36.), vec3(0.86, 2.87, 3.05), Y * 6.5, RayAligned);
    b.item(Pickup::Medkit, vec3(-3., 0.6, 34.));
}

pub fn jackal(b: &mut Builder) {
    wall(b, (-11., -9.), (50., 55.), 15.);
    wall(b, (-11., -9.), (60., 85.), 15.);
    tile(b, (-11., -9.), (55., 60.), 3.);
    wall(b, (9., 11.), (50., 65.), 15.);
    wall(b, (9., 11.), (79., 84.), 15.3);
    wall(b, (-9., 9.), (84., 86.), 15.4);
    stair(b, vec3(0., 0., 48.), vec3(0., 3., 55.), 8.);
    tile(b, (-9., 9.), (55., 84.), 3.);
    for x in [(-9., -4.), (4., 9.)] {
        wall(b, x, (50., 55.), 13.);
    }
    camp(b, vec3(0., 3., 57.), Z, None);
    for (k, home_x) in [-5., 0.].into_iter().enumerate() {
        let z = scales::slit(k);
        let home = vec3(home_x, 3. + BLOCK_HALF.y, z);
        let col = b.hull(home - BLOCK_HALF, home + BLOCK_HALF, Surface::Stone);
        b.footprints.pop();
        b.level.blocks.push(BlockDef { home, half: BLOCK_HALF, col });
        let x = if k == 0 { (-5.5, -2.5) } else { (-2.5, 0.5) };
        b.level.block_zones.push(Aabb::new(vec3(x.0, 3., z), vec3(x.1, 3., z)));
        for side in [-1., 1.] {
            tint(b, vec3((x.0 + x.1) * 0.5, 3.016, z + side * 0.55), vec3((x.1 - x.0) * 0.5, 0.015, 0.049), BRASS);
        }
        tint(b, vec3(-2.5, 3.035, z), vec3(0.65, 0.028, 0.65), JADE);
        // A jackal mask around the mouth of each dart tube.
        let snout = vec3(8.92, 3.81, z);
        b.solid(Mat::Stone, snout - vec3(0.23, 0.81, 0.94), snout + vec3(0.28, 2.85, 0.94));
        b.hull(snout - vec3(0.46, 0.81, 0.92), snout + vec3(0.21, 2.8, 0.92), Surface::Stone);
        tint(b, snout, vec3(0.41, 0.35, 0.43), INK);
        tint(b, snout + Y * 0.86, vec3(0.27, 0.6, 0.84), LAPIS);
        for side in [-1., 1.] {
            stud(b, snout + vec3(-0.29, 1., side * 0.47), -X, 0.16);
            rod(b, snout + Y * 1.51 + Z * side * 0.63, snout + Y * 2.71 + Z * side * 0.77, 0.15, INK);
        }
        prop(b, snout, vec3(0.47, 0.042, 0.042), BRASS, Motion::Dart(k));
        let flag = if k == 0 { DartOne } else { DartTwo };
        // A bar high on the colonnade rises as the matching slit is protected.
        for x in [(-9., -2.), (2., 8.92)] {
            wall(b, x, (z + 2.32, z + 3.05), 12.7);
        }
        door(b, vec3(0., 3., z + 2.66), true, 4., 6., flag);
        b.solid(Mat::Stone, vec3(-2., 9., z + 2.32), vec3(2., 12.68, z + 3.05));
    }
    b.near(vec3(-3., 3., 59.), 2.5, Action::Say("say.noon_jackal"));
    // Long crossing with a short set of recovery steps on its south side.
    wall(b, (9., 19.), (63., 65.), 16.);
    wall(b, (9., 19.), (79., 81.), 16.);
    tile(b, (9., 19.), (65., 71.5), -1.);
    wall(b, (9., 10.), (65., 71.45), 12.);
    tile(b, (9., 19.), (74., 79.), -1.);
    tile(b, (16., 19.), (71.5, 74.), -1.);
    stair(b, vec3(9., 3., 72.75), vec3(16., -1., 72.75), 2.5);
    rod(b, vec3(14., 12.6, 65.), vec3(14., 12.6, 79.), 0.34, INK);
    b.grapple_facing(vec3(14., 10.7, 74.), 5.5, vec3(14., 12.6, 74.), X);
    for x in [8.3, 19.6] {
        tint(b, vec3(x, 3.019, 74.), vec3(0.24, 0.018, 2.), BRASS);
    }
    // Secret behind the cracked brick, at the level of the trough.
    use_at(b, vec3(14., -1., 77.35), Z, Control::Brick);
    slab(b, vec3(14., 1., 78.25), vec3(1.45, 2., 0.42), Y * 4.3, Niche);
    for x in [11.9, 16.1] {
        wall(b, (x - 0.65, x + 0.65), (76.9, 79.), 8.5);
    }
    b.item(Pickup::Secret, vec3(14., 0., 78.86));
}

pub fn needle(b: &mut Builder) {
    tile(b, (19., 26.), (60., 84.), 3.);
    stair(b, vec3(26., 3., 74.), vec3(35., 8., 74.), 6.);
    for z in [(60., 71.), (77., 84.)] {
        wall(b, (26., 35.), z, 14.8);
    }
    tile(b, (35., 48.), (60., 84.), 8.);
    for x in [(19., 20.), (25., 42.), (47., 48.)] {
        wall(b, x, (84., 86.), 18.);
    }
    tile(b, (20., 25.), (84., 86.), 3.);
    tile(b, (42., 47.), (84., 86.), 8.);
    door(b, vec3(26.28, 3., 74.), false, 6., 9., ZenithWon);
    wall(b, (48., 50.), (60., 84.), 19.);
    wall(b, (19., 36.), (58., 60.), 17.);
    wall(b, (42., 48.), (58., 60.), 16.6);
    wall(b, (18., 19.), (60., 65.), 16.6);
    wall(b, (18., 19.), (79., 84.), 16.6);
    camp(b, vec3(22., 3., 74.), X, None);
    // A plinth keeps Kaia clear of the turning facets. The gold faces
    // meet at the end of the runners, where the two wings form one scarab.
    b.solid(Mat::Stone, vec3(36.95, 8., 75.96), vec3(41.99, 8.39, 78.04));
    for z in [75.94, 78.06] {
        b.solid(Mat::Wood, vec3(36.97, 8.2, z - 0.087), vec3(41.97, 8.96, z + 0.087));
    }
    // Horizontal rollers. The scarab is split across the join.
    for z in [76.55, 77.5] {
        rod(b, vec3(35., 8.23, z), vec3(45., 8.23, z), 0.15, BRASS);
    }
    let mut cap = Model::new();
    buf(&mut cap, Mat::Marble).lathe(Frame3::yaw(Vec3::ZERO, PI / 4.), &[(1.45, 0.), (1.31, 1.6), (0.06, 3.1)], 4, false);
    let wing = buf(&mut cap, Mat::Cloth);
    wing.tint = JADE;
    for j in 0..5 {
        let h = 0.2 * j as f32;
        wing.tube(&[vec3(0.86, 0.44 + h, -1.11), vec3(-0.52 + h * 0.46, 0.82 + h, -1.11)], 0.086, 0.061, 8);
    }
    for j in 0..5 {
        let h = 0.2 * j as f32;
        rod(b, vec3(42.23, 8.82 + h, 75.87), vec3(43.46 - h * 0.46, 9.2 + h, 75.87), 0.082, JADE);
    }
    buf(&mut cap, Mat::Gold).tube(&[vec3(0.9, 0.85, -0.94), vec3(0.9, 0.85, -1.16)], 0.31, 0.26, 12);
    let base = vec3(38., 8.38, 77.);
    let col = b.hull(base - vec3(1., 0., 1.), base + vec3(1., 1.67, 1.), Surface::Stone);
    b.footprints.pop();
    figure(b, cap, base, Motion::Cap(col));
    b.solid(Mat::Marble, vec3(42., 8., 75.96), vec3(44.1, 10., 78.04));
    stud(b, vec3(42.26, 9.23, 75.93), -Z, 0.29);
    for x in [38., 41.] {
        palm(b, vec3(x, 8., 81.), 8.);
    }
    use_at(b, vec3(38., 8., 75.27), Z, Control::Rotate);
    use_at(b, vec3(35.95, 8., 76.94), X, Control::Push);
    b.near(vec3(37., 8., 74.), 2.5, Action::Say("say.noon_tip"));
    // The high landing bends back to B, completely separate from the jar hall.
    door(b, vec3(39., 8., 59.5), true, 6., 6.5, Shadow);
    wall(b, (35., 36.), (56., 58.), 17.);
    wall(b, (42., 43.), (56., 58.), 17.);
    tile(b, (36., 42.), (56., 60.), 8.);
    tile(b, (36., 38.), (50., 56.), 8.);
    wall(b, (36., 38.), (48.15, 50.), 16.7);
    tile(b, (16., 22.), (54., 56.), 8.);
    tile(b, (22., 36.), (50., 56.), 8.);
    wall(b, (16., 35.), (56., 58.), 17.);
    wall(b, (22., 36.), (49.1, 50.), 17.4);
    wall(b, (22., 23.), (48., 49.1), 17.8);
    stair(b, vec3(19., 0., 44.), vec3(19., 8., 54.), 6.);
    tile(b, (12., 22.), (40., 44.), 0.);
    tile(b, (12., 16.), (44., 45.), 0.);
    wall(b, (14., 16.), (45., 56.), 15.7);
    wall(b, (22., 23.), (40., 48.), 14.);
    door(b, vec3(13., 0., 42.5), false, 5., 6., Shadow);
    b.solid(Mat::Stone, vec3(12., 6., 40.), vec3(14., 15., 45.));
    for k in 0..6 {
        let x = 17.6 + k as f32 * 3.3;
        b.item(Pickup::Gem, vec3(x, 8.6, 55.));
    }
}
pub fn balance(b: &mut Builder) {
    b.area = Area::Vault;
    tile(b, (24., 48.), (24., 48.), 0.);
    wall(b, (23., 49.), (22., 24.), 13.);
    for x in [(23., 24.), (48., 49.)] {
        wall(b, x, (24., 33.), 13.);
        wall(b, x, (39., 48.), 13.);
        b.solid(Mat::StoneDeep, vec3(x.0, 6., 33.), vec3(x.1, 13., 39.));
    }
    wall(b, (24., 39.), (48., 49.), 13.);
    wall(b, (43., 49.), (48., 49.), 13.);
    b.solid(Mat::StoneDeep, vec3(39., 6., 48.), vec3(43., 13., 49.));
    b.solid(Mat::StoneDeep, vec3(23.25, 12., 23.25), vec3(48.75, 16.73, 48.75));
    door(b, vec3(48.52, 0., 36.), false, 6., 6., Balance);
    door(b, vec3(41., 0., 48.58), true, 4., 6., Lid);
    camp(b, vec3(27., 0., 36.), X, Some(Shadow));
    for x in [27., 45.] {
        for z in [28., 43.] {
            palm(b, vec3(x, 0., z), 12.);
        }
    }
    b.near(vec3(31., 0., 35.), 3., Action::Say("say.noon_jars"));
    let at = vec3(36., 0., 37.);
    for k in 0..3 {
        let p = at + X * ((k as f32 - 1.) * 3.);
        use_at(b, p - Z * 1.06, Z, Control::Jar(k));
        b.solid(Mat::Marble, p - vec3(0.84, 0., 0.64), p + vec3(0.84, 0.7, 0.64));
        let mut m = Model::new();
        let g = buf(&mut m, Mat::Cloth);
        g.tint = [CLAY, LAPIS, JADE][k];
        g.lathe(Frame3::at(Vec3::ZERO), &[(0.28, 0.), (0.47, 0.63), (0.52, 0.96), (0.23, 1.22), (0.27, 1.4), (0., 1.4)], 16, true);
        for y in [0.17, 1.34] {
            buf(&mut m, Mat::Gold).cylinder(Frame3::at(Y * y), if y > 1. { 0.29 } else { 0.36 }, if y > 1. { 0.29 } else { 0.36 }, 0.075, 16);
        }
        for j in 0..=k {
            let dx = (j as f32 - k as f32 * 0.5) * 0.23;
            let a = vec3(dx, 0.8, -0.45);
            buf(&mut m, Mat::Gold).tube(&[a, a - Z * 0.12], 0.113, 0.1, 9);
            stud(b, p + vec3(dx, 0.37, -0.655), -Z, 0.106);
        }
        figure(b, m, p + Y * 0.71, Motion::Jar(k));
    }
    // Brass scale, weighted feather, folding drain, upper vent and return pedal.
    for x in [30.5, 41.5] {
        b.hull(vec3(x - 0.26, 0., 39.71), vec3(x + 0.26, 6.48, 40.29), Surface::Stone);
        tint(b, vec3(x, 3.24, 40.), vec3(0.2, 3.24, 0.25), LAPIS);
        for z in [39.82, 40.18] {
            rod(b, vec3(x, 6.3, 40.), vec3(x, 0.6, z), 0.045, BRASS);
        }
    }
    // Slatted guard encloses the moving pan and all three sockets.
    for j in 0..=26 {
        let x = 31.5 + j as f32 * 9. / 26.;
        tint(b, vec3(x, 0.5, 39.), vec3(0.043, 0.5, 0.042), INK);
        tint(b, vec3(x, 0.51, 41.), vec3(0.041, 0.51, 0.043), INK);
    }
    for h in [0.17, 0.92] {
        for z in [39., 41.] {
            tint(b, vec3(36., h, z), vec3(4.56, 0.07, 0.063), LAPIS);
        }
        for x in [31.5, 40.5] {
            tint(b, vec3(x, h, 40.), vec3(0.068, 0.075, 1.), LAPIS);
        }
    }
    for z in [39., 41.] {
        b.hull(vec3(31.42, 0., z - 0.07), vec3(40.58, 1., z + 0.07), Surface::Stone);
    }
    for x in [31.5, 40.5] {
        b.hull(vec3(x - 0.07, 0., 39.), vec3(x + 0.07, 1., 41.), Surface::Stone);
    }
    prop(b, vec3(36., 0.74, 40.), vec3(4.5, 0.16, 1.02), BRASS, Motion::Pan);
    prop(b, vec3(36., 6.67, 42.6), vec3(0.28, 0.22, 3.75), BRASS, Motion::Beam);
    prop(b, vec3(36., 6.4, 40.), vec3(5.9, 0.43, 0.29), INK, Motion::Pan);
    b.hull(vec3(35.54, 0., 42.33), vec3(36.46, 6.5, 43.07), Surface::Stone);
    tint(b, vec3(36., 3., 42.7), vec3(0.46, 3.5, 0.37), JADE);
    prop(b, vec3(36., 8.6, 47.8), vec3(2., 0.73, 0.12), INK, Motion::Vent);
    prop(b, vec3(40., 0.045, 34.), vec3(0.56, 0.04, 0.88), INK, Motion::Grille);
    let mut studs = Model::new();
    for i in 0..4 {
        let p = X * (i as f32 - 1.5);
        buf(&mut studs, Mat::Gold).tube(&[p, p - Z * 0.11], 0.33, 0.29, 12);
        buf(&mut studs, Mat::Ember).tube(&[p - Z * 0.09, p - Z * 0.19], 0.255, 0.001, 12);
    }
    figure(b, studs, vec3(36., 6.4, 39.78), Motion::Pan);
    disk(b, vec3(31., 4., 47.91), -Z, 2.);
    for x in [31., 41.] {
        lamp(b, vec3(x, 4.8, 37.8), vec3(3., 1.76, 0.56), 10.);
    }
    lamp(b, vec3(36., 3.8, 32.), vec3(0.48, 1.92, 2.75), 9.);
    use_at(b, vec3(36., 0., 31.5), -Z, Control::Reset);
    tint(b, vec3(36., 0.05, 31.5), vec3(0.8, 0.051, 0.6), CLAY);
    stud(b, vec3(36., 0.108, 31.5), Y, 0.37);
    b.area = Area::Necropolis;
}

pub fn well(b: &mut Builder) {
    // The dry landing is a checkpoint. Lintels seal the surface but leave
    // room for a full turn underneath. The middle bay opens to the sky.
    tile(b, (48., 55.), (33., 39.), 0.);
    wall(b, (49., 55.), (31., 33.), 14.);
    wall(b, (49., 55.), (39., 41.), 14.);
    camp(b, vec3(52., 0., 36.), X, Some(Balance));
    wall(b, (55., 77.), (26., 28.), 15.5);
    wall(b, (82., 85.), (26., 28.), 15.5);
    tile(b, (77., 82.), (26., 28.), 0.);
    door(b, vec3(79.5, 0., 27.), true, 5., 9., Drain);
    door(b, vec3(72., 0., 47.6), true, 4., 7.2, FloodWon);
    wall(b, (55., 57.), (28., 33.), 15.);
    wall(b, (55., 57.), (39., 48.), 15.4);
    wall(b, (83., 85.), (28., 41.), 15.7);
    wall(b, (83., 85.), (45., 48.), 15.7);
    tile(b, (83., 85.), (41., 45.), 0.);
    door(b, vec3(84., 0., 43.), false, 4., 10., FloodWon);
    wall(b, (57., 70.), (46., 48.), 16.);
    wall(b, (74., 83.), (46., 48.), 16.3);
    tile(b, (55., 58.), (33., 39.), 0.);
    tile(b, (57., 58.), (28., 33.), 0.);
    tile(b, (57., 58.), (39., 46.), 0.);
    tile(b, (58., 76.), (28., 46.), -6.7);
    let surface = -0.38;
    b.water_rect(vec2(58., 28.), vec2(76., 46.), surface, 6.32);
    b.level.pools.push(Aabb::new(vec3(58., -6.85, 28.), vec3(76., surface, 46.)));
    b.near(vec3(56., 0., 36.), 2.2, Action::Say("say.noon_well"));
    for (i, x) in [61.5, 70.5].into_iter().enumerate() {
        b.solid(Mat::StoneDeep, vec3(x, -2.96, 28.), vec3(x + 1.4, 11., 46.));
        for z in [32.8, 39.2] {
            b.solid(Mat::StoneDeep, vec3(x, -6.7, z - 0.44), vec3(x + 1.4, -2.96, z + 0.44));
        }
        tint(b, vec3(x - 0.06, -2.85, 36.), vec3(0.12, 0.13, 2.8), JADE);
        disk(b, vec3(x - 0.07, 1.4, 36.), -X, 0.9);
        let z = if i == 0 { 33. } else { 39. };
        lamp(b, vec3(x - 1., -4., z), vec3(0.34, 1.9, 2.3), 6.);
    }
    // A dry chin shelf clear of the centre swimming lane.
    b.solid(Mat::Marble, vec3(64.5, -1.1, 40.7), vec3(68., 0.05, 43.6));
    // Breathing statue. A trail of beads and a diagonal shaft of light.
    let p = vec3(66., -6.7, 40.);
    b.solid(Mat::StoneDeep, p - vec3(1.45, 0., 1.45), p + vec3(1.45, 1.03, 1.45));
    b.hull(p + vec3(-1.29, 1., -1.29), p + vec3(1.29, 8.8, 1.29), Surface::Stone);
    b.buf(Mat::Marble, p).lathe(Frame3::at(p), &[(1.42, 0.), (1.37, 1.), (0.7, 5.4), (1.34, 6.6), (0.7, 7.), (0.63, 8.5), (0., 8.68)], 12, false);
    tint(b, p + Y * 7.96, vec3(1.02, 0.69, 0.66), LAPIS);
    for x in [-0.35, 0.35] {
        stud(b, p + vec3(x, 7.96, -0.69), -Z, 0.18);
    }
    disk(b, p + vec3(0., 9.1, -0.5), -Z, 0.79);
    b.level.shafts.push((vec3(68., 9., 36.), vec3(72., -5., 36.), 2.4));
    b.gems(vec3(60., -5.6, 36.), vec3(74., -5.6, 36.), 7, 1.2);
    tile(b, (76., 83.), (28., 46.), 0.);
    use_at(b, vec3(79., 0., 39.), Z, Control::DrainChain);
    b.solid(Mat::Marble, vec3(77.89, 0., 39.84), vec3(80.11, 2., 40.23));
    b.hull(vec3(77.88, 0., 39.59), vec3(80.12, 2.02, 40.19), Surface::Stone);
    rod(b, vec3(79., 0.7, 40.), vec3(79., 8.6, 40.), 0.085, BRASS);
    rod(b, vec3(79., 8.6, 40.), vec3(84., 8.6, 40.), 0.18, INK);
    disk(b, vec3(79., 1.3, 39.8), -Z, 0.45);
    // Stepping stones rise from the bed. The last is the foot of the north stair.
    for (i, z) in [40.5, 43.65].into_iter().enumerate() {
        let x = if i == 0 { 74.23 } else { 73.5 };
        slab(b, vec3(x, -9.9, z), vec3(1.7, 3.29, 1.498), Y * 6.61, Drain);
    }
    door(b, vec3(72., -6.8, 46.32), true, 4., 14., Drain);
    b.solid(Mat::Stone, vec3(70., 7.2, 46.), vec3(74., 16., 48.));
    tile(b, (70., 74.), (46., 48.), 0.);
    stair(b, vec3(72., 0., 48.), vec3(72., 3., 56.), 4.);
    wall(b, (68., 70.), (48., 56.), 15.);
    wall(b, (74., 76.), (48., 56.), 15.3);
}

pub fn treasury(b: &mut Builder) {
    // The return passage turns west to the top of the rope above the hall.
    tile(b, (39., 43.), (48., 55.), 0.);
    tile(b, (43., 48.), (51., 55.), 0.);
    wall(b, (38., 39.), (49., 56.), 15.7);
    wall(b, (43., 48.), (49., 51.), 14.9);
    wall(b, (39., 59.), (55., 57.), 16.2);
    wall(b, (48., 60.), (49., 51.), 17.);
    tile(b, (48., 60.), (51., 55.), 3.);
    super::super::town::ladder(b, vec3(48., 0., 53.), -X, 3.);
    for dx in [-0.42, 0.42] {
        rod(b, vec3(47.91, 0., 53. + dx), vec3(47.91, 3.2, 53. + dx), 0.041, BRASS);
    }
    tile(b, (60., 68.), (51., 56.), 3.);
    wall(b, (60., 68.), (49., 51.), 16.6);
    wall(b, (59., 60.), (55., 84.), 17.);
    door(b, vec3(59.5, 3., 53.), false, 4., 6., Lid);
    b.solid(Mat::Stone, vec3(59., 9., 51.), vec3(60., 17., 55.));
    tile(b, (60., 84.), (56., 78.), 3.);
    wall(b, (76., 84.), (54., 56.), 15.);
    wall(b, (84., 86.), (56., 80.), 16.);
    tile(b, (84., 86.), (80., 84.), 3.);
    wall(b, (60., 66.), (78., 80.), 17.3);
    wall(b, (70., 84.), (78., 80.), 17.1);
    tile(b, (66., 70.), (78., 80.), 3.);
    door(b, vec3(68., 3., 78.8), true, 4., 6., Lid);
    b.solid(Mat::Stone, vec3(66., 9., 78.), vec3(70., 17., 80.));
    camp(b, vec3(72., 3., 61.), Z, Some(Drain));
    b.near(vec3(72., 3., 66.), 3., Action::Say("say.noon_lids"));
    for k in 0..3 {
        let p = scales::tread(k);
        prop(b, p + Y * 0.09, vec3(1.05, 0.088, 1.29), LAPIS, Motion::Pedal(k));
        use_at(b, p + Z * 0.85, Z, Control::Pin(k));
        // Three pans of the same diameter, different amounts of stone.
        let mut m = Model::new();
        let h = 0.27 + 0.23 * k as f32;
        buf(&mut m, Mat::Marble).lathe(Frame3::at(Vec3::ZERO), &[(0., 0.), (1.62, 0.), (1.54, h), (1.4, h + 0.18), (0., h + 0.18)], 16, false);
        buf(&mut m, Mat::Gold).cylinder(Frame3::at(Y * 0.12), 1.66, 1.66, 0.095, 16);
        figure(b, m, p + Z * 3.3 + Y * 2.08, Motion::Lid(k));
        for x in [-1., 1.] {
            let top = p + Z * 3.3 + X * x + Y * 9.;
            rod(b, top, top - Y * 7.42, 0.037, BRASS);
        }
        rod(b, p + Z * 1.49, p + Z * 1.49 + Y * 1.1, 0.085, BRASS);
        tint(b, p + vec3(0., 0.26, 1.44), vec3(0.22, 0.26, 0.22), LAPIS);
        b.hull(p + vec3(-0.21, 0., 1.24), p + vec3(0.21, 1.18, 1.64), Surface::Wood);
        stud(b, p + Z * 1.37 + Y * 0.96, -Z, 0.21);
        if k > 0 {
            prop(b, p + Z * 3.3 + Y * 0.85, vec3(0.37, 0.73, 0.36), SAND, Motion::Sand(k));
        }
    }
    rod(b, vec3(59., 12., 75.3), vec3(85., 12., 75.3), 0.43, INK);
    // The heaviest pan remains live. Sand reveals a route above the low aperture.
    for i in 0..7 {
        let height = (i + 1) as f32 * 0.24;
        let mut m = Model::new();
        let half = vec3(0.29, 1., 1.6);
        let g = buf(&mut m, Mat::Cloth);
        g.tint = SAND;
        g.bevel_box(Frame3::at(Vec3::ZERO), half, 0.057);
        move_by(b, m, vec3(77.56 + i as f32 * 0.55, 1.93, 74.), half, SandBank, Y * (height + 0.07), 1.2);
    }
    b.solid(Mat::Stone, vec3(81., 3., 72.), vec3(84., 6.95, 76.));
    // The solid lids are high enough for a running jump to this niche.
    // The same counterweight that releases the sand lifts its grille.
    for z in [71.83, 76.17] {
        b.solid(Mat::Stone, vec3(80.92, 3., z - 0.18), vec3(84.07, 13., z + 0.18));
    }
    door(b, vec3(81.1, 6.83, 74.), false, 4., 5.8, SandBank);
    b.item(Pickup::Secret, vec3(82.55, 7.62, 74.));
    for x in [62., 81.] {
        for z in [59., 68.] {
            palm(b, vec3(x, 3., z), 10.);
        }
    }
    b.gems(vec3(72., 3., 58.), vec3(72., 3., 67.), 4, 0.);
    b.item(Pickup::Medkit, vec3(66., 3.55, 66.));
}

pub fn barge(b: &mut Builder) {
    tile(b, (60., 84.), (80., 84.), 3.);
    wall(b, (58., 60.), (84., 121.), 18.);
    wall(b, (84., 86.), (84., 91.), 18.);
    wall(b, (84., 86.), (97., 121.), 18.);
    tile(b, (84., 86.), (91., 97.), 5.);
    door(b, vec3(68., 3., 84.28), true, 4., 8., PyramidWon);
    wall(b, (60., 84.), (121., 123.), 11.36);
    stair(b, vec3(68., 3., 84.), vec3(68., 5., 89.), 4.);
    for x in [(60., 66.), (70., 84.)] {
        wall(b, x, (84., 89.), 14.);
    }
    tile(b, (60., 84.), (89., 99.), 5.);
    camp(b, vec3(68., 5., 91.8), Z, Some(Lid));
    // A funerary barge on a bed of dunes. Strakes, high beaks, ribbed deck.
    for side in [-1., 1.] {
        let mid = vec3(72. + side * 3.65, 5.54, 99.12);
        b.hull(mid - vec3(1.08, 0.61, 0.28), mid + vec3(1.08, 1.12, 0.28), Surface::Wood);
    }
    for k in 0..20 {
        let z = 89.35 + k as f32 * 0.49;
        tint(b, vec3(72., 5.025, z), vec3(4.56, 0.026, 0.234), if k % 2 == 0 { CLAY } else { vec3(0.63, 0.28, 0.18) });
    }
    use_at(b, vec3(75., 5., 94.), Z, Control::Take);
    use_at(b, vec3(72., 5., 97.4), Z, Control::Rest);
    for x in [70.94, 73.06] {
        b.hull(vec3(x - 0.11, 5., 97.89), vec3(x + 0.11, 6.16, 98.11), Surface::Wood);
        tint(b, vec3(x, 5.56, 98.), vec3(0.11, 0.6, 0.11), BRASS);
    }
    let mut oar = Model::new();
    let g = buf(&mut oar, Mat::Cloth);
    g.tint = INK;
    g.lathe(Frame3::at(Vec3::ZERO), &[(0., -1.32), (0.24, -1.05), (0.29, -0.59), (0.086, -0.25), (0.073, 1.32), (0., 1.37)], 8, false);
    for j in 0..4 {
        buf(&mut oar, Mat::Gold).cylinder(Frame3::at(Y * (0.18 + j as f32 * 0.19)), 0.097, 0.097, 0.08, 12);
    }
    figure(b, oar, vec3(75., 6.4, 94.73), Motion::Oar);
    rod(b, vec3(60., 14., 104.), vec3(84., 14., 104.), 0.35, INK);
    b.grapple(vec3(72., 12.7, 104.), 5.5, vec3(72., 14., 104.));
    tile(b, (60., 77.), (99., 109.), 1.);
    tint(b, vec3(76.75, 1.032, 103.), vec3(0.12, 0.022, 4.), SAND);
    tile(b, (77., 84.), (106., 109.), 1.);
    stair(b, vec3(80.5, 5., 99.), vec3(80.5, 1., 106.), 7.);
    tile(b, (60., 84.), (109., 113.), 5.);
    stair(b, vec3(72., 5., 113.), vec3(72., 7., 118.), 8.);
    for x in [(60., 68.), (76., 84.)] {
        wall(b, x, (113., 118.), 15.);
    }
    tile(b, (60., 84.), (118., 121.), 7.);
    use_at(b, vec3(72., 7., 119.4), Z, Control::Leave);
    for side in [-1., 1.] {
        let a = vec3(72. + side * 3.7, 7., 120.2);
        rod(b, a, a + Y * 11., 0.16, BRASS);
    }
    b.solid(Mat::Marble, vec3(68.16, 7., 119.75), vec3(75.84, 8.34, 120.33));
    for x in [68.3, 75.7] {
        b.hull(vec3(x - 0.17, 7., 120.04), vec3(x + 0.17, 18., 120.36), Surface::Wood);
    }
    tint(b, vec3(72., 8.28, 120.), vec3(3.9, 0.17, 0.37), LAPIS);
    disk(b, vec3(72., 7.57, 119.72), -Z, 0.51);
    let fabric = b.buf(Mat::Cloth, vec3(72., 13., 120.));
    for (low, high, c) in [(0., 0.083, CLAY), (0.083, 0.12, LAPIS), (0.12, 0.17, BRASS), (0.17, 0.83, SAND), (0.83, 0.92, CLAY), (0.92, 1., BRASS)] {
        fabric.tint = c;
        fabric.surface(28, 9, |u, v| {
            let a = 2. * u - 1.;
            let t = high - v * (high - low);
            vec3(
                72. + a * 3.71,
                10.33 + 7.09 * t + 0.42 * (1. - t) * a * a,
                120.1 - (t * PI).sin() * (1.1 - 0.86 * a * a) + 0.035 * (a * 46. + t * 3.).cos(),
            )
        });
    }
    fabric.tint = Vec3::ONE;
    disk(b, vec3(72., 13.43, 118.88), -Z, 1.12);
}

pub fn survey(b: &mut Builder) {
    use Move::*;
    let mut path = |list: &[(f32, f32, f32)]| {
        for p in list.windows(2) {
            let at = |(x, y, z)| vec3(x, y, z);
            b.leg(Walk, at(p[0]), at(p[1]));
        }
    };
    path(&[
        (0., 4., 0.),
        (0., 4., 3.),
        (0., 2., 11.),
        (0., 0., 19.),
        (0., 0., 23.),
        (0., 0., 26.),
        (0., 0., 32.),
        (0., 0., 37.),
        (0., 0., 44.),
        (0., 0., 48.),
        (0., 3., 55.17),
        (0., 3., 57.),
        (-3., 3., 59.),
        (-6.2, 3., 62.),
    ]);
    path(&[(0., 3., 71.5), (0., 3., 74.), (4., 3., 74.), (8.7, 3., 74.)]);
    path(&[(19.4, 3., 74.), (22., 3., 74.), (25.85, 3., 74.), (35.15, 8., 74.), (38., 8., 74.), (38., 8., 75.), (39., 8., 70.), (39., 8., 63.)]);
    path(&[(25., 0., 36.), (27., 0., 36.), (31., 0., 36.), (33., 0., 35.6), (36., 0., 35.6), (39., 0., 35.6), (43., 0., 36.), (46., 0., 36.)]);
    path(&[(50., 0., 36.), (52., 0., 36.), (55., 0., 36.), (57., 0., 36.)]);
    path(&[(77., 0., 36.), (79., 0., 36.), (79., 0., 39.)]);
    path(&[(72., 0., 47.9), (72., 3., 56.13), (72., 3., 61.), (72., 3., 66.), (68., 3., 70.), (68., 3., 72.)]);
    path(&[(68., 3., 81.), (68., 3., 83.87), (68., 5., 89.13), (68., 5., 92.), (72., 5., 94.), (75., 5., 94.), (72., 5., 97.), (72., 5., 98.8)]);
    path(&[(72., 5., 109.3), (72., 5., 111.), (72., 5., 112.89), (72., 7., 118.16), (72., 7., 119.4)]);
    b.leg(Swing, vec3(8.7, 3., 74.), vec3(19.4, 3., 74.));
    b.leg(Swing, vec3(72., 5., 98.8), vec3(72., 5., 109.3));
}
