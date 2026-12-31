use crate::{atmosphere::Theme, campaign::Site, geometry::PointLight};
use macroquad::prelude::*;

pub fn quad(texture: Texture2D, points: [Vec3; 4], uv: [Vec2; 4]) -> Mesh {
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

fn hash2(x: i32, y: i32, seed: u32) -> f32 {
    let mut n = (x as u32)
        .wrapping_mul(374761393)
        .wrapping_add((y as u32).wrapping_mul(668265263))
        .wrapping_add(seed.wrapping_mul(2246822519));
    n = (n ^ (n >> 13)).wrapping_mul(1274126177);
    n = n ^ (n >> 16);
    (n & 0xffffff) as f32 / 16777215.
}

fn vnoise(x: f32, y: f32, seed: u32) -> f32 {
    let xi = x.floor();
    let yi = y.floor();
    let fx = x - xi;
    let fy = y - yi;
    let sx = fx * fx * (3. - 2. * fx);
    let sy = fy * fy * (3. - 2. * fy);
    let (ix, iy) = (xi as i32, yi as i32);
    let a = hash2(ix, iy, seed);
    let b = hash2(ix + 1, iy, seed);
    let c = hash2(ix, iy + 1, seed);
    let d = hash2(ix + 1, iy + 1, seed);
    let top = a + (b - a) * sx;
    let bot = c + (d - c) * sx;
    top + (bot - top) * sy
}

fn fbm(mut x: f32, mut y: f32, seed: u32) -> f32 {
    let mut sum = 0.;
    let mut amp = 0.5;
    let mut norm = 0.;
    for o in 0..4 {
        sum += vnoise(x, y, seed + o * 31) * amp;
        norm += amp;
        amp *= 0.5;
        x *= 2.03;
        y *= 2.03;
    }
    sum / norm
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

pub fn bake_paving(site: &Site, id: usize, theme: &Theme, lights: &[PointLight]) -> Image {
    let (w, h) = (760usize, 1240usize);
    let mut pixels = vec![0u8; w * h * 4];
    let wet = [0.69f32, 0.1, 0.90, 0.58, 0.2][id.min(4)];
    let base = theme.paving;
    let sky_ref = {
        let c = crate::geometry::mixc(
            crate::geometry::ink(theme.sky_mid),
            crate::geometry::ink(theme.horizon),
            0.19,
        );
        [c.r * 255., c.g * 255., c.b * 255.]
    };
    for y in 0..h {
        let wz = y as f32 / 20. - 54.;
        for x in 0..w {
            let wx = x as f32 / 20. - 19.;
            let sx = wx / 3.2;
            let sz = wz / 3.6;
            let slab = hash2(sx.floor() as i32, sz.floor() as i32, 91 + id as u32);
            let jx = (wx.rem_euclid(3.2)) < 0.055;
            let jz = (wz.rem_euclid(3.6)) < 0.055;
            let joint = jx || jz;
            let edge = (wx.rem_euclid(3.2))
                .min(3.2 - wx.rem_euclid(3.2))
                .min(wz.rem_euclid(3.6))
                .min(3.6 - wz.rem_euclid(3.6));
            let bevel = smoothstep(0.0, 0.12, edge);
            let grit = hash2(x as i32, y as i32, 3);
            let coarse = fbm(wx * 0.35, wz * 0.35, 11 + id as u32);
            let mid = fbm(wx * 1.6, wz * 1.6, 29 + id as u32);
            let crack_n = fbm(wx * 0.9 + 5., wz * 0.9, 47 + id as u32);
            let crack =
                (1. - (crack_n - 0.5).abs() * 42.).clamp(0., 1.) * smoothstep(0.48, 0.69, coarse);
            let stain = smoothstep(
                0.56,
                0.78,
                fbm(wx * 0.22 + 3., wz * 0.22 + 7., 71 + id as u32),
            );
            // Painted lane markings and bay lines.
            let lane = ((wx - 5.0).abs() < 0.11 || (wx + 4.4).abs() < 0.11)
                && wz.rem_euclid(6.) < 3.6
                && wz < 6.;
            let bay =
                wz > 0.4 && wz < 6.2 && (wx - 9.4).abs() < 0.07 && (wz - 0.4).rem_euclid(2.9) < 2.2;
            let chevron = (wz + 44.).abs() < 2.6
                && (wx * 1.1 + (wz + 44.).abs() * 0.9).rem_euclid(1.3) < 0.34
                && wx.abs() < 5.5;
            let paint = (lane || bay || chevron) && grit > 0.12 && mid > 0.28;
            let paint_col = match id {
                1 => [226., 214., 190.],
                2 => [214., 190., 132.],
                3 => [170., 214., 228.],
                4 => [232., 170., 118.],
                _ => [214., 178., 112.],
            };
            let mut col = [base[0], base[1], base[2]];
            let slab_tone = 0.88 + slab * 0.24;
            let noise = 0.86 + grit * 0.13 + (coarse - 0.5) * 0.3 + (mid - 0.5) * 0.14;
            for k in 0..3 {
                col[k] = base[k] * slab_tone * noise;
            }
            if paint {
                for k in 0..3 {
                    col[k] = paint_col[k] * (0.86 + grit * 0.18);
                }
            }
            if stain > 0.01 {
                for channel in &mut col {
                    *channel *= 1. - stain * 0.16;
                }
            }
            if crack > 0.01 {
                for channel in &mut col {
                    *channel *= 1. - crack * 0.45;
                }
            }
            if joint {
                for channel in &mut col {
                    *channel *= 0.66;
                }
            } else if bevel < 1. {
                for channel in &mut col {
                    *channel *= 0.9 + bevel * 0.1;
                }
            }
            // Puddles with sky reflection and lamp streaks.
            let pn = fbm(wx * 0.3 + 9.1, wz * 0.24 + 2.7, 131 + id as u32);
            let puddle = smoothstep(0.62 - wet * 0.16, 0.68 - wet * 0.16, pn) * wet;
            if puddle > 0.01 {
                let ripple = (wx * 3.1 + wz * 0.7).sin() * (wz * 4.3 - wx * 0.6).sin();
                let refl = 0.94 + ripple * 0.13 + mid * 0.20;
                for k in 0..3 {
                    let mirrored = sky_ref[k] * refl * 0.9;
                    col[k] = col[k] * (1. - puddle * 0.72) + mirrored * puddle * 0.72;
                }
            }
            // Contact occlusion and cast shadows from world blocks.
            let mut light = 1f32;
            for block in site.structures() {
                let dx = wx - block.p.x;
                let dz = wz - block.p.z;
                let half = block.size * 0.5;
                let low = ((dx - half.x) / 0.82).max((dz - half.z) / 0.48).max(0.);
                let high = ((dx + half.x) / 0.82)
                    .min((dz + half.z) / 0.48)
                    .min(block.size.y);
                light = light.min(1. - 0.48 * smoothstep(-0.15, 0.21 + low * 0.18, high - low));
                let cdx = (dx.abs() - half.x).max(0.);
                let cdz = (dz.abs() - half.z).max(0.);
                let cd = (cdx * cdx + cdz * cdz).sqrt();
                light *= 0.72 + 0.28 * smoothstep(0., 0.55, cd);
            }
            // Baked pools of lamp light on the ground.
            for l in lights {
                let dx = wx - l.p.x;
                let dz = wz - l.p.z;
                let d = (dx * dx + dz * dz).sqrt();
                if d < l.radius
                    && crate::campaign::obstruction(&site.blocks, vec3(wx, 0.01, wz), l.p).is_none()
                {
                    let att = 1. - d / l.radius;
                    // Broken wet streak under each lamp, stretched along the quay.
                    let stripe = (dx + (mid - 0.5) * 0.55).abs() / (0.32 + d * 0.12);
                    let reflection = puddle * (0.24 + grit * 0.76) / (1. + stripe * stripe);
                    let att = att * l.power * (att * 0.56 + reflection * 1.65);
                    let warm = [l.color.r, l.color.g, l.color.b];
                    for k in 0..3 {
                        col[k] += warm[k] * att * base[k] * 1.35;
                    }
                }
            }
            let idx = (y * w + x) * 4;
            for k in 0..3 {
                pixels[idx + k] = (col[k] * light).clamp(0., 255.) as u8;
            }
            pixels[idx + 3] = 255;
        }
    }
    Image {
        width: w as u16,
        height: h as u16,
        bytes: pixels,
    }
}

pub fn paving(id: usize) -> Mesh {
    let textures = [
        include_bytes!("../assets/sites/yard-0.png").as_slice(),
        include_bytes!("../assets/sites/yard-1.png").as_slice(),
        include_bytes!("../assets/sites/yard-2.png").as_slice(),
        include_bytes!("../assets/sites/yard-3.png").as_slice(),
        include_bytes!("../assets/sites/yard-4.png").as_slice(),
    ];
    let points = [
        vec3(-19., 0.001, -54.),
        vec3(19., 0.001, -54.),
        vec3(19., 0.001, 8.),
        vec3(-19., 0.001, 8.),
    ];
    let tex = Texture2D::from_file_with_format(textures[id], Some(ImageFormat::Png));
    tex.set_filter(FilterMode::Linear);
    quad(tex, points, [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y])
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
        if b.kind == crate::damage::CRATE {
            continue;
        }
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
