use crate::{geometry::Batch, sim::Game};
use macroquad::prelude::*;
pub fn structures(id: usize, b: &mut Batch) {
    if id == 1 {
        let foot = vec3(-11., 0., -58.);
        for i in 0..7 {
            let z = foot.z - i as f32 * 1.6;
            let x = foot.x + i as f32 * 3.6;
            b.beam(vec3(x, 0., z), vec3(x, 2., z), 0.17, 0.17, 0x646963);
            b.obox(
                vec3(x, 2.1, z),
                vec3(3.2, 0.13, 2.4),
                Quat::from_rotation_x(-0.45),
                0x46647a,
            );
            for j in -2..=2 {
                b.obox(
                    vec3(x + j as f32 * 0.56, 2.19, z),
                    vec3(0.021, 0.025, 2.4),
                    Quat::from_rotation_x(-0.45),
                    0xaebbb3,
                );
            }
        }
    } else {
        b.brick(
            vec3(34., 0.035, -22.),
            vec3(30., 0.04, 65.),
            if id == 0 { 0x547b81 } else { 0x3c6170 },
        );
        for j in 0..61 {
            let z = 6. - j as f32 * 0.97;
            let x = 22. + (j as f32 * 1.84).sin().abs() * 21.;
            b.brick(
                vec3(x, 0.067, z),
                vec3(0.16 + (j as f32).sin().abs() * 1.7, 0.012, 0.045),
                0x789399,
            );
        }
        if id == 2 {
            for z in [-22., -13.] {
                b.brick(vec3(25., 4., z), vec3(2.6, 8., 2.8), 0x869094);
                b.brick(vec3(41., 4., z), vec3(2.6, 8., 2.8), 0x869094);
                b.beam(vec3(25., 7.65, z), vec3(41., 7.65, z), 0.45, 0.5, 0xa88e68);
            }
        }
    }
}
fn ferry() -> Batch {
    let mut b = Batch::new();
    b.shell(
        vec3(0., 0.54, 5.9),
        vec3(0., 0.54, -6.8),
        vec2(2.05, 0.99),
        &[
            (0., 0.63),
            (0.06, 0.88),
            (0.34, 1.),
            (0.68, 1.),
            (0.9, 0.73),
            (1., 0.03),
        ],
        12,
        0x334a54,
    );
    b.brick(vec3(0., 1.16, 0.), vec3(3.55, 0.34, 9.5), 0xab7763);
    b.brick(vec3(0., 2.05, 0.7), vec3(3.05, 1.52, 6.6), 0xdbd6b8);
    b.brick(vec3(0., 2.86, 0.7), vec3(3.48, 0.16, 7.2), 0x657a7a);
    b.brick(vec3(0., 3.31, -0.75), vec3(2.5, 0.84, 2.7), 0xcac7ae);
    b.brick(vec3(0., 3.79, -0.75), vec3(2.83, 0.13, 3.), 0x4c646a);
    b.brick(vec3(0., 3.39, -2.12), vec3(2.04, 0.42, 0.04), 0x3f606d);
    for side in [-1., 1.] {
        for j in 0..6 {
            b.brick(
                vec3(side * 1.534, 2.25, -1.89 + j as f32 * 1.00),
                vec3(0.04, 0.62, 0.72),
                0x556e75,
            );
        }
    }
    b.beam(vec3(0., 3.78, 0.), vec3(0., 5.4, 0.), 0.07, 0.07, 0x7d8171);
    b.brick(vec3(0., 5.31, 0.), vec3(0.68, 0.1, 0.08), 0xd6ac6c);
    b
}
pub fn traffic(g: &Game) {
    if g.op == 1 {
        return;
    }
    let z = if g.op == 2 && g.stage == 1 {
        3. - (g.timer % 55.) * 0.68
    } else {
        -29.
    };
    thread_local! {static BOAT:Batch=ferry();}
    crate::geometry::transformed(
        Mat4::from_translation(vec3(30., 0.08 + (g.timer * 0.7).sin() * 0.03, z)),
        || BOAT.with(Batch::draw),
    );
}
