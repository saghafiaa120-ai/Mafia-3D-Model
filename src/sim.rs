use crate::campaign::*;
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
    pub aim: bool,
    pub fire: bool,
    pub reload: bool,
    pub heal: bool,
    pub switch: Option<usize>,
    pub use_key: bool,
}
pub const GUNS: [(&str, i32, f32, f32, f32); 3] = [
    ("Vesper carbine", 24, 0.135, 33., 1.45),
    ("Finch sidearm", 12, 0.24, 48., 0.9),
    ("Meridian repeater", 8, 0.55, 92., 1.75),
];
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Desk,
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
}
pub struct Guard {
    pub p: Vec3,
    pub home: Vec3,
    pub hp: f32,
    pub phase: f32,
    pub cd: f32,
    pub yaw: f32,
    pub alert: f32,
    pub flash: f32,
    pub fallen: f32,
    pub last: Vec3,
    pub heavy: bool,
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
    pub mags: [i32; 3],
    pub cool: f32,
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
}
impl Game {
    pub fn new(op: usize, stage: u8) -> Self {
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
            mags: GUNS.map(|g| g.1),
            cool: 0.,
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
        };
        let spots = if stage == 0 {
            g.site.guards.clone()
        } else {
            vec![vec3(6., 0., -29.), vec3(-7., 0., -16.)]
        };
        for p in spots {
            g.deploy(p);
        }
        g
    }
    fn deploy(&mut self, mut p: Vec3) {
        while self.site.blocks.iter().any(|b| b.hit(p, 0.4)) {
            p.z += 0.7;
        }
        let i = self.guards.len();
        self.guards.push(Guard {
            p,
            home: p,
            hp: if i % 3 == 2 { 105. } else { 76. },
            phase: i as f32 * 2.3,
            cd: 1.6 + i as f32 * 0.15,
            yaw: 3.14,
            alert: 0.,
            flash: 0.,
            fallen: 0.,
            last: p,
            heavy: i % 3 == 2,
        });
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
fn travel(blocks: &[Block], p: &mut Vec3, d: Vec3) {
    for v in [vec3(d.x, 0., 0.), vec3(0., 0., d.z)] {
        let n = *p + v;
        if !blocks.iter().any(|b| b.hit(n, 0.34) && n.y < b.size.y) {
            *p = n;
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
pub fn update(mut game: ResMut<Game>, input: Res<Controls>) {
    if game.mode == Mode::Live {
        tick(&mut game, &input)
    }
}
pub fn tick(g: &mut Game, c: &Controls) {
    let dt = c.dt.clamp(0., 0.05);
    g.timer += dt;
    g.quiet += dt;
    for t in [
        &mut g.cool,
        &mut g.recoil,
        &mut g.impact,
        &mut g.hurt,
        &mut g.slide,
        &mut g.note,
    ] {
        *t = (*t - dt).max(0.);
    }
    if let Some((_, _, ref mut t)) = g.trace {
        *t -= dt;
        if *t <= 0. {
            g.trace = None;
        }
    }
    if g.quiet > 5. {
        g.hp = (g.hp + dt * 9.).min(100.);
    }
    g.aim += (c.aim as u8 as f32 - g.aim) * (dt * 14.).min(1.);
    g.yaw += c.look.x * (1. - 0.45 * g.aim);
    g.pitch = (g.pitch + c.look.y * (1. - 0.45 * g.aim)).clamp(-1.28, 1.28);
    let forward = vec3(g.yaw.sin(), 0., -g.yaw.cos());
    let side = forward.cross(Vec3::Y);
    if c.slide && c.sprint && c.walk.y > 0. && g.p.y < 0.01 {
        g.slide = 0.62;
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
    let motion = if g.slide > 0. {
        forward
    } else {
        (side * c.walk.x + forward * c.walk.y).normalize_or_zero()
    };
    travel(&g.site.blocks, &mut g.p, motion * speed * dt);
    if c.jump && g.p.y <= 0.001 {
        g.vy = 5.;
    }
    g.vy -= dt * 15.;
    g.p.y = (g.p.y + g.vy * dt).max(0.);
    if g.p.y == 0. {
        g.vy = 0.;
    }
    g.height += ((if g.slide > 0. {
        0.68
    } else if c.duck {
        0.95
    } else {
        1.55
    }) - g.height)
        * (dt * 14.).min(1.);
    g.walk += speed * motion.length() * dt * 2.2;
    if g.walk - g.step > 3.1 && g.p.y < 0.01 {
        g.cues.push(Cue::Step);
        g.step = g.walk;
    }
    if let Some(n) = c.switch {
        if n != g.gun && n < 3 {
            g.gun = n;
            g.loading = 0.;
            g.cool = 0.25;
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
    } else if g.loading > 0. {
        g.loading -= dt;
        if g.loading <= 0. {
            g.mags[g.gun] = cap;
            g.loading = 0.;
        }
    } else if (c.reload || c.fire && g.mags[g.gun] == 0) && g.mags[g.gun] < cap {
        g.loading = reload;
        g.cues.push(Cue::Load);
    } else if c.fire && g.cool <= 0. {
        g.mags[g.gun] -= 1;
        g.cool = rate;
        g.recoil = 0.11;
        g.cues.push(if g.gun == 2 { Cue::Heavy } else { Cue::Shot });
        let eye = g.eye();
        let dir = g.dir();
        let mut nearest = ray_wall(&g.site.blocks, eye, dir);
        let mut target = None;
        for (i, e) in g.guards.iter_mut().enumerate() {
            if e.hp <= 0. {
                continue;
            }
            if e.p.distance(g.p) < 28. {
                e.alert = 6.;
                e.last = g.p;
            }
            for (h, r, m) in [(0.56, 0.36, 1.), (1.13, 0.46, 1.), (1.7, 0.31, 1.9)] {
                if let Some(d) = sphere(eye, dir, e.p + Vec3::Y * h, r) {
                    if d < nearest {
                        nearest = d;
                        target = Some((i, m));
                    }
                }
            }
        }
        if let Some((i, m)) = target {
            let e = &mut g.guards[i];
            e.hp -= power * m;
            g.impact = 0.18;
            g.cues.push(Cue::Hit);
            if e.hp <= 0. {
                g.kills += 1;
            }
        }
        g.trace = Some((
            eye + side * 0.22 + dir * 0.55 - Vec3::Y * 0.16,
            eye + dir * nearest.min(60.),
            0.055,
        ));
    }
    let eye = g.eye();
    for (i, e) in g.guards.iter_mut().enumerate() {
        if e.hp <= 0. {
            e.fallen = (e.fallen + dt * 3.).min(1.);
            continue;
        }
        e.flash = (e.flash - dt).max(0.);
        e.cd -= dt;
        let head = e.p + Vec3::Y * 1.45;
        let diff = eye - head;
        let dist = diff.length();
        let visible = dist < 27. + g.op as f32 * 3.
            && ray_wall(&g.site.blocks, head, diff.normalize_or_zero()) >= dist;
        if visible {
            e.alert = 5.;
            e.last = g.p;
        } else {
            e.alert = (e.alert - dt).max(0.);
        }
        let t = g.timer * 0.65 + i as f32;
        let towards = (e.last - e.p) * vec3(1., 0., 1.);
        let face = towards.normalize_or_zero();
        let desired = if e.alert <= 0. {
            (e.home + vec3(t.sin() * 2.2, 0., t.cos() * 1.1) - e.p).normalize_or_zero()
        } else if !visible || dist > 13. {
            face
        } else {
            vec3(face.z, 0., -face.x) * (t * 1.8).sin() * 0.8
        };
        let before = e.p;
        travel(
            &g.site.blocks,
            &mut e.p,
            desired * dt * if e.alert > 0. { 2.1 } else { 0.9 },
        );
        if desired.length() > 0.6 && before.distance_squared(e.p) < dt * dt * 0.08 {
            travel(
                &g.site.blocks,
                &mut e.p,
                vec3(desired.z, 0., -desired.x) * dt * 1.8 * if i % 2 == 0 { 1. } else { -1. },
            );
        }
        e.phase += before.distance(e.p) * 4.8;
        let f = if e.alert > 0. { face } else { desired };
        if f.length_squared() > 0.01 {
            let wanted = f.x.atan2(-f.z);
            let diff = wanted - e.yaw;
            e.yaw += diff.sin().atan2(diff.cos()) * (dt * 8.).min(1.);
        }
        if visible && e.cd <= 0. {
            e.flash = 0.12;
            e.cd = 1.5 + (i as f32 + t).sin().abs() * 0.9 - g.op as f32 * 0.16;
            g.cues.push(Cue::Return);
            let evasion = if fast || g.slide > 0. { 0.58 } else { 1. };
            g.hp -= ((9. + g.op as f32 * 1.3) - dist * 0.17).max(1.5) * evasion;
            g.quiet = 0.;
            if g.hurt <= 0. {
                g.cues.push(Cue::Hurt);
            }
            g.hurt = 0.34;
        }
    }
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
        } else if g.op == 1 {
            g.uplink = 14.;
            g.deploy(vec3(6., 0., -41.));
            g.deploy(vec3(-5., 0., -38.));
        } else {
            checkpoint(g);
        }
    }
}
fn checkpoint(g: &mut Game) {
    g.stage = 1;
    g.kits = 2;
    g.save = true;
    g.note = 5.;
    g.hp = 100.;
    g.mags = GUNS.map(|x| x.1);
    g.deploy(vec3(7., 0., -28.));
}
