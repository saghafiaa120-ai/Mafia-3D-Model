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
fn torso() -> Batch {
    let mut b = Batch::new();
    let cloth = 0x65736c;
    let plate = 0x3f4d4b;
    b.shell(
        vec3(0., 0.78, 0.),
        vec3(0., 1.49, 0.),
        vec2(0.245, 0.158),
        &[
            (0., 0.67),
            (0.14, 1.),
            (0.44, 0.9),
            (0.82, 1.12),
            (0.93, 0.98),
            (1., 0.46),
        ],
        14,
        cloth,
    );
    b.shell(
        vec3(0., 0.91, 0.),
        vec3(0., 1.45, -0.012),
        vec2(0.237, 0.17),
        &[(0., 0.8), (0.1, 1.), (0.74, 1.14), (0.96, 0.94), (1., 0.66)],
        12,
        plate,
    );
    for side in [-1., 1.] {
        b.beam(
            vec3(side * 0.145, 1.45, 0.),
            vec3(side * 0.15, 1.28, -0.154),
            0.055,
            0.036,
            0x93947b,
        );
        let shoulder = vec3(side * 0.255, 1.39, 0.);
        let elbow = vec3(side * 0.325, 1.10, -0.08);
        let hand = vec3(0.085, 1.255, if side < 0. { -0.47 } else { -0.24 });
        b.soft(shoulder + Vec3::Y * 0.054, elbow, vec2(0.105, 0.11), cloth);
        b.soft(elbow, hand, vec2(0.077, 0.083), cloth);
        b.soft(
            hand + Vec3::Z * 0.055,
            hand - Vec3::Z * 0.076,
            vec2(0.06, 0.055),
            0x343e38,
        );
        b.brick(
            shoulder + vec3(side * 0.095, -0.065, -0.005),
            vec3(0.012, 0.073, 0.093),
            0xc59162,
        );
    }
    for i in -1..2 {
        let x = i as f32 * 0.125;
        b.soft(
            vec3(x, 0.998, -0.158),
            vec3(x, 1.18, -0.158),
            vec2(0.065, 0.052),
            0x7d826a,
        );
        b.brick(vec3(x, 1.13, -0.212), vec3(0.095, 0.022, 0.012), 0x484e42);
    }
    for i in 0..3 {
        b.brick(
            vec3(0., 1.215 + i as f32 * 0.032, -0.19),
            vec3(0.25, 0.013, 0.018),
            0x667065,
        );
    }
    b.soft(
        vec3(0., 1.42, -0.015),
        vec3(0., 1.77, -0.035),
        vec2(0.133, 0.133),
        0x605e51,
    );
    b.shell(
        vec3(0., 1.63, -0.02),
        vec3(0., 1.84, -0.02),
        vec2(0.17, 0.17),
        &[
            (0., 0.95),
            (0.09, 1.08),
            (0.28, 1.),
            (0.61, 0.88),
            (0.83, 0.62),
            (1., 0.06),
        ],
        16,
        cloth,
    );
    b.brick(vec3(0., 1.73, -0.175), vec3(0.05, 0.058, 0.025), plate);
    for side in [-1., 1.] {
        b.soft(
            vec3(side * 0.059, 1.593, -0.15),
            vec3(side * 0.059, 1.665, -0.16),
            vec2(0.072, 0.035),
            0x252f30,
        );
        b.soft(
            vec3(side * 0.059, 1.608, -0.18),
            vec3(side * 0.059, 1.65, -0.18),
            vec2(0.054, 0.018),
            0xcc9963,
        );
        b.soft(
            vec3(side * 0.14, 1.535, 0.),
            vec3(side * 0.142, 1.651, 0.),
            vec2(0.028, 0.05),
            plate,
        );
    }
    b.soft(
        vec3(0., 1.46, -0.08),
        vec3(0., 1.595, -0.119),
        vec2(0.117, 0.08),
        0x414a43,
    );
    weapon(&mut b, vec3(0.085, 1.31, -0.35), 0);
    b
}
pub fn guard(e: &Guard, time: f32) {
    let pose = e.fallen;
    let root = Mat4::from_translation(e.p + Vec3::Y * (0.012 + pose * 0.13))
        * Mat4::from_rotation_y(-e.yaw)
        * Mat4::from_rotation_x(pose * 1.48);
    let mut b = Batch::new();
    let cloth = 0x65736c;
    let plate = 0x3f4d4b;
    let hip = 0.88 + e.phase.sin().abs() * 0.023;
    let breath = (time * 2.7 + e.phase).sin() * 0.009 * (1. - pose);
    for side in [-1., 1.] {
        let stride = (e.phase + side * 1.57).sin();
        let foot = vec3(side * 0.126, 0.12 + 0.045 * stride.max(0.), stride * 0.19);
        let knee = vec3(side * 0.14, 0.49, foot.z * 0.5 - 0.045);
        b.soft(
            vec3(side * 0.115, hip + 0.04, 0.),
            knee,
            vec2(0.122, 0.141),
            cloth,
        );
        b.soft(knee + Vec3::Y * 0.04, foot, vec2(0.089, 0.10), 0x526159);
        b.soft(
            knee + vec3(0., -0.08, -0.081),
            knee + vec3(0., 0.082, -0.08),
            vec2(0.084, 0.047),
            plate,
        );
        b.soft(
            foot + Vec3::Z * 0.087,
            foot - vec3(0., 0.033, 0.19),
            vec2(0.094, 0.088),
            0x373c39,
        );
    }
    thread_local! {static TORSO:Batch=torso();}
    transformed(
        root * Mat4::from_translation(Vec3::Y * (hip - 0.88 + breath)),
        || TORSO.with(Batch::draw),
    );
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
