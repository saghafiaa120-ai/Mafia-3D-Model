use std::{
    fs, io,
    path::{Path, PathBuf},
};
#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
    pub op: usize,
    pub stage: u8,
    pub started: bool,
    pub detail: bool,
    pub volume: u8,
    pub sens: u8,
    pub small: bool,
}
impl Default for Profile {
    fn default() -> Self {
        Self {
            op: 0,
            stage: 0,
            started: false,
            detail: true,
            volume: 3,
            sens: 2,
            small: false,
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
    fn parse(s: &str) -> Option<Self> {
        let mut a = s.split_whitespace();
        if a.next()? != "NF1" {
            return None;
        }
        let mut n = || a.next()?.parse::<u8>().ok();
        let p = Self {
            op: n()? as usize,
            stage: n()?,
            started: n()? == 1,
            detail: n()? == 1,
            volume: n()?,
            sens: n()?,
            small: n()? == 1,
        };
        (p.op <= 3 && p.stage <= 1 && p.volume <= 4 && p.sens <= 4).then_some(p)
    }
    pub fn write(&self, path: &Path) -> io::Result<()> {
        use std::io::Write;
        fs::create_dir_all(path.parent().unwrap())?;
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        let mut f = fs::File::create(&tmp)?;
        writeln!(
            f,
            "NF1 {} {} {} {} {} {} {}",
            self.op,
            self.stage,
            self.started as u8,
            self.detail as u8,
            self.volume,
            self.sens,
            self.small as u8
        )?;
        f.sync_all()?;
        drop(f);
        fs::rename(tmp, path)
    }
}
