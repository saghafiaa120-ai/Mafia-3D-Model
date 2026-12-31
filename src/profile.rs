use std::{
    fs, io,
    path::{Path, PathBuf},
};

pub const QUALITY: [&str; 4] = ["Low", "Medium", "High", "Ultra"];
pub const MISSIONS: usize = 5;
pub const XP_PER_LEVEL: u32 = 600;

#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
    pub op: usize,
    pub checkpoints: [u8; MISSIONS],
    pub started: bool,
    pub quality: u8,
    pub volume: u8,
    pub sens: u8,
    pub small: bool,
    pub difficulty: u8,
    pub best: [u32; MISSIONS],
    pub xp: u32,
}
impl Default for Profile {
    fn default() -> Self {
        Self {
            op: 0,
            checkpoints: [0; MISSIONS],
            started: false,
            quality: 2,
            volume: 3,
            sens: 2,
            small: false,
            difficulty: 1,
            best: [0; MISSIONS],
            xp: 0,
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
        line.push_str(&format!(" {}\n", self.quality));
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
