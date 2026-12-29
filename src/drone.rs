//! A player-controlled escort with a free-turning camera and burst fire.
use crate::{
    campaign::{obstruction, Block},
    geometry::*,
    sim::{Cue, Game},
};
use macroquad::prelude::*;

const RANGE: f32 = 24.;
const BURST_PAUSE: f32 = 1.62;
const DAMAGE: f32 = 13.;

#[derive(Default)]
pub struct Escort {
    pub active: bool,
    pub locked: bool,
    pub p: Vec3,
    aim: Vec3,
    yaw: f32,
    bank: f32,
    delay: f32,
    burst: u8,
    flash: f32,
    stuck: f32,
}
impl Escort {
    fn turret(&self) -> Vec3 {
        self.p - Vec3::Y * 0.115
    }
    pub fn muzzle(&self) -> Vec3 {
        self.turret() + self.aim * 0.245
    }
}

// Sweep a clearance volume for the rotor guards, including at the ends
// of fast camera turns. Prefer climbing to clipping through cover.
fn fly(blocks: &[Block], p: Vec3, goal: Vec3) -> Vec3 {
    let d = goal - p;
    let t = blocks
        .iter()
        .map(|b| {
            Block {
                size: b.size + vec3(0.94, 0.46, 0.94),
                ..*b
            }
            .ray(p, d)
        })
        .fold(1., f32::min);
    if t < 1. {
        p + d * (t - 0.01 / d.length().max(0.01)).max(0.)
    } else {
        goal
    }
}

pub fn update(g: &mut Game, toggle: bool, dt: f32) {
    let eye = g.eye();
    let forward = vec3(g.yaw.sin(), 0., -g.yaw.cos());
    let right = forward.cross(Vec3::Y);
    let blocks = &g.site.blocks;
    let d = &mut g.drone;
    if toggle {
        d.active = !d.active;
        d.locked = false;
        g.cues.push(Cue::Key);
        if d.active {
            d.p = eye + Vec3::Y * 0.5;
            d.aim = forward;
            d.yaw = g.yaw;
            d.burst = 0;
            d.delay = 0.55;
            d.stuck = 0.;
        }
    }
    if !d.active {
        return;
    }
    let anchor = eye + Vec3::Y * (1.02 + 0.085 * (g.timer * 3.4).sin());
    let lateral = right * (1.52 + 0.18 * (g.timer * 1.6).sin());
    let goal = anchor + forward * 2.85 - lateral;
    let mut goal = fly(blocks, anchor, goal);
    if goal.distance_squared(anchor) < 2. {
        goal = fly(blocks, anchor, anchor + forward * 2.5 + lateral);
    }
    let old = d.p;
    let step = (goal - old) * (1. - (-5. * dt).exp());
    d.p = fly(blocks, old, old + step.clamp_length_max(10. * dt));
    if d.p.distance_squared(old) < 0.00001 && goal.distance_squared(old) > 0.6 {
        d.p = fly(blocks, old, old + Vec3::Y * dt * 3.);
    }
    d.stuck = if d.p.distance_squared(eye) > 7. * 7. || d.p.distance_squared(eye) < 0.55 {
        d.stuck + dt
    } else {
        0.
    };
    if d.stuck > 0.65 {
        d.p = anchor;
        d.stuck = 0.;
        d.delay = 0.45;
    }
    d.bank += (step.dot(right) * 0.82 - d.bank) * (dt * 6.).min(1.);
    let turn = g.yaw - d.yaw;
    d.yaw += turn.sin().atan2(turn.cos()) * (dt * 5.).min(1.);
    d.delay = (d.delay - dt).max(0.);
    d.flash = (d.flash - dt).max(0.);
    let start = d.turret();
    let mut target = None;
    let mut best = RANGE * RANGE;
    for (i, e) in g.guards.iter().enumerate() {
        if e.hp <= 0. {
            continue;
        }
        let point = e.p + Vec3::Y * 1.14;
        let dist = point.distance_squared(start);
        if dist < best && dist > 0.25 && obstruction(blocks, start, point).is_none() {
            target = Some((i, point));
            best = dist;
        }
    }
    d.locked = target.is_some();
    let wanted = target.map_or(forward, |(_, point)| (point - start).normalize());
    let angle = d.aim.angle_between(wanted);
    if angle > 0.001 {
        d.aim = Quat::IDENTITY.slerp(
            Quat::from_rotation_arc(d.aim, wanted),
            (9. * dt / angle).min(1.),
        ) * d.aim;
        d.aim = d.aim.normalize_or(wanted);
    }
    let Some((i, point)) = target else {
        d.burst = 0;
        return;
    };
    if d.delay > 0. || d.aim.dot(wanted) < 0.999 || d.stuck > 0. {
        return;
    }
    d.aim = wanted;
    d.flash = 0.075;
    d.burst = (d.burst + 1) % 3;
    d.delay = if d.burst == 0 { BURST_PAUSE } else { 0.14 };
    let muzzle = d.muzzle();
    g.tracers
        .push(crate::fx::Tracer::new(muzzle, point, 0x55ffe0));
    g.cues.push(Cue::Drone);
    let e = &mut g.guards[i];
    e.hp -= DAMAGE;
    e.hit_t = 0.23;
    e.hit_head = false;
    e.hit_dir = wanted;
    e.kick = 0.36;
    e.alert = 6.;
    e.last = g.p;
    if e.hp <= 0. {
        g.kills += 1;
        g.reward_kill();
    }
}

const HUBS: [Vec3; 4] = [
    Vec3::new(-0.267, 0.048, -0.225),
    Vec3::new(0.267, 0.048, -0.225),
    Vec3::new(-0.267, 0.048, 0.225),
    Vec3::new(0.267, 0.048, 0.225),
];
struct Airframe {
    body: Batch,
    rotor: Batch,
    gimbal: Batch,
}
impl Airframe {
    fn build() -> Self {
        let mut b = Batch::new();
        let dark = 0x202c34;
        let armor = 0x94a9ac;
        let trim = 0xe0a143;
        b.ellipsoid(Vec3::ZERO, vec3(0.146, 0.079, 0.204), 12, 6, dark);
        b.shell(
            vec3(0., 0.031, 0.17),
            vec3(0., 0.031, -0.175),
            vec2(0.132, 0.067),
            &[(0., 0.58), (0.14, 0.92), (0.7, 1.), (1., 0.53)],
            10,
            armor,
        );
        b.brick(vec3(0., 0.087, 0.013), vec3(0.101, 0.026, 0.205), 0x445661);
        for i in 0..6 {
            b.brick(
                vec3(0., 0.102, 0.087 - i as f32 * 0.023),
                vec3(0.084, 0.007, 0.011),
                dark,
            );
        }
        for side in [-1., 1.] {
            b.brick(
                vec3(side * 0.092, 0.052, 0.045),
                vec3(0.021, 0.042, 0.203),
                trim,
            );
            b.beam(
                vec3(side * 0.055, 0.04, 0.132),
                vec3(side * 0.086, 0.151, 0.178),
                0.009,
                0.009,
                dark,
            );
            b.brick(
                vec3(side * 0.062, 0., 0.186),
                vec3(0.064, 0.037, 0.025),
                dark,
            );
        }
        for h in HUBS {
            b.beam(vec3(h.x * 0.21, 0., h.z * 0.3), h, 0.05, 0.041, dark);
            b.beam(vec3(h.x * 0.5, 0.04, h.z * 0.5), h, 0.014, 0.013, trim);
            b.drum(h, Vec2::splat(0.046), 0.092, 0.93, 10, dark);
            b.drum(h - Vec3::Y * 0.018, Vec2::splat(0.048), 0.014, 1., 10, trim);
            let ring = |i: usize| {
                let a = i as f32 * std::f32::consts::TAU / 16.;
                h + vec3(a.cos() * 0.177, 0.056, a.sin() * 0.177)
            };
            for i in 0..16 {
                b.beam(
                    ring(i),
                    ring(i + 1),
                    0.012,
                    0.014,
                    if i % 8 < 2 { armor } else { dark },
                );
                if i % 4 == 0 {
                    b.beam(h - Vec3::Y * 0.016, ring(i), 0.01, 0.009, dark);
                }
            }
        }
        b.unlit = true;
        for side in [-1., 1.] {
            b.brick(
                vec3(side * 0.062, 0., 0.201),
                vec3(0.05, 0.017, 0.01),
                0x73ffe1,
            );
        }
        let mut rotor = Batch::new();
        for j in 0..3 {
            let r = Quat::from_rotation_y(j as f32 * std::f32::consts::TAU / 3.);
            rotor.obox(r * Vec3::X * 0.084, vec3(0.159, 0.009, 0.029), r, dark);
            rotor.obox(r * Vec3::X * 0.151, vec3(0.02, 0.01, 0.03), r, trim);
        }
        let mut gimbal = Batch::new();
        gimbal.ellipsoid(Vec3::ZERO, vec3(0.086, 0.079, 0.085), 10, 6, 0x3e5057);
        gimbal.shell(
            Vec3::ZERO,
            Vec3::NEG_Z * 0.245,
            Vec2::splat(0.031),
            &[(0., 1.), (0.63, 0.9), (0.7, 0.65), (1., 0.65)],
            10,
            dark,
        );
        gimbal.unlit = true;
        gimbal.ellipsoid(
            vec3(0.047, 0.012, -0.065),
            Vec3::splat(0.019),
            8,
            4,
            0x6fffdb,
        );
        Self {
            body: b,
            rotor,
            gimbal,
        }
    }
}
thread_local! {static MODEL:Airframe=Airframe::build();}
pub fn portrait(time: f32, active: bool) {
    let d = Escort {
        active: true,
        p: vec3(-0.499, 1.45 + 0.039 * (time * 2.1).sin(), 2.23),
        aim: vec3(-0.26, -0.26, 1.).normalize(),
        yaw: 2.79,
        bank: 0.05 * (1.7 * time).sin(),
        ..Default::default()
    };
    let pivot = Mat4::from_translation(d.p);
    transformed(
        pivot * Mat4::from_scale(Vec3::splat(0.69)) * pivot.inverse(),
        || {
            draw(&d, if active { time } else { 0. }, Vec3::ZERO);
        },
    );
}

pub fn draw(d: &Escort, time: f32, eye: Vec3) {
    if !d.active || d.p.distance_squared(eye) < 0.46 {
        return;
    }
    MODEL.with(|m| {
        let body = Mat4::from_translation(d.p)
            * Mat4::from_rotation_y(-d.yaw)
            * Mat4::from_rotation_z(d.bank.clamp(-0.23, 0.23))
            * Mat4::from_rotation_x(-0.075);
        transformed(body, || m.body.draw());
        for (i, h) in HUBS.iter().enumerate() {
            let spin = if i == 0 || i == 3 { 1. } else { -1. };
            transformed(
                body * Mat4::from_translation(*h + Vec3::Y * 0.064)
                    * Mat4::from_rotation_y(time * spin * 67.),
                || m.rotor.draw(),
            );
        }
        let q = Quat::from_rotation_arc(Vec3::NEG_Z, d.aim);
        transformed(Mat4::from_rotation_translation(q, d.turret()), || {
            m.gimbal.draw()
        });
        if d.flash > 0. {
            draw_sphere(d.muzzle(), 0.053, None, ink(0xa6ffe5));
        }
    });
}
