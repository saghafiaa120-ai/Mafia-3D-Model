//! Depth-tested blast sprites. Procedural masks are baked once and all
//! transparent layers share one sorted draw after the opaque geometry.
use crate::{
    fx::Particle,
    geometry::{ink, mixc, with_alpha},
    sim::{Blast, BlastKind},
};
use macroquad::prelude::*;
use std::cell::RefCell;

const TILE: usize = 96;
const HAZE: usize = 0;
const FIRE: usize = 1;
const FLARE: usize = 2;
const PLUME: usize = 3;

fn noise(p: Vec2) -> f32 {
    let cell = p.floor();
    let t = p - cell;
    let t = t * t * (Vec2::splat(3.) - 2. * t);
    let at = |x: i32, y: i32| {
        let mut h = ((cell.x as i32 + x) as u32).wrapping_mul(0x9e3779b1)
            ^ ((cell.y as i32 + y) as u32).wrapping_mul(0x85ebca77);
        h = (h ^ (h >> 16)).wrapping_mul(0x45d9f3b);
        (h ^ (h >> 16)) as f32 / u32::MAX as f32
    };
    (at(0, 0) * (1. - t.x) + at(1, 0) * t.x) * (1. - t.y)
        + (at(0, 1) * (1. - t.x) + at(1, 1) * t.x) * t.y
}
fn atlas() -> Vec<u8> {
    let mut rgba = vec![0; TILE * TILE * 4 * 4];
    for y in 0..TILE {
        for x in 0..TILE {
            let p = vec2(x as f32 + 0.5, y as f32 + 0.5) * 2. / TILE as f32 - Vec2::ONE;
            let f = noise(p * 4.3) * 0.58 + noise(p * 10.1) * 0.27 + noise(p * 23.) * 0.15;
            let d = p.length();
            let edge = ((0.98 - d) * 6.).clamp(0., 1.);
            let cloud = (1. - d + 0.6 * (f - 0.5)).clamp(0., 1.);
            let fire = (cloud * 2.7 - 0.28).clamp(0., 1.);
            let h = (1. - p.y) * 0.5;
            // Keep a connected hot core at the base while turbulence
            // displaces the narrower tip of the flame.
            let core = (1. - p.x.abs() * 3.8 - (p.y - 0.31).abs() * 1.65).max(0.);
            let tongue = (1. - ((p.x + (f - 0.5) * h * 1.6) / (0.8 - 0.68 * h)).abs() - h * h
                + 0.66 * (f - 0.5))
                .clamp(core, 1.);
            let warm = |v: f32| {
                mixc(
                    mixc(ink(0xb22d09), ink(0xff841b), v * 2.),
                    ink(0xfff5bc),
                    v * 2. - 1.,
                )
            };
            for (i, c) in [
                with_alpha(mixc(ink(0x737679), WHITE, f), cloud * 1.44),
                with_alpha(warm(0.5 * fire + 0.65 * f), fire),
                with_alpha(WHITE, (1. - d).max(0.).powi(3)),
                with_alpha(warm(tongue * 1.2), tongue * 2.4),
            ]
            .iter()
            .enumerate()
            {
                let offset = (y * TILE * 4 + i * TILE + x) * 4;
                let pixel: [u8; 4] = with_alpha(*c, c.a.clamp(0., 1.) * edge).into();
                rgba[offset..offset + 4].copy_from_slice(&pixel);
            }
        }
    }
    rgba
}

#[derive(Clone, Copy)]
struct Sprite {
    p: Vec3,
    size: Vec2,
    angle: f32,
    color: Color,
    tile: usize,
    depth: f32,
}

struct Layers {
    eye: Vec3,
    forward: Vec3,
    sprites: Vec<Sprite>,
}
impl Layers {
    fn add(&mut self, p: Vec3, size: Vec2, angle: f32, color: Color, tile: usize) {
        let depth = (p - self.eye).dot(self.forward);
        if depth < 0.09 || color.a < 0.01 {
            return;
        }
        // Avoid a screen-sized opaque square on close-range detonation.
        let fade = ((depth - 0.09) / size.max_element().max(0.2)).min(1.);
        self.sprites.push(Sprite {
            p,
            size,
            angle,
            color: with_alpha(color, color.a * fade),
            tile,
            depth,
        });
    }
    fn burst(&mut self, b: &Blast, detail: bool) {
        let t = 1. - (b.life / b.max).clamp(0., 1.);
        let (scale, lift, count) = match b.kind {
            BlastKind::Rocket => (1.65, 1.58, 10),
            BlastKind::Frag => (0.95, 0.84, 7),
            BlastKind::Bottle => (0.79, 1.12, 8),
        };
        let count = if detail { count } else { count - 3 };
        let expand = 1. - (1. - t).powi(4);
        let flash = (1. - t * 2.45).max(0.);
        self.add(
            b.p + Vec3::Y * 0.18,
            Vec2::splat(scale * (0.62 + 2.6 * expand)),
            0.,
            with_alpha(ink(0xffdfa0), flash),
            FLARE,
        );
        for i in 0..count {
            let phase = i as f32 * 2.39996 + b.p.x * 0.81 + b.p.z;
            let k = (i as f32 + 0.5) / count as f32;
            let a = phase + t * 0.21;
            let radius = scale * expand * (1. - k) * 0.88;
            let p = b.p
                + vec3(
                    a.cos() * radius,
                    0.08 + lift * (0.17 + k) * expand * (0.44 + 0.61 * t),
                    a.sin() * radius,
                );
            let shape = if b.kind == BlastKind::Bottle {
                vec2(0.66, 1.27)
            } else {
                Vec2::ONE
            };
            let size = scale * (0.27 + 0.56 * expand) * (1.12 - 0.4 * k);
            let age = (t * (1.14 + 0.53 * k)).min(1.);
            let fire = mixc(WHITE, ink(0xfa4e16), age * age);
            self.add(
                p,
                shape * size,
                phase + t * 1.5,
                with_alpha(fire, 1. - age * age),
                FIRE,
            );
            if b.kind != BlastKind::Bottle && i % 2 == 0 {
                let ash = mixc(ink(0xbf7657), ink(0x444349), t * 2.);
                self.add(
                    p + Vec3::Y * (0.36 * t),
                    Vec2::splat(size * 1.42),
                    phase - t * 0.53,
                    with_alpha(ash, 3. * t * (1. - t)),
                    HAZE,
                );
            }
        }
    }
    fn particle(&mut self, p: &Particle) {
        let t = p.life / p.max;
        let phase = p.p.x * 0.73 + p.p.z * 0.41;
        if p.kind == 1 {
            let r = p.size * (1.15 + 1.89 * (1. - t));
            self.add(
                p.p,
                vec2(r * 1.12, r),
                phase + t * 0.62,
                with_alpha(p.color, p.color.a * t * t),
                HAZE,
            );
        } else if p.kind == 4 {
            let r = p.size * (0.55 + 0.73 * t);
            let lean = (phase + 8. * t).sin() * 0.22;
            self.add(
                p.p + Vec3::Y * r * 0.62,
                vec2(r * 1.55, r * 2.1),
                lean,
                with_alpha(mixc(p.color, WHITE, 0.64), p.color.a * t),
                PLUME,
            );
        }
    }
    fn write(&mut self, mesh: &mut Mesh, up: Vec3) {
        self.sprites
            .sort_unstable_by(|a, b| b.depth.total_cmp(&a.depth));
        mesh.vertices.clear();
        mesh.indices.clear();
        let right = self.forward.cross(up).normalize_or_zero();
        let up = right.cross(self.forward);
        for s in &self.sprites {
            let (sn, cs) = s.angle.sin_cos();
            let x = (right * cs + up * sn) * s.size.x;
            let y = (up * cs - right * sn) * s.size.y;
            let base = mesh.vertices.len() as u16;
            for (pt, u, v) in [
                (s.p - x - y, 0., 1.),
                (s.p + x - y, 1., 1.),
                (s.p + x + y, 1., 0.),
                (s.p - x + y, 0., 0.),
            ] {
                mesh.vertices.push(Vertex::new2(
                    pt,
                    vec2((s.tile as f32 + u) * 0.25, v),
                    s.color,
                ));
            }
            mesh.indices
                .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }
}

thread_local! {
    static CACHE: RefCell<(Layers, Mesh)> = {
        let tex = Texture2D::from_rgba8((TILE * 4) as u16, TILE as u16, &atlas());
        tex.set_filter(FilterMode::Linear);
        let layers = Layers { eye: Vec3::ZERO, forward: Vec3::NEG_Z, sprites: Vec::with_capacity(64) };
        let mesh = Mesh {
            vertices: Vec::with_capacity(256),
            indices: Vec::with_capacity(384),
            texture: Some(tex),
        };
        RefCell::new((layers, mesh))
    };
}
pub fn preload() {
    CACHE.with(|_| {});
}
pub fn draw(blasts: &[Blast], particles: &[Particle], cam: &Camera3D, detail: bool) {
    if blasts.is_empty() && particles.is_empty() {
        return;
    }
    CACHE.with(|cache| {
        let (layers, mesh) = &mut *cache.borrow_mut();
        layers.eye = cam.position;
        layers.forward = (cam.target - cam.position).normalize_or_zero();
        layers.sprites.clear();
        for b in blasts {
            layers.burst(b, detail);
        }
        for p in particles {
            layers.particle(p);
        }
        if !layers.sprites.is_empty() {
            layers.write(mesh, cam.up);
            draw_mesh(mesh);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn procedural_tiles_are_nonempty_and_fade_before_the_seams() {
        let src = atlas();
        for tile in 0..4 {
            let alpha = |x: usize, y: usize| src[(y * 4 * TILE + tile * TILE + x) * 4 + 3];
            assert!(alpha(TILE / 2, TILE / 2) > 32);
            for i in 0..TILE {
                for (x, y) in [(0, i), (i, 0), (TILE - 1, i), (i, TILE - 1)] {
                    assert_eq!(alpha(x, y), 0);
                }
            }
        }
    }
    #[test]
    fn detonations_are_sorted_finite_and_fit_one_draw() {
        let mut layers = Layers {
            eye: Vec3::ZERO,
            forward: Vec3::NEG_Z,
            sprites: Vec::new(),
        };
        let mut mesh = Mesh {
            vertices: vec![],
            indices: vec![],
            texture: None,
        };
        for detail in [false, true] {
            for kind in [BlastKind::Bottle, BlastKind::Frag, BlastKind::Rocket] {
                let mut b = Blast::new(Vec3::NEG_Z * 6., kind);
                for i in 0..10 {
                    layers.sprites.clear();
                    b.life = b.max * (1. - i as f32 / 10.);
                    layers.burst(&b, detail);
                    layers.write(&mut mesh, Vec3::Y);
                    if i == 2 {
                        assert!(mesh.indices.len() >= 24);
                    }
                    assert!(mesh.vertices.iter().all(|v| v.position.is_finite()
                        && v.uv.min_element() >= 0.
                        && v.uv.max_element() <= 1.));
                    assert!(layers.sprites.windows(2).all(|s| s[0].depth >= s[1].depth));
                    assert!(mesh.vertices.len() <= 64);
                }
            }
        }
    }
}
