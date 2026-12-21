use crate::{geometry::*, sim::*};
use macroquad::prelude::*;
fn weapon(b: &mut Batch, p: Vec3, id: usize) {
    let metal = 0x34404a;
    let trim = 0x839098;
    let body = if id == 2 { 0x756b56 } else { 0x48535a };
    let l = [0.49, 0.22, 0.61][id];
    let at = |x, y, z| p + vec3(x, y, z);
    let bevel = &[(0., 0.74), (0.035, 1.), (0.94, 1.), (1., 0.84)];
    b.shell(
        at(0., 0., l * 0.41),
        at(0., 0., -l * 0.32),
        vec2(0.054, 0.062),
        bevel,
        8,
        body,
    );
    b.shell(
        at(0., 0.015, -l * 0.28),
        at(0., 0.015, -l * 0.83),
        vec2(0.022, 0.022),
        bevel,
        12,
        metal,
    );
    b.shell(
        at(0., 0.015, -l * 0.78),
        at(0., 0.015, -l * 0.88),
        vec2(0.034, 0.034),
        bevel,
        12,
        trim,
    );
    b.soft(
        at(0., -0.03, l * 0.23),
        at(0., -0.187, l * 0.31),
        vec2(0.047, 0.054),
        0x333d3e,
    );
    b.beam(
        at(0., -0.044, l * 0.03),
        at(0., -0.104, l * 0.09),
        0.015,
        0.017,
        metal,
    );
    b.beam(
        at(0., -0.104, l * 0.09),
        at(0., -0.105, l * 0.24),
        0.015,
        0.017,
        metal,
    );
    if id == 1 {
        b.shell(
            at(0., 0.04, l * 0.43),
            at(0., 0.04, -l * 0.73),
            vec2(0.048, 0.04),
            bevel,
            8,
            0x68717a,
        );
        for i in 0..5 {
            b.brick(
                at(0., 0.04, l * 0.17 + 0.009 * i as f32),
                vec3(0.095, 0.043, 0.003),
                metal,
            );
        }
    } else {
        b.shell(
            at(0., 0., l * 0.39),
            at(0., -0.03, l * 0.82),
            vec2(0.042, 0.055),
            &[(0., 0.8), (0.2, 0.73), (0.47, 0.9), (0.94, 1.4), (1., 1.22)],
            8,
            0x404a48,
        );
        b.shell(
            at(0., 0.01, -l * 0.12),
            at(0., 0.014, -l * 0.64),
            vec2(0.056, 0.056),
            bevel,
            10,
            if id == 2 { 0x88755b } else { 0x526265 },
        );
        for j in 0..7 {
            let z = -l * 0.17 - j as f32 * 0.027;
            b.brick(at(0., 0.069, z), vec3(0.065, 0.014, 0.014), metal);
            for side in [-1., 1.] {
                b.brick(
                    at(side * 0.052, 0.01, z),
                    vec3(0.008, 0.015, 0.018),
                    0x202c30,
                );
            }
        }
        b.brick(at(-0.049, 0.01, 0.047), vec3(0.012, 0.023, 0.091), 0x202b2e);
        b.brick(at(-0.057, 0.01, 0.080), vec3(0.017, 0.02, 0.025), trim);
        if id == 2 {
            b.shell(
                at(0., 0.114, l * 0.31),
                at(0., 0.114, -l * 0.18),
                vec2(0.042, 0.042),
                &[
                    (0., 1.15),
                    (0.08, 1.18),
                    (0.21, 0.7),
                    (0.73, 0.7),
                    (0.91, 1.2),
                    (1., 1.2),
                ],
                14,
                metal,
            );
            b.brick(at(0., 0.082, 0.), vec3(0.035, 0.048, 0.112), metal);
        } else {
            for side in [-1., 1.] {
                b.beam(
                    at(side * 0.033, 0.067, l * 0.14),
                    at(side * 0.028, 0.121, l * 0.13),
                    0.011,
                    0.022,
                    metal,
                );
            }
            b.brick(at(0., 0.121, l * 0.13), vec3(0.063, 0.01, 0.022), trim);
        }
    }
    b.brick(at(0., 0.069, -l * 0.57), vec3(0.012, 0.05, 0.019), 0x81998c);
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
    b.shell(
        vec3(0., 0.88, 0.),
        vec3(0., 0.95, 0.),
        vec2(0.235, 0.163),
        &[(0., 0.96), (0.14, 1.), (0.85, 1.), (1., 0.94)],
        14,
        0x303b37,
    );
    b.brick(vec3(0., 0.921, -0.157), vec3(0.057, 0.043, 0.018), 0xadb29c);
    b.brick(
        vec3(-0.094, 1.33, -0.184),
        vec3(0.092, 0.041, 0.014),
        0xb9a88a,
    );
    b.soft(
        vec3(0.153, 1.21, -0.16),
        vec3(0.153, 1.34, -0.16),
        vec2(0.039, 0.032),
        0x273b3c,
    );
    b.beam(
        vec3(0.16, 1.30, -0.15),
        vec3(0.16, 1.44, -0.13),
        0.01,
        0.01,
        0x414f46,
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
    let mut shadow = Batch::new();
    shadow.drum(
        e.p + vec3(0.18, 0.015, 0.09),
        vec2(0.51 + e.fallen * 0.2, 0.28 + e.fallen * 0.42),
        0.002,
        1.,
        14,
        0x535e5a,
    );
    shadow.draw();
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
            foot - vec3(0., 0.057, 0.19),
            vec2(0.094, 0.116),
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
        + side * ((1. - g.aim) * 0.207 + sway)
        + up * (-0.185 + g.aim * 0.084 - reload * 0.085 - (g.healing * 2.6).sin().max(0.) * 0.22)
        + d * (0.70 - rec * 0.047);
    let matrix = Mat4::from_cols(
        side.extend(0.),
        up.extend(0.),
        (-d).extend(0.),
        origin.extend(1.),
    ) * Mat4::from_rotation_z(reload * 0.64)
        * Mat4::from_rotation_x(rec * 0.075);
    let mut b = Batch::new();
    thread_local! {static GEAR:[Batch;3]=std::array::from_fn(|id|{let mut b=Batch::new();weapon(&mut b,Vec3::ZERO,id);b});}
    transformed(matrix, || GEAR.with(|parts| parts[g.gun].draw()));
    if g.gun != 1 {
        let mag = vec3(
            -reload * 0.045,
            -0.052 - reload * 0.16,
            -0.031 + reload * 0.085,
        );
        b.shell(
            mag,
            mag + vec3(0., -0.128, 0.029),
            vec2(0.041, 0.058),
            &[(0., 1.), (0.82, 0.93), (0.89, 1.03), (1., 1.)],
            8,
            0x414c48,
        );
    }
    for (s, z) in [(1., 0.10), (-1., -0.14)] {
        let hand = vec3(
            0.045 * s,
            -0.082 - if s < 0. { reload * 0.16 } else { 0. },
            z + if s < 0. { reload * 0.14 } else { 0. },
        );
        let wrist = hand + vec3(s * 0.07, -0.034, 0.10);
        b.soft(
            wrist + vec3(s * 0.14, -0.15, 0.31),
            wrist,
            vec2(0.077, 0.072),
            0x30415c,
        );
        b.shell(
            wrist + vec3(s * 0.015, 0., 0.032),
            wrist,
            vec2(0.053, 0.049),
            &[(0., 1.), (1., 0.97)],
            10,
            0xdbd6c6,
        );
        b.soft(wrist, hand, vec2(0.049, 0.041), 0xc7b99f);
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
