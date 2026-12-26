use crate::campaign::{obstruction, Block};
use crate::geometry::with_alpha;
use macroquad::prelude::*;

#[derive(Clone, Copy)]
pub struct Particle {
    pub p: Vec3,
    pub v: Vec3,
    pub life: f32,
    pub max: f32,
    pub size: f32,
    pub color: Color,
    /// 0 spark, 1 smoke/dust, 2 shell casing, 3 water splash
    pub kind: u8,
    pub rot: f32,
    pub spin: f32,
}

pub fn step(ps: &mut Vec<Particle>, dt: f32) {
    let mut i = 0;
    while i < ps.len() {
        let p = &mut ps[i];
        p.life -= dt;
        if p.life <= 0. {
            ps.swap_remove(i);
            continue;
        }
        match p.kind {
            0 => {
                p.v.y -= 9.5 * dt;
                p.p += p.v * dt;
                if p.p.y < 0.02 {
                    p.p.y = 0.02;
                    p.v.y = -p.v.y * 0.35;
                    p.v.x *= 0.6;
                    p.v.z *= 0.6;
                }
            }
            1 => {
                p.v.y += 0.42 * dt;
                let drag = (1. - 1.6 * dt).max(0.);
                p.v.x *= drag;
                p.v.z *= drag;
                p.p += p.v * dt;
            }
            2 => {
                p.v.y -= 13. * dt;
                p.p += p.v * dt;
                if p.p.y < 0.025 {
                    p.p.y = 0.025;
                    p.v.y = -p.v.y * 0.4;
                    p.v.x *= 0.55;
                    p.v.z *= 0.55;
                    p.spin *= 0.55;
                    if p.v.y.abs() < 0.35 {
                        p.v = Vec3::ZERO;
                        p.spin = 0.;
                    }
                }
                p.rot += p.spin * dt;
            }
            _ => {
                p.v.y -= 6. * dt;
                p.p += p.v * dt;
            }
        }
        i += 1;
    }
}

pub fn project(cam: &Camera3D, p: Vec3, w: f32, h: f32) -> Option<(f32, f32, f32)> {
    let clip = cam.matrix() * p.extend(1.);
    if clip.w <= 0.05 {
        return None;
    }
    let nx = clip.x / clip.w;
    let ny = clip.y / clip.w;
    Some(((nx * 0.5 + 0.5) * w, (0.5 - ny * 0.5) * h, clip.w))
}

pub fn draw_overlay(ps: &[Particle], cam: &Camera3D, blocks: &[Block]) {
    let (w, h) = (screen_width(), screen_height());
    let px_per_unit = h / (2. * (cam.fovy * 0.5).tan());
    for p in ps {
        let Some((x, y, wclip)) = project(cam, p.p, w, h) else {
            continue;
        };
        if obstruction(blocks, cam.position, p.p).is_some() {
            continue;
        }
        let t = (p.life / p.max).clamp(0., 1.);
        match p.kind {
            0 => {
                let tail = p.p - p.v * 0.035;
                if let Some((tx, ty, _)) = project(cam, tail, w, h) {
                    draw_line(
                        x,
                        y,
                        tx,
                        ty,
                        (p.size * px_per_unit / wclip).clamp(1., 4.),
                        with_alpha(p.color, t),
                    );
                }
            }
            1 => {
                let grow = 1. + (1. - t) * 1.6;
                let r = (p.size * grow * px_per_unit / wclip).clamp(1., 240.);
                let a = t * t * p.color.a;
                draw_circle(x, y, r, with_alpha(p.color, a * 0.55));
                draw_circle(x, y, r * 0.62, with_alpha(p.color, a * 0.55));
            }
            2 => {
                let r = (p.size * px_per_unit / wclip).clamp(0.7, 6.);
                let dx = p.rot.cos() * r * 1.8;
                let dy = p.rot.sin() * r * 1.8;
                draw_line(
                    x - dx,
                    y - dy,
                    x + dx,
                    y + dy,
                    r.max(1.2),
                    with_alpha(p.color, 1.),
                );
            }
            _ => {
                let r = (p.size * px_per_unit / wclip).clamp(1., 80.);
                draw_circle_lines(x, y, r * (1.4 - t * 0.4), 1.2, with_alpha(p.color, t * 0.7));
            }
        }
    }
}

/// Camera-facing additive light bloom drawn in screen space after the 3D pass.
pub fn draw_glows(glows: &[(Vec3, f32, Color)], cam: &Camera3D, blocks: &[Block]) {
    let (w, h) = (screen_width(), screen_height());
    let px_per_unit = h / (2. * (cam.fovy * 0.5).tan());
    for &(p, radius, color) in glows {
        let Some((x, y, wclip)) = project(cam, p, w, h) else {
            continue;
        };
        if obstruction(blocks, cam.position, p).is_some() {
            continue;
        }
        let r = (radius * px_per_unit / wclip).clamp(2., 420.);
        for k in 0..8 {
            let f = 1. - k as f32 * 0.11;
            let a = 0.024 + k as f32 * 0.006;
            draw_circle(x, y, r * f, with_alpha(color, a * color.a));
        }
        draw_circle(x, y, r * 0.14, with_alpha(mix_white(color), 0.45 * color.a));
    }
}

fn mix_white(c: Color) -> Color {
    Color::new(
        (c.r + (1. - c.r) * 0.6).min(1.),
        (c.g + (1. - c.g) * 0.6).min(1.),
        (c.b + (1. - c.b) * 0.6).min(1.),
        1.,
    )
}
