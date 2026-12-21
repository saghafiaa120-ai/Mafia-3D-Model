use crate::geometry::ink;
use macroquad::prelude::*;
fn mix(a: Color, b: Color, t: f32) -> Color {
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        1.,
    )
}
pub fn sky(id: usize) -> Mesh {
    let mut mesh = Mesh {
        vertices: vec![],
        indices: vec![],
        texture: None,
    };
    let mut face = |points: &[(Vec3, Color)]| {
        let base = mesh.vertices.len() as u16;
        for &(p, c) in points {
            mesh.vertices.push(Vertex::new2(p, Vec2::ZERO, c));
        }
        for i in 1..points.len() - 1 {
            mesh.indices
                .extend_from_slice(&[base, base + i as u16, base + i as u16 + 1]);
        }
    };
    let horizon = ink([0xcad3c6, 0xffcf9e, 0x8293ab][id]);
    let top = ink([0x4a6d86, 0x7994a2, 0x172b47][id]);
    let ring = |i: usize, y: f32, r: f32| {
        let a = i as f32 * std::f32::consts::TAU / 80.;
        vec3(r * a.cos(), y, r * a.sin())
    };
    for i in 0..80 {
        for (y0, y1, t0, t1) in [
            (-32., 0., 0., 0.),
            (0., 18., 0., 0.38),
            (18., 54., 0.38, 0.82),
            (54., 110., 0.82, 1.),
        ] {
            face(&[
                (ring(i, y0, 99.), mix(horizon, top, t0)),
                (ring(i + 1, y0, 99.), mix(horizon, top, t0)),
                (ring(i + 1, y1, 99.), mix(horizon, top, t1)),
                (ring(i, y1, 99.), mix(horizon, top, t1)),
            ]);
        }
        face(&[
            (ring(i, 110., 99.), top),
            (ring(i + 1, 110., 99.), top),
            (Vec3::Y * 110., top),
        ]);
    }
    let sun = vec3(-35., [12., 18., 23.][id], -72.);
    let sun_color = ink(if id == 2 { 0xdde8ea } else { 0xffe6aa });
    let near_sun = mix(horizon, top, (sun.y / 18. * 0.38).min(0.52));
    let radii = if id == 2 {
        [4.2, 2.4, 1.35, 1.28, 0.01]
    } else {
        [8.0, 5.2, 2.6, 2.32, 0.01]
    };
    for ring in 0..4 {
        for i in 0..40 {
            let point = |i: usize, t: usize| {
                let a = i as f32 * std::f32::consts::TAU / 40.;
                (
                    sun + vec3(radii[t] * a.cos(), radii[t] * a.sin(), 0.),
                    mix(near_sun, sun_color, [0., 0.19, 0.36, 1., 1.][t]),
                )
            };
            face(&[
                point(i, ring),
                point(i + 1, ring),
                point(i + 1, ring + 1),
                point(i, ring + 1),
            ]);
        }
    }
    if id == 2 {
        for i in 0..108 {
            let a = i as f32 * 2.39996;
            let h = 12. + (i as f32 * 13.97).rem_euclid(59.);
            let p = vec3(87. * a.cos(), h, 87. * a.sin());
            let c = mix(top, WHITE, 0.3 + (i % 3) as f32 * 0.1);
            face(&[
                (p + vec3(-0.09, 0., 0.), c),
                (p + vec3(0.08, 0., 0.), c),
                (p + Vec3::Y * 0.16, c),
            ]);
        }
    }
    for layer in 0..2 {
        let r = if layer == 0 { 76. } else { 66. };
        let ridge = |i: usize| {
            let a = (i % 80) as f32;
            let h = (a * 0.52).sin() * 2.9 + (a * 1.83).cos() * 1.5 + (a * 0.16).sin() * 3.2;
            ring(i, 6. + h + layer as f32 * -1.4, r)
        };
        let c = mix(
            horizon,
            ink([0x637581, 0x937963, 0x42546c][id]),
            0.48 + layer as f32 * 0.27,
        );
        for i in 0..80 {
            face(&[
                (ring(i, -12., r), c),
                (ring(i + 1, -12., r), c),
                (ridge(i + 1), c),
                (ridge(i), c),
            ]);
        }
    }
    mesh
}
pub fn patina() -> Texture2D {
    let mut bytes = Vec::with_capacity(128 * 128 * 4);
    let mut seed = 8207u32;
    for y in 0..128 {
        for x in 0..128 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let edge = x.min(127 - x).min(y.min(127 - y)) as f32;
            let v = 222.
                + (seed >> 26) as f32 * 0.29
                + ((x as f32 * 0.11).sin() * (y as f32 * 0.09).cos()) * 5.
                - 15. * (-edge * 0.23).exp();
            let n = v as u8;
            bytes.extend([n, n, n, 255]);
        }
    }
    Texture2D::from_rgba8(128, 128, &bytes)
}
