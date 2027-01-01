//! Shared presentation of the works on the two approaches and in the archive.
use super::*;
#[derive(Default, Clone, Copy)]
pub(super) struct Solid {
    pub model: usize,
    pub col: usize,
}
pub(super) fn solid_model(b: &mut Builder, m: Model) -> Solid {
    let mut hull = Buf::default();
    for g in m.values() {
        hull.append(g, Mat4::IDENTITY);
    }
    Solid {
        col: b.mesh_hull(&hull, Surface::Stone),
        model: b.model(m),
    }
}
#[derive(Default)]
pub struct Wards {
    channels: channels::Water,
    nursery: nursery::Nursery,
    breeze: breeze::Air,
    archive: archive::Archive,
    lotus: lotus::Flower,
    jets: jets::Vents,
    counterweight: counterweight::Balance,
    mouths: mouths::Fountain,
    guardian: sculpture::Guardian,
    buttons: Vec<(usize, usize, Vec3, Flag)>,
}
pub(super) fn build(b: &mut Builder, w: &mut Wards) {
    channels::build(b, &mut w.channels);
    nursery::build(b, &mut w.nursery);
    breeze::build(b, &mut w.breeze);
    archive::build(b, &mut w.archive);
    lotus::build(b, &mut w.lotus);
    jets::build(b, &mut w.jets);
    counterweight::build(b, &mut w.counterweight);
    mouths::build(b, &mut w.mouths);
    sculpture::build(b, &mut w.guardian);
    controls::controls(|p, d, dev, _| {
        let mut ring_model = Model::new();
        let mut on = Model::new();
        for (m, material) in [(&mut ring_model, Mat::Trim), (&mut on, Mat::Glow)] {
            ring(part(m, material, MINT), Vec3::ZERO, d, 0.389, 0.042, 15);
        }
        w.buttons.push((
            b.model(ring_model),
            b.model(on),
            controls::hub(p, d) - d * 0.219,
            dev.sets.unwrap(),
        ));
    });
}
impl Wards {
    pub(crate) fn flow(
        &self,
        rise: f32,
        time: f32,
        emit: impl FnMut(usize, Mat4, terrain::Waterfall),
    ) {
        self.mouths.flow(rise, time, emit)
    }
    pub(crate) fn pose(&self, s: &City, _t: f32, f: &Keys, mut put: impl FnMut(usize, Vec3, Quat)) {
        self.channels
            .physical(s, _t, f, &mut |m, p, q| put(m.model, p, q));
        self.nursery
            .physical(s, _t, f, &mut |m, p, q| put(m.model, p, q));
        self.breeze
            .physical(s, _t, f, &mut |m, p, q| put(m.model, p, q));
        self.archive
            .physical(s, _t, f, &mut |m, p, q| put(m.model, p, q));
        self.lotus
            .physical(s, _t, f, &mut |m, p, q| put(m.model, p, q));
        self.counterweight
            .physical(s, _t, f, &mut |m, p, q| put(m.model, p, q));
        self.guardian.physical(s, &mut |m, p, q| put(m.model, p, q));
        self.channels.draw(s, _t, f, &mut put);
        self.nursery.draw(s, _t, f, &mut put);
        self.breeze.draw(s, _t, f, &mut put);
        self.archive.draw(s, _t, f, &mut put);
        self.lotus.draw(s, _t, f, &mut put);
        self.jets.draw(s, _t, f, &mut put);
        self.counterweight.draw(s, _t, f, &mut put);
        self.guardian.glyphs(s, _t, &mut put);
        for &(off, on, p, key) in &self.buttons {
            let hit = s.bounced.is_some_and(|(a, _)| a.distance(p) < 1.91);
            put(
                if f.contains(&key) || hit { on } else { off },
                p,
                Quat::IDENTITY,
            )
        }
    }
    pub(crate) fn collision(
        &self,
        s: &City,
        _t: f32,
        _f: &Keys,
        mut put: impl FnMut(usize, Vec3, Quat),
    ) {
        self.channels
            .physical(s, _t, _f, &mut |m, p, q| put(m.col, p, q));
        self.nursery
            .physical(s, _t, _f, &mut |m, p, q| put(m.col, p, q));
        self.breeze
            .physical(s, _t, _f, &mut |m, p, q| put(m.col, p, q));
        self.archive
            .physical(s, _t, _f, &mut |m, p, q| put(m.col, p, q));
        self.lotus
            .physical(s, _t, _f, &mut |m, p, q| put(m.col, p, q));
        self.counterweight
            .physical(s, _t, _f, &mut |m, p, q| put(m.col, p, q));
        self.guardian.physical(s, &mut |m, p, q| put(m.col, p, q));
    }
}
