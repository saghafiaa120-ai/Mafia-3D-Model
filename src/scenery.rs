use crate::{campaign::*, geometry::*};
use macroquad::prelude::*;
pub struct Environment {
    pub base: Batch,
    pub signs: Vec<Mesh>,
    pub paving: Mesh,
    pub sky: Mesh,
    pub trim: Batch,
}
fn hash(i: i32) -> f32 {
    let n = (i as u32)
        .wrapping_mul(2654435761)
        .rotate_left(11)
        .wrapping_mul(2246822519);
    (n >> 8) as f32 / 16777215.
}
pub fn build(id: usize, map: &Site) -> Environment {
    let op = &OPS[id];
    let mut b = Batch::new();
    let mut d = Batch::new();
    b.brick(vec3(0., -0.18, -22.), vec3(155., 0.35, 152.), op.ground);
    for z in [-5., -30., -47.] {
        for j in 0..7 {
            d.brick(
                vec3(-2.8 + j as f32, 0.012, z),
                vec3(0.48, 0.015, 2.4),
                0xc0ad83,
            );
        }
    }
    for (i, v) in map.blocks.iter().enumerate() {
        let p = v.p;
        let s = v.size;
        let c = match v.kind {
            0 => [0x866653, 0x566e73, 0x825c52][i % 3],
            1 => op.structure,
            2 => 0x82775c,
            _ => 0x65727a,
        };
        b.brick(p, s, c);
        b.brick(
            p + Vec3::Y * (s.y * 0.5),
            vec3(s.x + 0.12, 0.14, s.z + 0.12),
            if v.kind == 3 { 0x9ca8a7 } else { 0x444e51 },
        );
        match v.kind {
            0 => {
                for side in [-1., 1.] {
                    let face = p.z + side * (s.z * 0.5 + 0.035);
                    for j in 0..(s.x * 2.) as usize {
                        d.brick(
                            vec3(p.x - s.x * 0.5 + j as f32 * 0.5 + 0.17, p.y, face),
                            vec3(0.085, s.y - 0.14, 0.08),
                            c,
                        );
                    }
                    let end = p.x + side * (s.x * 0.5 + 0.045);
                    for j in [-0.28, -0.12, 0.12, 0.28] {
                        d.brick(
                            vec3(end, p.y, p.z + j * s.z),
                            vec3(0.08, s.y - 0.12, 0.07),
                            0x3e4748,
                        );
                    }
                    b.brick(
                        vec3(p.x - s.x * 0.2, p.y + 0.45, face + side * 0.06),
                        vec3(1.05, 0.25, 0.02),
                        0xd2c6aa,
                    );
                }
            }
            1 => {
                for side in [-1., 1.] {
                    let front = p.z + side * (s.z * 0.5 + 0.03);
                    let w = s.x * 0.68;
                    b.brick(vec3(p.x, s.y * 0.7, front), vec3(w, 0.66, 0.1), 0x283e49);
                    for j in 0..4 {
                        d.brick(
                            vec3(
                                p.x - w * 0.5 + w * j as f32 / 3.,
                                s.y * 0.7,
                                front + side * 0.06,
                            ),
                            vec3(0.065, 0.78, 0.06),
                            0xb2aba0,
                        );
                    }
                }
                b.brick(
                    p + Vec3::Y * (s.y * 0.5 + 0.32),
                    vec3(s.x * 0.45, 0.65, s.z * 0.5),
                    0x626e72,
                );
            }
            2 => {
                for x in [-0.4, 0.4] {
                    b.brick(
                        p + Vec3::X * (s.x * x),
                        vec3(0.13, s.y + 0.08, s.z + 0.08),
                        0x363f40,
                    );
                }
                for y in [-0.32, 0.32] {
                    b.brick(
                        p + Vec3::Y * (y * s.y),
                        vec3(s.x + 0.08, 0.1, s.z + 0.09),
                        0xb2a389,
                    );
                }
            }
            _ => {
                for j in 0..(s.x.max(s.z) / 3.2) as usize {
                    let axis = if s.x > s.z { Vec3::X } else { Vec3::Z };
                    let pt = p + axis * (j as f32 * 3.2 - s.x.max(s.z) * 0.5 + 0.4);
                    d.brick(
                        pt,
                        if s.x > s.z {
                            vec3(0.19, s.y + 0.12, s.z + 0.16)
                        } else {
                            vec3(s.x + 0.16, s.y + 0.12, 0.19)
                        },
                        0x89908d,
                    );
                }
            }
        }
    }
    for i in 0..10 {
        let side = if i % 2 == 0 { 1. } else { -1. };
        let x = side * 18.;
        let z = 4. - (i / 2) as f32 * 13.;
        b.beam(vec3(x, 0., z), vec3(x, 6., z), 0.14, 0.14, 0x454e52);
        b.beam(
            vec3(x, 6., z),
            vec3(x - side * 1.8, 6.4, z),
            0.12,
            0.14,
            0x454e52,
        );
        b.brick(
            vec3(x - side * 1.7, 6.32, z),
            vec3(0.73, 0.13, 0.38),
            0xffdb94,
        );
    }
    // An industrial skyline always supplies a landmark behind the objective.
    for i in 0..34 {
        let a = i as f32 * 0.185;
        let p = vec3(a.cos() * 62., 0., a.sin() * 65. - 22.);
        let h = 2. + hash(i) * 9.;
        b.brick(
            p + Vec3::Y * h * 0.5,
            vec3(4. + hash(i + 2) * 7., h, 5.),
            0x677780,
        );
        for j in 0..3 {
            d.brick(
                p + vec3(j as f32 - 1., h * 0.75, 2.53),
                vec3(0.55, 0.35, 0.06),
                0xe0b57c,
            );
        }
    }
    for j in 0..3 {
        let x = -26. + 24. * j as f32;
        let z = -60. + (j % 2) as f32 * 2.;
        match id {
            0 => {
                for side in [-1., 1.] {
                    b.beam(
                        vec3(x + side * 3., 0., z),
                        vec3(x + side, 16., z),
                        0.52,
                        0.62,
                        0xbb8b57,
                    );
                }
                b.beam(
                    vec3(x - 2., 15., z),
                    vec3(x + 13., 18., z),
                    0.42,
                    0.65,
                    0xe5a553,
                );
                b.beam(
                    vec3(x + 1., 19., z),
                    vec3(x + 13., 18., z),
                    0.09,
                    0.09,
                    0x50565c,
                );
                b.brick(vec3(x, 16., z), vec3(3.2, 3.8, 2.4), 0x957753);
                b.beam(
                    vec3(x + 12., 18., z),
                    vec3(x + 12., 8., z),
                    0.06,
                    0.06,
                    0x41494b,
                );
            }
            1 => {
                for side in [-1., 1.] {
                    b.beam(
                        vec3(x + side * 2., 0., z),
                        vec3(x, 17., z),
                        0.22,
                        0.22,
                        0xc0b099,
                    );
                }
                for k in 0..6 {
                    let y = k as f32 * 2.6;
                    b.beam(
                        vec3(x - 1.6 + y * 0.08, y, z),
                        vec3(x + 1.6 - y * 0.08, y + 2.6, z),
                        0.13,
                        0.13,
                        0x796456,
                    );
                }
                b.drum(vec3(x, 12., z), vec2(1.5, 1.5), 2., 2.2, 16, 0xd3c5af);
                b.brick(vec3(x, 17., z), vec3(0.2, 0.4, 0.2), 0xff6349);
            }
            _ => {
                b.drum(vec3(x, 0., z), vec2(5., 5.), 11., 1., 18, 0x76848a);
                b.drum(vec3(x, 11., z), vec2(5.2, 5.2), 1.6, 0.85, 18, 0x97a4a6);
                b.beam(vec3(x, 8.5, z), vec3(x + 24., 8.5, z), 0.8, 0.8, 0x857867);
            }
        }
    }
    b.brick(
        map.console + vec3(0., 0.65, -0.85),
        vec3(1.42, 1.3, 0.72),
        0x303f45,
    );
    b.brick(
        map.console + vec3(0., 1.03, -0.47),
        vec3(0.82, 0.4, 0.07),
        op.accent,
    );
    for j in 0..4 {
        d.brick(
            map.console + vec3(0.44, 0.75 + j as f32 * 0.15, -0.46),
            vec3(0.08, 0.07, 0.05),
            0xccead8,
        );
    }
    b.drum(map.exit, vec2(0.24, 0.24), 1.25, 0.72, 10, 0x485858);
    b.drum(
        map.exit + Vec3::Y * 1.25,
        vec2(0.17, 0.17),
        0.35,
        1.,
        10,
        0x83ffbd,
    );
    for i in 0..3 {
        let x = -26. + 24. * i as f32;
        let z = -60. + (i % 2) as f32 * 2.;
        if id == 0 {
            for j in 0..8 {
                let t = j as f32 / 8.;
                let z0 = vec3(x - 2. + 15. * t, 15. + 3. * t, z);
                let z1 = z0 + vec3(1.875, 0.375, 0.);
                d.beam(z0 + Vec3::Y * 0.9, z1 + Vec3::Y * 0.9, 0.13, 0.16, 0xbe8f5a);
                d.beam(z0, z1 + Vec3::Y * 0.9, 0.1, 0.1, 0xd1a367);
            }
            d.brick(vec3(x, 16.3, z + 1.23), vec3(2.56, 0.9, 0.06), 0x526d76);
        }
        if id == 2 {
            for j in 0..5 {
                d.drum(
                    vec3(x, j as f32 * 2. + 0.7, z),
                    vec2(5.04, 5.04),
                    0.09,
                    1.,
                    18,
                    0x899ca1,
                );
            }
        }
    }
    for i in 0..6 {
        let z = 2. - 9. * i as f32;
        d.brick(vec3(-18.12, 1.3, z), vec3(0.13, 0.16, 3.8), 0xd6ac62);
        d.beam(
            vec3(18.31, 1.85, z),
            vec3(18.31, 1.85, z - 8.8),
            0.12,
            0.12,
            0x99a59a,
        );
    }
    crate::landmarks::structures(id, &mut b);
    let grain = crate::atmosphere::patina();
    for mesh in &mut b.chunks {
        mesh.texture = Some(grain.clone());
    }
    Environment {
        base: b,
        paving: crate::yard::paving(map, id),
        signs: crate::yard::signage(map, id),
        trim: d,
        sky: crate::atmosphere::sky(id),
    }
}
