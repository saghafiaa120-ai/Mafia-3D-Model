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
    /// 0 spark, 1 smoke/dust, 2 shell casing, 3 blood, 4 flame, 5 debris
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
            2 | 5 => {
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
            4 => {
                // Flames rise and slow as they cool.
                p.v.y += 2.4 * dt;
                let drag = (1. - 2.2 * dt).max(0.);
                p.v.x *= drag;
                p.v.z *= drag;
                p.p += p.v * dt;
            }
            _ => {
                p.v.y -= 6. * dt;
                p.p += p.v * dt;
            }
        }
        i += 1;
    }
}

fn project(vp: Mat4, p: Vec3, w: f32, h: f32) -> Option<(f32, f32, f32)> {
    let clip = vp * p.extend(1.);
    if clip.w <= 0.05 {
        return None;
    }
    let nx = clip.x / clip.w;
    let ny = clip.y / clip.w;
    Some(((nx * 0.5 + 0.5) * w, (0.5 - ny * 0.5) * h, clip.w))
}

pub fn draw_overlay(ps: &[Particle], cam: &Camera3D, blocks: &[Block]) {
    let (w, h) = (screen_width(), screen_height());
    let vp = cam.matrix();
    let px_per_unit = h / (2. * (cam.fovy * 0.5).tan());
    for p in ps {
        if matches!(p.kind, 1 | 4) {
            continue;
        }
        let Some((x, y, wclip)) = project(vp, p.p, w, h) else {
            continue;
        };
        if x < -64.
            || x > w + 64.
            || y < -64.
            || y > h + 64.
            || obstruction(blocks, cam.position, p.p).is_some()
        {
            continue;
        }
        let t = (p.life / p.max).clamp(0., 1.);
        match p.kind {
            0 => {
                let tail = p.p - p.v * 0.035;
                if let Some((tx, ty, _)) = project(vp, tail, w, h) {
                    let head = vec2(x, y);
                    let end = vec2(tx, ty);
                    let width = (p.size * px_per_unit / wclip * 0.38).clamp(0.65, 1.65);
                    let side = (end - head).normalize_or_zero().perp() * width;
                    draw_triangle(head - side, head + side, end, with_alpha(p.color, t));
                    draw_line(
                        x,
                        y,
                        x + (tx - x) * 0.27,
                        y + (ty - y) * 0.27,
                        width,
                        with_alpha(mix_white(p.color), t),
                    );
                }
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
            3 => {
                let size = (p.size * px_per_unit / wclip).clamp(0.9, 4.5);
                let end = project(vp, p.p - p.v * 0.016, w, h).unwrap_or((x, y, wclip));
                draw_line(x, y, end.0, end.1, size, with_alpha(p.color, t * 0.9));
            }
            5 => {
                let r = (p.size * px_per_unit / wclip).clamp(0.9, 27.);
                let d = vec2(p.rot.cos(), p.rot.sin()) * r;
                let side = vec2(-d.y, d.x) * 0.34;
                let mid = vec2(x, y);
                let col = with_alpha(p.color, (t * 4.).min(1.));
                draw_triangle(mid - d, mid + side, mid + d, col);
                draw_triangle(
                    mid + d,
                    mid - side,
                    mid - d,
                    Color::new(col.r * 0.55, col.g * 0.55, col.b * 0.55, col.a),
                );
            }
            _ => {}
        }
    }
}

// Bake the broad falloff once. Each light replaces eight concentric disks
// and a hard central spot with two bilinearly filtered quads.
thread_local! {
    static HALO: Texture2D = {
        let mut pixels = Vec::with_capacity(128 * 128 * 4);
        for y in 0..128 {
            for x in 0..128 {
                let d = vec2(x as f32 - 63.5, y as f32 - 63.5).length() / 63.5;
                let a = (1. - d).max(0.).powi(2);
                pixels.extend([255, 255, 255, (255. * a) as u8]);
            }
        }
        let tex = Texture2D::from_rgba8(128, 128, &pixels);
        tex.set_filter(FilterMode::Linear);
        tex
    };
}
fn halo(x: f32, y: f32, rx: f32, ry: f32, color: Color) {
    HALO.with(|tex| {
        draw_texture_ex(
            tex,
            x - rx,
            y - ry,
            color,
            DrawTextureParams {
                dest_size: Some(vec2(rx * 2., ry * 2.)),
                ..Default::default()
            },
        )
    });
}

pub fn sword_flash(elapsed: f32, contact: bool) {
    let dt = elapsed - crate::sim::CONTACT_TIME;
    let fade = (1. - dt.abs() / if dt < 0. { 0.055 } else { 0.21 }).max(0.);
    if fade == 0. {
        return;
    }
    let (w, h) = (screen_width(), screen_height());
    let alpha = fade * fade * if contact { 0.25 } else { 0.07 };
    for x in [0., w] {
        for y in [0., h] {
            halo(x, y, w * 0.47, h * 0.65, Color::new(0.71, 0.86, 1., alpha));
        }
    }
}

pub fn draw_glows(glows: &[(Vec3, f32, Color)], cam: &Camera3D, blocks: &[Block]) {
    let (w, h) = (screen_width(), screen_height());
    let vp = cam.matrix();
    let px_per_unit = h / (2. * (cam.fovy * 0.5).tan());
    for &(p, radius, color) in glows {
        let Some((x, y, wclip)) = project(vp, p, w, h) else {
            continue;
        };
        let r = (radius * px_per_unit / wclip).clamp(2., 420.);
        if x < -r
            || x > w + r
            || y < -r
            || y > h + r
            || obstruction(blocks, cam.position, p).is_some()
        {
            continue;
        }
        halo(x, y, r, r, with_alpha(color, 0.48 * color.a));
        halo(
            x,
            y,
            r * 0.23,
            r * 0.23,
            with_alpha(mix_white(color), 0.58 * color.a),
        );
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

// Short, depth-tested tracer ribbons. The hot core travels toward the
// actual collision point, leaving a tapered wake instead of a static line.
pub struct Tracer {
    pub from: Vec3,
    pub to: Vec3,
    pub life: f32,
    color: u32,
}
impl Tracer {
    pub fn new(from: Vec3, to: Vec3, color: u32) -> Self {
        Self {
            from,
            to,
            life: 0.09,
            color,
        }
    }
}
pub fn trails(
    traces: &[Tracer],
    eye: Vec3,
    damage: &crate::damage::Damage,
    view: &crate::geometry::Frustum,
) {
    use crate::geometry::{ink, Batch};
    if traces.is_empty() && damage.marks.is_empty() {
        return;
    }
    let mut batch = Batch::new();
    for mark in &damage.marks {
        let p = mark.p;
        if p.distance_squared(eye) > 25. * 25.
            || !view.intersects(p, Vec3::splat(0.1))
            || mark.normal.dot(eye - p) < 0.
        {
            continue;
        }
        let x = mark.normal.any_orthonormal_vector() * mark.radius;
        let y = mark.normal.cross(x);
        let rim = ink(if mark.wood { 0xac7d4d } else { 0x756e60 });
        let core = ink(0x171719);
        for (u, v) in [(x, y), (y, -x), (-x, -y), (-y, x)] {
            let mid = (u + v) * 0.46;
            batch.quad([p, p + u * 0.6, p + mid, p + v * 0.6], [core; 4]);
            batch.quad(
                [p + u * 0.6, p + u, p + mid * 1.53, p + mid],
                [core, rim, rim, core],
            );
            batch.quad(
                [p + mid, p + mid * 1.53, p + v * 0.92, p + v * 0.6],
                [core, rim, rim, core],
            );
        }
    }
    for tr in traces {
        let dir = tr.to - tr.from;
        let width = dir.cross(eye - tr.from).normalize_or_zero();
        let k = (tr.life / 0.09).clamp(0., 1.);
        let end = tr.from.lerp(tr.to, (0.32 + (1. - k) * 1.3).min(1.));
        let start = tr.from.lerp(tr.to, (1. - k).powi(2));
        let w = (end.distance(eye) * 0.0016).clamp(0.009, 0.055);
        for (size, col, a) in [
            (2.6, ink(tr.color), 0.23),
            (1., ink(tr.color), 0.9),
            (0.37, WHITE, 1.),
        ] {
            let d = width * w * size;
            let head = with_alpha(col, a * k.sqrt());
            let tail = with_alpha(col, a * k * 0.18);
            batch.quad(
                [start - d * 0.18, end - d, end + d, start + d * 0.18],
                [tail, head, head, tail],
            );
        }
    }
    batch.draw();
}

/// Recycle a small world-space weather volume around the eye. Depth-tested
/// streaks pass behind cover. No simulation entities or per-frame allocations.
pub fn precipitation(eye: Vec3, dir: Vec3, time: f32, snow: bool, quality: usize) {
    thread_local! {static WEATHER:std::cell::RefCell<Mesh>=std::cell::RefCell::new(Mesh{
        vertices:Vec::with_capacity(1024),indices:Vec::with_capacity(1536),texture:None
    });}
    WEATHER.with(|cache| {
        let mut mesh = cache.borrow_mut();
        mesh.vertices.clear();
        mesh.indices.clear();
        let side = dir.cross(Vec3::Y).normalize_or_zero();
        let drift = if snow {
            vec3(0.42, -0.92, 0.19)
        } else {
            vec3(1.42, -9.2, 0.54)
        };
        for i in 0..[64, 96, 144, 256][quality] {
            let seed = i as f32;
            let raw = vec3(seed * 7.371, seed * 2.731, seed * 5.137) + drift * time - eye;
            let wrap = |v: f32, span: f32| (v + span * 0.5).rem_euclid(span) - span * 0.5;
            let delta = vec3(wrap(raw.x, 12.), wrap(raw.y, 6.), wrap(raw.z, 12.));
            if delta.dot(dir) < 0.65 || eye.y + delta.y < 0.15 {
                continue;
            }
            let fade = (1. - delta.length_squared() / 36.).max(0.);
            if fade < 0.01 {
                continue;
            }
            let p = eye + delta;
            let x = side * if snow { 0.009 } else { 0.0035 };
            let y = drift * if snow { 0.019 } else { 0.024 };
            let base = mesh.vertices.len() as u16;
            for (v, k) in [
                (p - x, 0.15),
                (p + x, 0.15),
                (p + x + y, 1.),
                (p - x + y, 1.),
            ] {
                mesh.vertices.push(Vertex::new2(
                    v,
                    Vec2::ZERO,
                    Color::new(0.78, 0.89, 0.96, k * fade * if snow { 0.8 } else { 0.35 }),
                ));
            }
            mesh.indices
                .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
        }
        if !mesh.indices.is_empty() {
            draw_mesh(&mesh);
        }
    });
}
