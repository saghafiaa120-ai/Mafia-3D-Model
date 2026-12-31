use crate::sim::{Game, Mode};
use macroquad::audio::*;

// Keep each event, level and set of alternating takes together. The same
// declaration assigns the cue indices and builds the embedded sample bank.
macro_rules! bank {
    ($($cue:ident $gain:literal [$($file:literal),+]),+ $(,)?) => {
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub enum Cue { $($cue),+ }
        const BANK: &[(f32, &[&[u8]])] = &[
            $(($gain, &[$(include_bytes!(concat!("../assets/audio/", $file, ".ogg"))),+])),+
        ];
    };
}
bank! {
    Shot       0.63 ["carbine", "carbine-b"],
    Pistol     0.59 ["pistol"],
    Heavy      0.78 ["sniper"],
    Shotgun    0.74 ["shotgun"],
    Return     0.37 ["return"],
    Drone      0.25 ["drone"],
    Hit        0.29 ["hit"],
    Load       0.37 ["load"],
    Empty      0.29 ["empty"],
    Medkit     0.31 ["medkit"],
    Key        0.20 ["key"],
    Step       0.17 ["step", "step-b"],
    Hurt       0.47 ["hurt"],
    Slash      0.55 ["slash", "slash-b"],
    Bolt       0.34 ["bolt"],
    Pump       0.43 ["pump"],
    Blast      0.69 ["blast"],
    Pin        0.29 ["pin"],
    Throw      0.33 ["throw"],
    Bottle     0.35 ["bottle"],
    Ignite     0.62 ["ignite"],
    Launch     0.64 ["launch"],
    Rumble     0.52 ["rumble"],
    Steel      0.51 ["steel"],
    GuardDown  0.42 ["guard-down"],
    PlayerDown 0.72 ["player-down"],
}
const SCORE: [&[u8]; 2] = [
    include_bytes!("../assets/audio/harbor.ogg"),
    include_bytes!("../assets/audio/pursuit.ogg"),
];

#[derive(Default)]
struct Mix {
    combat: f32,
    duck: f32,
    levels: [f32; 2],
}
impl Mix {
    fn advance(&mut self, g: &Game, dt: f32) {
        let dt = dt.clamp(0., 0.1);
        let live = g.mode == Mode::Live;
        if live {
            self.combat = (self.combat - dt).max(0.);
            self.duck = (self.duck - dt).max(0.);
            for cue in &g.cues {
                match cue {
                    Cue::Shot
                    | Cue::Pistol
                    | Cue::Heavy
                    | Cue::Shotgun
                    | Cue::Slash
                    | Cue::Return
                    | Cue::Drone
                    | Cue::Hurt
                    | Cue::Launch
                    | Cue::Ignite
                    | Cue::Blast => {
                        self.combat = 5.;
                        self.duck = 0.32;
                    }
                    _ => {}
                }
            }
        } else if !matches!(g.mode, Mode::Pause | Mode::Settings | Mode::Armory) {
            self.combat = 0.;
            self.duck = 0.;
        }
        let target = match g.mode {
            Mode::Down => [0., 0.],
            Mode::Pause | Mode::Settings | Mode::Armory => [0.105, 0.],
            Mode::Live if self.combat > 0. => [0., 0.20 - self.duck * 0.27],
            Mode::Live => [0.16, 0.],
            _ => [0.29, 0.],
        };
        let speed = if g.mode == Mode::Down || self.duck > 0. {
            8.
        } else {
            2.2
        };
        for (level, goal) in self.levels.iter_mut().zip(target) {
            *level += (goal - *level) * (1. - (-speed * dt).exp());
            if (*level - goal).abs() < 0.0005 {
                *level = goal;
            }
        }
    }
}

struct Sample {
    takes: Vec<Sound>,
    next: usize,
}

pub struct Audio {
    samples: Vec<Sample>,
    tracks: [Sound; 2],
    mix: Mix,
    volume: u8,
}

async fn decode(data: &[u8]) -> Sound {
    load_sound_from_bytes(data)
        .await
        .expect("Embedded Ogg Vorbis audio")
}
fn start(sound: &Sound, volume: f32, looped: bool) {
    play_sound(sound, PlaySoundParams { volume, looped });
}

impl Audio {
    pub async fn new() -> Self {
        let mut samples = Vec::with_capacity(BANK.len());
        for &(_, files) in BANK {
            let mut takes = Vec::new();
            for bytes in files {
                takes.push(decode(bytes).await);
            }
            samples.push(Sample { takes, next: 0 });
        }
        let tracks = [decode(SCORE[0]).await, decode(SCORE[1]).await];
        // Both loops share a tempo and length. Start together so fades stay in time.
        for track in &tracks {
            start(track, 0., true);
        }
        Self {
            samples,
            tracks,
            mix: Mix::default(),
            volume: 0,
        }
    }
    pub fn set_volume(&mut self, volume: u8) {
        self.volume = volume;
        if volume == 0 {
            for s in &self.samples {
                for take in &s.takes {
                    stop_sound(take);
                }
            }
        }
        self.apply_levels();
    }
    fn apply_levels(&self) {
        for (track, level) in self.tracks.iter().zip(self.mix.levels) {
            set_sound_volume(track, level * self.volume as f32 * 0.25);
        }
    }
    pub fn update(&mut self, g: &Game, volume: u8, dt: f32) {
        let previous = self.mix.levels;
        self.mix.advance(g, dt);
        if volume != self.volume {
            self.set_volume(volume);
        } else if volume > 0 && previous != self.mix.levels {
            self.apply_levels();
        }
        if volume == 0 {
            return;
        }
        // Simultaneous hits from one explosion should not stack identical peaks.
        let mut played = [false; BANK.len()];
        for &cue in &g.cues {
            if std::mem::replace(&mut played[cue as usize], true) {
                continue;
            }
            let scale = match cue {
                Cue::Return => attenuation(
                    g.guards
                        .iter()
                        .filter(|e| e.flash > 0.)
                        .map(|e| e.p.distance(g.p)),
                ),
                Cue::GuardDown => attenuation(
                    g.guards
                        .iter()
                        .filter(|e| e.hp <= 0. && e.dead_t <= 0.06)
                        .map(|e| e.p.distance(g.p)),
                ),
                Cue::Blast | Cue::Rumble | Cue::Ignite => attenuation(
                    g.blasts
                        .iter()
                        .filter(|b| b.life == b.max)
                        .map(|b| b.p.distance(g.p)),
                ),
                _ => 1.,
            };
            self.trigger(cue, scale);
        }
    }
    pub fn trigger(&mut self, cue: Cue, scale: f32) {
        if self.volume == 0 {
            return;
        }
        let sample = &mut self.samples[cue as usize];
        // Leave headroom for a nearby blast, its low tail and player damage
        // landing together, even at the highest setting.
        let gain = BANK[cue as usize].0 * scale * self.volume as f32 * 0.21;
        start(&sample.takes[sample.next], gain, false);
        sample.next = (sample.next + 1) % sample.takes.len();
    }
}

fn attenuation(distances: impl Iterator<Item = f32>) -> f32 {
    let d = distances.reduce(f32::min).unwrap_or_default();
    (10. / (6. + d)).clamp(0.10, 1.)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn music_follows_combat_pause_recovery_and_death() {
        let mut game = Game::new(0, 0);
        let mut mix = Mix::default();
        let settle = |mix: &mut Mix, g: &Game, ticks| {
            for _ in 0..ticks {
                mix.advance(g, 1. / 60.);
                assert!(mix.levels.iter().all(|v| (0.0..=0.3).contains(v)));
            }
        };
        game.mode = Mode::Live;
        settle(&mut mix, &game, 180);
        assert!(mix.levels[0] > 0.15 && mix.levels[1] == 0.);
        game.cues.push(Cue::Shot);
        settle(&mut mix, &game, 30);
        let ducked = mix.levels[1];
        game.cues.clear();
        settle(&mut mix, &game, 90);
        assert!(mix.levels[1] > ducked && mix.levels[0] < 0.01);
        game.mode = Mode::Pause;
        settle(&mut mix, &game, 360);
        assert!(mix.levels[1] < 0.01 && mix.combat > 0.);
        game.mode = Mode::Live;
        settle(&mut mix, &game, 90);
        assert!(mix.levels[1] > 0.18);
        settle(&mut mix, &game, 360);
        assert!(mix.levels[0] > 0.15 && mix.levels[1] < 0.01);
        game.mode = Mode::Down;
        settle(&mut mix, &game, 60);
        assert_eq!(mix.levels, [0., 0.]);
    }

    #[test]
    fn embedded_audio_stays_compact_and_distant_sounds_are_quieter() {
        let size: usize = BANK
            .iter()
            .flat_map(|(_, files)| files.iter())
            .chain(SCORE.iter())
            .map(|file| file.len())
            .sum();
        assert!(size < 1_000_000);
        assert_eq!(attenuation([2., 19.].into_iter()), 1.);
        assert!(attenuation([20.].into_iter()) < 0.4);
    }
}
