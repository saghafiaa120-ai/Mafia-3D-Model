use crate::campaign::*;
use crate::free;
use crate::fx::Particle;
use crate::geometry::{ink, with_alpha};
use crate::motion::{self, Spring, Stride, RADIUS};
use bevy_ecs::prelude::*;
use macroquad::prelude::*;

#[derive(Resource, Default, Clone)]
pub struct Controls {
    pub dt: f32,
    pub walk: Vec2,
    pub look: Vec2,
    pub sprint: bool,
    pub duck: bool,
    pub slide: bool,
    pub jump: bool,
    pub jump_held: bool,
    pub aim: bool,
    pub fire: bool,
    pub reload: bool,
    pub inspect: bool,
    pub heal: bool,
    pub drone: bool,
    pub switch: Option<usize>,
    pub cycle: i32,
    pub use_key: bool,
}
pub const GUNS: [(&str, i32, f32, f32, f32); 8] = [
    ("Vesper carbine", 24, 0.135, 33., 1.45),
    ("Finch sidearm", 12, 0.24, 48., 0.9),
    ("Meridian SR", 5, 0.95, 128., 2.15),
    ("Dusk sabre", 0, 0.54, 112., 0.),
    ("Frag grenade", 2, 0.8, 150., 0.),
    ("Molotov", 2, 0.9, 30., 0.),
    ("RPG", 2, 1.0, 190., 0.),
    ("Tidebreaker 12", 6, 0.78, 16., 2.6),
];
pub const SWORD: usize = 3;
pub const FRAG: usize = 4;
pub const MOLOTOV: usize = 5;
pub const RPG: usize = 6;
pub const SHOTGUN: usize = 7;
/// Pellets fired by one Tidebreaker 12 shell.
pub const SHOTGUN_PELLETS: usize = 8;
/// True for hand-thrown ordnance and rockets launched from the throw pose.
pub fn is_throwable(id: usize) -> bool {
    matches!(id, FRAG | MOLOTOV | RPG)
}
/// True for weapons fed from the magazine table and fired down the sights.
pub fn is_firearm(id: usize) -> bool {
    matches!(id, 0 | 1 | 2 | SHOTGUN)
}
/// One pellet's damage multiplier at range: full inside seven metres, falling
/// to one third at extreme range.
pub fn shotgun_falloff(dist: f32) -> f32 {
    (1. - (dist - 7.).max(0.) / 18. * 0.67).max(0.33)
}
pub const SWING_DURATION: f32 = 0.50;
pub const SWORD_REACH: f32 = 2.28;
pub const CONTACT_TIME: f32 = 0.14;
pub const THROW_DURATION: f32 = 0.72;
pub const RELEASE_TIME: f32 = 0.21;
pub const RELEASE_REMAINING: f32 = THROW_DURATION - RELEASE_TIME;
pub const GUN_COUNT: usize = GUNS.len();
/// Projectile kinds carried by `Shell`.
pub const SHELL_RPG: u8 = 0;
pub const ROCKET_SPEED: f32 = 43.;
pub const ROCKET_LIFETIME: f32 = 3.2;
pub const SHELL_FRAG: u8 = 1;
pub const SHELL_MOLOTOV: u8 = 2;
/// In-flight explosive projectile.
#[derive(Clone, Copy)]
pub struct Shell {
    pub p: Vec3,
    pub v: Vec3,
    pub kind: u8,
    pub fuse: f32,
    pub spin: f32,
    pub orientation: Quat,
}
impl Shell {
    pub fn rotation(&self) -> Quat {
        if self.kind == SHELL_RPG {
            Quat::from_rotation_arc(Vec3::NEG_Z, self.v.normalize_or(Vec3::NEG_Z))
        } else {
            self.orientation
                * Quat::from_rotation_x(self.spin)
                * Quat::from_rotation_z(self.spin * 0.18)
        }
    }
}
/// Lingering fire left by a Molotov cocktail.
#[derive(Clone, Copy)]
pub struct Fire {
    pub p: Vec3,
    pub radius: f32,
    pub life: f32,
    pub max: f32,
    tick: f32,
    emit: f32,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BlastKind {
    Rocket,
    Frag,
    Bottle,
}

#[derive(Clone, Copy)]
pub struct Blast {
    pub p: Vec3,
    pub kind: BlastKind,
    pub life: f32,
    pub max: f32,
}
impl Blast {
    pub fn new(p: Vec3, kind: BlastKind) -> Self {
        let max = match kind {
            BlastKind::Rocket => 0.74,
            BlastKind::Frag => 0.43,
            BlastKind::Bottle => 0.53,
        };
        Self {
            p,
            kind,
            life: max,
            max,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Desk,
    Select,
    Brief,
    Live,
    Pause,
    Settings,
    Armory,
    Down,
    Report,
    End,
}
pub use crate::sound::Cue;

pub struct Guard {
    pub p: Vec3,
    pub home: Vec3,
    patrol_goal: Vec3,
    patrol_time: f32,
    pub hp: f32,
    pub phase: f32,
    pub cd: f32,
    pub yaw: f32,
    pub alert: f32,
    pub flash: f32,
    pub fallen: f32,
    pub last: Vec3,
    // Animation and steering state.
    pub vel: Vec3,
    pub stride: Stride,
    pub speed: f32,
    pub aim: f32,
    pub kick: f32,
    pub hit_t: f32,
    pub hit_dir: Vec3,
    pub hit_head: bool,
    pub dead_t: f32,
    pub death: u8,
    pub look: Vec2,
    pub turn: f32,
    pub bark: f32,
    pub idle_seed: f32,
    pub service: f32,
    stride_dt: f32,
    fired: u8,
}

#[derive(Resource)]
pub struct Game {
    pub mode: Mode,
    pub op: usize,
    pub stage: u8,
    pub site: Site,
    pub p: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub height: f32,
    pub vy: f32,
    pub slide: f32,
    pub aim: f32,
    pub walk: f32,
    pub hp: f32,
    pub gun: usize,
    pub mags: [i32; GUN_COUNT],
    pub cool: f32,
    pub bolt: f32,
    trigger_held: bool,
    pub loading: f32,
    /// True when the active reload began from an empty magazine, selecting
    /// the full bolt/pump rack and its sound cues.
    pub reload_empty: bool,
    /// Next reload cue stage to fire; reset whenever a reload starts or ends.
    pub reload_stage: u8,
    pub kits: u8,
    pub healing: f32,
    pub recoil: f32,
    pub impact: f32,
    pub hurt: f32,
    pub quiet: f32,
    pub guards: Vec<Guard>,
    positions: Vec<(Vec3, bool)>,
    pub timer: f32,
    pub uplink: f32,
    pub hold: f32,
    pub note: f32,
    pub kills: u32,
    pub cues: Vec<Cue>,
    pub save: bool,
    pub tracers: Vec<crate::fx::Tracer>,
    pub drone: crate::drone::Escort,
    step: f32,
    // Physics and first-person animation state.
    pub vel: Vec3,
    pub grounded: bool,
    pub coyote: f32,
    pub jump_buf: f32,
    pub land: f32,
    pub crouch_f: f32,
    pub sprint_f: f32,
    pub slide_f: f32,
    pub sway_x: Spring,
    pub sway_y: Spring,
    pub kick_p: Spring,
    pub kick_y: Spring,
    pub flinch: Spring,
    pub roll: f32,
    pub switch_t: f32,
    pub inspect: f32,
    pub parry: f32,
    pub flash: f32,
    pub particles: Vec<Particle>,
    pub rng: u32,
    pub step_side: bool,
    pub slide_dir: Vec3,
    pub last_look: Vec2,
    /// Optional cinematic camera override used by the render check.
    pub debug_cam: Option<(Vec3, Vec3, f32)>,
    pub difficulty: u8,
    pub melee_t: f32,
    pub melee_side: f32,
    /// Strikes landed this session; every third sword blow is an overhead chop.
    pub combo: u8,
    pub overhead: bool,
    pub blade_contact: bool,
    pub heat: f32,
    pub shot_n: u32,
    pub shots: u32,
    pub hits: u32,
    pub score: u32,
    pub grade: char,
    /// Endless free-roam sector instead of one of the fixed campaign missions.
    pub free: bool,
    pub free_cell: (i32, i32),
    pub free_spawn_t: f32,
    /// Throw / launch animation timer.
    pub throw_t: f32,
    /// Grenades, Molotovs and rocket shells currently in flight.
    pub shells: Vec<Shell>,
    /// Active Molotov fire patches.
    pub fires: Vec<Fire>,
    /// Active explosion flashes.
    pub blasts: Vec<Blast>,
    /// Staggered campaign reinforcements: (spawn point, remaining delay).
    pub pending: Vec<(Vec3, f32)>,
}

impl Game {
    pub fn new(op: usize, stage: u8) -> Self {
        Self::new_with(op, stage, 1)
    }
    pub fn new_with(op: usize, stage: u8, difficulty: u8) -> Self {
        let site = site(op);
        let p = if stage == 0 {
            vec3(0., 0., 4.)
        } else {
            site.console + Vec3::Z * 2.
        };
        let mut g = Self {
            mode: Mode::Brief,
            op,
            stage,
            site,
            p,
            yaw: if stage == 0 { 0. } else { std::f32::consts::PI },
            pitch: 0.,
            height: 1.55,
            vy: 0.,
            slide: 0.,
            aim: 0.,
            walk: 0.,
            hp: 100.,
            gun: 0,
            mags: std::array::from_fn(|i| GUNS[i].1),
            cool: 0.,
            bolt: 0.,
            trigger_held: false,
            loading: 0.,
            reload_empty: false,
            reload_stage: 0,
            kits: 2,
            healing: 0.,
            recoil: 0.,
            impact: 0.,
            hurt: 0.,
            quiet: 0.,
            guards: Vec::new(),
            positions: Vec::with_capacity(10),
            timer: 0.,
            uplink: 0.,
            hold: 0.,
            note: 0.,
            kills: 0,
            cues: Vec::new(),
            save: false,
            tracers: Vec::new(),
            drone: Default::default(),
            step: 0.,
            vel: Vec3::ZERO,
            grounded: true,
            coyote: 0.,
            jump_buf: 0.,
            land: 0.,
            crouch_f: 0.,
            sprint_f: 0.,
            slide_f: 0.,
            sway_x: Spring::default(),
            sway_y: Spring::default(),
            kick_p: Spring::default(),
            kick_y: Spring::default(),
            flinch: Spring::default(),
            roll: 0.,
            switch_t: 0.,
            inspect: 0.,
            parry: 0.,
            flash: 0.,
            particles: Vec::new(),
            rng: 0x51f15e + op as u32 * 977 + stage as u32 * 131,
            step_side: false,
            slide_dir: Vec3::NEG_Z,
            last_look: Vec2::ZERO,
            debug_cam: None,
            difficulty: difficulty.min(2),
            melee_t: 0.,
            melee_side: 1.,
            combo: 0,
            overhead: false,
            blade_contact: false,
            heat: 0.,
            shot_n: 0,
            shots: 0,
            hits: 0,
            score: 0,
            grade: '-',
            free: false,
            free_cell: (i32::MIN, i32::MIN),
            free_spawn_t: 0.,
            throw_t: 0.,
            shells: Vec::new(),
            fires: Vec::new(),
            blasts: Vec::new(),
            pending: Vec::new(),
        };
        let extra = DIFFICULTY[g.difficulty as usize].3;
        let mut spots = if stage == 0 {
            g.site.guards.clone()
        } else {
            vec![
                vec3(6., 0., -29.),
                vec3(-7., 0., -16.),
                vec3(12., 0., -33.),
                vec3(-12., 0., -12.),
            ]
        };
        if extra > 0 {
            spots.push(vec3(-15.5, 0., -49.5));
        } else if extra < 0 {
            spots.pop();
        }
        let opening = if difficulty == 0 { 2 } else { 3 };
        for (i, p) in spots.into_iter().enumerate() {
            if i >= opening || !g.deploy(p, false) {
                g.pending.push((p, 3.));
            }
        }
        g
    }

    fn campaign_cap(&self) -> usize {
        (self.site.guards.len() as i32 + DIFFICULTY[self.difficulty as usize].3).clamp(3, 8)
            as usize
    }

    fn advance_patrols(&mut self, dt: f32) {
        if self.pending.is_empty() {
            return;
        }
        for (_, delay) in &mut self.pending {
            *delay -= dt;
        }
        let Some(i) = self.pending.iter().position(|(_, delay)| *delay <= 0.) else {
            return;
        };
        let origin = self.pending[i].0;
        if self.deploy(origin, true) {
            self.pending.remove(i);
            // Reinforcements from different events share a single cooldown.
            for (_, delay) in &mut self.pending {
                *delay = delay.max(3.);
            }
        } else {
            self.pending[i].1 = 1.;
        }
    }

    pub fn rand(&mut self) -> f32 {
        self.rng = self.rng.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.rng >> 8) as f32 / 16777216.
    }
    /// Start an endless patrol in the streamed free-roam sector.
    pub fn new_freeroam(difficulty: u8) -> Self {
        let mut g = Self::new_with(0, 0, difficulty);
        g.free = true;
        g.op = 0;
        g.stage = 0;
        g.p = vec3(0., 0., 4.);
        g.yaw = 0.;
        g.pitch = 0.;
        g.height = 1.55;
        g.free_cell = free::cell_of(g.p);
        g.site = Site::endless(free::blocks_around(g.p));
        g.guards.clear();
        g.pending.clear();
        g.shells.clear();
        g.fires.clear();
        g.blasts.clear();
        g.timer = 0.;
        g.kills = 0;
        g.note = 0.;
        g.gun = 0;
        g.rng = 0x51f1fe;
        g.free_spawn_t = 3.;
        // Only a small scouting pair is on the field at insertion; the rest
        // of the patrol arrives one at a time on the spawn timer.
        for _ in 0..Self::FREE_INITIAL {
            if !g.deploy_free() {
                break;
            }
        }
        g
    }
    pub const FREE_INITIAL: usize = 2;
    fn free_cap(&self) -> usize {
        match self.difficulty.min(2) {
            0 => 4,
            1 => 5,
            _ => 6,
        }
    }
    fn spawn_guard(&mut self, p: Vec3, yaw: f32) {
        let i = self.guards.len();
        let hp_mult = DIFFICULTY[self.difficulty.min(2) as usize].2;
        self.guards.push(Guard {
            p,
            home: p,
            patrol_goal: p,
            patrol_time: 0.,
            hp: (if i % 3 == 2 { 105. } else { 76. }) * hp_mult,
            phase: i as f32 * 2.3,
            cd: 1.6 + i as f32 * 0.15,
            yaw,
            alert: 0.,
            flash: 0.,
            fallen: 0.,
            last: p,
            vel: Vec3::ZERO,
            stride: Stride::new(p, yaw),
            speed: 0.,
            aim: 0.,
            kick: 0.,
            hit_t: 0.,
            hit_dir: Vec3::NEG_Z,
            service: 0.,
            stride_dt: 0.,
            fired: 0,
            hit_head: false,
            dead_t: 0.,
            death: ((i as u32 * 7 + self.op as u32 * 3 + self.stage as u32) % 3) as u8,
            look: Vec2::ZERO,
            turn: 0.,
            bark: 0.,
            idle_seed: i as f32 * 1.73 + 0.4,
        });
    }
    /// Pick a spawn point that is always ahead of the player and, where the
    /// streamed cover allows, hidden behind a solid until the guard advances.
    fn free_spot(&mut self) -> Option<Vec3> {
        let fwd = vec3(self.yaw.sin(), 0., -self.yaw.cos());
        let eye = self.eye();
        let mut fallback = None;
        for pass in 0..2 {
            for _ in 0..64 {
                let angle = self.yaw + (self.rand() * 2. - 1.) * 1.02;
                let dist = 22. + self.rand() * 15.;
                let dir = vec3(angle.sin(), 0., -angle.cos());
                if dir.dot(fwd) < 0.35 {
                    continue;
                }
                let p = vec3(self.p.x + dir.x * dist, 0., self.p.z + dir.z * dist);
                if self.site.blocks.iter().any(|b| b.hit(p, 0.62)) {
                    continue;
                }
                if self.guards.iter().any(|g| g.p.distance_squared(p) < 81.) {
                    continue;
                }
                let covered = obstruction(&self.site.blocks, eye, p + Vec3::Y * 1.35).is_some();
                if covered {
                    return Some(p);
                }
                if pass == 1 && dist > 30. && fallback.is_none() {
                    fallback = Some(p);
                }
            }
        }
        fallback
    }
    fn deploy_free(&mut self) -> bool {
        if self.guards.iter().filter(|e| e.hp > 0.).count() >= self.free_cap() {
            return false;
        }
        let Some(p) = self.free_spot() else {
            return false;
        };
        let face = ((self.p - p) * vec3(1., 0., 1.)).normalize_or_zero();
        let yaw = face.x.atan2(-face.z);
        self.spawn_guard(p, yaw);
        true
    }
    fn deploy(&mut self, origin: Vec3, joining: bool) -> bool {
        if self.guards.iter().filter(|e| e.hp > 0.).count() >= self.campaign_cap() {
            return false;
        }
        let eye = self.eye();
        let facing = self.view_dir();
        let open = |p: Vec3| {
            let delta = p - self.p;
            if p.x.abs() >= 18.
                || !(-53.0..7.0).contains(&p.z)
                || delta.length_squared() < 100.
                || self.guards.iter().any(|e| e.p.distance_squared(p) < 49.)
                || self.site.blocks.iter().any(|b| b.hit(p, 0.55))
            {
                return false;
            }
            !joining
                || delta.normalize().dot(facing) < -0.1
                || hidden_guard(self.site.structures(), eye, p)
        };
        // Search around the intended post first. A blocked post is deferred
        // rather than spawning on top of a guard or in the player's sight.
        let candidate = (0..=12)
            .flat_map(|ring| {
                (-ring..=ring).flat_map(move |dx: i32| {
                    (-ring..=ring)
                        .filter(move |dz| dx.abs().max(dz.abs()) == ring)
                        .map(move |dz| origin + vec3(dx as f32, 0., dz as f32))
                })
            })
            .find(|&p| open(p));
        let Some(p) = candidate else {
            return false;
        };
        let face = self.p - p;
        self.spawn_guard(p, face.x.atan2(-face.z));
        true
    }
    pub(crate) fn reward_kill(&mut self) {
        if !self.free {
            return;
        }
        if self.kills > 0 && self.kills.is_multiple_of(10) {
            self.note = 4.5;
        }
        self.kits = (self.kits + 1).min(4);
        for i in 0..GUN_COUNT {
            if !is_firearm(i) {
                continue;
            }
            let cap = GUNS[i].1;
            self.mags[i] = (self.mags[i] + (cap + 1) / 2).min(cap);
        }
        // Explosives return more slowly: one frag per kill, a Molotov every
        // second kill and a rocket round every third.
        for (j, i) in [FRAG, MOLOTOV, RPG].into_iter().enumerate() {
            if self.kills > 0 && self.kills.is_multiple_of(j as u32 + 1) {
                self.mags[i] = (self.mags[i] + 1).min(GUNS[i].1);
            }
        }
    }
    /// Apply a difficulty change to an in-progress mission without resetting it.
    pub fn set_difficulty(&mut self, difficulty: u8) {
        let d = difficulty.min(2);
        let old = self.difficulty.min(2);
        if d == old {
            self.difficulty = d;
            return;
        }
        let old_hp = DIFFICULTY[old as usize].2;
        let new_hp = DIFFICULTY[d as usize].2;
        let ratio = new_hp / old_hp;
        for e in self.guards.iter_mut() {
            if e.hp > 0. {
                e.hp *= ratio;
            }
        }
        self.difficulty = d;
        if self.free {
            let cap = self.free_cap();
            while self.guards.iter().filter(|e| e.hp > 0.).count() > cap {
                let mut far = 0;
                let mut far_d = -1.;
                for (i, e) in self.guards.iter().enumerate() {
                    if e.hp <= 0. {
                        continue;
                    }
                    let dist = e.p.distance_squared(self.p);
                    if dist > far_d {
                        far_d = dist;
                        far = i;
                    }
                }
                self.guards.remove(far);
            }
            // Raising the cap never floods the field: the spawn timer brings
            // in the extra patrols one at a time.
            if self.guards.iter().filter(|e| e.hp > 0.).count() < cap {
                self.free_spawn_t = self.free_spawn_t.min(0.9);
            }
        }
    }
    pub fn eye(&self) -> Vec3 {
        self.p + Vec3::Y * self.height
    }
    pub fn dir(&self) -> Vec3 {
        vec3(
            self.yaw.sin() * self.pitch.cos(),
            self.pitch.sin(),
            -self.yaw.cos() * self.pitch.cos(),
        )
    }
    /// Camera aim direction including visual recoil kick and flinch.
    pub fn view_dir(&self) -> Vec3 {
        let yaw = self.yaw + self.kick_y.value * 0.035 + self.flinch.value * 0.04;
        let pitch = (self.pitch + self.kick_p.value * 0.035).clamp(-1.45, 1.45);
        vec3(
            yaw.sin() * pitch.cos(),
            pitch.sin(),
            -yaw.cos() * pitch.cos(),
        )
    }
    /// First-person camera position including head bob, crouch dip and landing.
    pub fn cam_pos(&self) -> Vec3 {
        let phase = self.walk;
        let amp = (1. - self.aim * 0.72) * (0.6 + 0.4 * self.sprint_f);
        let bob_y = (phase * 2.).sin() * 0.024 * amp * if self.grounded { 1. } else { 0. };
        let bob_x = phase.sin() * 0.014 * amp * if self.grounded { 1. } else { 0. };
        let side = vec3(self.yaw.cos(), 0., self.yaw.sin());
        self.eye()
            + Vec3::Y * (bob_y - self.land * 0.13 - self.slide_f * 0.08 - self.crouch_f * 0.02)
            + side * bob_x
    }
    pub fn guarding(&self) -> bool {
        self.gun == SWORD
            && self.aim > 0.72
            && self.melee_t == 0.
            && self.healing == 0.
            && self.switch_t == 0.
    }
    pub fn feed_count(&self) -> u8 {
        (GUNS[SHOTGUN].1 - self.mags[SHOTGUN]).clamp(1, 6) as u8
    }
    pub fn scope(&self) -> f32 {
        if self.gun != 2 || self.debug_cam.is_some() {
            return 0.;
        }
        let t = ((self.aim - 0.58) / 0.38).clamp(0., 1.);
        t * t * (3. - 2. * t)
    }
    /// Camera basis: position, forward, rolled-up vector, roll angle and FOV.
    pub fn camera(&self) -> (Vec3, Vec3, Vec3, f32, f32) {
        if let Some((pos, target, fov)) = self.debug_cam {
            let dir = (target - pos).normalize_or_zero();
            return (pos, dir, Vec3::Y, 0., fov);
        }
        let dir = self.view_dir();
        let phase = self.walk;
        let strafe_roll = (phase).sin() * 0.006 * (1. - self.aim * 0.6);
        let roll = self.roll + strafe_roll - self.slide_f * 0.055;
        let up = Quat::from_axis_angle(dir, roll) * Vec3::Y;
        let base = 70. + self.sprint_f * 4. + self.slide_f * 5.
            - self.aim * if self.gun == SWORD { 5. } else { 24. };
        // Vertical FOV for 4x magnification relative to the 70 degree camera.
        let fov = base + (19.86 - base) * self.scope();
        (self.cam_pos(), dir, up, roll, fov)
    }
    pub fn destination(&self) -> Vec3 {
        if self.stage == 0 {
            self.site.console
        } else {
            self.site.exit
        }
    }
    /// Short HUD caption for the active reload's beat, synchronized with the
    /// viewmodel magazine, bolt and pump phases.
    pub fn reload_label(&self) -> &'static str {
        if self.loading <= 0. {
            return "";
        }
        let total = GUNS[self.gun].4.max(0.01);
        let t = (1. - self.loading / total).clamp(0., 1.);
        match self.gun {
            SHOTGUN => {
                if t < 0.08 {
                    "SHELL PORT"
                } else if t < 0.84 {
                    "FEEDING SHELLS"
                } else {
                    "RACKING PUMP"
                }
            }
            0..=2 => {
                if t < 0.12 {
                    "MAG RELEASE"
                } else if t < 0.62 {
                    "STRIPPING MAG"
                } else if t < 0.84 {
                    "SEATING MAG"
                } else if self.reload_empty {
                    "RACKING BOLT"
                } else {
                    "MAG SEATED"
                }
            }
            _ => "RELOADING",
        }
    }
    pub fn objective(&self) -> &'static str {
        if self.free {
            return "Hold the endless sector";
        }
        if self.stage == 1 {
            "Reach extraction lamp"
        } else if self.uplink > 0. {
            "Protect relay link"
        } else {
            OPS[self.op].action
        }
    }
}
fn ray_wall(blocks: &[Block], p: Vec3, d: Vec3) -> f32 {
    blocks.iter().map(|b| b.ray(p, d)).fold(200., f32::min)
}
fn sphere(p: Vec3, d: Vec3, c: Vec3, r: f32) -> Option<f32> {
    let v = c - p;
    let t = v.dot(d);
    let h = r * r - (v.length_squared() - t * t);
    (t > 0. && h >= 0.).then(|| t - h.sqrt())
}
impl Guard {
    pub fn muzzle(&self) -> Vec3 {
        let forward = vec3(self.yaw.sin(), 0., -self.yaw.cos());
        self.p + Vec3::Y * 1.28 + forward * 0.95 + forward.cross(Vec3::Y) * 0.12
    }

    // Pick a clear leg through the yard. Probe with the same capsule used for
    // movement so a clear line at eye height cannot route us over a low crate.
    fn patrol(&mut self, blocks: &[Block], dt: f32) -> (Vec3, f32) {
        self.patrol_time -= dt;
        if self.patrol_time <= 0. || self.p.distance_squared(self.patrol_goal) < 0.3 {
            let mut best = f32::NEG_INFINITY;
            let heading = self.yaw + 0.65 * self.idle_seed.sin();
            for j in 0..12 {
                let angle = heading + j as f32 * std::f32::consts::TAU / 12.;
                let dir = vec3(angle.sin(), 0., -angle.cos());
                let mut end = self.p;
                for _ in 0..15 {
                    let mut next = end;
                    motion::travel(blocks, &mut next, dir * 0.4);
                    if (next - end - dir * 0.4).length_squared() > 0.00001 {
                        break;
                    }
                    end = next;
                }
                let score = self.p.distance(end) + dir.dot(self.vel) * 0.55
                    - (end.distance(self.home) - 5.).max(0.) * 1.35;
                if score > best {
                    best = score;
                    self.patrol_goal = end;
                }
            }
            self.patrol_time = 0.55 + self.p.distance(self.patrol_goal) / 1.25;
        }
        let dir = (self.patrol_goal - self.p).normalize_or_zero();
        let facing = vec3(self.yaw.sin(), 0., -self.yaw.cos()).dot(dir);
        (
            dir,
            (1.48 + 0.12 * self.idle_seed.sin()) * facing.clamp(0.18, 1.),
        )
    }
}
pub fn update(mut game: ResMut<Game>, input: Res<Controls>) {
    if game.mode == Mode::Live {
        tick(&mut game, &input)
    }
}
#[allow(clippy::too_many_arguments)]
fn pfx_to(
    parts: &mut Vec<Particle>,
    p: Vec3,
    v: Vec3,
    life: f32,
    size: f32,
    color: Color,
    kind: u8,
    rot: f32,
    spin: f32,
) {
    if parts.len() >= 360 {
        parts.swap_remove(0);
    }
    parts.push(Particle {
        p,
        v,
        life,
        max: life,
        size,
        color,
        kind,
        rot,
        spin,
    });
}
#[allow(clippy::too_many_arguments)]
fn pfx(
    g: &mut Game,
    p: Vec3,
    v: Vec3,
    life: f32,
    size: f32,
    color: Color,
    kind: u8,
    rot: f32,
    spin: f32,
) {
    pfx_to(&mut g.particles, p, v, life, size, color, kind, rot, spin);
}

fn eject_casing(g: &mut Game, eye: Vec3, dir: Vec3, side: Vec3) {
    let hull = g.gun == SHOTGUN;
    let eject = eye + dir * if hull { 0.34 } else { 0.3 } + side * 0.12 - Vec3::Y * 0.09;
    let cr: [f32; 4] = std::array::from_fn(|_| g.rand());
    pfx(
        g,
        eject,
        side * (if hull { 1.45 } else { 1.2 } + cr[0] * 0.6)
            + Vec3::Y * (if hull { 1.15 } else { 1.4 } + cr[1] * 0.5)
            - dir * 0.4,
        1.1,
        if hull { 0.036 } else { 0.022 },
        ink(if hull { 0xb84b36 } else { 0xd9b25e }),
        2,
        cr[2] * 3.,
        14. + cr[3] * 10.,
    );
}

/// Fire one Tidebreaker shell as a spread of independent pellet rays. Damage
/// falls off with distance, each pellet can land a head multiplier, and the
/// whole blast advances accuracy and impact feedback only once.
fn shotgun_shot(g: &mut Game, eye: Vec3, base_dir: Vec3, side: Vec3, planar: f32) {
    let power = GUNS[SHOTGUN].3;
    let muzzle = crate::actors::vm_muzzle(g, eye, base_dir, g.camera().2);
    let barrel_hit = obstruction(&g.site.blocks, eye, muzzle);
    let glow = barrel_hit.map_or(muzzle, |hit| hit - base_dir * 0.03);
    let sc = 0xffd88a;
    for _ in 0..6 {
        let a = g.rand() * std::f32::consts::TAU;
        let sp = 0.45 + g.rand() * 1.05;
        let h = g.rand();
        pfx(
            g,
            glow,
            base_dir * 2.2 + vec3(a.cos() * sp, 0.22 + h * 0.5, a.sin() * sp),
            0.26,
            0.055,
            with_alpha(ink(sc), 0.88),
            0,
            0.,
            0.,
        );
    }
    for _ in 0..2 {
        let drift = 0.12 + g.rand() * 0.16;
        pfx(
            g,
            glow + base_dir * 0.05,
            base_dir * (0.55 + drift) + vec3(0., 0.18, 0.),
            0.62,
            0.12,
            with_alpha(ink(0xb9c0c2), 0.38),
            1,
            0.,
            0.,
        );
    }
    // One alert sweep per shot instead of repeating it for every pellet.
    for e in g.guards.iter_mut() {
        if e.hp > 0. && e.p.distance(g.p) < 28. {
            e.alert = 6.;
            e.last = g.p;
            e.bark = 0.8;
        }
    }
    let spread = (0.052 + planar * 0.006 + g.heat * 0.0022) * (1. - g.aim * 0.42)
        + if g.grounded { 0. } else { 0.012 };
    let mut any_hit = false;
    for pellet in 0..SHOTGUN_PELLETS {
        let angle =
            std::f32::consts::TAU * (pellet as f32 + g.rand() * 0.55) / SHOTGUN_PELLETS as f32;
        let radius = spread * (0.24 + 0.76 * g.rand().sqrt());
        let dir = (base_dir + side * (angle.cos() * radius) + Vec3::Y * (angle.sin() * radius))
            .normalize_or_zero();
        let mut nearest =
            ray_wall(&g.site.blocks, eye, dir).min(g.site.damage.ground_distance(eye, dir));
        let mut target = None;
        for (i, e) in g.guards.iter().enumerate() {
            if e.hp <= 0. {
                continue;
            }
            if sphere(eye, dir, e.p + Vec3::Y * 0.9, 1.15).is_some() {
                if let Some((dist, mult)) = crate::actors::hit_pose(e, g.timer, eye, dir) {
                    if dist < nearest {
                        nearest = dist;
                        target = Some((i, mult));
                    }
                }
            }
        }
        let mut impact = eye + dir * nearest.min(70.);
        let blocked = barrel_hit.or_else(|| obstruction(&g.site.blocks, muzzle, impact));
        if let Some(hit) = blocked {
            target = None;
            impact = hit;
            nearest = eye.distance(hit);
        }
        let pellet_muzzle = if barrel_hit.is_some() {
            impact - dir * 0.03
        } else {
            muzzle
        };
        let rr: [f32; 6] = std::array::from_fn(|_| g.rand());
        if let Some((i, m)) = target {
            any_hit = true;
            let falloff = shotgun_falloff(nearest);
            let e = &mut g.guards[i];
            e.hp -= power * m * falloff;
            e.hit_t = 0.34;
            e.hit_dir = dir;
            e.hit_head = m > 1.5;
            let push = vec3(dir.x, 0., dir.z).normalize_or_zero();
            e.vel += push * if m > 1.5 { 0.7 } else { 0.32 } * falloff;
            e.kick = 1.;
            g.impact = 0.18;
            let hit_p = eye + dir * nearest;
            let col = ink(0x861d21);
            for k in 0..2 {
                let a = rr[k] * std::f32::consts::TAU;
                let h = rr[k + 2];
                pfx_to(
                    &mut g.particles,
                    hit_p,
                    vec3(a.cos() * 1.1, 0.5 + h, a.sin() * 1.1),
                    0.34,
                    0.019,
                    with_alpha(col, 0.45),
                    3,
                    0.,
                    0.,
                );
            }
            if e.hp <= 0. {
                g.kills += 1;
                g.reward_kill();
            }
        } else if nearest <= 70. {
            let (normal, wood) = g.site.damage.mark(&g.site.blocks, impact, g.gun);
            let hit_p = impact + normal * 0.025;
            let ground = (impact.y - g.site.damage.height(impact)).abs() < 0.015;
            let col = ink(if wood {
                0xbd9469
            } else if ground {
                0xb4a58c
            } else {
                0xffd27a
            });
            for k in 0..3 {
                let a = rr[k] * std::f32::consts::TAU;
                let sp = 1.0 + rr[k + 2] * 1.9;
                let h = rr[(k + 4) % 6];
                pfx(
                    g,
                    hit_p,
                    vec3(a.cos() * sp, 0.5 + h * 1.3, a.sin() * sp) * 0.6 + normal * (sp * 0.62),
                    if wood || ground { 0.44 } else { 0.26 },
                    if wood { 0.033 } else { 0.022 },
                    with_alpha(col, 0.9),
                    if wood || ground { 5 } else { 0 },
                    a,
                    sp * 4.5,
                );
            }
            pfx(
                g,
                hit_p,
                vec3(0., 0.28, 0.) + dir * -0.18,
                0.45,
                0.085,
                with_alpha(ink(0xa8a79c), 0.32),
                1,
                0.,
                0.,
            );
        }
        g.tracers
            .push(crate::fx::Tracer::new(pellet_muzzle, impact, 0xffc46a));
    }
    if any_hit {
        g.hits += 1;
        g.cues.push(Cue::Hit);
    }
}

pub fn tick(g: &mut Game, c: &Controls) {
    let dt = c.dt.clamp(0., 0.05);
    if g.free {
        let cell = free::cell_of(g.p);
        if cell != g.free_cell || g.site.blocks.is_empty() {
            g.free_cell = cell;
            g.site.blocks = free::blocks_around(g.p);
            g.site.remove_broken();
        }
    }
    let previous_swing = g.melee_t;
    let previous_throw = g.throw_t;
    let mut release_delay = 0.;
    let pressed = c.fire && !g.trigger_held;
    g.trigger_held = c.fire;
    let previous_bolt = g.bolt;
    g.timer += dt;
    g.quiet += dt;
    for t in [
        &mut g.parry,
        &mut g.cool,
        &mut g.bolt,
        &mut g.recoil,
        &mut g.impact,
        &mut g.hurt,
        &mut g.slide,
        &mut g.note,
        &mut g.land,
        &mut g.flash,
        &mut g.switch_t,
        &mut g.melee_t,
        &mut g.throw_t,
    ] {
        *t = (*t - dt).max(0.);
    }
    g.advance_patrols(dt);
    // Springs for viewmodel sway and camera kick.
    let look_dx = (c.look.x / (dt.max(0.001) * 2.4)).clamp(-3., 3.);
    let look_dy = (c.look.y / (dt.max(0.001) * 2.4)).clamp(-3., 3.);
    g.sway_x.update(dt, -look_dx * 0.02, 110., 17.);
    g.sway_y.update(dt, -look_dy * 0.02, 110., 17.);
    g.kick_p.decay(dt, 190., 21.);
    g.kick_y.decay(dt, 190., 21.);
    g.flinch.decay(dt, 120., 16.);
    g.last_look = c.look;
    g.heat = (g.heat - dt * 4.2).max(0.);
    g.tracers.retain_mut(|t| {
        t.life -= dt;
        t.life > 0.
    });
    if g.quiet > 5. {
        g.hp = (g.hp + dt * 9.).min(100.);
    }
    if g.gun == RPG && previous_throw > 0.28 && g.throw_t <= 0.28 && g.mags[RPG] > 0 {
        g.cues.push(Cue::Bolt);
    }
    if previous_bolt > 0.48 && g.bolt <= 0.48 {
        match g.gun {
            2 => g.cues.push(Cue::Bolt),
            SHOTGUN => g.cues.push(Cue::Pump),
            _ => {}
        }
    }
    let cycling = if g.gun == SHOTGUN {
        g.bolt > 0.
    } else {
        (0.08..0.54).contains(&g.bolt)
    };
    let can_aim = g.loading <= 0. && g.healing <= 0. && g.switch_t <= 0. && !cycling;
    let aimable = !is_throwable(g.gun);
    let response = if g.gun == 2 { 10. } else { 14. };
    g.aim += ((c.aim && can_aim && aimable) as u8 as f32 - g.aim) * (dt * response).min(1.);
    let sensitivity = (1. - 0.45 * g.aim) * (1. - 0.58 * g.scope());
    g.yaw += c.look.x * sensitivity;
    g.pitch = (g.pitch + c.look.y * sensitivity).clamp(-1.28, 1.28);
    // Player movement physics.
    let forward = vec3(g.yaw.sin(), 0., -g.yaw.cos());
    let side = forward.cross(Vec3::Y);
    if previous_bolt > 0.34 && g.bolt <= 0.34 {
        eject_casing(g, g.cam_pos(), g.view_dir(), side);
    }
    let wish = (side * c.walk.x + forward * c.walk.y).normalize_or_zero();
    if c.jump {
        g.jump_buf = 0.14;
    } else {
        g.jump_buf = (g.jump_buf - dt).max(0.);
    }
    let support = g
        .site
        .damage
        .floor(g.p, motion::support(&g.site.blocks, g.p, RADIUS));
    let was_grounded = g.grounded;
    let grounded = g.p.y <= support + 0.004 && g.vy <= 0.001;
    if grounded {
        g.coyote = 0.12;
    } else {
        g.coyote = (g.coyote - dt).max(0.);
    }
    if c.slide && c.sprint && c.walk.y > 0. && grounded && g.slide <= 0. {
        g.slide = 0.62;
        g.slide_dir = forward;
        let cur = g.vel.dot(forward);
        g.vel = forward * cur.max(7.6);
        g.land = 0.25;
    }
    let fast = c.sprint && !c.duck && !c.aim && c.walk.y > 0.;
    let speed = if g.slide > 0. {
        8.
    } else if c.duck {
        2.1
    } else if fast {
        6.5
    } else if c.aim && aimable {
        2.8
    } else {
        4.2
    };
    if g.slide > 0. {
        let k = (g.slide / 0.62).clamp(0., 1.);
        let target = g.slide_dir * (6.4 + 1.9 * k.powf(0.7));
        g.vel = motion::accelerate(g.vel, target, 26. * dt);
    } else if grounded {
        let accel = if wish.length_squared() > 0.01 {
            40.
        } else {
            36.
        };
        g.vel = motion::accelerate(g.vel, wish * speed, accel * dt);
    } else {
        g.vel = motion::accelerate(g.vel, wish * speed, 9. * dt);
    }
    let before = g.p;
    let delta = g.vel * dt;
    motion::travel(&g.site.blocks, &mut g.p, vec3(delta.x, 0., delta.z));
    let moved = vec3(g.p.x - before.x, 0., g.p.z - before.z);
    if dt > 0. {
        if (moved.x - delta.x).abs() > 1e-5 {
            g.vel.x = moved.x / dt;
        }
        if (moved.z - delta.z).abs() > 1e-5 {
            g.vel.z = moved.z / dt;
        }
    }
    // Jump with coyote time, buffering, variable height and slide-jump boost.
    if g.jump_buf > 0. && (grounded || g.coyote > 0.) {
        g.vy = 6.05;
        g.jump_buf = 0.;
        g.coyote = 0.;
        g.grounded = false;
        if g.slide > 0. {
            g.vel += g.slide_dir * 1.5;
            g.slide = 0.;
        }
        g.land = 0.;
    }
    if !grounded || g.vy > 0. {
        let grav = if g.vy > 0. && !c.jump_held { 25. } else { 15. };
        // Integrate the parabola exactly so the landing window on low
        // barricades is consistent at 20, 30 and 60 Hz.
        g.p.y -= dt * dt * grav * 0.5;
        g.p.y += g.vy * dt;
        g.vy -= dt * grav;
    }
    let floor = motion::support(
        &g.site.blocks,
        vec3(g.p.x, before.y.max(g.p.y), g.p.z),
        RADIUS,
    );
    let floor = g.site.damage.floor(g.p, floor);
    let follow_slope = grounded && support <= 0. && floor <= 0.;
    if (g.p.y <= floor || follow_slope) && g.vy <= 0. {
        let impact = -g.vy;
        g.p.y = floor;
        g.vy = 0.;
        if !was_grounded {
            if impact > 1.2 {
                g.land = (impact / 7.5).clamp(0.15, 1.);
                g.flinch.impulse(-impact * 0.5);
                let col = ink(0x9a9a92);
                for _ in 0..5 {
                    let a = g.rand() * std::f32::consts::TAU;
                    let sp = 0.5 + g.rand() * 1.1;
                    pfx(
                        g,
                        g.p + vec3(a.cos() * 0.2, 0.05, a.sin() * 0.2),
                        vec3(a.cos() * sp, 0.35, a.sin() * sp),
                        0.5,
                        0.09,
                        with_alpha(col, 0.45),
                        1,
                        0.,
                        0.,
                    );
                }
            }
            g.cues.push(Cue::Step);
        }
        g.grounded = true;
    } else {
        g.grounded = false;
    }
    g.crouch_f +=
        ((if c.duck || g.slide > 0. { 1. } else { 0. }) - g.crouch_f) * (dt * 12.).min(1.);
    g.slide_f += ((if g.slide > 0. { 1. } else { 0. }) - g.slide_f) * (dt * 14.).min(1.);
    let planar_speed = vec2(g.vel.x, g.vel.z).length();
    g.sprint_f +=
        ((if fast && planar_speed > 5. { 1. } else { 0. }) - g.sprint_f) * (dt * 8.).min(1.);
    g.height += ((if g.slide > 0. {
        0.68
    } else if c.duck {
        0.95
    } else {
        1.55
    }) - g.height)
        * (dt * 14.).min(1.);
    g.walk += planar_speed * dt * 2.2;
    g.roll = (-c.walk.x * 0.018 * (1. - g.aim * 0.6) + g.flinch.value * 0.35).clamp(-0.09, 0.09);
    if g.walk - g.step > 3.1 && g.grounded && planar_speed > 0.8 {
        g.cues.push(Cue::Step);
        g.step = g.walk;
        g.step_side = !g.step_side;
        let s = if g.step_side { 0.11 } else { -0.11 };
        let at = g.p + Quat::from_rotation_y(-g.yaw) * vec3(s, 0.04, 0.05);
        let col = if g.op == 1 {
            ink(0xb59a76)
        } else if g.op == 2 {
            ink(0x8fa4b8)
        } else {
            ink(0x9aa8a8)
        };
        for _ in 0..2 {
            let a = g.rand() * std::f32::consts::TAU;
            let h = g.rand();
            let size = 0.06 + g.sprint_f * 0.03;
            pfx(
                g,
                at,
                vec3(a.cos() * 0.25, 0.28 + h * 0.2, a.sin() * 0.25),
                0.45,
                size,
                with_alpha(col, 0.32),
                1,
                0.,
                0.,
            );
        }
    }
    let mut pick = c.switch.filter(|&n| n < GUN_COUNT);
    if pick.is_none() && c.cycle != 0 {
        pick = Some(((g.gun as i32 + c.cycle).rem_euclid(GUN_COUNT as i32)) as usize);
    }
    if let Some(n) = pick {
        if n != g.gun {
            g.gun = n;
            g.flash = 0.;
            g.recoil = 0.;
            g.parry = 0.;
            g.inspect = 0.;
            g.cues.push(match n {
                SWORD => Cue::Steel,
                FRAG | MOLOTOV => Cue::Throw,
                SHOTGUN => Cue::Pump,
                2 | RPG => Cue::Bolt,
                _ => Cue::Load,
            });
            g.loading = 0.;
            g.reload_stage = 0;
            g.reload_empty = false;
            g.cool = 0.22;
            g.aim = 0.;
            g.bolt = 0.;
            g.switch_t = 0.26;
            g.melee_t = 0.;
            g.throw_t = 0.;
        }
    }
    let inspecting = c.inspect
        && !c.fire
        && !c.aim
        && !c.sprint
        && !c.reload
        && !c.heal
        && g.loading + g.healing + g.switch_t + g.throw_t + g.melee_t + g.bolt == 0.;
    g.inspect +=
        ((inspecting as u8 as f32) - g.inspect) * (dt * if inspecting { 8. } else { 18. }).min(1.);
    let (_, cap, rate, power, reload) = GUNS[g.gun];
    let one_shot = matches!(g.gun, 2 | SHOTGUN);
    if c.heal
        && g.throw_t <= 0.
        && g.melee_t <= 0.
        && g.hp < 99.9
        && g.kits > 0
        && g.loading == 0.
        && g.healing == 0.
    {
        g.kits -= 1;
        g.healing = 1.2;
        g.cues.push(Cue::Medkit);
    }
    if g.healing > 0. {
        g.healing = (g.healing - dt).max(0.);
        if g.healing == 0. {
            g.hp = (g.hp + 55.).min(100.);
            g.cues.push(Cue::Key);
        }
    } else if g.gun == SWORD {
        // Sword melee sweep.
        if c.fire && g.cool <= 0. && g.switch_t <= 0. && g.healing == 0. {
            g.cool = rate;
            g.melee_t = SWING_DURATION;
            g.melee_side = -g.melee_side;
            g.combo = g.combo.wrapping_add(1);
            // Two diagonal sweeps, then an overhead chop: the combo stays
            // varied while every strike keeps the same reach and cadence.
            g.overhead = g.combo.is_multiple_of(3);
            g.blade_contact = false;
            g.cues.push(Cue::Slash);
        }
        let contact = SWING_DURATION - CONTACT_TIME;
        if previous_swing > contact && g.melee_t <= contact && g.melee_t > 0. {
            let eye = g.cam_pos();
            let dir = g.view_dir();
            let mut best: Option<(usize, f32, Vec3)> = None;
            for (i, e) in g.guards.iter().enumerate() {
                if e.hp <= 0. {
                    continue;
                }
                // Pick the visible point on the torso nearest the centre of the swing.
                let height = ((eye + dir * eye.distance(e.p + Vec3::Y)).y - e.p.y).clamp(0.7, 1.58);
                let target = e.p + Vec3::Y * height;
                let to = target - eye;
                let dist = to.length();
                let alignment = to.normalize_or_zero().dot(dir);
                if dist > SWORD_REACH
                    || alignment < 0.86
                    || obstruction(&g.site.blocks, eye, target).is_some()
                {
                    continue;
                }
                let score = dist + 3. * (1. - alignment);
                if best.is_none_or(|(_, d, _)| score < d) {
                    best = Some((i, score, target));
                }
            }
            if let Some((i, _, hp)) = best {
                let rr: [f32; 6] = std::array::from_fn(|_| g.rand());
                let e = &mut g.guards[i];
                e.hp -= power;
                e.hit_t = 0.4;
                let slash = if g.overhead {
                    // The chop drives down through the guard instead of
                    // sweeping across, so the stagger reads vertically.
                    (dir * 0.62 - Vec3::Y * 0.55 + side * g.melee_side * 0.2).normalize_or_zero()
                } else {
                    (dir - side * g.melee_side * 0.92).normalize_or_zero()
                };
                e.hit_dir = slash;
                e.hit_head = false;
                e.death = 2;
                e.kick = 0.9;
                e.vel += vec3(slash.x, 0., slash.z).normalize_or_zero() * 3.3;
                e.alert = 6.;
                e.last = g.p;
                e.bark = 0.8;
                g.blade_contact = true;
                g.impact = 0.26;
                g.hits += 1;
                g.cues.push(Cue::Hit);
                let killed = e.hp <= 0.;
                if killed {
                    g.kills += 1;
                }
                g.kick_y.impulse(if g.overhead {
                    -g.melee_side * 0.9
                } else {
                    -g.melee_side * 1.8
                });
                for k in 0..5 {
                    let a = rr[k % 6] * std::f32::consts::TAU;
                    let sp = 1.0 + rr[(k + 1) % 6] * 1.6;
                    pfx_to(
                        &mut g.particles,
                        hp,
                        vec3(a.cos() * sp, 0.4 + rr[2] * 1.2, a.sin() * sp) + slash * 1.2,
                        0.3,
                        0.024,
                        with_alpha(ink(0x841f21), 0.88),
                        3,
                        0.,
                        0.,
                    );
                }
                if killed {
                    g.reward_kill();
                }
            } else if let Some(at) = obstruction(&g.site.blocks, eye, eye + dir * SWORD_REACH) {
                g.blade_contact = true;
                g.cues.push(Cue::Steel);
                for i in 0..7 {
                    let fan = i as f32 / 6.;
                    let v = -dir * (0.7 + fan) + Vec3::Y * (fan * 3.8 - 1.1)
                        - side * g.melee_side * (1. + (i % 3) as f32 * 0.79);
                    pfx_to(
                        &mut g.particles,
                        at - dir * 0.025,
                        v,
                        0.12 + fan * 0.14,
                        0.012,
                        ink(0xffcc75),
                        0,
                        0.,
                        0.,
                    );
                }
                pfx_to(
                    &mut g.particles,
                    at - dir * 0.02,
                    Vec3::Y * 0.35 - dir * 0.6,
                    0.18,
                    0.05,
                    with_alpha(ink(0xcfd8d8), 0.58),
                    1,
                    0.,
                    0.,
                );
            }
        }
    } else if is_throwable(g.gun) {
        // A switch during the wind-up cancels the gesture without consuming
        // the item. Only the release frame creates a projectile.
        let mut launch = g.gun != RPG
            && previous_throw > RELEASE_REMAINING
            && g.throw_t <= RELEASE_REMAINING
            && g.throw_t > 0.;
        if pressed && g.cool <= 0. && g.switch_t <= 0. {
            if g.mags[g.gun] > 0 {
                g.cool = rate;
                if g.gun == RPG {
                    g.throw_t = rate;
                    launch = true;
                } else {
                    g.throw_t = THROW_DURATION;
                    if g.gun == FRAG {
                        g.cues.push(Cue::Pin);
                    }
                }
            } else {
                g.cool = 0.3;
                g.cues.push(Cue::Empty);
            }
        }
        if launch && g.mags[g.gun] > 0 {
            g.mags[g.gun] -= 1;
            g.shots += 1;
            g.recoil = 0.11;
            if g.gun != RPG {
                release_delay = (previous_throw - RELEASE_REMAINING).clamp(0., dt);
            }
            launch_throwable(g);
        }
    } else if g.loading > 0. {
        g.loading -= dt;
        let t = (1. - g.loading.max(0.) / reload.max(0.01)).clamp(0., 1.);
        let feeds = g.feed_count();
        let stage = reload_stage_at(g.gun, g.reload_empty, t, feeds);
        while g.reload_stage < stage {
            g.reload_stage += 1;
            if let Some(cue) = reload_cue(g.gun, g.reload_empty, g.reload_stage, feeds) {
                g.cues.push(cue);
            }
        }
        if g.loading <= 0. {
            g.mags[g.gun] = cap;
            g.loading = 0.;
            g.reload_stage = 0;
            g.reload_empty = false;
        }
    } else if g.bolt > 0. {
        // Finish extracting and chambering before accepting another round.
    } else if (c.reload || c.fire && g.mags[g.gun] == 0) && g.mags[g.gun] < cap {
        let empty = g.mags[g.gun] == 0;
        g.reload_empty = empty;
        g.reload_stage = 0;
        g.loading = reload;
        g.cues.push(if empty { Cue::Empty } else { Cue::Load });
    } else if (if one_shot { pressed } else { c.fire }) && g.cool <= 0. && g.switch_t <= 0. {
        if one_shot {
            g.bolt = 0.68;
        }
        g.mags[g.gun] -= 1;
        g.cool = rate;
        g.recoil = 0.11;
        g.flash = 0.065;
        g.heat = (g.heat + 1.).min(7.);
        g.shots += 1;
        let kick = match g.gun {
            2 => 2.4,
            SHOTGUN => 2.1,
            1 => 1.3,
            _ => 1.0,
        };
        g.kick_p.impulse((13. + g.heat * 2.1 + g.aim * -3.) * kick);
        let alt = if g.shot_n.is_multiple_of(2) { 1. } else { -1. };
        let side_kick = alt * (2.6 + g.heat * 0.7) * (0.6 + g.rand() * 0.7) * kick;
        g.kick_y.impulse(side_kick);
        g.shot_n = g.shot_n.wrapping_add(1);
        g.cues.push(match g.gun {
            1 => Cue::Pistol,
            2 => Cue::Heavy,
            SHOTGUN => Cue::Shotgun,
            _ => Cue::Shot,
        });
        let eye = g.cam_pos();
        let base_dir = g.view_dir();
        let planar = vec2(g.vel.x, g.vel.z).length();
        if g.gun == SHOTGUN {
            shotgun_shot(g, eye, base_dir, side, planar);
        } else {
            // Bloom: hip-fire while moving and sustained fire open the cone.
            let spread = ((0.0012 + planar * 0.0009 + g.heat * 0.0022) * (1. - g.aim * 0.75)
                + if g.grounded { 0. } else { 0.0035 })
                * if g.gun == 2 {
                    let stability = g.scope() * (1. - planar / 3.).clamp(0., 1.);
                    2.6 - 2.55 * stability
                } else {
                    1.
                };
            let dir = (base_dir
                + side * ((g.rand() - 0.5) * spread)
                + Vec3::Y * ((g.rand() - 0.5) * spread))
                .normalize();
            let mut nearest =
                ray_wall(&g.site.blocks, eye, dir).min(g.site.damage.ground_distance(eye, dir));
            let mut target = None;
            for (i, e) in g.guards.iter_mut().enumerate() {
                if e.hp <= 0. {
                    continue;
                }
                if e.p.distance(g.p) < 28. {
                    e.alert = 6.;
                    e.last = g.p;
                    e.bark = 0.8;
                }
                if sphere(eye, dir, e.p + Vec3::Y * 0.9, 1.15).is_some() {
                    if let Some((dist, mult)) = crate::actors::hit_pose(e, g.timer, eye, dir) {
                        if dist < nearest {
                            nearest = dist;
                            target = Some((i, mult));
                        }
                    }
                }
            }
            // Muzzle smoke, sparks and an ejected casing.
            let muzzle = crate::actors::vm_muzzle(g, eye, base_dir, g.camera().2);
            // A clear reticle can still leave the barrel behind nearby cover.
            let aim_point = eye + dir * nearest.min(70.);
            let barrel_blocked = obstruction(&g.site.blocks, eye, muzzle);
            let blocked = barrel_blocked.or_else(|| obstruction(&g.site.blocks, muzzle, aim_point));
            let impact = blocked.unwrap_or(aim_point);
            if blocked.is_some() {
                target = None;
                nearest = eye.distance(impact);
            }
            let muzzle = if barrel_blocked.is_some() {
                impact - dir * 0.03
            } else {
                muzzle
            };
            let sc = if g.gun == 2 { 0xffc46a } else { 0xffd88a };
            for _ in 0..3 {
                let a = g.rand() * std::f32::consts::TAU;
                let sp = 0.4 + g.rand() * 0.8;
                let h = g.rand();
                pfx(
                    g,
                    muzzle,
                    dir * 1.8 + vec3(a.cos() * sp, 0.2 + h * 0.4, a.sin() * sp),
                    0.22,
                    0.045,
                    with_alpha(ink(sc), 0.85),
                    0,
                    0.,
                    0.,
                );
            }
            pfx(
                g,
                muzzle + dir * 0.05,
                dir * 0.55 + vec3(0., 0.18, 0.),
                0.55,
                0.1,
                with_alpha(ink(0xb9c0c2), 0.35),
                1,
                0.,
                0.,
            );
            if !matches!(g.gun, 2 | SHOTGUN) {
                eject_casing(g, eye, dir, side);
            }
            if let Some((i, m)) = target {
                let rr: [f32; 8] = std::array::from_fn(|_| g.rand());
                g.hits += 1;
                let e = &mut g.guards[i];
                e.hp -= power * m;
                e.hit_t = 0.34;
                e.hit_dir = dir;
                e.hit_head = m > 1.5;
                let push = vec3(dir.x, 0., dir.z).normalize_or_zero();
                e.vel += push * if m > 1.5 { 2.0 } else { 0.9 };
                e.kick = 1.;
                g.impact = 0.18;
                g.cues.push(Cue::Hit);
                let hit_p = eye + dir * nearest;
                let col = ink(0x861d21);
                for k in 0..4 {
                    let a = rr[k] * std::f32::consts::TAU;
                    let h = rr[k + 4];
                    pfx_to(
                        &mut g.particles,
                        hit_p,
                        vec3(a.cos() * 1.2, 0.5 + h, a.sin() * 1.2),
                        0.4,
                        0.019,
                        with_alpha(col, 0.5),
                        3,
                        0.,
                        0.,
                    );
                }
                if e.hp <= 0. {
                    g.kills += 1;
                    g.reward_kill();
                }
            } else if nearest <= 70. {
                let (normal, wood) = g.site.damage.mark(&g.site.blocks, impact, g.gun);
                let hit_p = impact + normal * 0.025;
                let ground = (impact.y - g.site.damage.height(impact)).abs() < 0.015;
                let col = ink(if wood {
                    0xbd9469
                } else if ground {
                    0xb4a58c
                } else {
                    0xffd27a
                });
                for _ in 0..5 {
                    let a = g.rand() * std::f32::consts::TAU;
                    let sp = 1.2 + g.rand() * 2.4;
                    let h = g.rand();
                    pfx(
                        g,
                        hit_p,
                        vec3(a.cos() * sp, 0.6 + h * 1.6, a.sin() * sp) * 0.65
                            + normal * (sp * 0.78),
                        if wood || ground { 0.52 } else { 0.28 },
                        if wood { 0.039 } else { 0.025 },
                        with_alpha(col, 0.95),
                        if wood || ground { 5 } else { 0 },
                        a,
                        sp * 5.,
                    );
                }
                pfx(
                    g,
                    hit_p,
                    vec3(0., 0.35, 0.) + dir * -0.2,
                    0.55,
                    0.11,
                    with_alpha(ink(0xa8a79c), 0.4),
                    1,
                    0.,
                    0.,
                );
            }
            g.tracers
                .push(crate::fx::Tracer::new(muzzle, impact, 0xffbb52));
        }
    }
    let guard_forward = if g.guarding() {
        Some(g.view_dir())
    } else {
        None
    };
    // ---- Guards: perception, steering and animation state ------------------
    let eye = g.eye();
    let mut rng = g.rng;
    let mut next_rand = || {
        rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
        (rng >> 8) as f32 / 16777216.
    };
    {
        let blocks = &g.site.blocks;
        let cues = &mut g.cues;
        let parts = &mut g.particles;
        let player = g.p;
        let timer = g.timer;
        let op = g.op as f32;
        let difficulty = g.difficulty;
        let dmg_mult = DIFFICULTY[difficulty.min(2) as usize].1;
        let guards = &mut g.guards;
        let spots = &mut g.positions;
        spots.clear();
        spots.extend(guards.iter().map(|g| (g.p, g.hp > 0.)));
        for (i, e) in guards.iter_mut().enumerate() {
            if e.hp <= 0. {
                if e.dead_t == 0. && e.p.distance_squared(player) < 30. * 30. {
                    cues.push(Cue::GuardDown);
                }
                e.dead_t += dt;
                e.fallen = (e.fallen + dt * 3.2).min(1.);
                e.flash = (e.flash - dt).max(0.);
                e.kick = (e.kick - dt * 4.).max(0.);
                let d = e.vel * dt;
                motion::travel(blocks, &mut e.p, vec3(d.x, 0., d.z));
                e.p.y = g.site.damage.height(e.p);
                e.vel *= (1. - dt * 6.).max(0.);
                e.speed = 0.;
                continue;
            }
            e.flash = (e.flash - dt).max(0.);
            e.kick = (e.kick - dt * 5.5).max(0.);
            e.hit_t = (e.hit_t - dt).max(0.);
            e.bark = (e.bark - dt).max(0.);
            e.cd -= dt;
            e.service = (e.service - dt).max(0.);
            let stride_drift = e.stride.feet[0]
                .distance(e.p)
                .max(e.stride.feet[1].distance(e.p));
            if !stride_drift.is_finite() || stride_drift > 3. {
                e.stride.reset(e.p, e.yaw);
            }
            let head = e.p + Vec3::Y * 1.45;
            let diff = eye - head;
            let dist = diff.length();
            let visible =
                dist < 27. + op * 3. && ray_wall(blocks, head, diff.normalize_or_zero()) >= dist;
            if visible {
                e.alert = 5.;
                e.last = player;
            } else {
                e.alert = (e.alert - dt).max(0.);
            }
            let t = timer * 0.65 + i as f32;
            let towards = (e.last - e.p) * vec3(1., 0., 1.);
            let face = towards.normalize_or_zero();
            let alert = e.alert > 0.;
            if alert {
                e.patrol_time = 0.;
            }
            // Steering target and gait speed.

            let (desired, target_speed) = if !alert {
                e.patrol(blocks, dt)
            } else if !visible && dist > 1.2 {
                (face, 2.55)
            } else if dist > 12. {
                (face, 2.3)
            } else {
                // Combat strafe with a gentle stand-off ring.
                let tangent =
                    vec3(face.z, 0., -face.x) * (t * 1.9).sin() * if i % 2 == 0 { 1. } else { -1. };
                let ring = if dist < 5. {
                    -face * 0.6
                } else if dist > 9. {
                    face * 0.4
                } else {
                    Vec3::ZERO
                };
                (
                    (tangent * 0.85 + ring).normalize_or_zero(),
                    if dist < 5. { 1.9 } else { 1.45 },
                )
            };
            // Separation from other guards and the player.
            let mut push = Vec3::ZERO;
            for (j, &(opos, alive)) in spots.iter().enumerate() {
                if j == i || !alive {
                    continue;
                }
                let d = e.p - opos;
                let l2 = d.x * d.x + d.z * d.z;
                if l2 < 2.4 * 2.4 && l2 > 0.000001 {
                    let l = l2.sqrt();
                    push += vec3(d.x, 0., d.z) / l * (2.4 - l);
                }
            }
            let dp = e.p - player;
            let dl = vec2(dp.x, dp.z).length();
            if dl < 0.85 && dl > 0.001 {
                push += vec3(dp.x, 0., dp.z) / dl * (0.85 - dl) * 1.6;
            }
            let wanted = desired * target_speed + push * 2.2;
            let accel = if alert { 18. } else { 6.5 };
            e.vel = motion::accelerate(e.vel, vec3(wanted.x, 0., wanted.z), accel * dt);
            let before = e.p;
            let d = e.vel * dt;
            motion::travel(blocks, &mut e.p, vec3(d.x, 0., d.z));
            let step = before.distance(e.p);
            if desired.length() > 0.6 && step < d.length() * 0.25 && d.length() > 0.002 {
                if !alert {
                    e.patrol_time = 0.;
                }
                // Slide around an obstacle with a lateral detour.
                let detour = vec3(desired.z, 0., -desired.x) * if i % 2 == 0 { 1. } else { -1. };
                motion::travel(blocks, &mut e.p, detour * dt * 1.8);
            }
            let actual = before.distance(e.p) / dt.max(0.001);
            e.speed += (actual - e.speed) * (dt * 10.).min(1.);
            // Yaw: face player while engaged, otherwise face travel direction.
            let f = if alert && (visible || dist < 9.) {
                face
            } else {
                desired
            };
            if f.length_squared() > 0.01 {
                let wanted_yaw = f.x.atan2(-f.z);
                let dyaw = wanted_yaw - e.yaw;
                let turn = dyaw.sin().atan2(dyaw.cos()) * (dt * 7.5).min(1.);
                e.yaw += turn;
                e.turn += (turn / dt.max(0.001) - e.turn) * (dt * 8.).min(1.);
            }
            e.p.y = g.site.damage.height(e.p);
            e.phase += actual * dt * 3.4;
            // Stagger distant foot placement while keeping movement and shots at full rate.
            e.stride_dt += dt;
            if dist < 24. || e.stride_dt >= 1. / 24. || e.hit_t > 0. {
                e.stride
                    .update(e.p, e.yaw, (e.p - before) / dt.max(0.001), e.stride_dt);
                e.stride_dt = 0.;
                for leg in 0..2 {
                    e.stride.feet[leg].y =
                        g.site.damage.height(e.stride.feet[leg]) + e.stride.leg_lift(leg);
                }
            }
            e.aim += ((if alert { 1. } else { 0. }) - e.aim) * (dt * 5.5).min(1.);
            // Head look: track the player when alert, scan slowly when idle.
            let (want_yaw, want_pitch) = if alert && visible {
                let local = Quat::from_rotation_y(e.yaw) * (eye - (e.p + Vec3::Y * 1.55));
                (
                    local.x.atan2(-local.z).clamp(-1.0, 1.0),
                    local.y.atan2(local.x.hypot(local.z)).clamp(-0.55, 0.55),
                )
            } else {
                let s = (timer * 0.55 + e.idle_seed).sin();
                (s * 0.55, (timer * 0.3 + e.idle_seed * 2.).sin() * 0.08)
            };
            e.look.x += (want_yaw - e.look.x) * (dt * 4.5).min(1.);
            e.look.y += (want_pitch - e.look.y) * (dt * 4.5).min(1.);
            if visible
                && e.cd <= 0.
                && e.aim > 0.45
                && vec3(e.yaw.sin(), 0., -e.yaw.cos()).dot(face) > 0.88
            {
                let mp = e.muzzle();
                if obstruction(blocks, e.p + Vec3::Y * 1.28, mp).is_some()
                    || obstruction(blocks, mp, eye).is_some()
                {
                    // Try another angle after strafing past the obstruction.
                    e.cd = 0.12;
                    continue;
                }
                e.flash = 0.12;
                e.fired += 1;
                if e.fired == 5 {
                    e.service = 0.54;
                    e.fired = 0;
                }
                e.kick = 1.;
                let pace = if difficulty == 2 { 0.78 } else { 1. };
                e.cd = ((1.5 + (i as f32 + t).sin().abs() * 0.9 - op * 0.16) * pace).max(0.55);
                cues.push(Cue::Return);
                let evasion = if fast_evade(c) { 0.58 } else { 1. };
                let accuracy = (0.91 - dist * 0.014 + difficulty as f32 * 0.035).clamp(0.35, 0.96);
                let hit = next_rand() < accuracy * e.aim * evasion;
                // A raised guard absorbs part of a frontal hit, never flank or blast damage.
                let blocked = hit
                    && guard_forward.is_some_and(|f| f.dot((mp - eye).normalize_or_zero()) > 0.86);
                if blocked {
                    g.parry = 0.24;
                    cues.push(Cue::Steel);
                    for j in 0..4 {
                        pfx_to(
                            parts,
                            eye + forward * 0.66,
                            side * (j as f32 - 1.4) + Vec3::Y * (0.55 * j as f32),
                            0.16,
                            0.024,
                            ink(0xffd98e),
                            0,
                            0.,
                            0.,
                        );
                    }
                }
                let end = if hit {
                    eye + (mp - eye).normalize_or_zero() * 0.55
                } else {
                    eye + side * if i % 2 == 0 { 0.95 } else { -0.95 } + Vec3::Y * 0.14
                };
                let stop = obstruction(blocks, mp, end).unwrap_or(end);
                g.tracers.push(crate::fx::Tracer::new(mp, stop, 0xff7048));
                if hit {
                    g.hp -= ((9. + op * 1.3) - dist * 0.17).max(1.5)
                        * dmg_mult
                        * if blocked { 0.65 } else { 1. };
                    g.quiet = 0.;
                    if g.hurt <= 0. {
                        cues.push(Cue::Hurt);
                    }
                    g.hurt = 0.34;
                    g.flinch.impulse(-3.2);
                    g.kick_y.impulse((next_rand() - 0.5) * 6.);
                }
                // Muzzle flash spark at the guard rifle.
                let fw = vec3(e.yaw.sin(), 0., -e.yaw.cos());
                for _ in 0..2 {
                    let a = next_rand() * std::f32::consts::TAU;
                    pfx_to(
                        parts,
                        mp,
                        fw * 1.6 + vec3(a.cos() * 0.5, 0.25, a.sin() * 0.5),
                        0.2,
                        0.05,
                        with_alpha(ink(0xffd27a), 0.9),
                        0,
                        0.,
                        0.,
                    );
                }
                pfx_to(
                    parts,
                    mp,
                    fw * 0.4 + vec3(0., 0.2, 0.),
                    0.5,
                    0.1,
                    with_alpha(ink(0xb9c0c2), 0.32),
                    1,
                    0.,
                    0.,
                );
            }
        }
    }
    g.rng = rng;
    update_throwables(g, dt, release_delay);
    if g.hp > 0. {
        crate::drone::update(g, c.drone, dt);
    }
    // Fallen guards sink away three seconds after going down.
    g.guards.retain(|e| e.hp > 0. || e.dead_t < 3.0);
    crate::fx::step(&mut g.particles, dt);
    if g.hp <= 0. {
        g.cues.retain(|c| *c != Cue::Hurt);
        g.cues.push(Cue::PlayerDown);
        g.mode = Mode::Down;
        return;
    }
    if g.free {
        // Free roam: recycle guards that have slipped out of the streamed
        // blocks and trickle reinforcements into cover ahead of the player,
        // one at a time, so a crowd never appears in a single frame.
        let p = g.p;
        g.guards
            .retain(|e| e.hp <= 0. || e.p.distance_squared(p) < 48. * 48.);
        g.free_spawn_t -= dt;
        if g.free_spawn_t <= 0. {
            let alive = g.guards.iter().filter(|e| e.hp > 0.).count();
            let delay = 3. + g.rand() * 1.5;
            if alive < g.free_cap() {
                if g.deploy_free() {
                    g.free_spawn_t = delay;
                } else {
                    g.free_spawn_t = 0.35;
                }
            } else {
                g.free_spawn_t = delay.min(0.6);
            }
        }
        g.hold = 0.;
        g.uplink = 0.;
        return;
    }
    if g.uplink > 0. {
        g.uplink -= dt;
        if g.uplink <= 0. {
            checkpoint(g);
        }
        return;
    }
    let near = g.p.distance(g.destination()) < 2.8;
    if c.use_key && near {
        g.hold += dt;
    } else {
        g.hold = 0.;
    }
    if g.hold >= 0.65 {
        g.hold = 0.;
        g.cues.push(Cue::Key);
        if g.stage == 1 {
            g.mode = Mode::Report;
            g.save = true;
            let acc = if g.shots > 0 {
                (g.hits as f32 / g.shots as f32).min(1.)
            } else {
                1.
            };
            let time_bonus = (260. - g.timer).max(0.) * 1.6;
            let base = 380. + g.kills as f32 * 55. + time_bonus + acc * 280.;
            let mult = [0.8, 1.0, 1.4][g.difficulty.min(2) as usize];
            g.score = (base * mult) as u32;
            g.grade = crate::interface::grade_of(g.score);
        } else if g.op == 1 {
            g.uplink = 14.;
            // Relay reinforcements arrive one at a time over the hold.
            g.pending.push((vec3(6., 0., -41.), 3.));
            g.pending.push((vec3(-5., 0., -38.), 6.));
        } else {
            checkpoint(g);
        }
    }
}
fn fast_evade(c: &Controls) -> bool {
    (c.sprint && c.walk.y > 0.) || c.duck
}
/// Reload beats at normalized progress `t`, chosen per weapon and whether the
/// magazine started empty. The viewmodel uses these same phase boundaries.
pub fn feed_time(index: u8, count: u8) -> f32 {
    0.08 + 0.72 * (index + 1) as f32 / count as f32
}
fn reload_stage_at(gun: usize, empty: bool, t: f32, feeds: u8) -> u8 {
    match gun {
        SHOTGUN => {
            (0..feeds).filter(|&i| t >= feed_time(i, feeds)).count() as u8 + (t >= 0.88) as u8
        }
        0..=2 => {
            let mut n = 0;
            if t >= 0.62 {
                n += 1;
            }
            if t >= 0.82 {
                n += 1;
            }
            if empty && t >= 0.86 {
                n += 1;
            }
            n
        }
        _ => 0,
    }
}
fn reload_cue(gun: usize, empty: bool, stage: u8, feeds: u8) -> Option<Cue> {
    match gun {
        SHOTGUN if stage == feeds + 1 => Some(Cue::Pump),
        SHOTGUN if (1..=feeds).contains(&stage) => Some(Cue::Load),
        0..=2 => match stage {
            1 => Some(Cue::Load),
            2 => Some(if empty { Cue::Key } else { Cue::Load }),
            3 if empty => Some(Cue::Bolt),
            _ => None,
        },
        _ => None,
    }
}
fn checkpoint(g: &mut Game) {
    g.stage = 1;
    g.kits = 2;
    g.save = true;
    g.note = 5.;
    g.hp = 100.;
    g.mags = std::array::from_fn(|i| GUNS[i].1);
    g.throw_t = 0.;
    g.shells.clear(); // keep the checkpoint fair: no stray live explosives
    g.fires.clear();
    g.pending.clear();
    g.pending.push((vec3(7., 0., -28.), 3.));
}

/// Launch the selected throwable or rocket round from the first-person eye.
fn launch_throwable(g: &mut Game) {
    let eye = g.cam_pos();
    let dir = g.view_dir();
    let right = dir.cross(g.camera().2).normalize_or_zero();
    let up = right.cross(dir).normalize_or_zero();
    let basis = Quat::from_mat3(&Mat3::from_cols(right, up, -dir));
    let (release, rotation) = crate::actors::release_pose(g.gun);
    let carry = vec3(g.vel.x, 0., g.vel.z) * 0.6;
    let (kind, p, v, fuse) = match g.gun {
        FRAG => (
            SHELL_FRAG,
            eye + basis * release,
            dir * 14.5 + Vec3::Y * 4.2 + carry,
            2.4,
        ),
        MOLOTOV => (
            SHELL_MOLOTOV,
            eye + basis * release,
            dir * 15.5 + Vec3::Y * 3.6 + carry,
            4.0,
        ),
        _ => (SHELL_RPG, eye, dir * ROCKET_SPEED, ROCKET_LIFETIME),
    };
    let p = contact(g, eye, p).map_or(p, |h| h.0);
    let spin = 0.;
    g.shells.push(Shell {
        p,
        v,
        kind,
        fuse,
        spin,
        orientation: basis * rotation,
    });
    g.cues.push(match g.gun {
        RPG => Cue::Launch,
        MOLOTOV => Cue::Bottle,
        _ => Cue::Throw,
    });
    if g.gun == RPG {
        g.flash = 0.065;
        g.kick_p.impulse(6.5);
        g.flinch.impulse(-1.8);
        for _ in 0..4 {
            let a = g.rand() * std::f32::consts::TAU;
            let sp = 0.5 + g.rand() * 1.1;
            let rise = 0.4 + g.rand() * 0.5;
            pfx(
                g,
                crate::actors::vm_muzzle(g, eye, dir, up),
                dir * 2.2 + vec3(a.cos() * sp, rise, a.sin() * sp),
                0.5,
                0.12,
                with_alpha(ink(0xb9c0c2), 0.38),
                1,
                0.,
                0.,
            );
        }
    }
}

// Sweep the full frame segment against expanded colliders. The visual
// centre stays on the near side even at low frame rates and thin walls.
fn contact(g: &Game, from: Vec3, to: Vec3) -> Option<(Vec3, Vec3)> {
    let delta = to - from;
    if delta.length_squared() < 1e-10 {
        return None;
    }
    let mut t = 2.;
    let mut normal = Vec3::Y;
    let site = &g.site;
    // Rockets can reach cells beyond the player's walking neighbourhood.
    let mut distant = Vec::new();
    if g.free {
        let start = free::cell_of(from);
        let end = free::cell_of(to);
        for x in start.0.min(end.0)..=start.0.max(end.0) {
            for z in start.1.min(end.1)..=start.1.max(end.1) {
                if (x - g.free_cell.0).abs().max((z - g.free_cell.1).abs()) > free::SIM_RADIUS {
                    distant.extend(
                        free::generate(x, z)
                            .blocks
                            .into_iter()
                            .filter(|b| !site.damage.broken(b)),
                    );
                }
            }
        }
    }
    for block in site.blocks.iter().chain(&distant) {
        let b = Block {
            size: block.size + Vec3::splat(0.16),
            ..*block
        };
        let hit = b.ray(from, delta);
        if hit > 1. || hit >= t {
            continue;
        }
        let local = from + delta * hit - b.p;
        let edge = local.abs() - b.size * 0.5;
        let i = if edge.y >= edge.x.max(edge.z) {
            1
        } else if edge.x > edge.z {
            0
        } else {
            2
        };
        let mut n = Vec3::ZERO;
        n[i] = local[i].signum();
        if hit == 0. && n.dot(delta) >= 0. {
            continue;
        }
        normal = n;
        t = hit;
    }
    let above = |p: Vec3| p.y - 0.08 - site.damage.height(p);
    if above(to) <= 0. && (above(from) > 0. || above(to) < above(from)) {
        let mut lo = 0.;
        let mut hi = 1.;
        for _ in 0..10 {
            let mid = (lo + hi) * 0.5;
            if above(from + delta * mid) > 0. {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        if hi < t {
            let mut p = from + delta * hi;
            p.y = site.damage.height(p) + 0.08;
            return Some((p, Vec3::Y));
        }
    }
    (t <= 1.).then(|| (from + delta * t + normal * 0.002, normal))
}

fn fragments(g: &mut Game, at: Vec3, tint: u32, size: f32) {
    for k in 0..10 {
        let a = k as f32 * 2.399 + g.rand() * 0.35;
        let speed = 1.2 + g.rand() * 3.4;
        let v = vec3(a.cos() * speed, 1.3 + g.rand() * 3.6, a.sin() * speed);
        pfx(
            g,
            at,
            v,
            0.65 + 0.05 * k as f32,
            size * (0.6 + (k % 4) as f32 * 0.18),
            ink(tint),
            5,
            a,
            12. - k as f32 * 2.7,
        );
    }
}

/// Radial explosion: area damage with cover attenuation, particles, flash and
/// knockback. Guards caught in the blast alert the rest of the patrol.
fn explode(g: &mut Game, at: Vec3, radius: f32, power: f32, heavy: bool) {
    if heavy {
        let broken = if g.free && at.distance_squared(g.p) > 48. * 48. {
            let mut blocks = free::blocks_around(at);
            blocks.retain(|b| !g.site.damage.broken(b));
            g.site.damage.strike(&blocks, at)
        } else {
            g.site.damage.strike(&g.site.blocks, at)
        };
        if !broken.is_empty() {
            g.site.remove_broken();
            for p in broken {
                fragments(g, p, 0xbc905b, 0.095);
            }
        }
        if at.y <= 0.34 {
            fragments(g, at, 0x6a5845, 0.076);
        }
    }
    g.blasts.push(Blast::new(
        at,
        if heavy {
            BlastKind::Rocket
        } else {
            BlastKind::Frag
        },
    ));
    let rr: [f32; 12] = std::array::from_fn(|_| g.rand());
    for k in 0..18 {
        let a = rr[k % 12] * std::f32::consts::TAU + k as f32 * 0.7;
        let sp = (2.1 + (k % 5) as f32 * 1.15) * if heavy { 1.22 } else { 1.48 };
        let up_v = 0.6 + rr[(k + 3) % 12] * if heavy { 5.4 } else { 3.4 };
        pfx(
            g,
            at + Vec3::Y * 0.15,
            vec3(a.cos() * sp, up_v, a.sin() * sp),
            0.35 + rr[(k + 5) % 12] * 0.35,
            if k % 3 == 0 { 0.09 } else { 0.055 },
            if k % 2 == 0 {
                with_alpha(ink(0xffd27a), 0.95)
            } else {
                with_alpha(ink(0xff8a3c), 0.9)
            },
            if k % 4 == 0 { 1 } else { 0 },
            0.,
            0.,
        );
    }
    for k in 0..8 {
        let a = (k as f32 / 8.) * std::f32::consts::TAU + rr[k];
        let sp = 0.6 + rr[(k + 4) % 12] * 1.2;
        pfx(
            g,
            at + Vec3::Y * 0.25,
            vec3(a.cos() * sp, 0.5 + rr[(k + 6) % 12] * 0.8, a.sin() * sp),
            0.9 + rr[(k + 2) % 12] * 0.6,
            (0.26 + rr[(k + 7) % 12] * 0.2) * if heavy { 1.46 } else { 1. },
            with_alpha(ink(if k % 2 == 0 { 0x7a7a74 } else { 0x4f514d }), 0.42),
            1,
            0.,
            0.,
        );
    }
    g.cues.push(Cue::Blast);
    if heavy {
        g.cues.push(Cue::Rumble);
    }
    // A distant impact must not kick the player's current weapon.
    let shake = (1. - g.eye().distance(at) / (radius * 3.4)).clamp(0., 1.);
    let damp = if obstruction(&g.site.blocks, at, g.eye()).is_some() {
        0.21
    } else {
        1.
    };
    g.flinch
        .impulse((if heavy { -5.5 } else { -4.2 }) * shake * shake * damp);
    let player = g.p;
    let mut hits = 0u32;
    let mut kills = 0u32;
    {
        let blocks = &g.site.blocks;
        for e in g.guards.iter_mut() {
            if e.hp <= 0. {
                continue;
            }
            let c = e.p + Vec3::Y * 0.9;
            let d = c.distance(at);
            if d > radius {
                continue;
            }
            let falloff = (1. - d / radius).clamp(0., 1.);
            let blocked = obstruction(blocks, at + Vec3::Y * 0.35, c).is_some();
            let dmg = power * (0.22 + 0.78 * falloff) * if blocked { 0.35 } else { 1. };
            let dir = (c - at).normalize_or_zero();
            e.hp -= dmg;
            e.hit_t = 0.45;
            let forward = vec3(e.yaw.sin(), 0., -e.yaw.cos()).dot(dir);
            e.death = if forward.abs() < 0.55 {
                2
            } else {
                u8::from(forward > 0.)
            };
            e.hit_dir = dir;
            e.hit_head = false;
            e.kick = 1.2;
            e.vel += vec3(dir.x, 0., dir.z).normalize_or_zero()
                * (2.5 + 4.5 * falloff)
                * if heavy { 1.25 } else { 1. };
            e.alert = 6.;
            e.last = player;
            e.bark = 0.8;
            hits += 1;
            if e.hp <= 0. {
                kills += 1;
            }
        }
    }
    if hits > 0 {
        g.impact = 0.24;
        g.hits += 1;
    }
    for _ in 0..kills {
        g.kills += 1;
        g.reward_kill();
    }
    // Self damage: mild, falls off with distance and is absorbed by cover.
    let pc = player + Vec3::Y * 0.9;
    let pd = pc.distance(at);
    if pd < radius {
        let (falloff, blocked) = {
            let blocks = &g.site.blocks;
            (
                (1. - pd / radius).clamp(0., 1.),
                obstruction(blocks, at + Vec3::Y * 0.35, pc).is_some(),
            )
        };
        let dmg = power * (0.10 + 0.16 * falloff) * if blocked { 0.25 } else { 1. };
        if dmg > 1. {
            if g.hurt <= 0. {
                g.cues.push(Cue::Hurt);
            }
            g.hp -= dmg;
            g.quiet = 0.;
            g.hurt = 0.34;
            g.flinch.impulse(-4.);
            let push = (player - at) * vec3(1., 0., 1.);
            g.vel += push.normalize_or_zero() * (2.2 * falloff + 0.6);
        }
    }
}

/// Ignite the ground where a Molotov shatters.
fn ignite(g: &mut Game, at: Vec3) {
    g.blasts.push(Blast::new(at, BlastKind::Bottle));
    fragments(g, at, 0x83b497, 0.046);
    let floor = motion::support(&g.site.blocks, at, 0.01);
    let p = vec3(at.x, g.site.damage.floor(at, floor) + 0.02, at.z);
    g.fires.push(Fire {
        p,
        radius: 2.9,
        life: 7.0,
        max: 7.0,
        tick: 0.,
        emit: 0.,
    });
    let rr: [f32; 8] = std::array::from_fn(|_| g.rand());
    for k in 0..12 {
        let a = k as f32 * 2.399 + rr[0];
        let r = rr[k % 8] * 1.4;
        pfx(
            g,
            at + vec3(a.cos() * r * 0.25, 0.08, a.sin() * r * 0.25),
            vec3(a.cos() * 1.2, 1.5 + rr[(k + 1) % 8] * 1.5, a.sin() * 1.2),
            0.4 + rr[(k + 2) % 8] * 0.35,
            0.14 + rr[(k + 3) % 8] * 0.1,
            with_alpha(ink(if k % 2 == 0 { 0xffa03a } else { 0xffd46a }), 0.9),
            4,
            0.,
            0.,
        );
    }
    for k in 0..6 {
        let a = rr[k % 8] * std::f32::consts::TAU;
        pfx(
            g,
            at,
            vec3(a.cos() * 2., 1.4 + rr[(k + 2) % 8], a.sin() * 2.),
            0.4,
            0.04,
            with_alpha(ink(0xffc46a), 0.9),
            0,
            0.,
            0.,
        );
    }
    g.cues.push(Cue::Ignite);
}

/// Advance shells, explosions, fire patches and their damage for one tick.
fn update_throwables(g: &mut Game, dt: f32, release_delay: f32) {
    for b in g.blasts.iter_mut() {
        b.life -= dt;
    }
    g.blasts.retain(|b| b.life > 0.);

    // ---- In-flight shells --------------------------------------------------
    let mut shells = std::mem::take(&mut g.shells);
    let mut remaining = shells.len();
    shells.retain_mut(|s| {
        // Only the most recently launched projectile has a partial step.
        remaining -= 1;
        let dt = if remaining == 0 {
            dt - release_delay
        } else {
            dt
        };
        s.fuse -= dt;
        if s.kind != SHELL_RPG {
            s.v.y -= if s.kind == SHELL_FRAG { 13. } else { 12.5 } * dt;
        }
        let from = s.p;
        let end = from + s.v * dt;
        let surface = contact(g, from, end);
        s.p = surface.map_or(end, |h| h.0);
        // Trace the unobstructed segment, not just its end. At 20 Hz a
        // rocket can cross an entire character between simulation steps.
        let dir = s.v.normalize_or_zero();
        let mut distance = from.distance(s.p);
        let mut victim = None;
        for (i, e) in g.guards.iter().enumerate().filter(|(_, e)| e.hp > 0.) {
            for (height, r) in [(0.4, 0.37), (0.96, 0.43), (1.49, 0.34)] {
                let center = e.p + Vec3::Y * height;
                if let Some(t) = sphere(from, dir, center, r) {
                    if t < distance && obstruction(&g.site.blocks, from, center).is_none() {
                        distance = t.max(0.);
                        victim = Some(i);
                    }
                }
            }
        }
        if victim.is_some() {
            s.p = from + dir * distance;
        }
        let hit = surface.is_some() || victim.is_some();
        match s.kind {
            SHELL_RPG if hit => {
                explode(g, s.p, 6.2, 190., true);
                return false;
            }
            SHELL_FRAG if victim.is_some() || s.fuse <= 0. => {
                explode(g, s.p, 5.2, 150., false);
                return false;
            }
            SHELL_MOLOTOV if hit => {
                ignite(g, s.p);
                if let Some(i) = victim {
                    let e = &mut g.guards[i];
                    e.hp -= 35.;
                    e.hit_t = 0.4;
                    e.hit_head = false;
                    e.hit_dir = dir;
                    e.vel += dir * vec3(1., 0., 1.) * 1.6;
                    e.alert = 6.;
                    e.last = g.p;
                    g.impact = 0.24;
                    g.hits += 1;
                    if e.hp <= 0. {
                        g.kills += 1;
                        g.reward_kill();
                    }
                }
                return false;
            }
            SHELL_FRAG => {
                if let Some((_, n)) = surface {
                    let vn = s.v.dot(n).min(0.);
                    let tangent = s.v - n * vn;
                    let rolling = n.y > 0.9 && vn > -1.;
                    let drag = if rolling {
                        (1. - dt * 4.).max(0.)
                    } else {
                        0.72
                    };
                    s.v = tangent * drag - n * if rolling { 0. } else { vn * 0.38 };
                    if rolling {
                        if s.v.length_squared() < 0.01 {
                            s.v = Vec3::ZERO;
                        }
                        // Spend the rest of the tick rolling along the surface.
                        let goal = vec3(end.x, s.p.y, end.z);
                        s.p = contact(g, s.p, goal).map_or(goal, |h| h.0);
                    }
                }
                s.spin -= dt * (s.v.length() * 2.).min(10.);
            }
            _ => s.spin -= dt * 4.4,
        }
        if s.fuse <= 0. || s.p.distance_squared(g.p) > 140. * 140. {
            return false;
        }
        if s.kind == SHELL_RPG {
            let steps = (distance / 0.32).ceil().clamp(1., 7.) as usize;
            for k in 0..steps {
                let p = from.lerp(s.p, (k as f32 + 0.5) / steps as f32);
                if p.distance_squared(g.cam_pos()) > 0.9 {
                    pfx(
                        g,
                        p,
                        Vec3::Y * 0.32,
                        0.34,
                        0.078,
                        with_alpha(ink(0xb9c0c2), 0.38),
                        1,
                        0.,
                        0.,
                    );
                }
            }
        } else if s.kind == SHELL_MOLOTOV {
            pfx(
                g,
                s.p + s.rotation() * vec3(0.010, 0.157, -0.017),
                Vec3::Y * 0.3,
                0.18,
                0.066,
                with_alpha(ink(0xff9a38), 0.85),
                4,
                0.,
                0.,
            );
        }
        true
    });
    g.shells = shells;
    // ---- Molotov fire patches ---------------------------------------------
    if !g.fires.is_empty() {
        let fires = std::mem::take(&mut g.fires);
        let mut kept = Vec::with_capacity(fires.len());
        let mut rng = g.rng;
        let mut rand = || {
            rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
            (rng >> 8) as f32 / 16777216.
        };
        for mut f in fires {
            f.life -= dt;
            f.tick -= dt;
            f.emit -= dt;
            if f.life <= 0. {
                continue;
            }
            // Fire drops with a destroyed box or a newly cratered floor.
            let floor = motion::support(&g.site.blocks, f.p, 0.01);
            f.p.y = g.site.damage.floor(f.p, floor) + 0.02;
            let fade = (f.life / f.max).clamp(0., 1.);
            while f.emit <= 0. {
                f.emit += 0.024;
                let a = rand() * std::f32::consts::TAU;
                let r = rand().sqrt() * f.radius * 0.82;
                let mut at = f.p + vec3(a.cos() * r, 0., a.sin() * r);
                let support = if f.p.y > 0.04 {
                    motion::support(&g.site.blocks, at, 0.01)
                } else {
                    0.
                };
                at.y = g.site.damage.floor(at, support) + 0.06 + rand() * 0.10;
                if (f.p.y - at.y).abs() > 0.6 || obstruction(&g.site.blocks, f.p, at).is_some() {
                    continue;
                }
                let hot = rand();
                let col = if hot > 0.55 {
                    with_alpha(ink(0xffca5a), 0.9 * fade + 0.1)
                } else if hot > 0.2 {
                    with_alpha(ink(0xff8a2e), 0.85 * fade + 0.1)
                } else {
                    with_alpha(ink(0xd9481f), 0.75 * fade + 0.1)
                };
                pfx_to(
                    &mut g.particles,
                    at,
                    vec3(
                        (rand() - 0.5) * 0.5,
                        0.19 + rand() * 0.56,
                        (rand() - 0.5) * 0.5,
                    ),
                    0.35 + rand() * 0.5,
                    0.14 + rand() * 0.18,
                    col,
                    4,
                    0.,
                    0.,
                );
                if rand() < 0.22 {
                    pfx_to(
                        &mut g.particles,
                        at + Vec3::Y * 0.35,
                        vec3(
                            (rand() - 0.5) * 0.4,
                            0.7 + rand() * 0.5,
                            (rand() - 0.5) * 0.4,
                        ),
                        1.1 + rand() * 0.5,
                        0.2 + rand() * 0.14,
                        with_alpha(ink(0x3a3936), 0.34),
                        1,
                        0.,
                        0.,
                    );
                }
            }
            if f.tick <= 0. {
                f.tick = 0.25;
                let player = g.p;
                let mut hits = 0u32;
                let mut kills = 0u32;
                {
                    let blocks = &g.site.blocks;
                    let eye_fire = f.p + Vec3::Y * 0.35;
                    for e in g.guards.iter_mut() {
                        if e.hp <= 0. {
                            continue;
                        }
                        let dx = e.p.x - f.p.x;
                        let dz = e.p.z - f.p.z;
                        if (e.p.y - f.p.y).abs() > 1.3 || dx * dx + dz * dz > f.radius * f.radius {
                            continue;
                        }
                        // A solid wall between the flames and the guard shelters them.
                        if obstruction(blocks, eye_fire, e.p + Vec3::Y * 0.85).is_some()
                            && obstruction(blocks, eye_fire, e.p + Vec3::Y * 0.3).is_some()
                        {
                            continue;
                        }
                        e.hp -= 4.5;
                        e.hit_t = 0.3;
                        e.hit_head = false;
                        let push = vec3(dx, 0., dz).normalize_or_zero();
                        e.hit_dir = push;
                        e.alert = 6.;
                        e.last = player;
                        e.bark = 0.8;
                        e.vel += push * 0.6;
                        hits += 1;
                        if e.hp <= 0. {
                            kills += 1;
                        }
                    }
                }
                let pdx = player.x - f.p.x;
                let pdz = player.z - f.p.z;
                if pdx * pdx + pdz * pdz < f.radius * f.radius
                    && (player.y - f.p.y).abs() < 1.3
                    && obstruction(
                        &g.site.blocks,
                        f.p + Vec3::Y * 0.35,
                        player + Vec3::Y * 0.85,
                    )
                    .is_none()
                {
                    if g.hurt <= 0. {
                        g.cues.push(Cue::Hurt);
                    }
                    g.hp -= 2.2;
                    g.quiet = 0.;
                    g.hurt = 0.34;
                }
                if hits > 0 {
                    g.impact = 0.15;
                    g.hits += 1;
                }
                for _ in 0..kills {
                    g.kills += 1;
                    g.reward_kill();
                }
            }
            kept.push(f);
        }
        g.fires = kept;
        g.rng = rng;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reload_stages_and_cues_follow_magazine_and_shell_beats() {
        // Magazine-fed firearms: three beats, plus a bolt rack only when dry.
        for gun in [0usize, 1, 2] {
            assert_eq!(reload_stage_at(gun, false, 0.0, 4), 0);
            assert_eq!(reload_stage_at(gun, false, 0.61, 4), 0);
            assert_eq!(reload_stage_at(gun, false, 0.62, 4), 1);
            assert_eq!(reload_stage_at(gun, false, 0.82, 4), 2);
            assert_eq!(reload_stage_at(gun, false, 0.99, 4), 2);
            assert_eq!(reload_stage_at(gun, true, 0.84, 4), 2);
            assert_eq!(reload_stage_at(gun, true, 0.86, 4), 3);
            assert_eq!(reload_stage_at(gun, true, 1.0, 4), 3);
            assert_eq!(reload_cue(gun, false, 0, 4), None);
            assert_eq!(reload_cue(gun, false, 1, 4), Some(Cue::Load));
            assert_eq!(reload_cue(gun, false, 2, 4), Some(Cue::Load));
            assert_eq!(reload_cue(gun, false, 3, 4), None);
            assert_eq!(reload_cue(gun, true, 1, 4), Some(Cue::Load));
            assert_eq!(reload_cue(gun, true, 2, 4), Some(Cue::Key));
            assert_eq!(reload_cue(gun, true, 3, 4), Some(Cue::Bolt));
            assert_eq!(reload_cue(gun, true, 4, 4), None);
        }
        // Pump shotgun: four shell feeds and a closing rack, never a bolt cue.
        let stages = [
            feed_time(0, 4),
            feed_time(1, 4),
            feed_time(2, 4),
            feed_time(3, 4),
            0.88,
        ];
        for n in 0..=5 {
            let t = if n == 0 { 0.0 } else { stages[n - 1] };
            assert_eq!(reload_stage_at(SHOTGUN, false, t, 4), n as u8);
            assert_eq!(reload_stage_at(SHOTGUN, true, t, 4), n as u8);
        }
        assert_eq!(reload_stage_at(SHOTGUN, false, 0.999, 4), 5);
        for stage in 1..=4 {
            assert_eq!(reload_cue(SHOTGUN, false, stage, 4), Some(Cue::Load));
        }
        assert_eq!(reload_cue(SHOTGUN, false, 5, 4), Some(Cue::Pump));
        assert_eq!(reload_cue(SHOTGUN, false, 6, 4), None);
        // Weapons that do not reload from a magazine stay silent.
        for gun in [SWORD, FRAG, MOLOTOV, RPG] {
            assert_eq!(reload_stage_at(gun, true, 0.99, 4), 0);
            assert_eq!(reload_cue(gun, true, 1, 4), None);
        }
    }
}
