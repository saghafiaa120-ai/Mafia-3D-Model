use crate::campaign::*;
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
    pub heal: bool,
    pub switch: Option<usize>,
    pub cycle: i32,
    pub use_key: bool,
}
pub const GUNS: [(&str, i32, f32, f32, f32); 4] = [
    ("Vesper carbine", 24, 0.135, 33., 1.45),
    ("Finch sidearm", 12, 0.24, 48., 0.9),
    ("Meridian SR", 5, 0.95, 128., 2.15),
    ("Night knife", 0, 0.42, 95., 0.),
];
pub const SWING_DURATION: f32 = 0.38;
pub const CONTACT_TIME: f32 = 0.125;
pub const GUN_COUNT: usize = GUNS.len();
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Desk,
    Select,
    Brief,
    Live,
    Pause,
    Settings,
    Down,
    Report,
    End,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Cue {
    Shot,
    Heavy,
    Return,
    Hit,
    Load,
    Key,
    Step,
    Hurt,
    Slash,
    Bolt,
}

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
    pub mags: [i32; 4],
    pub cool: f32,
    pub bolt: f32,
    trigger_held: bool,
    pub loading: f32,
    pub kits: u8,
    pub healing: f32,
    pub recoil: f32,
    pub impact: f32,
    pub hurt: f32,
    pub quiet: f32,
    pub guards: Vec<Guard>,
    pub timer: f32,
    pub uplink: f32,
    pub hold: f32,
    pub note: f32,
    pub kills: u32,
    pub cues: Vec<Cue>,
    pub save: bool,
    pub trace: Option<(Vec3, Vec3, f32)>,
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
    pub heat: f32,
    pub shot_n: u32,
    pub shots: u32,
    pub hits: u32,
    pub score: u32,
    pub grade: char,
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
            mags: [GUNS[0].1, GUNS[1].1, GUNS[2].1, 0],
            cool: 0.,
            bolt: 0.,
            trigger_held: false,
            loading: 0.,
            kits: 2,
            healing: 0.,
            recoil: 0.,
            impact: 0.,
            hurt: 0.,
            quiet: 0.,
            guards: Vec::new(),
            timer: 0.,
            uplink: 0.,
            hold: 0.,
            note: 0.,
            kills: 0,
            cues: Vec::new(),
            save: false,
            trace: None,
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
            heat: 0.,
            shot_n: 0,
            shots: 0,
            hits: 0,
            score: 0,
            grade: '-',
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
            for &(x, z) in [(-15.5, -49.5), (15.5, -8.0), (0.5, -39.5), (-14.5, -19.0)]
                .iter()
                .take(extra as usize)
            {
                spots.push(vec3(x, 0., z));
            }
        } else if extra < 0 && spots.len() > 2 {
            spots.pop();
        }
        for p in spots {
            g.deploy(p);
        }
        g
    }
    pub fn rand(&mut self) -> f32 {
        self.rng = self.rng.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.rng >> 8) as f32 / 16777216.
    }
    fn deploy(&mut self, origin: Vec3) {
        let cap = (self.site.guards.len() as i32 + DIFFICULTY[self.difficulty as usize].3)
            .clamp(3, 10) as usize;
        if self.guards.iter().filter(|e| e.hp > 0.).count() >= cap {
            return;
        }
        let open = |p: Vec3| {
            p.x.abs() < 18.
                && p.z > -53.
                && p.z < 7.
                && self.site.blocks.iter().all(|b| !b.hit(p, 0.48))
                && self.guards.iter().all(|g| g.p.distance_squared(p) > 1.)
        };
        let Some(p) = (0..=8)
            .flat_map(|ring| {
                (-ring..=ring).flat_map(move |dx: i32| {
                    (-ring..=ring)
                        .filter(move |dz| dx.abs().max(dz.abs()) == ring)
                        .map(move |dz| origin + vec3(dx as f32, 0., dz as f32))
                })
            })
            .find(|&p| open(p))
        else {
            return;
        };
        let i = self.guards.len();
        let yaw = std::f32::consts::PI;
        let hp_mult = DIFFICULTY[self.difficulty as usize].2;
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
            hit_head: false,
            dead_t: 0.,
            death: ((i as u32 * 7 + self.op as u32 * 3 + self.stage as u32) % 3) as u8,
            look: Vec2::ZERO,
            turn: 0.,
            bark: 0.,
            idle_seed: i as f32 * 1.73 + 0.4,
        });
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
        let base = 70. + self.sprint_f * 4. + self.slide_f * 5. - self.aim * 24.;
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
    pub fn objective(&self) -> &'static str {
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
    if parts.len() > 170 {
        parts.remove(0);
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
    let eject = eye + dir * 0.3 + side * 0.12 - Vec3::Y * 0.09;
    let cr: [f32; 4] = std::array::from_fn(|_| g.rand());
    pfx(
        g,
        eject,
        side * (1.2 + cr[0] * 0.6) + Vec3::Y * (1.4 + cr[1] * 0.5) - dir * 0.4,
        1.1,
        0.022,
        ink(0xd9b25e),
        2,
        cr[2] * 3.,
        14. + cr[3] * 10.,
    );
}

pub fn tick(g: &mut Game, c: &Controls) {
    let dt = c.dt.clamp(0., 0.05);
    let previous_swing = g.melee_t;
    let pressed = c.fire && !g.trigger_held;
    g.trigger_held = c.fire;
    let previous_bolt = g.bolt;
    g.timer += dt;
    g.quiet += dt;
    for t in [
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
    ] {
        *t = (*t - dt).max(0.);
    }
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
    if let Some((_, _, ref mut t)) = g.trace {
        *t -= dt;
        if *t <= 0. {
            g.trace = None;
        }
    }
    if g.quiet > 5. {
        g.hp = (g.hp + dt * 9.).min(100.);
    }
    if previous_bolt > 0.48 && g.bolt <= 0.48 {
        g.cues.push(Cue::Bolt);
    }
    let can_aim =
        g.loading <= 0. && g.healing <= 0. && g.switch_t <= 0. && !(0.08..0.54).contains(&g.bolt);
    let response = if g.gun == 2 { 10. } else { 14. };
    g.aim += ((c.aim && can_aim) as u8 as f32 - g.aim) * (dt * response).min(1.);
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
    let support = motion::support(&g.site.blocks, g.p, RADIUS);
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
    } else if c.aim {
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
        g.vy = 5.0;
        g.jump_buf = 0.;
        g.coyote = 0.;
        g.grounded = false;
        if g.slide > 0. {
            g.vel += g.slide_dir * 1.5;
            g.slide = 0.;
        }
        g.land = 0.;
    } else if !grounded {
        let grav = if g.vy > 0. && !c.jump_held { 25. } else { 15. };
        g.vy -= dt * grav;
    }
    if !grounded || g.vy > 0. {
        g.p.y += g.vy * dt;
    }
    let floor = motion::support(
        &g.site.blocks,
        vec3(g.p.x, before.y.max(g.p.y), g.p.z),
        RADIUS,
    );
    if g.p.y <= floor && g.vy <= 0. {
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
            g.loading = 0.;
            g.cool = 0.22;
            g.aim = 0.;
            g.bolt = 0.;
            g.switch_t = 0.26;
            g.melee_t = 0.;
        }
    }
    let (_, cap, rate, power, reload) = GUNS[g.gun];
    if c.heal && g.hp < 99.9 && g.kits > 0 && g.loading == 0. && g.healing == 0. {
        g.kits -= 1;
        g.healing = 1.2;
        g.cues.push(Cue::Load);
    }
    if g.healing > 0. {
        g.healing = (g.healing - dt).max(0.);
        if g.healing == 0. {
            g.hp = (g.hp + 55.).min(100.);
            g.cues.push(Cue::Key);
        }
    } else if g.gun == 3 {
        // Knife melee sweep.
        if c.fire && g.cool <= 0. && g.switch_t <= 0. && g.healing == 0. {
            g.cool = rate;
            g.melee_t = SWING_DURATION;
            g.melee_side = -g.melee_side;
            g.cues.push(Cue::Slash);
        }
        let contact = SWING_DURATION - CONTACT_TIME;
        if previous_swing > contact && g.melee_t <= contact && g.melee_t > 0. {
            let eye = g.cam_pos();
            let dir = g.view_dir();
            let mut best: Option<(usize, f32)> = None;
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
                if dist > 2.0
                    || alignment < 0.7
                    || obstruction(&g.site.blocks, eye, target).is_some()
                {
                    continue;
                }
                let score = dist + 3. * (1. - alignment);
                if best.is_none_or(|(_, d)| score < d) {
                    best = Some((i, score));
                }
            }
            if let Some((i, _)) = best {
                let rr: [f32; 6] = std::array::from_fn(|_| g.rand());
                let e = &mut g.guards[i];
                e.hp -= power;
                e.hit_t = 0.4;
                e.hit_dir = dir;
                e.hit_head = false;
                e.kick = 0.6;
                e.vel += vec3(dir.x, 0., dir.z).normalize_or_zero() * 2.6;
                e.alert = 6.;
                e.last = g.p;
                e.bark = 0.8;
                g.impact = 0.26;
                g.hits += 1;
                g.cues.push(Cue::Hit);
                if e.hp <= 0. {
                    g.kills += 1;
                }
                let hp = e.p + Vec3::Y * (1.0 + rr[0] * 0.35);
                for k in 0..5 {
                    let a = rr[k % 6] * std::f32::consts::TAU;
                    let sp = 1.0 + rr[(k + 1) % 6] * 1.6;
                    pfx_to(
                        &mut g.particles,
                        hp,
                        vec3(a.cos() * sp, 0.4 + rr[2] * 1.2, a.sin() * sp) + dir * 1.2,
                        0.3,
                        0.05,
                        with_alpha(ink(0xffd27a), 0.9),
                        0,
                        0.,
                        0.,
                    );
                }
            } else if let Some(at) = obstruction(&g.site.blocks, eye, eye + dir * 1.6) {
                g.cues.push(Cue::Step);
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
    } else if g.loading > 0. {
        g.loading -= dt;
        if g.loading <= 0. {
            g.mags[g.gun] = cap;
            g.loading = 0.;
        }
    } else if g.bolt > 0. {
        // Finish extracting and chambering before accepting another round.
    } else if (c.reload || c.fire && g.mags[g.gun] == 0) && g.mags[g.gun] < cap {
        g.loading = reload;
        g.cues.push(Cue::Load);
    } else if (if g.gun == 2 { pressed } else { c.fire }) && g.cool <= 0. && g.switch_t <= 0. {
        if g.gun == 2 {
            g.bolt = 0.68;
        }
        g.mags[g.gun] -= 1;
        g.cool = rate;
        g.recoil = 0.11;
        g.flash = 0.065;
        g.heat = (g.heat + 1.).min(7.);
        g.shots += 1;
        let kick = if g.gun == 2 {
            2.4
        } else if g.gun == 1 {
            1.3
        } else {
            1.0
        };
        g.kick_p.impulse((13. + g.heat * 2.1 + g.aim * -3.) * kick);
        let alt = if g.shot_n.is_multiple_of(2) { 1. } else { -1. };
        let side_kick = alt * (2.6 + g.heat * 0.7) * (0.6 + g.rand() * 0.7) * kick;
        g.kick_y.impulse(side_kick);
        g.shot_n = g.shot_n.wrapping_add(1);
        g.cues.push(if g.gun == 2 { Cue::Heavy } else { Cue::Shot });
        let eye = g.cam_pos();
        let base_dir = g.view_dir();
        // Bloom: hip-fire while moving and sustained fire open the cone.
        let planar = vec2(g.vel.x, g.vel.z).length();
        let spread = ((0.0012 + planar * 0.0009 + g.heat * 0.0022) * (1. - g.aim * 0.75)
            + if g.grounded { 0. } else { 0.0035 })
            * if g.gun == 2 {
                let stability = g.scope() * (1. - planar / 3.).clamp(0., 1.);
                2.6 - 2.55 * stability
            } else {
                1.
            };
        let dir =
            (base_dir + side * ((g.rand() - 0.5) * spread) + Vec3::Y * ((g.rand() - 0.5) * spread))
                .normalize();
        let mut nearest = ray_wall(&g.site.blocks, eye, dir);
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
        if g.gun != 2 {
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
            let col = ink(0xd9c9a8);
            for k in 0..4 {
                let a = rr[k] * std::f32::consts::TAU;
                let h = rr[k + 4];
                pfx_to(
                    &mut g.particles,
                    hit_p,
                    vec3(a.cos() * 1.2, 0.5 + h, a.sin() * 1.2),
                    0.4,
                    0.07,
                    with_alpha(col, 0.5),
                    1,
                    0.,
                    0.,
                );
            }
            if e.hp <= 0. {
                g.kills += 1;
            }
        } else if nearest < 80. {
            let hit_p = impact;
            let col = ink(0xffd27a);
            for _ in 0..5 {
                let a = g.rand() * std::f32::consts::TAU;
                let sp = 1.2 + g.rand() * 2.4;
                let h = g.rand();
                pfx(
                    g,
                    hit_p,
                    vec3(a.cos() * sp, 0.6 + h * 1.6, a.sin() * sp),
                    0.28,
                    0.04,
                    with_alpha(col, 0.95),
                    0,
                    0.,
                    0.,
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
        g.trace = Some((muzzle, impact, 0.075));
    }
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
        let spots: Vec<(Vec3, bool)> = guards.iter().map(|g| (g.p, g.hp > 0.)).collect();
        for (i, e) in guards.iter_mut().enumerate() {
            if e.hp <= 0. {
                e.dead_t += dt;
                e.fallen = (e.fallen + dt * 3.2).min(1.);
                e.flash = (e.flash - dt).max(0.);
                e.kick = (e.kick - dt * 4.).max(0.);
                let d = e.vel * dt;
                motion::travel(blocks, &mut e.p, vec3(d.x, 0., d.z));
                e.vel *= (1. - dt * 6.).max(0.);
                e.speed = 0.;
                continue;
            }
            e.flash = (e.flash - dt).max(0.);
            e.kick = (e.kick - dt * 5.5).max(0.);
            e.hit_t = (e.hit_t - dt).max(0.);
            e.bark = (e.bark - dt).max(0.);
            e.cd -= dt;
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
                let l = vec2(d.x, d.z).length();
                if l < 1.0 && l > 0.001 {
                    push += vec3(d.x, 0., d.z) / l * (1.0 - l);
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
            e.phase += actual * dt * 3.4;
            e.stride
                .update(e.p, e.yaw, (e.p - before) / dt.max(0.001), dt);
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
                e.kick = 1.;
                let pace = if difficulty == 2 { 0.78 } else { 1. };
                e.cd = ((1.5 + (i as f32 + t).sin().abs() * 0.9 - op * 0.16) * pace).max(0.55);
                cues.push(Cue::Return);
                let evasion = if fast_evade(c) { 0.58 } else { 1. };
                let accuracy = (0.91 - dist * 0.014 + difficulty as f32 * 0.035).clamp(0.35, 0.96);
                if next_rand() < accuracy * e.aim * evasion {
                    g.hp -= ((9. + op * 1.3) - dist * 0.17).max(1.5) * dmg_mult;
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
    // Fallen guards sink away three seconds after going down.
    g.guards.retain(|e| e.hp > 0. || e.dead_t < 3.0);
    crate::fx::step(&mut g.particles, dt);
    if g.hp <= 0. {
        g.mode = Mode::Down;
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
            g.deploy(vec3(6., 0., -41.));
            g.deploy(vec3(-5., 0., -38.));
        } else {
            checkpoint(g);
        }
    }
}
fn fast_evade(c: &Controls) -> bool {
    (c.sprint && c.walk.y > 0.) || c.duck
}
fn checkpoint(g: &mut Game) {
    g.stage = 1;
    g.kits = 2;
    g.save = true;
    g.note = 5.;
    g.hp = 100.;
    g.mags = [GUNS[0].1, GUNS[1].1, GUNS[2].1, 0];
    g.deploy(vec3(7., 0., -28.));
}
