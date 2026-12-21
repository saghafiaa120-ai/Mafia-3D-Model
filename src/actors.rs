use crate::{geometry::*, sim::*};
use macroquad::prelude::*;
fn weapon(b: &mut Batch, p: Vec3, id: usize) {
    let metal = 0x34404a;
    let trim = 0x839098;
    let body = if id == 2 { 0x756b56 } else { 0x48535a };
    let l = [0.49, 0.22, 0.61][id];
    let at = |x, y, z| p + vec3(x, y, z);
    b.brick(p, vec3(0.10, 0.13, l), body);
    b.brick(at(0., 0.055, 0.), vec3(0.104, 0.04, l * 0.94), trim);
    b.obox(
        at(0., -0.11, l * 0.21),
        vec3(0.084, 0.19, 0.095),
        Quat::from_rotation_x(-0.2),
        0x293338,
    );
    if id != 1 {
        b.brick(at(0., -0.105, -0.01), vec3(0.075, 0.15, 0.11), 0x343d3d);
        b.brick(at(0., 0., l * 0.69), vec3(0.075, 0.09, 0.21), metal);
        for j in 0..6 {
            b.brick(
                at(0., 0.02, -l * 0.14 - 0.024 * j as f32),
                vec3(0.113, 0.115, 0.012),
                0x252f35,
            );
        }
        b.brick(at(0., 0.093, l * 0.17), vec3(0.082, 0.03, 0.069), metal);
        for side in [-1., 1.] {
            b.brick(
                at(side * 0.04, 0.119, l * 0.17),
                vec3(0.012, 0.064, 0.045),
                trim,
            );
        }
        b.brick(at(0., 0.15, l * 0.17), vec3(0.086, 0.012, 0.045), trim);
    }
    b.brick(at(0., 0., -l * 0.57), vec3(0.047, 0.052, l * 0.29), metal);
    b.brick(at(0., 0.083, -l * 0.4), vec3(0.016, 0.055, 0.025), 0xaab7a8);
}
pub fn guard(e: &Guard, time: f32) {
    if e.fallen >= 1. && e.p.length_squared() > 10000. {
        return;
    }
    let pose = e.fallen;
    let root = Mat4::from_translation(e.p + Vec3::Y * (0.012 + pose * 0.13))
        * Mat4::from_rotation_y(-e.yaw)
        * Mat4::from_rotation_x(pose * 1.48);
    let mut b = Batch::new();
    let cloth = if e.heavy { 0x626e64 } else { 0x667682 };
    let plate = 0x34444b;
    let strap = 0x9a8b71;
    let hip = 0.87 + e.phase.sin().abs() * 0.022;
    let breath = (time * 2.7 + e.phase).sin() * 0.012 * (1. - pose);
    for s in [-1., 1.] {
        let foot = vec3(s * 0.15, 0.11, (e.phase + s * 1.57).sin() * 0.19);
        let knee = vec3(s * 0.145, 0.48, foot.z * 0.55 - 0.07);
        b.beam(vec3(s * 0.12, hip, 0.), knee, 0.205, 0.23, cloth);
        b.beam(knee, foot, 0.15, 0.17, 0x49565a);
        b.brick(knee - Vec3::Z * 0.11, vec3(0.155, 0.16, 0.07), plate);
        b.brick(foot - Vec3::Z * 0.055, vec3(0.18, 0.19, 0.32), 0x2d3539);
    }
    b.drum(
        vec3(0., hip - 0.06, 0.),
        vec2(0.24, 0.16),
        0.53,
        1.22,
        8,
        cloth,
    );
    b.brick(
        vec3(0., 1.23 + breath, -0.11),
        vec3(0.43, 0.40, 0.19),
        plate,
    );
    for i in -1..2 {
        b.brick(
            vec3(i as f32 * 0.129, 1.14, -0.223),
            vec3(0.11, 0.14, 0.065),
            strap,
        );
    }
    b.brick(vec3(0., 1.24, 0.17), vec3(0.4, 0.43, 0.19), 0x556059);
    b.drum(
        vec3(0., 1.44 + breath, 0.),
        vec2(0.167, 0.153),
        0.29,
        1.,
        10,
        0x343f44,
    );
    b.drum(
        vec3(0., 1.62 + breath, 0.),
        vec2(0.22, 0.208),
        0.17,
        0.66,
        10,
        cloth,
    );
    b.brick(
        vec3(0., 1.61 + breath, -0.149),
        vec3(0.30, 0.085, 0.05),
        0xbd8660,
    );
    b.brick(
        vec3(0., 1.60 + breath, -0.179),
        vec3(0.22, 0.034, 0.02),
        0xf3b786,
    );
    for s in [-1., 1.] {
        let shoulder = vec3(s * 0.285, 1.38 + breath, 0.);
        let elbow = vec3(s * 0.34, 1.05 + breath, -0.09);
        let hand = vec3(0.10, 1.26 + breath, if s < 0. { -0.46 } else { -0.24 });
        b.beam(shoulder, elbow, 0.19, 0.19, cloth);
        b.brick(shoulder, vec3(0.20, 0.17, 0.23), plate);
        b.beam(elbow, hand, 0.14, 0.15, cloth);
        b.brick(hand, vec3(0.125, 0.12, 0.15), 0x343b3c);
    }
    weapon(&mut b, vec3(0.11, 1.31 + breath, -0.35), 0);
    if e.flash > 0. {
        b.drum(
            vec3(0.11, 1.30, -0.72),
            vec2(0.08, 0.16),
            0.12,
            0.2,
            5,
            0xffcf70,
        );
    }
    transformed(root, || b.draw());
}
pub fn viewmodel(g: &Game) {
    let d = g.dir();
    let side = d.cross(Vec3::Y).normalize();
    let up = side.cross(d);
    let rec = g.recoil / 0.11;
    let reload = (g.loading / GUNS[g.gun].4 * std::f32::consts::PI)
        .sin()
        .max(0.);
    let sway = g.walk.sin() * 0.009 * (1. - g.aim);
    let origin = g.eye()
        + side * ((1. - g.aim) * 0.245 + sway)
        + up * (-0.19 + g.aim * 0.061 - reload * 0.14)
        + d * (0.56 - rec * 0.064);
    let matrix = Mat4::from_cols(
        side.extend(0.),
        up.extend(0.),
        (-d).extend(0.),
        origin.extend(1.),
    ) * Mat4::from_rotation_z(reload * 0.64)
        * Mat4::from_rotation_x(rec * 0.075);
    let mut b = Batch::new();
    weapon(&mut b, Vec3::ZERO, g.gun);
    for (s, z) in [(1., 0.10), (-1., -0.14)] {
        let hand = vec3(0.045 * s, -0.082, z);
        let wrist = hand + vec3(s * 0.07, -0.034, 0.10);
        b.beam(
            wrist + vec3(s * 0.11, -0.13, 0.24),
            wrist,
            0.115,
            0.115,
            0x29364d,
        );
        b.beam(
            wrist,
            wrist + vec3(-s * 0.012, 0., -0.035),
            0.09,
            0.095,
            0xe3ddd0,
        );
        b.beam(wrist, hand, 0.082, 0.083, 0xaf8066);
        for i in 0..4 {
            b.brick(
                hand + vec3(-s * 0.024, 0.018 - i as f32 * 0.014, -0.023),
                vec3(0.069, 0.014, 0.052),
                0xc2997e,
            );
        }
    }
    if rec > 0.63 {
        b.drum(
            vec3(0., -0.014, -[0.37, 0.17, 0.47][g.gun]),
            vec2(0.043, 0.086),
            0.068,
            0.1,
            5,
            0xffcd6c,
        );
    }
    transformed(matrix, || b.draw());
}
