//! Shorthand for Tono synthesis graphs.
use tono_core::{
    catalog::Voice,
    dsl::{Adsr, Curve, Modulator, Node, NoiseColor, Value},
    song::{Song, note_vel},
};

pub fn chain(stages: impl IntoIterator<Item = Node>) -> Node {
    Node::Chain { stages: stages.into_iter().collect() }
}
pub fn mix(inputs: impl IntoIterator<Item = Node>) -> Node {
    Node::Mix { inputs: inputs.into_iter().collect() }
}
pub fn mul(inputs: impl IntoIterator<Item = Node>) -> Node {
    Node::Mul { inputs: inputs.into_iter().collect() }
}
pub fn gain(amount: impl Into<Value>) -> Node {
    Node::Gain { amount: amount.into() }
}
pub fn env(a: f32, d: f32, s: f32, r: f32) -> Node {
    Node::Env { adsr: Adsr { a, d, s, r, punch: 0.0 } }
}
/// Falls to -60 dB in `secs`.
pub fn decay(secs: f32) -> Node {
    gain(Modulator::Slide { from: 1.0, to: 0.001, secs, curve: Curve::Exp })
}
pub fn low(cutoff: impl Into<Value>, q: f32) -> Node {
    Node::Lowpass { cutoff: cutoff.into(), q }
}
pub fn high(cutoff: f32, q: f32) -> Node {
    Node::Highpass { cutoff: cutoff.into(), q }
}
pub fn band(cutoff: f32, q: f32) -> Node {
    Node::Bandpass { cutoff: cutoff.into(), q }
}
pub fn peak(cutoff: f32, q: f32, gain_db: f32) -> Node {
    Node::Peak { cutoff: cutoff.into(), q, gain_db }
}
pub fn noise(color: NoiseColor) -> Node {
    Node::Noise { color }
}
pub fn mode(freq: f32, gain: f32, decay: f32) -> tono_core::dsl::Mode {
    tono_core::dsl::Mode { freq, decay, gain }
}
/// A struck or plucked body. Tono allows 64 modes per bank, so larger ones are split. The contact is as short as Tono allows (0.3 ms) and
/// its low-pass effect is undone, so that the levels of the modes alone decide the tone.
pub fn strike(mut modes: Vec<tono_core::dsl::Mode>) -> Node {
    for m in &mut modes {
        let x = m.freq * 0.0003;
        let pulse = (std::f32::consts::PI * x).sin() / (std::f32::consts::PI * x) / (1.0 - x * x);
        m.gain /= pulse.clamp(0.25, 1.0);
    }
    mix(modes.chunks(64).map(|m| chain([Node::Impact { hardness: 1.0, velocity: 1.0 }, Node::Modal { modes: m.to_vec(), mix: 1.0 }])))
}
/// A burst of noise around `hz`: fingers, breath, skin, wood.
pub fn puff(hz: f32, q: f32, secs: f32, level: f32) -> Node {
    chain([noise(NoiseColor::White), band(hz, q), decay(secs), gain(level)])
}

/// A voice of the Tono catalogue holding one note for `secs`.
pub fn catalogue(voice: Voice, pitch: &str, secs: f32, vel: f32) -> Node {
    const BPM: f32 = 60.0;
    let mut song = Song::new("note", BPM);
    song.steps_per_beat = 48;
    song.add_voice("voice", &voice);
    song.add_pattern("note", 1, vec![note_vel(0, (secs * 48.0) as u32, pitch, vel)]);
    song.arrange("voice", "note", 0);
    let doc = song.to_doc().expect("a catalogue voice plays one note");
    let Node::Tracks { mut tracks, .. } = doc.root else { unreachable!("songs compile to tracks") };
    tracks.remove(0).node
}
