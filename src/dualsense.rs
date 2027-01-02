//! What a DualSense can do beyond shaking: triggers that push back, its light, and the way to its speaker.
//!
//! SDL passes the bytes on as they are, by cable and over Bluetooth. Their layout is `DS5EffectsState_t` in `SDL_hidapi_ps5.c`, and the
//! effects of the triggers are those that `dualsensectl` documents. Sound and fine vibration go another way: see `audio/pad.rs`.
use crate::types::Weapon;
use sdl3::gamepad::{Gamepad, GamepadType};

/// What the hands should feel right now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Feel {
    pub weapon: Weapon,
    /// Pulling the trigger would fire.
    pub ready: bool,
    /// The pistols are too hot.
    pub jammed: bool,
    pub hp: f32,
}

/// Resistance of one trigger. Places run from 0 (let go) to 9, strengths from 1 to 8.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Trigger {
    Loose,
    /// The same push from `from` on.
    Firm { from: u8, strength: u8 },
    /// Hard up to a point where it gives way, like the trigger of a gun.
    Breaks { from: u8, to: u8, strength: u8 },
}
impl Trigger {
    fn bytes(self) -> [u8; 11] {
        let mut out = [0; 11];
        match self {
            Trigger::Loose => out[0] = 0x05,
            Trigger::Firm { from, strength } => {
                let (mut zones, mut forces) = (0u16, 0u32);
                for z in from.min(9)..10 {
                    zones |= 1 << z;
                    forces |= (strength.clamp(1, 8) as u32 - 1) << (3 * z);
                }
                out[0] = 0x21;
                out[1..3].copy_from_slice(&zones.to_le_bytes());
                out[3..7].copy_from_slice(&forces.to_le_bytes());
            }
            Trigger::Breaks { from, to, strength } => {
                let from = from.clamp(2, 7);
                let zones = 1u16 << from | 1u16 << to.clamp(from + 1, 8);
                out[0] = 0x25;
                out[1..3].copy_from_slice(&zones.to_le_bytes());
                out[3] = strength.clamp(1, 8) - 1;
            }
        }
        out
    }
}

/// Left and right trigger. The break comes where `input::TRIGGER_ON` fires.
fn triggers(feel: Option<Feel>) -> [Trigger; 2] {
    let Some(f) = feel else { return [Trigger::Loose; 2] };
    let fire = match f.weapon {
        _ if f.jammed => Trigger::Firm { from: 2, strength: 7 },
        _ if !f.ready => Trigger::Loose,
        Weapon::Pistols => Trigger::Breaks { from: 2, to: 4, strength: 3 },
        Weapon::Blunderbuss => Trigger::Breaks { from: 2, to: 4, strength: 8 },
    };
    [Trigger::Firm { from: 3, strength: 2 }, fire]
}

const SIZE: usize = 47;
const RIGHT: usize = 10;
const LEFT: usize = 21;
/// `speaker`: changes where sound goes; on, the left channel stays with the headphones and the right one leaves through the speaker.
fn packet([left, right]: [Trigger; 2], speaker: Option<bool>) -> [u8; SIZE] {
    let mut p = [0; SIZE];
    p[0] = 0x04 | 0x08;
    p[RIGHT..RIGHT + 11].copy_from_slice(&right.bytes());
    p[LEFT..LEFT + 11].copy_from_slice(&left.bytes());
    if let Some(on) = speaker {
        p[0] |= 0x20 | 0x80;
        p[5] = 0x64;
        p[7] = if on { 2 << 4 } else { 0 };
    }
    p
}

/// The colour tells how she is, in steps so that it does not change all the time.
fn colour(hp: f32) -> [u8; 3] {
    match hp {
        h if h > 0.6 => [0, 70, 60],
        h if h > 0.3 => [90, 50, 0],
        _ => [110, 0, 0],
    }
}
/// What SDL shows for the first player.
const PLAIN: [u8; 3] = [0, 0, 64];

/// What one gamepad was told last: it only hears of changes.
#[derive(Default)]
pub struct Link {
    sent: Option<[u8; SIZE]>,
    light: Option<[u8; 3]>,
    speaker: Option<bool>,
}
impl Link {
    pub fn is_dualsense(pad: &Gamepad) -> bool {
        !cfg!(target_os = "android") && pad.r#type() == GamepadType::PS5
    }
    /// `None` leaves it as it was found.
    pub fn show(&mut self, pad: &mut Gamepad, feel: Option<Feel>, speaker: bool) {
        if speaker || self.speaker.is_some() {
            self.speaker = Some(speaker);
        }
        let p = packet(triggers(feel), self.speaker);
        if self.sent != Some(p) && (feel.is_some() || self.sent.is_some()) {
            self.sent = Some(p);
            // A copy of the gamepad, or a driver that cannot do it: then it is an ordinary one.
            let _ = pad.send_effect(&p);
        }
        let light = feel.map_or(PLAIN, |f| colour(f.hp));
        if self.light != Some(light) && (feel.is_some() || self.light.is_some()) {
            self.light = Some(light);
            let _ = pad.set_led(light[0], light[1], light[2]);
        }
    }
    /// It has been changed and has to be put back before the game ends.
    pub fn touched(&self) -> bool {
        self.sent.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const CALM: Feel = Feel { weapon: Weapon::Pistols, ready: true, jammed: false, hp: 1.0 };

    #[test]
    fn effects_have_the_bytes_that_the_gamepad_expects() {
        assert_eq!(Trigger::Loose.bytes(), [5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        // `dualsensectl trigger right weapon 2 4 8` and `feedback 8 2`.
        assert_eq!(Trigger::Breaks { from: 2, to: 4, strength: 8 }.bytes()[..4], [0x25, 0b1_0100, 0, 7]);
        assert_eq!(Trigger::Firm { from: 8, strength: 2 }.bytes()[..7], [0x21, 0, 0b11, 0, 0, 0, 0b0000_1001]);
        let p = packet([Trigger::Loose, Trigger::Breaks { from: 2, to: 4, strength: 3 }], None);
        assert_eq!((p[0], p[7], p[10], p[21]), (0x0c, 0, 0x25, 0x05), "right before left");
        // Neither 0x01 nor 0x02: those would take the motors away from the sound.
        assert_eq!(packet([Trigger::Loose; 2], Some(true))[0] & 3, 0);
        assert_eq!(packet([Trigger::Loose; 2], Some(true))[7], 0x20);
    }

    #[test]
    fn the_trigger_tells_the_state_of_the_weapon() {
        let of = |f: Feel| triggers(Some(f))[1];
        assert_ne!(of(CALM), of(Feel { weapon: Weapon::Blunderbuss, ..CALM }));
        assert_eq!(of(Feel { ready: false, ..CALM }), Trigger::Loose);
        assert!(matches!(of(Feel { jammed: true, ready: false, ..CALM }), Trigger::Firm { .. }));
        assert_eq!(triggers(None), [Trigger::Loose; 2]);
        assert_ne!(colour(1.0), colour(0.2));
    }
}
