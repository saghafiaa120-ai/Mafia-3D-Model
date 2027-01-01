use crate::atmosphere::Theme;
use crate::geometry::{ink, mixc, Batch, PointLight};
use macroquad::prelude::*;

fn h1(i: i32) -> f32 {
    let mut n = (i as u32)
        .wrapping_mul(2654435761)
        .rotate_left(13)
        .wrapping_mul(2246822519);
    n ^= n >> 15;
    (n & 0xffffff) as f32 / 16777215.
}

/// Street lamp with a real baked light pool, emissive lens and soft halo cone.
#[allow(clippy::too_many_arguments)]
pub fn lamp_post(
    base: &mut Batch,
    trim: &mut Batch,
    glow: &mut Batch,
    halo: &mut Batch,
    p: Vec3,
    dir: f32,
    height: f32,
    color: u32,
    power: f32,
    lit: bool,
) -> PointLight {
    let pole = 0x2f383d;
    base.drum(p, vec2(0.19, 0.19), 0.22, 0.72, 10, 0x3b4448);
    base.drum(
        p + Vec3::Y * 0.22,
        vec2(0.115, 0.115),
        height - 0.22,
        0.72,
        10,
        pole,
    );
    let top = p + Vec3::Y * height;
    let dx = dir.cos();
    let dz = dir.sin();
    let arm = top + vec3(dx * 1.55, 0.38, dz * 1.55);
    base.beam(
        top - Vec3::Y * 0.05,
        top + vec3(dx * 0.55, 0.34, dz * 0.55),
        0.075,
        0.075,
        pole,
    );
    base.beam(top + vec3(dx * 0.5, 0.34, dz * 0.5), arm, 0.07, 0.07, pole);
    base.beam(
        top,
        top + vec3(dx * 0.62, 0.06, dz * 0.62),
        0.05,
        0.05,
        0x272f33,
    );
    trim.obox(
        arm + vec3(dx * 0.12, -0.05, dz * 0.12),
        vec3(0.62, 0.14, 0.34),
        Quat::from_rotation_y(-dir),
        0x272f33,
    );
    let lens = arm + vec3(dx * 0.2, -0.13, dz * 0.2);
    let c = if lit { color } else { 0x4a5054 };
    if lit {
        glow.obox(
            lens,
            vec3(0.48, 0.045, 0.24),
            Quat::from_rotation_y(-dir),
            c,
        );
        // Volumetric cone and halo shell (translucent, drawn last).
        let cone_col = crate::geometry::with_alpha(mixc(ink(color), WHITE, 0.2), 0.042);
        let core_col = crate::geometry::with_alpha(mixc(ink(color), WHITE, 0.3), 0.08);
        halo.cone_c(
            lens - Vec3::Y * 0.02,
            lens - Vec3::Y * 3.1,
            1.55,
            16,
            cone_col,
        );
        halo.ellipsoid_c(
            lens - Vec3::Y * 0.04,
            vec3(0.44, 0.24, 0.32),
            10,
            5,
            core_col,
        );
    }
    PointLight {
        p: lens,
        color: ink(color),
        radius: if lit { 9.5 } else { 0.1 },
        power: if lit { power } else { 0. },
    }
}

/// Corrugated freight container or site shed.
#[allow(clippy::too_many_arguments)]
pub fn container(
    base: &mut Batch,
    trim: &mut Batch,
    glow: &mut Batch,
    p: Vec3,
    s: Vec3,
    color: u32,
    accent: u32,
    seed: i32,
    lit: bool,
) {
    let dark = shade_u32(color, 0.78);
    let lite = shade_u32(color, 1.1);
    let body = s - vec3(0.06, 0.1, 0.06);
    base.brick(p - Vec3::Y * 0.03, body, color);
    // corner posts and rails
    for sx in [-1., 1.] {
        for sz in [-1., 1.] {
            trim.brick(
                vec3(
                    p.x + sx * (s.x * 0.5 - 0.07),
                    p.y,
                    p.z + sz * (s.z * 0.5 - 0.07),
                ),
                vec3(0.17, s.y + 0.06, 0.17),
                dark,
            );
        }
    }
    for sy in [-1., 1.] {
        let y = p.y + sy * (s.y * 0.5 - 0.07);
        base.brick(
            vec3(p.x, y, p.z + s.z * 0.5 + 0.035),
            vec3(s.x + 0.04, 0.16, 0.09),
            dark,
        );
        base.brick(
            vec3(p.x, y, p.z - s.z * 0.5 - 0.035),
            vec3(s.x + 0.04, 0.16, 0.09),
            dark,
        );
        base.brick(
            vec3(p.x + s.x * 0.5 + 0.035, y, p.z),
            vec3(0.09, 0.16, s.z + 0.04),
            dark,
        );
        base.brick(
            vec3(p.x - s.x * 0.5 - 0.035, y, p.z),
            vec3(0.09, 0.16, s.z + 0.04),
            dark,
        );
    }
    let wide = s.x > 9.5;
    if wide {
        // Shed / warehouse face: roller door, service door and lit strip windows.
        for side in [-1., 1.] {
            let face = p.z + side * (s.z * 0.5 + 0.05);
            let door_w = 3.0;
            let dx = p.x + if side > 0. { -s.x * 0.2 } else { s.x * 0.2 };
            base.brick(vec3(dx, 1.42, face), vec3(door_w, 2.84, 0.08), 0x2c363c);
            for j in 0..9 {
                base.brick(
                    vec3(dx, 0.18 + j as f32 * 0.31, face + side * 0.05),
                    vec3(door_w - 0.12, 0.25, 0.04),
                    if j % 2 == 0 { 0x3a464d } else { 0x333f45 },
                );
            }
            trim.brick(
                vec3(dx, 2.9, face + side * 0.06),
                vec3(door_w + 0.3, 0.16, 0.12),
                0x1f272b,
            );
            // Hazard stripe on door edge
            for j in 0..6 {
                trim.brick(
                    vec3(dx - 1.3 + j as f32 * 0.5, 0.28, face + side * 0.075),
                    vec3(0.25, 0.2, 0.03),
                    if j % 2 == 0 { 0xd8b04e } else { 0x23282a },
                );
            }
            // Window band
            let wx = p.x + if side > 0. { s.x * 0.26 } else { -s.x * 0.26 };
            base.brick(vec3(wx, 2.0, face), vec3(2.6, 0.85, 0.06), 0x1d272d);
            if lit {
                glow.brick(
                    vec3(wx, 2.0, face + side * 0.04),
                    vec3(2.36, 0.64, 0.03),
                    0xd9c08a,
                );
            } else {
                trim.brick(
                    vec3(wx, 2.0, face + side * 0.04),
                    vec3(2.36, 0.64, 0.03),
                    0x3e4c55,
                );
            }
            for j in 0..3 {
                trim.brick(
                    vec3(wx - 0.78 + j as f32 * 0.78, 2.0, face + side * 0.06),
                    vec3(0.07, 0.7, 0.04),
                    0x1c2428,
                );
            }
        }
        base.brick(
            p + Vec3::Y * (s.y * 0.5 + 0.05),
            vec3(s.x + 0.2, 0.14, s.z + 0.2),
            dark,
        );
        // Roof ribs
        for i in 0..(s.x / 0.9) as usize {
            trim.brick(
                vec3(p.x - s.x * 0.5 + 0.5 + i as f32 * 0.9, s.y + 0.13, p.z),
                vec3(0.1, 0.06, s.z + 0.05),
                lite,
            );
        }
    } else {
        // Shipping container: corrugated sides, door gear on both ends, ID stripe.
        for side in [-1., 1.] {
            let face = p.z + side * (s.z * 0.5 + 0.03);
            let n = (s.x / 0.42) as usize;
            for j in 0..n {
                let x = p.x - s.x * 0.5 + 0.25 + j as f32 * 0.42;
                let c = if j % 2 == 0 { dark } else { lite };
                trim.brick(vec3(x, p.y, face), vec3(0.16, s.y - 0.28, 0.055), c);
            }
        }
        for side in [-1., 1.] {
            let face = p.x + side * (s.x * 0.5 + 0.03);
            let n = (s.z / 0.42) as usize;
            for j in 0..n {
                let z = p.z - s.z * 0.5 + 0.25 + j as f32 * 0.42;
                let c = if j % 2 == 0 { dark } else { lite };
                trim.brick(vec3(face, p.y, z), vec3(0.055, s.y - 0.28, 0.16), c);
            }
        }
        // Doors on the two Z faces.
        for side in [-1., 1.] {
            let face = p.z + side * (s.z * 0.5 + 0.075);
            let door_w = s.x.min(2.5) * 0.82;
            trim.brick(
                vec3(p.x, p.y, face - side * 0.02),
                vec3(door_w, s.y - 0.42, 0.05),
                shade_u32(color, 0.9),
            );
            trim.brick(vec3(p.x, p.y, face), vec3(0.05, s.y - 0.46, 0.05), dark);
            for sx in [-0.32, 0.32] {
                let x = p.x + sx * door_w;
                trim.beam(
                    vec3(x, p.y - s.y * 0.5 + 0.18, face + side * 0.04),
                    vec3(x, p.y + s.y * 0.5 - 0.2, face + side * 0.04),
                    0.035,
                    0.035,
                    0x9aa3a2,
                );
                for y in [-0.55, 0., 0.55] {
                    trim.brick(
                        vec3(x, p.y + y * s.y * 0.5, face + side * 0.05),
                        vec3(0.13, 0.07, 0.05),
                        0x2a3235,
                    );
                }
            }
            trim.brick(
                vec3(p.x, p.y + 0.08, face + side * 0.06),
                vec3(door_w * 0.92, 0.12, 0.035),
                accent,
            );
        }
        // Painted label block
        let lx = p.x - s.x * 0.22;
        trim.brick(
            vec3(lx, p.y + 0.42, p.z + s.z * 0.5 + 0.075),
            vec3(1.25, 0.42, 0.02),
            0xd9d2bd,
        );
        trim.brick(
            vec3(lx, p.y + 0.42, p.z + s.z * 0.5 + 0.088),
            vec3(0.86, 0.11, 0.015),
            accent,
        );
        trim.brick(
            vec3(lx, p.y + 0.3, p.z + s.z * 0.5 + 0.088),
            vec3(0.56, 0.07, 0.015),
            0x3b4548,
        );
        // Rust and grime near the sill.
        for j in 0..4 {
            let x = p.x - s.x * 0.4 + h1(seed + j) * s.x * 0.8;
            trim.brick(
                vec3(x, p.y - s.y * 0.5 + 0.12, p.z + s.z * 0.5 + 0.075),
                vec3(0.25 + h1(seed + j + 9) * 0.4, 0.2, 0.02),
                0x4d3f35,
            );
        }
        // Roof corrugation
        for j in 0..(s.z / 0.5) as usize {
            trim.brick(
                vec3(p.x, s.y + 0.035, p.z - s.z * 0.5 + 0.3 + j as f32 * 0.5),
                vec3(s.x - 0.2, 0.05, 0.12),
                lite,
            );
        }
        let _ = glow;
    }
}

/// Service building / relay shelter with lit windows, roof gear and lamps.
#[allow(clippy::too_many_arguments)]
pub fn building(
    base: &mut Batch,
    trim: &mut Batch,
    glow: &mut Batch,
    p: Vec3,
    s: Vec3,
    t: &Theme,
    seed: i32,
    lit: bool,
) {
    let wall = t.structure;
    let trim_c = shade_u32(wall, 0.72);
    let light_c = shade_u32(wall, 1.12);
    // Plinth and main volume
    base.brick(
        p - Vec3::Y * 0.03,
        vec3(s.x + 0.14, s.y - 0.02, s.z + 0.14),
        trim_c,
    );
    base.brick(p + Vec3::Y * 0.05, s - vec3(0.1, 0.16, 0.1), wall);
    // Roof slab + parapet
    base.brick(
        p + Vec3::Y * (s.y * 0.5 + 0.05),
        vec3(s.x + 0.24, 0.16, s.z + 0.24),
        trim_c,
    );
    for side in [-1., 1.] {
        base.brick(
            p + vec3(0., s.y * 0.5 + 0.22, side * (s.z * 0.5 - 0.06)),
            vec3(s.x + 0.1, 0.24, 0.12),
            light_c,
        );
        base.brick(
            p + vec3(side * (s.x * 0.5 - 0.06), s.y * 0.5 + 0.22, 0.),
            vec3(0.12, 0.24, s.z + 0.1),
            light_c,
        );
    }
    // Corner pilasters
    for sx in [-1., 1.] {
        for sz in [-1., 1.] {
            trim.brick(
                p + vec3(sx * (s.x * 0.5 - 0.02), 0., sz * (s.z * 0.5 - 0.02)),
                vec3(0.2, s.y - 0.1, 0.2),
                trim_c,
            );
        }
    }
    for side in [-1., 1.] {
        let face = p.z + side * (s.z * 0.5 + 0.035);
        // Panel seams
        for j in 1..((s.x / 2.2) as usize).max(1) {
            let x = p.x - s.x * 0.5 + j as f32 * (s.x / (s.x / 2.2).max(1.));
            trim.brick(
                vec3(x, p.y + 0.05, face),
                vec3(0.055, s.y - 0.2, 0.04),
                trim_c,
            );
        }
        // Windows
        let wins = ((s.x / 3.4) as usize).clamp(2, 4);
        let span = s.x * 0.78;
        let ww = (span / wins as f32 - 0.45).clamp(0.9, 1.9);
        for j in 0..wins {
            let x = p.x - span * 0.5 + span * (j as f32 + 0.5) / wins as f32;
            let wy = p.y + s.y * 0.16;
            trim.brick(vec3(x, wy, face), vec3(ww + 0.22, 1.1, 0.07), trim_c);
            let on = lit && h1(seed * 7 + j as i32 * 13 + side as i32 * 3) > 0.22;
            if on {
                glow.brick(
                    vec3(x, wy, face + side * 0.05),
                    vec3(ww, 0.86, 0.03),
                    0xffd89a,
                );
            } else {
                trim.brick(
                    vec3(x, wy, face + side * 0.05),
                    vec3(ww, 0.86, 0.03),
                    0x2c3d49,
                );
            }
            // mullions & sill
            trim.brick(
                vec3(x, wy, face + side * 0.07),
                vec3(0.06, 0.9, 0.035),
                0x1f282c,
            );
            trim.brick(
                vec3(x, wy, face + side * 0.07),
                vec3(ww, 0.06, 0.035),
                0x1f282c,
            );
            trim.brick(
                vec3(x, wy - 0.6, face + side * 0.06),
                vec3(ww + 0.28, 0.09, 0.14),
                light_c,
            );
            trim.brick(
                vec3(x, wy + 0.6, face + side * 0.05),
                vec3(ww + 0.2, 0.07, 0.1),
                trim_c,
            );
        }
        // Door with canopy and bulkhead light
        let dx = p.x + side * s.x * 0.22;
        trim.brick(
            vec3(dx, p.y - s.y * 0.5 + 1.12, face + side * 0.01),
            vec3(1.12, 2.24, 0.09),
            trim_c,
        );
        base.brick(
            vec3(dx, p.y - s.y * 0.5 + 1.1, face + side * 0.05),
            vec3(0.92, 2.08, 0.06),
            shade_u32(wall, 0.62),
        );
        trim.brick(
            vec3(dx, p.y - s.y * 0.5 + 1.95, face + side * 0.09),
            vec3(0.66, 0.5, 0.03),
            0x2b3c48,
        );
        trim.brick(
            vec3(dx + 0.32, p.y - s.y * 0.5 + 1.02, face + side * 0.1),
            vec3(0.06, 0.22, 0.05),
            0xb7b09b,
        );
        trim.brick(
            vec3(dx, p.y - s.y * 0.5 + 2.34, face + side * 0.16),
            vec3(1.5, 0.1, 0.42),
            trim_c,
        );
        if lit {
            glow.brick(
                vec3(dx, p.y - s.y * 0.5 + 2.24, face + side * 0.1),
                vec3(0.28, 0.09, 0.14),
                0xffd489,
            );
        }
        // Accent stripe
        trim.brick(
            vec3(p.x, p.y + s.y * 0.5 - 0.24, face + side * 0.035),
            vec3(s.x * 0.94, 0.12, 0.03),
            t.accent,
        );
    }
    // Side conduits
    for side in [-1., 1.] {
        let face = p.x + side * (s.x * 0.5 + 0.04);
        trim.beam(
            vec3(face, p.y - s.y * 0.5 + 0.3, p.z + s.z * 0.3),
            vec3(face, p.y + s.y * 0.5 - 0.3, p.z + s.z * 0.3),
            0.07,
            0.07,
            0x384349,
        );
        trim.beam(
            vec3(face, p.y - s.y * 0.5 + 0.3, p.z - s.z * 0.18),
            vec3(face, p.y + s.y * 0.5 - 0.3, p.z - s.z * 0.18),
            0.05,
            0.05,
            0x2e383d,
        );
    }
    // Roof gear: AC unit, vents, antenna, beacon.
    let roof = p.y + s.y * 0.5 + 0.13;
    let ax = p.x - s.x * 0.2;
    let az = p.z - s.z * 0.15;
    base.brick(vec3(ax, roof + 0.36, az), vec3(1.25, 0.68, 0.95), 0x67757a);
    trim.brick(vec3(ax, roof + 0.62, az), vec3(1.1, 0.12, 0.8), 0x3a4549);
    for j in 0..5 {
        trim.brick(
            vec3(ax - 0.4 + j as f32 * 0.2, roof + 0.36, az + 0.485),
            vec3(0.07, 0.44, 0.03),
            0x2b3438,
        );
    }
    base.drum(
        vec3(p.x + s.x * 0.18, roof, p.z + s.z * 0.18),
        vec2(0.16, 0.16),
        0.72,
        1.,
        10,
        0x59666b,
    );
    base.drum(
        vec3(p.x + s.x * 0.18, roof + 0.72, p.z + s.z * 0.18),
        vec2(0.24, 0.24),
        0.12,
        0.9,
        10,
        0x3c474c,
    );
    base.beam(
        vec3(p.x + s.x * 0.3, roof, p.z - s.z * 0.2),
        vec3(p.x + s.x * 0.3, roof + 2.6, p.z - s.z * 0.2),
        0.055,
        0.055,
        0x596468,
    );
    trim.beam(
        vec3(p.x + s.x * 0.3 - 0.35, roof + 2.2, p.z - s.z * 0.2),
        vec3(p.x + s.x * 0.3 + 0.35, roof + 2.2, p.z - s.z * 0.2),
        0.04,
        0.04,
        0x596468,
    );
    if lit {
        glow.brick(
            vec3(p.x + s.x * 0.3, roof + 2.66, p.z - s.z * 0.2),
            vec3(0.1, 0.1, 0.1),
            0xff5a4a,
        );
    }
    // Wall-mounted floodlight
    for side in [-1., 1.] {
        let face = p.z + side * (s.z * 0.5 + 0.12);
        trim.brick(
            vec3(p.x - s.x * 0.32, p.y + s.y * 0.5 - 0.42, face),
            vec3(0.34, 0.14, 0.2),
            0x2c3539,
        );
        if lit {
            glow.brick(
                vec3(p.x - s.x * 0.32, p.y + s.y * 0.5 - 0.52, face + side * 0.05),
                vec3(0.26, 0.05, 0.14),
                0xffe0aa,
            );
        }
    }
}

pub fn shade_u32(c: u32, f: f32) -> u32 {
    let col = ink(c);
    let r = (col.r * f).clamp(0., 1.) * 255.;
    let g = (col.g * f).clamp(0., 1.) * 255.;
    let b = (col.b * f).clamp(0., 1.) * 255.;
    ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
}

/// Wooden / metal crate with planks, braces and a stencilled band.
pub fn crate_stack(base: &mut Batch, trim: &mut Batch, p: Vec3, s: Vec3, t: &Theme, seed: i32) {
    let wood = [0x8a6c48, 0x7d6142, 0x94764f][(seed.unsigned_abs() as usize) % 3];
    let dark = shade_u32(wood, 0.7);
    let lite = shade_u32(wood, 1.12);
    // Pallet base
    base.brick(
        vec3(p.x, 0.07, p.z),
        vec3(s.x * 0.94, 0.14, s.z * 0.94),
        dark,
    );
    for sx in [-0.38, 0., 0.38] {
        trim.brick(
            vec3(p.x + sx * s.x, 0.055, p.z),
            vec3(0.16, 0.11, s.z * 0.96),
            shade_u32(dark, 0.8),
        );
    }
    let by = p.y + 0.02;
    let bh = s.y - 0.12;
    base.brick(vec3(p.x, by, p.z), vec3(s.x - 0.08, bh, s.z - 0.08), wood);
    // Planks on all four sides
    let rows = (bh / 0.24).max(2.) as usize;
    for side in [-1., 1.] {
        let fz = p.z + side * (s.z * 0.5 - 0.02);
        for j in 0..rows {
            let y = by - bh * 0.5 + (j as f32 + 0.5) * bh / rows as f32;
            let c = if j % 2 == 0 { lite } else { wood };
            trim.brick(
                vec3(p.x, y, fz),
                vec3(s.x - 0.04, bh / rows as f32 - 0.025, 0.045),
                c,
            );
        }
        let fx = p.x + side * (s.x * 0.5 - 0.02);
        for j in 0..rows {
            let y = by - bh * 0.5 + (j as f32 + 0.5) * bh / rows as f32;
            let c = if j % 2 == 0 { lite } else { wood };
            trim.brick(
                vec3(fx, y, p.z),
                vec3(0.045, bh / rows as f32 - 0.025, s.z - 0.04),
                c,
            );
        }
    }
    // Corner irons
    for sx in [-1., 1.] {
        for sz in [-1., 1.] {
            trim.brick(
                vec3(
                    p.x + sx * (s.x * 0.5 - 0.055),
                    by,
                    p.z + sz * (s.z * 0.5 - 0.055),
                ),
                vec3(0.13, bh + 0.04, 0.13),
                0x4a4f4e,
            );
        }
    }
    // Diagonal braces front and back
    for side in [-1., 1.] {
        let fz = p.z + side * (s.z * 0.5 + 0.005);
        trim.beam(
            vec3(p.x - s.x * 0.42, by - bh * 0.4, fz),
            vec3(p.x + s.x * 0.42, by + bh * 0.4, fz),
            0.075,
            0.045,
            dark,
        );
    }
    // Stencil band and metal straps
    trim.brick(
        vec3(p.x, by + bh * 0.18, p.z + s.z * 0.5 + 0.015),
        vec3(s.x * 0.62, 0.14, 0.025),
        t.accent,
    );
    for sx in [-0.26, 0.26] {
        trim.brick(
            vec3(p.x + sx * s.x, by, p.z + s.z * 0.5 + 0.02),
            vec3(0.07, bh * 0.96, 0.03),
            0x3c4345,
        );
    }
    // Top lid rim
    base.brick(
        vec3(p.x, by + bh * 0.5 + 0.025, p.z),
        vec3(s.x - 0.02, 0.07, s.z - 0.02),
        lite,
    );
}

/// Perimeter wall, concrete barrier or low quay parapet.
pub fn wall_section(
    base: &mut Batch,
    trim: &mut Batch,
    glow: &mut Batch,
    p: Vec3,
    s: Vec3,
    t: &Theme,
    seed: i32,
) {
    let concrete = shade_u32(t.wall, 0.95);
    let dark = shade_u32(t.wall, 0.72);
    let lite = shade_u32(t.wall, 1.12);
    base.brick(p, s, concrete);
    // Base plinth and cap
    base.brick(
        p - Vec3::Y * (s.y * 0.5 - 0.14),
        vec3(s.x + 0.08, 0.28, s.z + 0.08),
        dark,
    );
    base.brick(
        p + Vec3::Y * (s.y * 0.5),
        vec3(s.x + 0.14, 0.14, s.z + 0.14),
        lite,
    );
    let long_x = s.x > s.z;
    let len = if long_x { s.x } else { s.z };
    let thick = if long_x { s.z } else { s.x };
    let count = (len / 4.0).max(1.) as usize;
    for i in 0..=count {
        let along = -len * 0.5 + i as f32 * len / count as f32;
        let q = if long_x {
            vec3(
                p.x + along.clamp(-len * 0.5 + 0.1, len * 0.5 - 0.1),
                p.y,
                p.z,
            )
        } else {
            vec3(
                p.x,
                p.y,
                p.z + along.clamp(-len * 0.5 + 0.1, len * 0.5 - 0.1),
            )
        };
        let sz = if long_x {
            vec3(0.28, s.y + 0.04, thick + 0.1)
        } else {
            vec3(thick + 0.1, s.y + 0.04, 0.28)
        };
        trim.brick(q, sz, dark);
    }
    if s.y > 2.0 {
        // Horizontal seam, conduit and barbed wire.
        for sy in [-0.28, 0.22] {
            let seam = if long_x {
                vec3(p.x, p.y + sy * s.y, p.z + s.z * 0.5 + 0.012)
            } else {
                vec3(p.x + s.x * 0.5 + 0.012, p.y + sy * s.y, p.z)
            };
            trim.brick(
                seam,
                if long_x {
                    vec3(s.x * 0.98, 0.045, 0.03)
                } else {
                    vec3(0.03, 0.045, s.z * 0.98)
                },
                dark,
            );
        }
        let pipe_c = 0x3b464b;
        if long_x {
            trim.beam(
                vec3(
                    p.x - s.x * 0.46,
                    p.y + s.y * 0.5 - 0.36,
                    p.z + s.z * 0.5 + 0.1,
                ),
                vec3(
                    p.x + s.x * 0.46,
                    p.y + s.y * 0.5 - 0.36,
                    p.z + s.z * 0.5 + 0.1,
                ),
                0.09,
                0.09,
                pipe_c,
            );
            for j in 0..((s.x / 2.4) as usize).max(1) {
                let x = p.x - s.x * 0.5 + 1.2 + j as f32 * 2.4;
                trim.brick(
                    vec3(x, p.y + s.y * 0.5 - 0.36, p.z + s.z * 0.5 + 0.07),
                    vec3(0.1, 0.2, 0.12),
                    0x2c3539,
                );
            }
        } else {
            trim.beam(
                vec3(
                    p.x + s.x * 0.5 + 0.1,
                    p.y + s.y * 0.5 - 0.36,
                    p.z - s.z * 0.46,
                ),
                vec3(
                    p.x + s.x * 0.5 + 0.1,
                    p.y + s.y * 0.5 - 0.36,
                    p.z + s.z * 0.46,
                ),
                0.09,
                0.09,
                pipe_c,
            );
        }
        // Barbed wire coils along the cap.
        let y = p.y + s.y * 0.5 + 0.34;
        for j in 0..(len / 0.85) as usize {
            let along = -len * 0.5 + 0.4 + j as f32 * 0.85;
            let q = if long_x {
                vec3(p.x + along, y, p.z)
            } else {
                vec3(p.x, y, p.z + along)
            };
            trim.ellipsoid(q, vec3(0.36, 0.15, 0.36), 7, 4, 0x394347);
            if j % 2 == 0 {
                trim.beam(q - Vec3::Y * 0.22, q + Vec3::Y * 0.2, 0.03, 0.03, 0x2c3539);
            }
        }
        // Warning placards on the wall face
        if long_x && h1(seed) > 0.35 {
            let x = p.x + (h1(seed + 3) - 0.5) * s.x * 0.6;
            let fz = p.z + s.z * 0.5 + 0.035;
            trim.brick(vec3(x, p.y + 0.2, fz), vec3(1.1, 0.72, 0.03), 0xc9c3ad);
            trim.brick(
                vec3(x, p.y + 0.2, fz + 0.02),
                vec3(0.86, 0.1, 0.02),
                t.accent,
            );
            trim.brick(
                vec3(x, p.y + 0.05, fz + 0.02),
                vec3(0.6, 0.08, 0.02),
                0x343e42,
            );
        }
    } else {
        // Low barrier: hazard band and pipe rail.
        let fz = p.z + s.z * 0.5 + 0.03;
        let fx = p.x + s.x * 0.5 + 0.03;
        let bands = (len / 0.7) as usize;
        for j in 0..bands {
            let c = if j % 2 == 0 { 0xd8b04e } else { 0x252a2c };
            let along = -len * 0.5 + 0.35 + j as f32 * 0.7;
            if long_x {
                trim.brick(
                    vec3(p.x + along, p.y - s.y * 0.5 + 0.3, fz),
                    vec3(0.34, 0.2, 0.035),
                    c,
                );
            } else {
                trim.brick(
                    vec3(fx, p.y - s.y * 0.5 + 0.3, p.z + along),
                    vec3(0.035, 0.2, 0.34),
                    c,
                );
            }
        }
        // Steel rail on top
        let rail_c = 0x7d8a8c;
        let top = p.y + s.y * 0.5 + 0.5;
        let posts = (len / 2.2).max(1.) as usize;
        for i in 0..=posts {
            let along = -len * 0.5 + 0.2 + i as f32 * (len - 0.4) / posts as f32;
            let q = if long_x {
                vec3(p.x + along, p.y + s.y * 0.5 + 0.25, p.z)
            } else {
                vec3(p.x, p.y + s.y * 0.5 + 0.25, p.z + along)
            };
            trim.beam(q - Vec3::Y * 0.25, q + Vec3::Y * 0.25, 0.06, 0.06, rail_c);
        }
        if long_x {
            for y in [top - 0.02, top - 0.3] {
                trim.beam(
                    vec3(p.x - s.x * 0.5 + 0.1, y, p.z),
                    vec3(p.x + s.x * 0.5 - 0.1, y, p.z),
                    0.055,
                    0.07,
                    rail_c,
                );
            }
        } else {
            for y in [top - 0.02, top - 0.3] {
                trim.beam(
                    vec3(p.x, y, p.z - s.z * 0.5 + 0.1),
                    vec3(p.x, y, p.z + s.z * 0.5 - 0.1),
                    0.07,
                    0.055,
                    rail_c,
                );
            }
        }
        let _ = glow;
    }
}

pub fn barrel(base: &mut Batch, trim: &mut Batch, p: Vec3, color: u32) {
    let dark = shade_u32(color, 0.72);
    base.drum(p, vec2(0.29, 0.29), 0.88, 0.96, 12, color);
    for y in [0.24, 0.58] {
        trim.drum(p + Vec3::Y * y, vec2(0.305, 0.305), 0.055, 1., 12, dark);
    }
    trim.drum(
        p + Vec3::Y * 0.86,
        vec2(0.26, 0.26),
        0.04,
        1.,
        12,
        shade_u32(color, 0.62),
    );
    trim.brick(p + vec3(0.1, 0.88, 0.05), vec3(0.1, 0.03, 0.1), 0x30383b);
}

pub fn pallet(base: &mut Batch, p: Vec3, yaw: f32) {
    let q = Quat::from_rotation_y(yaw);
    let wood = 0x7a6144;
    for i in 0..3 {
        base.obox(
            p + q * vec3((i as f32 - 1.) * 0.45, 0.06, 0.),
            vec3(0.14, 0.12, 1.05),
            q,
            shade_u32(wood, 0.78),
        );
    }
    for j in 0..6 {
        base.obox(
            p + q * vec3(0., 0.14, -0.45 + j as f32 * 0.18),
            vec3(1.15, 0.045, 0.14),
            q,
            if j % 2 == 0 {
                wood
            } else {
                shade_u32(wood, 1.1)
            },
        );
    }
}

pub fn crate_small(base: &mut Batch, trim: &mut Batch, p: Vec3, s: f32, yaw: f32, color: u32) {
    let q = Quat::from_rotation_y(yaw);
    let dark = shade_u32(color, 0.72);
    base.obox(p + Vec3::Y * (s * 0.5), vec3(s, s, s), q, color);
    for sx in [-1., 1.] {
        for sz in [-1., 1.] {
            trim.obox(
                p + Vec3::Y * (s * 0.5)
                    + q * vec3(sx * (s * 0.5 - 0.03), 0., sz * (s * 0.5 - 0.03)),
                vec3(0.07, s + 0.04, 0.07),
                q,
                dark,
            );
        }
    }
    trim.obox(
        p + Vec3::Y * (s * 0.5 + 0.01),
        vec3(s + 0.04, 0.05, s + 0.04),
        q,
        shade_u32(color, 1.12),
    );
}

pub fn traffic_cone(base: &mut Batch, trim: &mut Batch, p: Vec3) {
    base.brick(p + Vec3::Y * 0.025, vec3(0.42, 0.05, 0.42), 0x2c2f30);
    base.cone(p + Vec3::Y * 0.05, p + Vec3::Y * 0.72, 0.17, 10, 0xe06a34);
    trim.drum(
        p + Vec3::Y * 0.34,
        vec2(0.125, 0.125),
        0.12,
        0.72,
        10,
        0xe8e2d0,
    );
}

pub fn bollard(base: &mut Batch, trim: &mut Batch, p: Vec3) {
    base.drum(p, vec2(0.3, 0.3), 0.12, 0.85, 12, 0x3a4448);
    base.drum(p + Vec3::Y * 0.12, vec2(0.2, 0.2), 0.52, 0.82, 12, 0x4b5659);
    trim.drum(p + Vec3::Y * 0.64, vec2(0.28, 0.28), 0.14, 1., 12, 0x394346);
    trim.ellipsoid(p + Vec3::Y * 0.82, vec3(0.2, 0.12, 0.2), 10, 4, 0x505b5d);
    // rope loop
    trim.ellipsoid(
        p + vec3(0.28, 0.24, 0.05),
        vec3(0.2, 0.26, 0.12),
        9,
        4,
        0x9a8968,
    );
}

pub fn fence_run(base: &mut Batch, trim: &mut Batch, a: Vec3, b: Vec3, h: f32, color: u32) {
    let delta = b - a;
    let len = delta.length();
    if len < 0.1 {
        return;
    }
    let dir = delta / len;
    let n = (len / 2.4).max(1.) as usize;
    for i in 0..=n {
        let p = a + dir * (len * i as f32 / n as f32);
        base.drum(p, vec2(0.075, 0.075), h + 0.1, 0.7, 8, color);
        trim.drum(
            p + Vec3::Y * (h + 0.1),
            vec2(0.1, 0.1),
            0.06,
            0.6,
            8,
            shade_u32(color, 0.7),
        );
    }
    for y in [0.12, h * 0.52, h] {
        trim.beam(a + Vec3::Y * y, b + Vec3::Y * y, 0.045, 0.045, color);
    }
    // Sparse mesh diagonal wires.
    let wires = (len / 0.5) as usize;
    for i in 0..wires {
        let t0 = i as f32 / wires as f32;
        let p0 = a + dir * (len * t0);
        let t1 = ((i + 1) as f32 / wires as f32).min(1.);
        let p1 = a + dir * (len * t1);
        trim.beam(
            p0 + Vec3::Y * 0.14,
            p1 + Vec3::Y * h,
            0.014,
            0.014,
            shade_u32(color, 0.78),
        );
        trim.beam(
            p0 + Vec3::Y * h,
            p1 + Vec3::Y * 0.14,
            0.014,
            0.014,
            shade_u32(color, 0.78),
        );
    }
}

pub fn pipe_run(base: &mut Batch, trim: &mut Batch, pts: &[Vec3], radius: f32, color: u32) {
    for w in pts.windows(2) {
        base.soft(w[0], w[1], vec2(radius, radius), color);
        trim.ellipsoid(
            w[1],
            Vec3::splat(radius * 1.25),
            8,
            4,
            shade_u32(color, 0.72),
        );
    }
    let a = pts[0];
    let b = *pts.last().unwrap();
    let len = a.distance(b);
    let n = (len / 2.6).max(1.) as usize;
    let dir = (b - a).normalize_or_zero();
    for i in 0..=n {
        let p = a + dir * (len * i as f32 / n as f32);
        trim.brick(
            p - Vec3::Y * (radius + 0.07),
            vec3(0.1, radius + 0.16, 0.34),
            0x394347,
        );
    }
}

#[allow(clippy::too_many_arguments)]
pub fn sign_board(
    base: &mut Batch,
    trim: &mut Batch,
    glow: &mut Batch,
    p: Vec3,
    yaw: f32,
    color: u32,
    accent: u32,
    lit: bool,
) {
    let q = Quat::from_rotation_y(yaw);
    base.obox(p + Vec3::Y * 1.1, vec3(0.09, 2.2, 0.09), q, 0x4a5559);
    let board = p + Vec3::Y * 2.05;
    trim.obox(board, vec3(1.45, 0.95, 0.07), q, 0x2e383c);
    if lit {
        glow.obox(
            board + q * vec3(0., 0., 0.045),
            vec3(1.28, 0.78, 0.02),
            q,
            color,
        );
    } else {
        trim.obox(
            board + q * vec3(0., 0., 0.045),
            vec3(1.28, 0.78, 0.02),
            q,
            color,
        );
    }
    trim.obox(
        board + q * vec3(0., -0.1, 0.06),
        vec3(0.95, 0.13, 0.02),
        q,
        accent,
    );
    trim.obox(
        board + q * vec3(0., 0.14, 0.06),
        vec3(0.62, 0.07, 0.02),
        q,
        0x283236,
    );
}

pub fn ac_unit(base: &mut Batch, trim: &mut Batch, p: Vec3, yaw: f32, color: u32) {
    let q = Quat::from_rotation_y(yaw);
    base.obox(p + Vec3::Y * 0.4, vec3(1.05, 0.75, 0.5), q, color);
    trim.obox(
        p + Vec3::Y * 0.79,
        vec3(1.12, 0.08, 0.56),
        q,
        shade_u32(color, 0.72),
    );
    for j in 0..5 {
        trim.obox(
            p + Vec3::Y * (0.18 + j as f32 * 0.12) + q * vec3(0., 0., 0.26),
            vec3(0.84, 0.045, 0.035),
            q,
            0x323c40,
        );
    }
    base.drum(
        p + vec3(0.2, 0.9, 0.),
        vec2(0.09, 0.09),
        0.5,
        1.,
        8,
        0x4b5559,
    );
}

pub fn dumpster(base: &mut Batch, trim: &mut Batch, p: Vec3, yaw: f32, color: u32) {
    let q = Quat::from_rotation_y(yaw);
    base.obox(p + Vec3::Y * 0.55, vec3(1.85, 1.0, 1.05), q, color);
    trim.obox(
        p + Vec3::Y * 1.09,
        vec3(1.95, 0.1, 1.15),
        q,
        shade_u32(color, 0.68),
    );
    trim.obox(
        p + Vec3::Y * 1.16,
        vec3(1.8, 0.05, 1.0),
        q,
        shade_u32(color, 0.88),
    );
    for sx in [-0.7, 0.7] {
        trim.obox(
            p + q * vec3(sx, 0.78, 0.53),
            vec3(0.2, 0.12, 0.06),
            q,
            0x2c3538,
        );
    }
    for sx in [-0.78, 0.78] {
        for sz in [-0.42, 0.42] {
            base.drum(
                p + q * vec3(sx, 0., sz),
                vec2(0.07, 0.07),
                0.1,
                1.,
                8,
                0x252c2f,
            );
        }
    }
}

/// Steel lattice gantry crane used on the quay and floodgate sites.
#[allow(clippy::too_many_arguments)]
pub fn crane(
    base: &mut Batch,
    trim: &mut Batch,
    glow: &mut Batch,
    x: f32,
    z: f32,
    scale: f32,
    t: &Theme,
    seed: i32,
) {
    let steel = 0xc08d55;
    let dark = 0x7c5a3a;
    let leg_h = 13.0 * scale;
    let span = 6.4 * scale;
    let w = 0.36 * scale;
    for side in [-1., 1.] {
        for along in [-1., 1.] {
            let lx = x + side * span;
            let lz = z + along * 1.5 * scale;
            base.beam(vec3(lx, 0., lz), vec3(lx, leg_h, lz), w, w, steel);
            // diagonal braces
            trim.beam(
                vec3(lx, 0.3, lz),
                vec3(lx, leg_h * 0.5, z),
                0.12 * scale,
                0.12 * scale,
                dark,
            );
            trim.beam(
                vec3(lx, leg_h * 0.5, z),
                vec3(lx, leg_h, lz),
                0.12 * scale,
                0.12 * scale,
                dark,
            );
        }
        // side cross beam
        base.beam(
            vec3(x + side * span, leg_h * 0.5, z - 1.5 * scale),
            vec3(x + side * span, leg_h * 0.5, z + 1.5 * scale),
            0.18 * scale,
            0.18 * scale,
            dark,
        );
        base.beam(
            vec3(x + side * span, leg_h - 0.2, z - 1.7 * scale),
            vec3(x + side * span, leg_h - 0.2, z + 1.7 * scale),
            0.22 * scale,
            0.22 * scale,
            steel,
        );
    }
    // Portal beam across the top
    base.beam(
        vec3(x - span - 1.2 * scale, leg_h, z),
        vec3(x + span + 1.2 * scale, leg_h, z),
        0.3 * scale,
        0.34 * scale,
        steel,
    );
    // A-frame and boom
    let top = vec3(x - 2.2 * scale, leg_h + 4.2 * scale, z);
    for along in [-1., 1.] {
        base.beam(
            vec3(x - 1.2 * scale, leg_h, z + along * 1.3 * scale),
            top + vec3(0., 0., along * 0.3 * scale),
            0.2 * scale,
            0.2 * scale,
            steel,
        );
    }
    base.beam(
        vec3(x - 1.6 * scale, leg_h + 4.0 * scale, z),
        vec3(x + 12.5 * scale, leg_h + 6.0 * scale, z),
        0.16 * scale,
        0.22 * scale,
        shade_u32(steel, 1.08),
    );
    base.beam(
        vec3(x - 1.8 * scale, leg_h + 4.1 * scale, z),
        vec3(x + 12.5 * scale, leg_h + 6.0 * scale, z),
        0.05 * scale,
        0.05 * scale,
        0x3d4548,
    );
    base.beam(
        vec3(x - 5.4 * scale, leg_h + 1.0 * scale, z),
        top,
        0.16 * scale,
        0.16 * scale,
        steel,
    );
    base.brick(
        vec3(x - 5.6 * scale, leg_h + 0.55 * scale, z),
        vec3(2.0, 1.2, 1.6) * scale,
        0x8b755a,
    );
    // Trolley, cab and hoist
    let tx = x + (4.0 + h1(seed) * 4.0) * scale;
    let ty = leg_h + 4.0 * scale + (tx - x) * 0.16;
    trim.brick(
        vec3(tx, ty - 0.25 * scale, z),
        vec3(1.5, 0.42, 1.4) * scale,
        0x5c4b3a,
    );
    base.brick(
        vec3(tx + 0.7 * scale, ty - 1.25 * scale, z + 0.95 * scale),
        vec3(1.25, 1.35, 1.0) * scale,
        0xd8c39b,
    );
    if seed % 2 == 0 {
        glow.brick(
            vec3(tx + 0.7 * scale, ty - 1.15 * scale, z + 1.46 * scale),
            vec3(0.85, 0.5, 0.04) * scale,
            0xffe0a8,
        );
    }
    let hook_y = (5.0 + h1(seed + 5) * 3.0) * scale;
    for sx in [-0.4, 0.4] {
        trim.beam(
            vec3(tx + sx * scale, ty - 0.4 * scale, z),
            vec3(tx + sx * scale, hook_y + 0.5 * scale, z),
            0.035 * scale,
            0.035 * scale,
            0x2e3639,
        );
    }
    trim.brick(
        vec3(tx, hook_y + 0.4 * scale, z),
        vec3(0.9, 0.35, 0.5) * scale,
        0x4a4238,
    );
    trim.beam(
        vec3(tx, hook_y + 0.3 * scale, z),
        vec3(tx, hook_y - 0.4 * scale, z),
        0.1 * scale,
        0.1 * scale,
        0x30383b,
    );
    // Hanging container on some cranes
    if seed % 3 != 0 {
        let cw = 4.6 * scale;
        let ch = 2.3 * scale;
        let cy = hook_y - 0.4 * scale - ch * 0.5;
        let col = [0x9c5a48, 0x456d78, 0x8d7a4c][seed.unsigned_abs() as usize % 3];
        base.brick(vec3(tx, cy, z), vec3(cw, ch, 2.2 * scale), col);
        for j in 0..6 {
            trim.brick(
                vec3(
                    tx - cw * 0.5 + 0.3 + j as f32 * cw / 6.2,
                    cy,
                    z + 1.12 * scale,
                ),
                vec3(0.14 * scale, ch * 0.9, 0.06 * scale),
                shade_u32(col, 0.78),
            );
        }
        trim.beam(
            vec3(tx - cw * 0.42, cy + ch * 0.5, z),
            vec3(tx, hook_y + 0.3 * scale, z),
            0.04 * scale,
            0.04 * scale,
            0x2c3437,
        );
        trim.beam(
            vec3(tx + cw * 0.42, cy + ch * 0.5, z),
            vec3(tx, hook_y + 0.3 * scale, z),
            0.04 * scale,
            0.04 * scale,
            0x2c3437,
        );
    }
    // Aviation beacon
    let beacon = top + Vec3::Y * 0.35 * scale;
    base.beam(top, beacon, 0.06 * scale, 0.06 * scale, 0x3b4346);
    glow.ellipsoid(beacon, Vec3::splat(0.16 * scale), 8, 5, 0xff5a45);
    let _ = t;
}

/// Low-poly rock for desert and shoreline dressing.
pub fn rock(base: &mut Batch, p: Vec3, size: f32, color: u32, seed: i32) {
    let dark = shade_u32(color, 0.8);
    base.ellipsoid(
        p + vec3(0., size * 0.28, 0.),
        vec3(size, size * 0.55, size * 0.8),
        7,
        4,
        color,
    );
    base.ellipsoid(
        p + vec3(size * 0.55, size * 0.16, size * 0.2),
        vec3(size * 0.5, size * 0.34, size * 0.5),
        6,
        4,
        dark,
    );
    if seed % 2 == 0 {
        base.ellipsoid(
            p + vec3(-size * 0.45, size * 0.12, -size * 0.15),
            vec3(size * 0.42, size * 0.28, size * 0.4),
            6,
            4,
            shade_u32(color, 0.9),
        );
    }
}

/// Saguaro-style cactus assembled from rounded segments.
pub fn cactus(base: &mut Batch, p: Vec3, h: f32, color: u32) {
    let dark = shade_u32(color, 0.82);
    base.soft(p, p + Vec3::Y * h, vec2(0.16, 0.16), color);
    base.ellipsoid(p + Vec3::Y * h, vec3(0.16, 0.2, 0.16), 8, 4, dark);
    let arm = |b: &mut Batch, y: f32, side: f32, len: f32| {
        let a = p + vec3(side * 0.16, y, 0.);
        let b1 = p + vec3(side * 0.48, y + 0.18, 0.);
        let c = b1 + Vec3::Y * len;
        b.soft(a, b1, vec2(0.105, 0.105), color);
        b.soft(b1, c, vec2(0.105, 0.105), color);
        b.ellipsoid(c, vec3(0.105, 0.13, 0.105), 8, 4, dark);
    };
    arm(base, h * 0.42, -1., h * 0.3);
    arm(base, h * 0.52, 1., h * 0.24);
}

/// Dry desert shrub: a few crossed fronds.
pub fn shrub(base: &mut Batch, p: Vec3, size: f32, color: u32) {
    for i in 0..6 {
        let a = i as f32 * 1.047 + size * 3.1;
        let d = vec3(a.cos(), 0., a.sin());
        let tip = p + d * size + Vec3::Y * size * (0.55 + 0.25 * (i as f32).sin());
        let root = p + Vec3::Y * 0.05;
        base.beam(root, tip, 0.04 * size, 0.022 * size, color);
        for j in 0..5 {
            let at = root.lerp(tip, 0.25 + j as f32 * 0.14);
            let across = d.cross(Vec3::Y) * if j % 2 == 0 { 1. } else { -1. };
            let mid = at + size * (d * 0.08 + across * 0.14 + Vec3::Y * 0.15);
            let end = mid + size * (d * 0.14 + across * 0.16 + Vec3::Y * 0.03);
            let width = d * size * 0.064;
            base.quad(
                [at, mid - width, end, mid + width],
                [
                    ink(shade_u32(color, 0.38)),
                    ink(color),
                    ink(shade_u32(color, 1.32)),
                    ink(shade_u32(color, 0.67)),
                ],
            );
        }
        base.beam(
            tip,
            tip + d * size * 0.3 - Vec3::Y * 0.08,
            0.04 * size,
            0.035 * size,
            shade_u32(color, 0.82),
        );
    }
}

/// Flat solar panel array on a steel frame.
pub fn solar_panel(_base: &mut Batch, trim: &mut Batch, p: Vec3, yaw: f32) {
    let q = Quat::from_rotation_y(yaw);
    for sx in [-1.2, 1.2] {
        trim.beam(
            p + q * vec3(sx, 0., -0.5),
            p + q * vec3(sx, 1.1, -0.5),
            0.08,
            0.08,
            0x5a6468,
        );
        trim.beam(
            p + q * vec3(sx, 0., 0.5),
            p + q * vec3(sx, 0.55, 0.5),
            0.08,
            0.08,
            0x5a6468,
        );
    }
    let tilt = Quat::from_rotation_x(0.42);
    let qq = q * tilt;
    trim.obox(
        p + q * vec3(0., 1.0, 0.),
        vec3(3.1, 0.09, 1.9),
        qq,
        0x232d38,
    );
    for i in 0..5 {
        for j in 0..3 {
            trim.obox(
                p + q * vec3(-1.2 + i as f32 * 0.6, 1.055, -0.58 + j as f32 * 0.58),
                vec3(0.54, 0.02, 0.52),
                qq,
                0x2e4a6b,
            );
        }
    }
}

/// Tall antenna mast with cross arms and a red obstruction beacon.
pub fn mast(base: &mut Batch, trim: &mut Batch, glow: &mut Batch, p: Vec3, h: f32, color: u32) {
    let red = 0xb4533f;
    let white = 0xd7d2c2;
    let seg = 8;
    for i in 0..seg {
        let y0 = h * i as f32 / seg as f32;
        let y1 = h * (i + 1) as f32 / seg as f32;
        let w = 0.34 - 0.2 * i as f32 / seg as f32;
        base.beam(
            p + Vec3::Y * y0,
            p + Vec3::Y * y1,
            w,
            w,
            if i % 2 == 0 { red } else { white },
        );
    }
    for i in 1..4 {
        let y = h * i as f32 / 4.2;
        let span = 1.5 - i as f32 * 0.25;
        trim.beam(
            p + vec3(-span, y, 0.),
            p + vec3(span, y, 0.),
            0.07,
            0.07,
            0x8a8f8c,
        );
        trim.beam(
            p + vec3(0., y, -span),
            p + vec3(0., y, span),
            0.07,
            0.07,
            0x8a8f8c,
        );
    }
    glow.ellipsoid(p + Vec3::Y * (h + 0.18), Vec3::splat(0.22), 8, 5, 0xff5a45);
    let _ = color;
}

/// Potted / wall-mounted relay horn speaker.
pub fn horn(base: &mut Batch, trim: &mut Batch, p: Vec3, yaw: f32, color: u32) {
    let q = Quat::from_rotation_y(yaw);
    trim.beam(p, p + q * vec3(0., 0.25, 0.), 0.06, 0.06, 0x3c4548);
    base.cone(
        p + q * vec3(0., 0.25, 0.),
        p + q * vec3(0., 0.32, 0.55),
        0.26,
        10,
        color,
    );
    trim.ellipsoid(
        p + q * vec3(0., 0.32, 0.5),
        vec3(0.16, 0.16, 0.06),
        8,
        4,
        0x2a3337,
    );
}
