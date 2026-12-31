//! Recorded effects and ambience, decoded from the Ogg Vorbis files in `assets/sfx` (made by `tools/build_sfx.py`).
use super::{ambience::Bed, dsp::*, sample::Sample, sfx::Cue};
use lewton::{inside_ogg::OggStreamReader, samples::InterleavedSamples};
use std::io::Cursor;

/// Every take of a cue.
pub fn takes(cue: Cue) -> Vec<Sample> {
    if cue == Cue::Game(crate::types::Sfx::Bell) {
        // A single bronze impact. The lip and waist have inharmonic modes
        // with different decay times and a slight beating of the lowest pair.
        let strike: Vec<f32> = (0..(RATE * 2.4) as usize)
            .map(|n| {
                let t = n as f32 / RATE;
                let modes = [(246., 1., 2.), (247.8, 0.45, 2.), (511., 0.62, 3.), (608., 0.4, 4.), (1382., 0.4, 7.), (3271., 0.35, 33.)];
                modes.into_iter().map(|(hz, gain, decay)| gain * (hz * std::f32::consts::TAU * t).sin() * (-decay * t).exp()).sum::<f32>()
                    * (t * 350.).min(1.)
                    * ((2.4 - t) * 10.).min(1.)
            })
            .collect();
        return vec![Sample::one_shot(&strike)];
    }
    let name = match cue {
        Cue::Game(s) => snake_case(&format!("{s:?}")),
        other => snake_case(&format!("{other:?}")),
    };
    (1..)
        .map(|take| format!("sfx/{name}_{take}.ogg"))
        .take_while(|file| crate::assets::exists(file))
        .filter_map(|file| Some(Sample::one_shot(&decode(&file)?[0])))
        .collect()
}

pub fn bed(bed: Bed) -> Option<Sample> {
    let channels = decode(&format!("sfx/amb_{}.ogg", snake_case(&format!("{bed:?}"))))?;
    Some(Sample::looped(&channels.iter().map(Vec::as_slice).collect::<Vec<_>>()))
}

/// One vector per channel. A damaged file is reported and skipped: the game goes on without that sound.
fn decode(file: &str) -> Option<Vec<Vec<f32>>> {
    if !crate::assets::exists(file) {
        return None;
    }
    let read = || {
        let mut ogg = OggStreamReader::new(Cursor::new(crate::assets::load(file)))?;
        let mut channels = vec![vec![]; ogg.ident_hdr.audio_channels as usize];
        while let Some(packet) = ogg.read_dec_packet_generic::<InterleavedSamples<f32>>()? {
            for frame in packet.samples.chunks_exact(packet.channel_count) {
                channels.iter_mut().zip(frame).for_each(|(c, x)| c.push(*x));
            }
        }
        // The last page says where the sound really ends; the rest of its last packet is padding.
        if let Some(end) = ogg.get_last_absgp() {
            channels.iter_mut().for_each(|c| c.truncate(end as usize));
        }
        Ok::<_, lewton::VorbisError>((ogg.ident_hdr.audio_sample_rate, channels))
    };
    match read() {
        Ok((rate, channels)) if rate == RATE as u32 && channels.iter().all(|c| !c.is_empty()) => Some(channels),
        Ok((rate, _)) => {
            log::warn!("{file}: empty or at {rate} Hz");
            None
        }
        Err(e) => {
            log::warn!("{file}: {e}");
            None
        }
    }
}

fn snake_case(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_uppercase() && !out.is_empty() {
            out.push('_');
        }
        out.extend(c.to_lowercase());
    }
    out
}
