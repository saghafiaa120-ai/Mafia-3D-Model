use crate::sim::Cue;
use macroquad::audio::*;
pub struct Audio {
    sounds: Vec<Sound>,
    bed: Sound,
}
fn wave(index: usize) -> Vec<u8> {
    let sr = 22050u32;
    let duration = [
        0.30, 0.48, 0.27, 0.13, 0.49, 0.35, 0.10, 0.21, 0.25, 0.29, 8.,
    ][index];
    let count = (sr as f32 * duration) as u32;
    let mut b = Vec::new();
    b.extend(b"RIFF");
    b.extend((36 + count * 2).to_le_bytes());
    b.extend(b"WAVEfmt ");
    b.extend(16u32.to_le_bytes());
    b.extend(1u16.to_le_bytes());
    b.extend(1u16.to_le_bytes());
    b.extend(sr.to_le_bytes());
    b.extend((sr * 2).to_le_bytes());
    b.extend(2u16.to_le_bytes());
    b.extend(16u16.to_le_bytes());
    b.extend(b"data");
    b.extend((count * 2).to_le_bytes());
    let mut seed = 421u32;
    let mut low = 0.;
    for i in 0..count {
        let t = i as f32 / sr as f32;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = (seed >> 8) as f32 / 8388608. - 1.;
        low = 0.85 * low + 0.15 * noise;
        let osc = |freq: f32| (t * freq * std::f32::consts::TAU).sin();
        let env = |r: f32| (-t * r).exp();
        let y = match index {
            0..=2 => {
                let base = [81., 56., 118.][index];
                (noise * 0.52 * env(56.)
                    + low * 1.8 * env(15.)
                    + osc(base + 22. * env(14.)) * 0.6 * env(15.))
                    * (1. - t / duration)
            }
            3 => osc(1070.) * env(45.) * 0.3 + osc(1530.) * env(66.) * 0.12,
            4 => noise * (env(40.) + (-(t - 0.31).abs() * 84.).exp()) * 0.5,
            5 => osc(if t < 0.13 { 520. } else { 780. }) * (1. - t / duration) * 0.22,
            6 => (low + osc(61.) * 0.33) * env(38.),
            7 => low * env(14.) + osc(60.) * 0.3 * env(18.),
            8 => {
                let arc = (t * std::f32::consts::PI / duration).sin().powi(3);
                (low * 1.15 + noise * 0.085 + osc(520. - 780. * t) * 0.055) * arc
            }
            9 => {
                let latch = (-(t - 0.19).abs() * 98.).exp();
                (noise * 0.38 + osc(1250.) * 0.12) * (env(60.) + latch) + low * 0.44 * env(8.)
            }
            _ => {
                let wind = 0.55 + 0.45 * osc(0.125);
                (osc(55.) * 0.14 + osc(82.5) * 0.08 + osc(110.125) * 0.06 + low * 0.09) * wind
            }
        };
        b.extend(((y.clamp(-1., 1.) * 28000.) as i16).to_le_bytes());
    }
    b
}
impl Audio {
    pub async fn new() -> Self {
        let mut sounds = Vec::new();
        for i in 0..10 {
            sounds.push(load_sound_from_bytes(&wave(i)).await.unwrap());
        }
        Self {
            sounds,
            bed: load_sound_from_bytes(&wave(10)).await.unwrap(),
        }
    }
    pub fn ambience(&self, v: u8) {
        stop_sound(&self.bed);
        if v > 0 {
            play_sound(
                &self.bed,
                PlaySoundParams {
                    looped: true,
                    volume: v as f32 * 0.08,
                },
            );
        }
    }
    pub fn play(&self, c: Cue, v: u8) {
        if v == 0 {
            return;
        }
        let index = c as usize;
        play_sound(
            &self.sounds[index],
            PlaySoundParams {
                looped: false,
                volume: v as f32
                    * if c == Cue::Return {
                        0.07
                    } else if c == Cue::Step {
                        0.084
                    } else {
                        0.17
                    },
            },
        );
    }
}
