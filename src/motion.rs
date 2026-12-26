use crate::campaign::Block;
use macroquad::prelude::*;

/// Collision radius of a person capsule against the world blocks.
pub const RADIUS: f32 = 0.34;
fn overlaps(b: &Block, p: Vec3, r: f32) -> bool {
    let q = ((p - b.p).abs() - b.size * 0.5).max(Vec3::ZERO);
    q.x * q.x + q.z * q.z < r * r
}

/// Clip each horizontal axis against the rounded footprint of a vertical block.
/// Blocks whose top is at or below the feet are ignored so a person can stand
/// on roofs, crates and catwalks.
pub fn travel(blocks: &[Block], p: &mut Vec3, d: Vec3) {
    for (axis, other) in [(0, 2), (2, 0)] {
        let mut step = d[axis];
        for b in blocks {
            let top = b.p.y + b.size.y * 0.5;
            if b.kind != crate::campaign::PERIMETER && p.y >= top - 0.002 {
                continue;
            }
            let edge = ((p[other] - b.p[other]).abs() - b.size[other] * 0.5).max(0.);
            if edge >= RADIUS {
                continue;
            }
            let ext = b.size[axis] * 0.5 + (RADIUS * RADIUS - edge * edge).sqrt();
            let dist = b.p[axis] - p[axis];
            if step > 0. && dist >= ext - 0.001 {
                step = step.min((dist - ext).max(0.));
            }
            if step < 0. && -dist >= ext - 0.001 {
                step = step.max((dist + ext).min(0.));
            }
        }
        p[axis] += step;
    }
}

/// Highest walkable surface under the footprint that is not above the feet.
/// The yard floor is at y = 0.
pub fn support(blocks: &[Block], p: Vec3, r: f32) -> f32 {
    blocks
        .iter()
        .filter(|b| overlaps(b, p, r))
        .map(|b| b.p.y + b.size.y * 0.5)
        .filter(|&y| y <= p.y + 0.003)
        .fold(0., f32::max)
}

/// Move a velocity toward `wanted` by at most `limit` (acceleration * dt).
pub fn accelerate(v: Vec3, wanted: Vec3, limit: f32) -> Vec3 {
    v + (wanted - v).clamp_length_max(limit)
}

/// Analytic two-bone IK: returns the middle joint position. The limb bends
/// toward the `pole` hint (for example knees toward local forward).
pub fn two_bone_ik(root: Vec3, target: Vec3, l1: f32, l2: f32, pole: Vec3) -> Vec3 {
    let delta = target - root;
    let dist = delta.length();
    let dir = if dist > 0.0001 {
        delta / dist
    } else {
        Vec3::NEG_Z
    };
    let d = dist.clamp((l1 - l2).abs() + 0.001, l1 + l2 - 0.004);
    let along = (l1 * l1 - l2 * l2 + d * d) / (2. * d);
    let height = (l1 * l1 - along * along).max(0.).sqrt();
    let mut bend = pole - dir * pole.dot(dir);
    if bend.length_squared() < 1e-5 {
        bend = Vec3::Y - dir * dir.y;
    }
    let bend = bend.normalize_or_zero();
    root + dir * along + bend * height
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// A critically damped spring used for camera kick, sway and recoil.
#[derive(Clone, Copy, Debug, Default)]
pub struct Spring {
    pub value: f32,
    pub vel: f32,
}

impl Spring {
    pub fn update(&mut self, dt: f32, target: f32, stiffness: f32, damping: f32) {
        let force = (target - self.value) * stiffness - self.vel * damping;
        self.vel += force * dt;
        self.value += self.vel * dt;
    }
    pub fn impulse(&mut self, v: f32) {
        self.vel += v;
    }
    pub fn decay(&mut self, dt: f32, stiffness: f32, damping: f32) {
        self.update(dt, 0., stiffness, damping);
    }
}

/// World-space foot planting state for a walking character. One foot stays
/// rooted while the other swings to its predicted support point, so the motion
/// reads as real weight transfer instead of feet sliding along the ground.
#[derive(Clone, Copy, Debug)]
pub struct Stride {
    pub feet: [Vec3; 2],
    pub active: usize,
    pub from: Vec3,
    pub to: Vec3,
    pub progress: f32,
    pub duration: f32,
    pub lift: f32,
    pub stride_phase: f32,
}

impl Default for Stride {
    fn default() -> Self {
        Self::new(Vec3::ZERO, 0.)
    }
}

impl Stride {
    pub fn rest(p: Vec3, yaw: f32, leg: usize) -> Vec3 {
        let side = if leg == 0 { -1. } else { 1. };
        p + Quat::from_rotation_y(-yaw) * vec3(side * 0.132, 0., side * 0.022)
    }

    pub fn new(p: Vec3, yaw: f32) -> Self {
        Self {
            feet: [Self::rest(p, yaw, 0), Self::rest(p, yaw, 1)],
            active: 0,
            from: p,
            to: p,
            progress: 1.,
            duration: 0.3,
            lift: 0.,
            stride_phase: 0.,
        }
    }

    pub fn reset(&mut self, p: Vec3, yaw: f32) {
        *self = Self::new(p, yaw);
    }

    pub fn leg_lift(&self, leg: usize) -> f32 {
        if self.active == leg && self.progress < 1. {
            self.lift
        } else {
            0.
        }
    }

    /// Foot pitch (radians, positive = toe down) for heel-toe roll.
    pub fn foot_roll(&self, leg: usize) -> f32 {
        if self.active == leg && self.progress < 1. {
            let t = self.progress;
            // Toe pushes off early, heel strikes at the end.
            let push = (1. - t * 2.2).clamp(0., 1.);
            let strike = ((t - 0.72) / 0.28).clamp(0., 1.);
            (push * 0.42 - strike * 0.30) * (self.lift / 0.05).min(1.)
        } else {
            0.
        }
    }

    /// Advance both feet for a body at `p` facing `yaw` with planar velocity `vel`.
    pub fn update(&mut self, p: Vec3, yaw: f32, vel: Vec3, dt: f32) {
        // A single non-finite value would otherwise poison every later pose.
        if !p.is_finite()
            || !yaw.is_finite()
            || !vel.is_finite()
            || !dt.is_finite()
            || self.active > 1
            || !self.progress.is_finite()
            || !self.duration.is_finite()
            || !self.lift.is_finite()
            || !self.stride_phase.is_finite()
            || !self.from.is_finite()
            || !self.to.is_finite()
            || !self.feet[0].is_finite()
            || !self.feet[1].is_finite()
        {
            self.reset(
                if p.is_finite() { p } else { Vec3::ZERO },
                if yaw.is_finite() { yaw } else { 0. },
            );
        }
        let dt = dt.clamp(0., 0.1);
        let planar = vec3(vel.x, 0., vel.z);
        let speed = planar.length();
        let right = vec3(yaw.cos(), 0., yaw.sin());
        let forward = vec3(yaw.sin(), 0., -yaw.cos());
        let side_speed = planar.dot(right);
        // Keep the planted ankle inside the leg's reachable horizontal arc.
        // A strafe needs quicker steps than forward travel to avoid crossing.
        let cadence = (0.36 / (speed + 0.48 * side_speed.abs()).max(0.1)).clamp(0.115, 0.325);
        if self.progress >= 1. {
            let rest = [Self::rest(p, yaw, 0), Self::rest(p, yaw, 1)];
            let errors = [
                self.feet[0].distance(rest[0]),
                self.feet[1].distance(rest[1]),
            ];
            let next = if speed > 0.3 {
                1 - self.active
            } else {
                usize::from(errors[1] > errors[0])
            };
            let threshold = (0.04 + speed * 0.035).clamp(0.045, 0.15);
            if speed < 0.12 && errors.iter().all(|&d| d < threshold) {
                self.lift = 0.;
                return;
            }
            self.active = next;
            self.progress = 0.;
            self.from = self.feet[next];
            self.duration = cadence;
        }
        let leg = self.active;
        let side = if leg == 0 { -1. } else { 1. };
        self.duration = self.duration.min(cadence);
        self.progress = (self.progress + dt / self.duration).min(1.);
        // Aim a little beyond touchdown, re-evaluating the landing during turns.
        let lead = self.duration * (1.46 - self.progress);
        let lateral = (0.132 + side * side_speed * lead).clamp(0.08, 0.285);
        let ahead = (planar.dot(forward) * lead - side * 0.022).clamp(-0.49, 0.49);
        self.to = p + right * (side * lateral) + forward * ahead;
        let t = self.progress;
        let span = self.from.distance(self.to);
        // f32 sin(PI) is slightly negative; clamp the arc before powf so the
        // lift never becomes NaN at the end of a stride.
        let arc = (std::f32::consts::PI * t).sin().max(0.);
        self.lift = arc.powf(0.8) * (0.028 + span * 0.08).min(0.135);
        let swing = self.from.lerp(self.to, smooth(t));
        self.feet[leg] = swing + Vec3::Y * self.lift;
        // A sudden reversal, knockback or blocked step can invalidate an old
        // foot plant. Bound drift in the current facing frame, on both legs.
        for (index, foot) in self.feet.iter_mut().enumerate() {
            let sign = if index == 0 { -1. } else { 1. };
            let delta = *foot - p;
            let x = (delta.dot(right) * sign).clamp(0.078, 0.29);
            let z = delta.dot(forward).clamp(-0.27, 0.27);
            *foot = p
                + right * (x * sign)
                + forward * z
                + Vec3::Y * if leg == index { self.lift } else { 0. };
        }
        self.stride_phase =
            (self.stride_phase + speed * dt * 2.4).rem_euclid(std::f32::consts::TAU);
    }
}
