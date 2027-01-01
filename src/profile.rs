use crate::customization::Customization;
use std::{
    fs, io,
    path::{Path, PathBuf},
};

pub const QUALITY: [&str; 4] = ["Low", "Medium", "High", "Ultra"];
pub const MISSIONS: usize = 5;
pub const XP_PER_LEVEL: u32 = 600;

/// Granular effect switches. Each quality preset supplies defaults, and the
/// settings screen lets the player override any of them individually.
pub const FX_SHADOWS: u8 = 1;
pub const FX_TEXTURES: u8 = 2;
pub const FX_REFLECTIONS: u8 = 4;
pub const FX_PARTICLES: u8 = 8;
pub const FX_ATMOSPHERE: u8 = 16;
pub const FX_AO: u8 = 32;
pub const FX_ALL: u8 =
    FX_AO | FX_SHADOWS | FX_TEXTURES | FX_REFLECTIONS | FX_PARTICLES | FX_ATMOSPHERE;
pub const FX_LABELS: [(&str, &str); 6] = [
    ("Contact shadows", "Directional ground shadows"),
    ("Texture detail", "Surface layers and character detail"),
    ("Wet reflections", "Water and harbour reflection pass"),
    ("Particles", "Sparks, tracers, glows and post dust"),
    ("Environment FX", "Lamp bloom, halos and landmark lighting"),
    ("Ambient occlusion", "Ground and facade contact shading"),
];

/// Low keeps only the authored base surfaces, Medium enables textures and
/// particles, High and Ultra enable every optional pass.
pub fn preset_flags(quality: u8) -> u8 {
    match quality {
        0 => 0,
        1 => FX_TEXTURES | FX_PARTICLES,
        _ => FX_ALL,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
    pub op: usize,
    pub checkpoints: [u8; MISSIONS],
    pub started: bool,
    pub quality: u8,
    pub fx: u8,
    pub video: Video,
    pub volume: u8,
    pub sens: u8,
    pub small: bool,
    pub difficulty: u8,
    pub best: [u32; MISSIONS],
    pub xp: u32,
    pub custom: Customization,
}
impl Default for Profile {
    fn default() -> Self {
        Self {
            op: 0,
            checkpoints: [0; MISSIONS],
            started: false,
            quality: 2,
            fx: preset_flags(2),
            video: Video::preset(2),
            volume: 3,
            sens: 2,
            small: false,
            difficulty: 1,
            best: [0; MISSIONS],
            xp: 0,
            custom: Customization::default(),
        }
    }
}
impl Profile {
    pub fn path() -> PathBuf {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir)
            .join("NightFrequency")
            .join("field-record.txt")
    }
    pub fn read(path: &Path) -> Self {
        fs::read_to_string(path)
            .ok()
            .and_then(|s| Self::parse(&s))
            .unwrap_or_default()
    }
    pub fn parse(s: &str) -> Option<Self> {
        let mut a = s.split_whitespace();
        let version = a.next()?;
        if version != "NF1" && version != "NF2" {
            return None;
        }
        let mut n = || a.next()?.parse::<u8>().ok();
        let op = n()? as usize;
        let stage = n()?;
        if op >= MISSIONS || stage > 1 {
            return None;
        }
        let mut p = Self {
            op,
            started: n()? == 1,
            quality: if n()? == 1 { 2 } else { 0 },
            volume: n()?,
            sens: n()?,
            small: n()? == 1,
            ..Default::default()
        };
        if version == "NF2" {
            p.difficulty = n()?;
            for best in &mut p.best {
                let v = a.next()?.parse::<u32>().ok()?;
                *best = v.min(99999);
            }
            p.xp = a.next()?.parse::<u32>().ok()?.min(999999);
        }
        // Old saves only carry the active stage. New NF2 records append one
        // checkpoint per operation while keeping the legacy prefix readable.
        for stage_slot in &mut p.checkpoints {
            if let Some(value) = a.next() {
                *stage_slot = value.parse().ok()?;
                if *stage_slot > 1 {
                    return None;
                }
            }
        }
        p.checkpoints[op] = stage;
        if let Some(q) = a.next().and_then(|v| v.parse::<u8>().ok()) {
            p.quality = q.min(3);
        }
        p.fx = preset_flags(p.quality);
        // Effect overrides are stored as a single x-prefixed two-digit hex
        // token ahead of the cosmetic payload; a missing token derives the
        // per-preset defaults above.
        let mut rest: Vec<&str> = a.collect();
        if let Some(flags) = rest
            .first()
            .and_then(|t| t.strip_prefix('x'))
            .filter(|h| h.len() == 2)
            .and_then(|h| u8::from_str_radix(h, 16).ok())
        {
            p.fx = flags & FX_ALL;
            rest.remove(0);
        }
        p.video = Video::preset(p.quality);
        if let Some(t) = rest.last().and_then(|s| s.strip_prefix("v1-")) {
            if let Ok(values) = <[u8; 4]>::try_from(t.as_bytes()) {
                for (i, v) in values.into_iter().enumerate() {
                    if v.is_ascii_digit() && ((v - b'0') as usize) < VIDEO[i].1.len() {
                        p.video.0[i] = v - b'0';
                    }
                }
            }
            rest.pop();
        }
        // Cosmetic loadout and saved presets are appended last so records
        // written before customization existed still load with factory gear.
        if !rest.is_empty() {
            p.custom = Customization::from_tokens(&rest);
        }
        (p.volume <= 4 && p.sens <= 4 && p.difficulty <= 2).then_some(p)
    }
    pub fn write(&self, path: &Path) -> io::Result<()> {
        use std::io::Write;
        fs::create_dir_all(path.parent().unwrap())?;
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        let mut f = fs::File::create(&tmp)?;
        let mut line = format!(
            "NF2 {} {} {} {} {} {} {} {}",
            self.op,
            self.checkpoints[self.op],
            self.started as u8,
            (self.quality > 0) as u8,
            self.volume,
            self.sens,
            self.small as u8,
            self.difficulty
        );
        for v in self.best {
            line.push_str(&format!(" {v}"));
        }
        line.push_str(&format!(" {}", self.xp));
        for stage in self.checkpoints {
            line.push_str(&format!(" {stage}"));
        }
        line.push_str(&format!(" {} x{:02x}", self.quality, self.fx & FX_ALL));
        for token in self.custom.tokens() {
            line.push(' ');
            line.push_str(&token);
        }
        line.push_str(" v1-");
        for v in self.video.0 {
            line.push(char::from(b'0' + v));
        }
        line.push('\n');
        f.write_all(line.as_bytes())?;
        f.sync_all()?;
        drop(f);
        fs::rename(tmp, path)?;
        Ok(())
    }
    /// Operator level derived from total experience.
    pub fn level(&self) -> u32 {
        1 + self.xp / XP_PER_LEVEL
    }
    pub fn level_progress(&self) -> f32 {
        (self.xp % XP_PER_LEVEL) as f32 / XP_PER_LEVEL as f32
    }
    pub fn rank(&self) -> &'static str {
        match self.level() {
            1 => "Field Recruit",
            2 => "Field Agent",
            3 => "Signal Officer",
            4 => "Night Operative",
            _ => "Ghost",
        }
    }
    pub fn cleared(&self, op: usize) -> bool {
        op < MISSIONS && self.best[op] > 0
    }
    pub fn total_best(&self) -> u32 {
        self.best.iter().sum()
    }
    /// Record a mission result: keeps the best score and recomputes total XP.
    pub fn record(&mut self, op: usize, score: u32) {
        if op < MISSIONS {
            self.best[op] = self.best[op].max(score);
        }
        self.xp = self.total_best();
    }
}

pub const VIDEO: [(&str, &[&str]); 4] = [
    (
        "Render scale",
        &["Adaptive", "100%", "87.5%", "75%", "62.5%"],
    ),
    ("Anti-aliasing", &["Off", "Soft", "Edge"]),
    ("Draw distance", &["64 m", "82 m", "Full"]),
    (
        "Frame limit",
        &["Off", "30", "45", "60", "90", "120", "144"],
    ),
];
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Video(pub [u8; 4]);
impl Video {
    pub fn preset(q: u8) -> Self {
        Self([0, q.saturating_sub(1).min(2), q.min(2), 0])
    }
    pub fn cycle(&mut self, i: usize) {
        self.0[i] = (self.0[i] + 1) % VIDEO[i].1.len() as u8;
    }
    pub fn scale(self, automatic: f32) -> f32 {
        [automatic, 1., 0.875, 0.75, 0.625][self.0[0] as usize]
    }
    pub fn distance(self) -> f32 {
        [64., 82., 152.][self.0[2] as usize]
    }
    pub fn limit(self) -> u32 {
        [0, 30, 45, 60, 90, 120, 144][self.0[3] as usize]
    }
}
