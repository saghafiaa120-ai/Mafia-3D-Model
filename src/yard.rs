use crate::campaign::Site;
use macroquad::prelude::*;
fn quad(texture: Texture2D, points: [Vec3; 4], uv: [Vec2; 4]) -> Mesh {
    Mesh {
        vertices: points
            .into_iter()
            .zip(uv)
            .map(|(p, u)| Vertex::new2(p, u, WHITE))
            .collect(),
        indices: vec![0, 1, 2, 0, 2, 3],
        texture: Some(texture),
    }
}
pub fn paving(site: &Site, id: usize) -> Mesh {
    let (w, h) = (456, 744);
    let mut pixels = vec![0u8; w * h * 4];
    let mut random = 70317u32;
    for y in 0..h {
        for x in 0..w {
            let wx = x as f32 / 12. - 19.;
            let wz = y as f32 / 12. - 54.;
            random = random.wrapping_mul(1664525).wrapping_add(1013904223);
            let grit = (random >> 24) as f32 / 255.;
            let joint = (wx + 19.).rem_euclid(5.4) < 0.075 || (wz + 54.).rem_euclid(6.7) < 0.084;
            let grain = (wx * 0.49 + (wz * 0.21).sin()).cos() * (wz * 0.66).sin();
            let base = if id == 1 {
                [167., 143., 115.]
            } else if id == 2 {
                [92., 107., 118.]
            } else {
                [121., 129., 126.]
            };
            let paint =
                ((wx - 5.0).abs() < 0.11 || (wx + 4.4).abs() < 0.11) && wz.rem_euclid(6.) < 4.;
            let drain = (wx + 15.2).abs() < 0.18 && (wz * 5.).sin() > -0.64;
            let mut light = 1f32;
            for block in &site.blocks {
                let dx = wx - block.p.x;
                let dz = wz - block.p.z;
                let half = block.size * 0.5;
                let low = ((dx - half.x) / 0.82).max((dz - half.z) / 0.48).max(0.);
                let high = ((dx + half.x) / 0.82)
                    .min((dz + half.z) / 0.48)
                    .min(block.size.y);
                light = light.min(1. - 0.39 * ((high - low + 0.12) * 2.8).clamp(0., 1.));
            }
            let noise = 0.90 + grit * 0.15 + grain * 0.064;
            let idx = (y * w + x) * 4;
            for k in 0..3 {
                let c = if drain {
                    45.
                } else if paint && grit > 0.15 {
                    [210., 174., 110.][k]
                } else {
                    base[k]
                };
                pixels[idx + k] = (c * noise * light * if joint { 0.72 } else { 1. }) as u8;
            }
            pixels[idx + 3] = 255;
        }
    }
    let points = [
        vec3(-19., 0.001, -54.),
        vec3(19., 0.001, -54.),
        vec3(19., 0.001, 8.),
        vec3(-19., 0.001, 8.),
    ];
    quad(
        Texture2D::from_rgba8(w as u16, h as u16, &pixels),
        points,
        [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y],
    )
}
pub fn signage(site: &Site, id: usize) -> Vec<Mesh> {
    let tex = Texture2D::from_file_with_format(
        include_bytes!("../assets/signals.png"),
        Some(ImageFormat::Png),
    );
    let panel = |p: Vec3, w: f32, h: f32, row: usize| {
        let dx = Vec3::X * w * 0.5;
        let dy = Vec3::Y * h * 0.5;
        let v = row as f32 / 8.;
        let end = (row + 1) as f32 / 8.;
        quad(
            tex.clone(),
            [p - dx + dy, p + dx + dy, p + dx - dy, p - dx - dy],
            [vec2(0., v), vec2(1., v), vec2(1., end), vec2(0., end)],
        )
    };
    let mut signs = vec![
        panel(vec3(0., 2.05, -53.40), 8., 2., id),
        panel(site.console + vec3(0., 1.04, -0.421), 0.84, 0.28, 6),
    ];
    for (i, b) in site.blocks.iter().enumerate().skip(4).take(6) {
        let size = b.size.x.min(4.0) * 0.82;
        signs.push(panel(
            b.p + vec3(0., -0.06, b.size.z * 0.5 + 0.13),
            size,
            size * 0.25,
            3 + i % 3,
        ));
    }
    signs
}
