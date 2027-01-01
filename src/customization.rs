//! Cosmetic weapon loadout: finishes, procedural patterns, attachments, sword
//! furniture and saved presets. Nothing in this module changes ballistics,
//! magazine size, reload time or hit detection.
use crate::sim::{FRAG, GUN_COUNT, MOLOTOV, RPG, SWORD};
use macroquad::prelude::{Color, Vec2};

pub const PRESET_SLOTS: usize = 3;
pub const SLOT_COUNT: usize = 11;

pub const SLOT_FINISH: usize = 0;
pub const SLOT_PATTERN: usize = 1;
pub const SLOT_ACCENT: usize = 2;
pub const SLOT_OPTIC: usize = 3;
pub const SLOT_MUZZLE: usize = 4;
pub const SLOT_RAIL: usize = 5;
pub const SLOT_MAG: usize = 6;
pub const SLOT_BLADE: usize = 7;
pub const SLOT_GUARD: usize = 8;
pub const SLOT_WRAP: usize = 9;
pub const SLOT_SHEEN: usize = 10;

pub const SLOT_NAMES: [&str; SLOT_COUNT] = [
    "Finish", "Pattern", "Accent", "Optic", "Muzzle", "Rail kit", "Magazine", "Blade", "Guard",
    "Grip", "Polish",
];

#[derive(Clone, Copy)]
pub struct Finish {
    pub name: &'static str,
    pub color: u32,
    pub strength: f32,
}

/// The first finish is the original factory palette and leaves geometry
/// untouched so existing screenshots and tests remain comparable.
pub const FINISHES: [Finish; 8] = [
    Finish {
        name: "Midnight factory",
        color: 0x39464d,
        strength: 0.0,
    },
    Finish {
        name: "Blued steel",
        color: 0x34557a,
        strength: 0.82,
    },
    Finish {
        name: "Burnt bronze",
        color: 0x9a5a30,
        strength: 0.86,
    },
    Finish {
        name: "Ghost grey",
        color: 0x8a979c,
        strength: 0.86,
    },
    Finish {
        name: "Oxide red",
        color: 0x93332d,
        strength: 0.82,
    },
    Finish {
        name: "Olive drab",
        color: 0x5d6b3d,
        strength: 0.84,
    },
    Finish {
        name: "Ivory ceramic",
        color: 0xd9d2bd,
        strength: 0.84,
    },
    Finish {
        name: "Gold inlay",
        color: 0xc9a04a,
        strength: 0.86,
    },
];

#[derive(Clone, Copy)]
pub struct Accent {
    pub name: &'static str,
    pub color: u32,
    pub strength: f32,
}

pub const ACCENTS: [Accent; 8] = [
    Accent {
        name: "None",
        color: 0xffffff,
        strength: 0.0,
    },
    Accent {
        name: "Brass",
        color: 0xd8aa5c,
        strength: 0.78,
    },
    Accent {
        name: "Gold",
        color: 0xf0ca68,
        strength: 0.82,
    },
    Accent {
        name: "Ivory",
        color: 0xeee6d0,
        strength: 0.8,
    },
    Accent {
        name: "Crimson",
        color: 0xc63a32,
        strength: 0.8,
    },
    Accent {
        name: "Teal",
        color: 0x3fcbb6,
        strength: 0.8,
    },
    Accent {
        name: "Royal blue",
        color: 0x4673dc,
        strength: 0.8,
    },
    Accent {
        name: "Violet",
        color: 0x8e5cd8,
        strength: 0.8,
    },
];

pub const PATTERNS: [&str; 6] = [
    "Solid",
    "Carbon weave",
    "Tiger stripe",
    "Hex grid",
    "Damascus",
    "Engraved scroll",
];

const OPTICS: [&str; 3] = ["Factory sights", "Reflex sight", "2× prism scope"];
const MERIDIAN_OPTICS: [&str; 3] = ["Factory 4× optic", "Sunshade hood", "Competition turrets"];
const MUZZLES: [&str; 3] = ["Bare muzzle", "Compensator", "Suppressor"];
const RAILS: [&str; 3] = ["Bare rail", "Angled foregrip", "Tactical light"];
const MAGS: [&str; 2] = ["Standard magazine", "Extended magazine"];
const BLADES: [&str; 3] = ["Dusk sabre", "Quaternius rapier", "Highland claymore"];
const GUARDS: [&str; 3] = ["Swept quillons", "Cross guard", "Cup guard"];
const WRAPS: [&str; 4] = ["Leather wrap", "Cord wrap", "Ivory grip", "Wire wrap"];

const FIREARM_SLOTS: [usize; 8] = [0, 1, 2, 10, 3, 4, 5, 6];
const SWORD_SLOTS: [usize; 7] = [0, 1, 2, 10, 7, 8, 9];
const THROWABLE_SLOTS: [usize; 4] = [0, 1, 2, 10];

pub fn slots(gun: usize) -> &'static [usize] {
    match gun {
        SWORD => &SWORD_SLOTS,
        FRAG | MOLOTOV | RPG => &THROWABLE_SLOTS,
        _ => &FIREARM_SLOTS,
    }
}

pub fn option_count(slot: usize) -> usize {
    match slot {
        0 => FINISHES.len(),
        1 => PATTERNS.len(),
        2 => ACCENTS.len(),
        3..=5 => 3,
        6 => 2,
        7 | 8 => 3,
        9 => 4,
        SLOT_SHEEN => 3,
        _ => 1,
    }
}

pub fn option_label(gun: usize, slot: usize, value: usize) -> &'static str {
    let v = value % option_count(slot).max(1);
    match slot {
        0 => FINISHES[v].name,
        1 => PATTERNS[v],
        2 => ACCENTS[v].name,
        3 if gun == 2 => MERIDIAN_OPTICS[v],
        3 => OPTICS[v],
        4 => MUZZLES[v],
        5 => RAILS[v],
        6 => MAGS[v],
        7 => BLADES[v],
        8 => GUARDS[v],
        9 => WRAPS[v],
        SLOT_SHEEN => ["Satin", "Matte", "Mirror steel"][v],
        _ => "",
    }
}

pub fn finish_color(value: u8) -> Color {
    let c = FINISHES[(value as usize) % FINISHES.len()].color;
    Color::from_rgba((c >> 16) as u8, (c >> 8) as u8, c as u8, 255)
}

pub fn accent_color(value: u8) -> Color {
    let c = ACCENTS[(value as usize) % ACCENTS.len()].color;
    Color::from_rgba((c >> 16) as u8, (c >> 8) as u8, c as u8, 255)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct WeaponCustom {
    pub finish: u8,
    pub pattern: u8,
    pub accent: u8,
    pub optic: u8,
    pub muzzle: u8,
    pub rail: u8,
    pub mag: u8,
    pub blade: u8,
    pub guard: u8,
    pub wrap: u8,
    pub sheen: u8,
}

impl WeaponCustom {
    pub fn get(&self, slot: usize) -> u8 {
        match slot {
            SLOT_FINISH => self.finish,
            SLOT_PATTERN => self.pattern,
            SLOT_ACCENT => self.accent,
            SLOT_OPTIC => self.optic,
            SLOT_MUZZLE => self.muzzle,
            SLOT_RAIL => self.rail,
            SLOT_MAG => self.mag,
            SLOT_BLADE => self.blade,
            SLOT_GUARD => self.guard,
            SLOT_WRAP => self.wrap,
            SLOT_SHEEN => self.sheen,
            _ => 0,
        }
    }
    pub fn set(&mut self, slot: usize, value: usize) {
        let v = (value % option_count(slot).max(1)) as u8;
        match slot {
            SLOT_FINISH => self.finish = v,
            SLOT_PATTERN => self.pattern = v,
            SLOT_ACCENT => self.accent = v,
            SLOT_OPTIC => self.optic = v,
            SLOT_MUZZLE => self.muzzle = v,
            SLOT_RAIL => self.rail = v,
            SLOT_MAG => self.mag = v,
            SLOT_BLADE => self.blade = v,
            SLOT_GUARD => self.guard = v,
            SLOT_WRAP => self.wrap = v,
            SLOT_SHEEN => self.sheen = v,
            _ => {}
        }
    }
    pub fn normalize(&mut self) {
        for slot in 0..SLOT_COUNT {
            let v = self.get(slot) as usize % option_count(slot);
            self.set(slot, v);
        }
    }
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
    /// Keep original slots in the low 40 bits so old loadouts decode as satin.
    pub fn code(&self) -> u64 {
        [SLOT_SHEEN, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9]
            .into_iter()
            .fold(0u64, |acc, slot| (acc << 4) | (self.get(slot) as u64 & 15))
    }
    pub fn from_code(code: u64) -> Self {
        let mut w = Self::default();
        w.set(SLOT_SHEEN, ((code >> 40) & 15) as usize);
        for slot in (0..10).rev() {
            w.set(slot, ((code >> (4 * (9 - slot))) & 15) as usize);
        }
        w
    }
    pub fn token(&self) -> String {
        format!("{:010x}", self.code())
    }
    pub fn from_token(token: &str) -> Option<Self> {
        if token.is_empty() || token.len() > 16 {
            return None;
        }
        u64::from_str_radix(token, 16).ok().map(Self::from_code)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Customization {
    pub weapons: [WeaponCustom; GUN_COUNT],
    pub presets: [Option<[WeaponCustom; GUN_COUNT]>; PRESET_SLOTS],
}

impl Default for Customization {
    fn default() -> Self {
        Self {
            weapons: [WeaponCustom::default(); GUN_COUNT],
            presets: [None; PRESET_SLOTS],
        }
    }
}

impl Customization {
    pub fn normalize(&mut self) {
        for w in &mut self.weapons {
            w.normalize();
        }
        for preset in self.presets.iter_mut().flatten() {
            for w in preset {
                w.normalize();
            }
        }
    }
    pub fn save_preset(&mut self, slot: usize) {
        if slot < PRESET_SLOTS {
            self.presets[slot] = Some(self.weapons);
        }
    }
    pub fn load_preset(&mut self, slot: usize) -> bool {
        if let Some(loadout) = self.presets.get(slot).copied().flatten() {
            self.weapons = loadout;
            true
        } else {
            false
        }
    }
    pub fn clear_preset(&mut self, slot: usize) {
        if slot < PRESET_SLOTS {
            self.presets[slot] = None;
        }
    }
    pub fn reset(&mut self) {
        *self = Self::default();
    }
    /// Saved after the quality token: eight weapon codes, then for every
    /// preset a 0/1 flag followed by eight codes when occupied.
    pub fn tokens(&self) -> Vec<String> {
        let mut out: Vec<String> = self.weapons.iter().map(WeaponCustom::token).collect();
        for preset in &self.presets {
            match preset {
                Some(ws) => {
                    out.push("1".into());
                    out.extend(ws.iter().map(WeaponCustom::token));
                }
                None => out.push("0".into()),
            }
        }
        out
    }
    pub fn from_tokens(tokens: &[&str]) -> Self {
        let mut c = Self::default();
        let mut at = 0usize;
        let take = |at: &mut usize| -> Option<&str> {
            let v = tokens.get(*at).copied();
            if v.is_some() {
                *at += 1;
            }
            v
        };
        // An old, truncated or corrupt weapon block simply keeps factory
        // defaults; presets after a complete weapon block load independently.
        for w in &mut c.weapons {
            let Some(v) = take(&mut at).and_then(WeaponCustom::from_token) else {
                return Self::default();
            };
            *w = v;
        }
        for preset in &mut c.presets {
            let Some(flag) = take(&mut at) else { break };
            if flag != "1" {
                continue;
            }
            let mut loadout = [WeaponCustom::default(); GUN_COUNT];
            let mut complete = true;
            for w in &mut loadout {
                match take(&mut at).and_then(WeaponCustom::from_token) {
                    Some(v) => *w = v,
                    None => {
                        complete = false;
                        break;
                    }
                }
            }
            if complete {
                *preset = Some(loadout);
            } else {
                break;
            }
        }
        c.normalize();
        c
    }
}

/// Uniforms consumed by the weapon shader. `tint.a` and `accent.a` are the
/// blend strengths; `pattern` holds the pattern mode and gloss scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkinUniforms {
    pub tint: [f32; 4],
    pub accent: [f32; 4],
    pub pattern: [f32; 2],
}

impl SkinUniforms {
    #[cfg(test)]
    pub fn default_factory() -> Self {
        Self::from_custom(&WeaponCustom::default())
    }
    pub fn from_custom(w: &WeaponCustom) -> Self {
        let f = FINISHES[(w.finish as usize) % FINISHES.len()];
        let a = ACCENTS[(w.accent as usize) % ACCENTS.len()];
        let rgb = |c: u32| {
            [
                ((c >> 16) & 255) as f32 / 255.,
                ((c >> 8) & 255) as f32 / 255.,
                (c & 255) as f32 / 255.,
            ]
        };
        let f = rgb(f.color);
        let a = rgb(a.color);
        Self {
            tint: [
                f[0],
                f[1],
                f[2],
                FINISHES[(w.finish as usize) % FINISHES.len()].strength,
            ],
            accent: [
                a[0],
                a[1],
                a[2],
                ACCENTS[(w.accent as usize) % ACCENTS.len()].strength,
            ],
            pattern: [
                (w.pattern as usize % PATTERNS.len()) as f32,
                [1., 0.18, 1.85][(w.sheen % 3) as usize],
            ],
        }
    }
}

/// CPU-side approximation of the shader skin for the fallback path that draws
/// without the custom weapon material. `p` is the weapon-local position.
pub fn cpu_skin(base: Color, w: &WeaponCustom, p: macroquad::prelude::Vec3) -> Color {
    let f = FINISHES[(w.finish as usize) % FINISHES.len()];
    let a = ACCENTS[(w.accent as usize) % ACCENTS.len()];
    let lum = base.r * 0.299 + base.g * 0.587 + base.b * 0.114;
    let mut c = base;
    if f.strength > 0. {
        let fc = finish_color(w.finish);
        let target = [
            fc.r * (0.24 + lum * 1.7),
            fc.g * (0.24 + lum * 1.7),
            fc.b * (0.24 + lum * 1.7),
        ];
        c.r += (target[0] - c.r) * f.strength;
        c.g += (target[1] - c.g) * f.strength;
        c.b += (target[2] - c.b) * f.strength;
    }
    let sheen = [1., 0.84, 1.15][(w.sheen % 3) as usize];
    c.r *= sheen;
    c.g *= sheen;
    c.b *= sheen;
    if a.strength > 0. && !w.pattern.is_multiple_of(PATTERNS.len() as u8) {
        let mask = pattern_mask(w.pattern, p);
        let ac = accent_color(w.accent);
        let gain = 0.55 + lum * 0.9;
        c.r += (ac.r * gain - c.r) * mask * a.strength;
        c.g += (ac.g * gain - c.g) * mask * a.strength;
        c.b += (ac.b * gain - c.b) * mask * a.strength;
    }
    Color::new(c.r.clamp(0., 1.), c.g.clamp(0., 1.), c.b.clamp(0., 1.), 1.)
}

fn pattern_mask(mode: u8, p: macroquad::prelude::Vec3) -> f32 {
    match mode {
        1 => {
            // Carbon weave: alternating two-centimetre twill cells.
            let x = (p.x + p.z * 0.37) * 190.;
            let y = (p.y + p.z * 0.61) * 190.;
            ((x.sin() * y.sin()) * 0.5 + 0.5).powf(3.0)
        }
        2 => {
            // Tiger stripe: sweeping bands running around the receiver.
            let v = (p.z * 46. + 2.1 * (p.x * 72.).sin() + 1.6 * (p.y * 88.).sin()).sin();
            smoothstep(0.15, 0.55, v)
        }
        3 => {
            // Hex grid, sampled in a plane wrapped around the vertical axis.
            let q = macroquad::prelude::vec2(
                (p.x + p.z * 0.42) * 95.,
                (p.y + p.z * 0.18) * 95. * 1.732,
            );
            let s = macroquad::prelude::vec2(1., 1.7320508);
            let modv = |a: macroquad::prelude::Vec2, b: macroquad::prelude::Vec2| {
                macroquad::prelude::vec2(
                    a.x - b.x * (a.x / b.x).floor(),
                    a.y - b.y * (a.y / b.y).floor(),
                )
            };
            let a = modv(q, s) - s * 0.5;
            let b = modv(q - s * 0.5, s) - s * 0.5;
            let g = if a.length_squared() < b.length_squared() {
                a
            } else {
                b
            };
            let edge = g.x.abs().max((g.y.abs() * 0.866 + g.x.abs() * 0.5).max(0.));
            smoothstep(0.31, 0.40, edge)
        }
        4 => {
            // Damascus: layered swirls.
            let w = (p.z * 58. + p.y * 42. + (p.x * 61. + 0.4).sin() * 1.4).sin();
            let v = (w * 2.2 + p.z * 31. + p.y * 22.).sin();
            (v.abs() * 1.4).clamp(0., 1.) * 0.8
        }
        5 => {
            // Engraved scroll: tight repeating curls along the flat.
            let v = (p.z * 175. + (p.x * 140. + p.y * 55.).sin() * 2.4).sin();
            smoothstep(0.72, 0.96, v) * 0.85
        }
        _ => 0.,
    }
}

pub fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Interactive state of the 3D armory preview. Kept separate from the
/// persisted profile so camera gestures never touch the save record.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArmoryView {
    pub gun: usize,
    pub slot: usize,
    pub yaw: f32,
    pub pitch: f32,
    pub zoom: f32,
    pub dragging: bool,
}

impl Default for ArmoryView {
    fn default() -> Self {
        Self {
            gun: 0,
            slot: SLOT_FINISH,
            yaw: -1.05,
            pitch: 0.16,
            zoom: 1.,
            dragging: false,
        }
    }
}

impl ArmoryView {
    pub fn reset_view(&mut self) {
        self.yaw = -1.05;
        self.pitch = 0.16;
        self.zoom = 1.;
    }
    pub fn select_gun(&mut self, gun: usize) {
        if gun < GUN_COUNT {
            self.gun = gun;
            let list = slots(gun);
            if !list.contains(&self.slot) {
                self.slot = list[0];
            }
        }
    }
    pub fn cycle_slot(&mut self, delta: i32) {
        let list = slots(self.gun);
        let at = list.iter().position(|&s| s == self.slot).unwrap_or(0) as i32;
        let next = (at + delta).rem_euclid(list.len() as i32) as usize;
        self.slot = list[next];
    }
    pub fn drag(&mut self, delta: Vec2) {
        self.yaw += delta.x * 0.012;
        self.pitch = (self.pitch + delta.y * 0.010).clamp(-1.15, 1.15);
    }
    pub fn zoom_by(&mut self, wheel: f32) {
        self.zoom = (self.zoom * (1. + wheel * 0.10)).clamp(0.62, 1.6);
    }
}

/// Deterministic cosmetic roll for the selected weapon, used by the
/// "Randomize" workbench button. Purely cosmetic fields, never gameplay.
pub fn randomize_weapon(w: &mut WeaponCustom, gun: usize, seed: u32) {
    let mut state = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    let mut roll = |n: usize| -> usize {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        ((state >> 8) as usize) % n.max(1)
    };
    for &slot in slots(gun) {
        let count = option_count(slot);
        let value = match slot {
            SLOT_FINISH => 1 + roll(count - 1),
            SLOT_ACCENT => roll(count),
            _ => roll(count),
        };
        w.set(slot, value);
    }
    if w.pattern == 0 && w.accent != 0 && roll(2) == 0 {
        w.pattern = (1 + roll(PATTERNS.len() - 1)) as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_round_trip_and_normalize() {
        let w = WeaponCustom {
            finish: 7,
            pattern: 5,
            accent: 7,
            optic: 2,
            muzzle: 2,
            rail: 1,
            mag: 1,
            blade: 2,
            guard: 2,
            wrap: 3,
            sheen: 2,
        };
        let code = w.code();
        assert_eq!(WeaponCustom::from_code(code), w);
        assert_eq!(WeaponCustom::from_token(&w.token()), Some(w));
        let mut bad = WeaponCustom::from_token("ffffffffff").unwrap();
        bad.normalize();
        for slot in 0..SLOT_COUNT {
            assert!((bad.get(slot) as usize) < option_count(slot));
        }
        assert_eq!(WeaponCustom::from_token("zz"), None);
    }

    #[test]
    fn presets_save_load_and_clear() {
        let mut c = Customization::default();
        c.weapons[SWORD].set(SLOT_BLADE, 2);
        c.weapons[0].set(SLOT_FINISH, 3);
        c.save_preset(1);
        assert!(c.presets[1].is_some());
        c.weapons[0].set(SLOT_FINISH, 5);
        assert!(c.load_preset(1));
        assert_eq!(c.weapons[0].finish, 3);
        assert_eq!(c.weapons[SWORD].blade, 2);
        c.clear_preset(1);
        assert!(!c.load_preset(1));
        assert!(!c.load_preset(99));
    }

    #[test]
    fn token_stream_round_trips_with_truncation_fallback() {
        let mut c = Customization::default();
        c.weapons[1].set(SLOT_FINISH, 2);
        c.weapons[2].set(SLOT_ACCENT, 4);
        c.weapons[SWORD].set(SLOT_GUARD, 1);
        c.save_preset(0);
        c.save_preset(2);
        let tokens: Vec<String> = c.tokens();
        let refs: Vec<&str> = tokens.iter().map(String::as_str).collect();
        assert_eq!(Customization::from_tokens(&refs), c);
        // Fewer than eight weapon codes falls back to factory gear.
        assert_eq!(
            Customization::from_tokens(&refs[..4]),
            Customization::default()
        );
        // Complete weapons plus the full first preset and the flag for the
        // second load everything written before the truncation point.
        let partial: Vec<&str> = refs.iter().copied().take(8 + 1 + GUN_COUNT + 1).collect();
        let parsed = Customization::from_tokens(&partial);
        assert_eq!(parsed.weapons, c.weapons);
        assert_eq!(parsed.presets[0].unwrap()[SWORD].guard, 1);
        assert!(parsed.presets[1].is_none());
        let mut broken: Vec<&str> = refs.clone();
        broken[1] = "not-hex";
        assert_eq!(
            Customization::from_tokens(&broken),
            Customization::default()
        );
    }

    #[test]
    fn malformed_codes_never_exceed_option_count() {
        for gun in 0..GUN_COUNT {
            for slot in slots(gun) {
                let mut w = WeaponCustom::from_code(u64::MAX);
                w.normalize();
                assert!((w.get(*slot) as usize) < option_count(*slot));
                assert!(!option_label(gun, *slot, w.get(*slot) as usize).is_empty());
            }
        }
    }

    #[test]
    fn armory_view_orbits_clamps_and_resets() {
        let mut v = ArmoryView::default();
        let home = v;
        v.select_gun(SWORD);
        assert_eq!(v.gun, SWORD);
        assert!(slots(SWORD).contains(&v.slot));
        assert_eq!(v.slot, SLOT_FINISH);
        v.slot = SLOT_BLADE;
        v.select_gun(0);
        assert_eq!(v.gun, 0);
        assert_eq!(
            v.slot, SLOT_FINISH,
            "unsupported slots fall back per weapon"
        );
        v.slot = SLOT_OPTIC;
        v.select_gun(1);
        assert_eq!(v.slot, SLOT_OPTIC, "shared slots survive a weapon change");
        v.select_gun(99);
        assert_eq!(v.gun, 1);
        v.select_gun(SWORD);
        v.slot = SLOT_FINISH;
        v.cycle_slot(1);
        assert_eq!(v.slot, SLOT_PATTERN);
        v.cycle_slot(-1);
        assert_eq!(v.slot, SLOT_FINISH);
        v.cycle_slot(-1);
        assert_eq!(
            v.slot, SLOT_WRAP,
            "slot cycling wraps inside the weapon list"
        );
        let yaw = v.yaw;
        v.drag(Vec2::new(10., 500.));
        assert!((v.yaw - yaw - 0.12).abs() < 1e-5);
        assert!((v.pitch - 1.15).abs() < 1e-6);
        v.drag(Vec2::new(0., -5000.));
        assert!((v.pitch + 1.15).abs() < 1e-6);
        v.zoom_by(100.);
        assert_eq!(v.zoom, 1.6);
        v.zoom_by(-100.);
        assert_eq!(v.zoom, 0.62);
        v.reset_view();
        assert_eq!(v.yaw, home.yaw);
        assert_eq!(v.pitch, home.pitch);
        assert_eq!(v.zoom, 1.);
        assert_eq!(v.slot, SLOT_WRAP, "view reset never changes the selection");
    }

    #[test]
    fn randomize_is_deterministic_and_within_bounds() {
        for gun in 0..GUN_COUNT {
            let mut a = WeaponCustom::default();
            let mut b = WeaponCustom::default();
            randomize_weapon(&mut a, gun, 0x5eed);
            randomize_weapon(&mut b, gun, 0x5eed);
            assert_eq!(a, b);
            assert_ne!(a.finish, 0, "randomize always picks a real finish");
            for slot in 0..SLOT_COUNT {
                assert!((a.get(slot) as usize) < option_count(slot));
            }
            let mut normalized = a;
            normalized.normalize();
            assert_eq!(a, normalized);
        }
    }

    #[test]
    fn factory_uniforms_leave_surfaces_unchanged() {
        let u = SkinUniforms::default_factory();
        assert_eq!(u.tint[3], 0.);
        assert_eq!(u.accent[3], 0.);
        let base = Color::new(0.2, 0.3, 0.4, 1.);
        let out = cpu_skin(
            base,
            &WeaponCustom::default(),
            macroquad::prelude::Vec3::ZERO,
        );
        assert!((out.r - base.r).abs() < 1e-6 && (out.b - base.b).abs() < 1e-6);
        let mut w = WeaponCustom::default();
        w.set(SLOT_FINISH, 2);
        w.set(SLOT_PATTERN, 2);
        w.set(SLOT_ACCENT, 4);
        let out = cpu_skin(base, &w, macroquad::prelude::vec3(0.02, 0.04, -0.3));
        assert!(out.r < 1. && out.g < 1. && out.b < 1.);
        assert_ne!(out.r, base.r);
    }
}
