use crate::atmosphere::Theme;
use crate::geometry::{ink, mixc, with_alpha, Batch};
use crate::props;
use macroquad::prelude::*;

/// Hero structures that define each site's silhouette.
pub fn structures(
    id: usize,
    base: &mut Batch,
    trim: &mut Batch,
    glow: &mut Batch,
    halo: &mut Batch,
    t: &Theme,
) {
    match id {
        0 => quay(base, trim, glow, halo, t),
        1 => array(base, trim, glow, halo, t),
        2 => floodgate(base, trim, glow, halo, t),
        3 => cold_store(base, trim, glow, halo, t),
        _ => relay_hill(base, trim, glow, halo, t),
    }
}

/// Cold Store (BLACKFROST DEPOT): insulated warehouses, cryo tanks, an
/// icebreaker in the basin and broken ice sheets on the water.
fn cold_store(base: &mut Batch, trim: &mut Batch, glow: &mut Batch, halo: &mut Batch, t: &Theme) {
    let frost = 0xd7e5ea;
    let wall = 0x7b929e;
    let dark = 0x3f4f58;
    // Refrigerated warehouse row beyond the west wall.
    for (i, z) in [-43.0f32, -22.0, -1.0].iter().enumerate() {
        let x = -28.5;
        base.brick(vec3(x, 4.2, *z), vec3(12.6, 8.4, 16.4), wall);
        base.brick(vec3(x, 8.55, *z), vec3(13.2, 0.45, 17.0), frost);
        base.brick(vec3(x, 0.45, *z), vec3(13.0, 0.9, 16.8), dark);
        for y in [3.1, 6.1] {
            trim.brick(vec3(x + 6.34, y, *z), vec3(0.12, 0.22, 16.0), 0x9bb0ba);
        }
        // Roller doors facing the yard.
        for j in 0..2 {
            let dz = *z - 3.6 + j as f32 * 7.2;
            base.brick(vec3(x + 6.34, 2.6, dz), vec3(0.16, 4.0, 4.2), 0x516671);
            for k in 0..6 {
                trim.brick(
                    vec3(x + 6.44, 0.9 + k as f32 * 0.62, dz),
                    vec3(0.08, 0.1, 4.0),
                    0x394852,
                );
            }
            glow.brick(vec3(x + 6.43, 5.3, dz), vec3(0.06, 0.34, 1.6), 0x9fe6ff);
        }
        // Roof chillers and fans.
        for j in 0..3 {
            let cz = *z - 5.4 + j as f32 * 5.4;
            base.brick(vec3(x - 1.5, 9.25, cz), vec3(2.8, 0.9, 2.4), 0x526672);
            trim.brick(vec3(x - 1.5, 9.74, cz), vec3(2.2, 0.12, 2.2), 0x2c3a42);
            trim.drum(
                vec3(x - 1.5, 9.8, cz),
                vec2(0.9, 0.9),
                0.14,
                1.,
                12,
                0x71868f,
            );
        }
        if i == 0 {
            base.brick(vec3(x - 4.6, 9.8, *z + 3.2), vec3(1.4, 2.4, 1.4), dark);
            glow.brick(
                vec3(x - 4.6, 11.08, *z + 3.2),
                vec3(0.5, 0.16, 0.5),
                0x9fe6ff,
            );
        }
    }
    // Cryo storage tanks on the north-west apron.
    for (x, z, r, h) in [
        (-27.5f32, -57.5f32, 2.6f32, 6.4f32),
        (-35.0, -56.5, 2.2, 5.4),
    ] {
        base.drum(vec3(x, 0., z), vec2(r, r), h, 1., 16, 0x9db4be);
        base.drum(
            vec3(x, h, z),
            vec2(r * 0.94, r * 0.94),
            0.6,
            0.82,
            16,
            0x738892,
        );
        for y in [1.2, 3.4, 5.2] {
            trim.drum(
                vec3(x, y, z),
                vec2(r + 0.04, r + 0.04),
                0.16,
                1.,
                16,
                0x516672,
            );
        }
        trim.beam(
            vec3(x, h + 0.5, z),
            vec3(x, h + 1.8, z),
            0.24,
            0.24,
            0x44545d,
        );
        trim.beam(
            vec3(x - 1.5, h + 1.8, z),
            vec3(x + 1.5, h + 1.8, z),
            0.2,
            0.2,
            0x44545d,
        );
        glow.ellipsoid(vec3(x, h + 1.95, z), Vec3::splat(0.16), 8, 4, 0x9fe6ff);
    }
    props::pipe_run(
        base,
        trim,
        &[
            vec3(-27.5, 4.2, -57.5),
            vec3(-21.0, 4.2, -57.5),
            vec3(-21.0, 5.6, -51.5),
            vec3(-21.0, 5.6, -31.0),
        ],
        0.22,
        0xb9cbd2,
    );
    // Icebreaker moored in the basin: red hull, white superstructure, deck crane.
    let sx = 36.5;
    let sz = -22.0;
    base.brick(vec3(sx, 0.85, sz), vec3(8.6, 2.2, 34.0), 0x9c4038);
    base.brick(vec3(sx, 2.05, sz), vec3(9.1, 0.5, 34.6), 0x30414c);
    base.brick(vec3(sx, -0.35, sz), vec3(8.0, 0.5, 33.4), 0x1d2c36);
    base.cone(
        vec3(sx, 0.85, sz - 17.0),
        vec3(sx, 0.85, sz - 24.5),
        4.3,
        12,
        0x9c4038,
    );
    base.cone(
        vec3(sx, 2.05, sz - 17.0),
        vec3(sx, 2.05, sz - 22.2),
        4.4,
        12,
        0x30414c,
    );
    base.cone(
        vec3(sx, -0.35, sz - 16.7),
        vec3(sx, -0.35, sz - 23.4),
        3.9,
        12,
        0x1d2c36,
    );
    // Bridge block near the stern.
    base.brick(vec3(sx, 3.3, sz + 10.4), vec3(6.4, 2.2, 8.2), 0xd5e0e4);
    base.brick(vec3(sx, 3.45, sz + 10.4), vec3(6.6, 0.42, 8.4), 0x496273);
    base.brick(vec3(sx, 4.9, sz + 10.0), vec3(5.2, 1.5, 5.4), 0xc8d4d8);
    base.brick(vec3(sx, 5.78, sz + 10.0), vec3(5.7, 0.26, 5.9), 0x3d5260);
    base.brick(vec3(sx, 5.15, sz + 6.86), vec3(4.2, 0.62, 0.06), 0x223c4a);
    for side in [-1.0f32, 1.0] {
        for j in 0..4 {
            glow.brick(
                vec3(sx + side * 2.68, 3.62, sz + 7.6 + j as f32 * 1.6),
                vec3(0.04, 0.56, 0.92),
                if j == 1 { 0xffd892 } else { 0xbfe9ff },
            );
        }
    }
    // Funnel and mast.
    base.drum(
        vec3(sx, 5.9, sz + 13.6),
        vec2(0.64, 0.64),
        2.2,
        0.92,
        12,
        0xd5e0e4,
    );
    base.drum(
        vec3(sx, 7.7, sz + 13.6),
        vec2(0.68, 0.68),
        0.42,
        1.,
        12,
        0x3f6f8b,
    );
    trim.beam(
        vec3(sx, 6.3, sz + 8.8),
        vec3(sx, 11.4, sz + 8.8),
        0.1,
        0.1,
        0x93a2a8,
    );
    trim.beam(
        vec3(sx - 1.2, 9.6, sz + 8.8),
        vec3(sx + 1.2, 9.6, sz + 8.8),
        0.06,
        0.06,
        0x93a2a8,
    );
    glow.ellipsoid(vec3(sx, 11.55, sz + 8.8), Vec3::splat(0.18), 8, 4, 0x9fe6ff);
    // Angled deck crane amidships.
    base.beam(
        vec3(sx - 2.4, 2.4, sz - 3.0),
        vec3(sx - 2.4, 7.4, sz - 3.0),
        0.34,
        0.34,
        0xd0a04a,
    );
    base.beam(
        vec3(sx - 2.4, 7.2, sz - 3.0),
        vec3(sx - 1.2, 9.2, sz - 10.5),
        0.26,
        0.26,
        0xd0a04a,
    );
    trim.beam(
        vec3(sx - 1.2, 9.2, sz - 10.5),
        vec3(sx - 1.2, 3.4, sz - 10.5),
        0.05,
        0.05,
        0x262e32,
    );
    base.brick(
        vec3(sx - 1.2, 3.2, sz - 10.5),
        vec3(1.1, 0.7, 0.9),
        0x3b464c,
    );
    // Broken ice sheets and floes in the basin.
    for (x, z, rx, rz) in [
        (24.0f32, -34.0f32, 2.6f32, 3.8f32),
        (23.5, -8.0, 2.2, 3.1),
        (45.0, -30.0, 3.4, 2.4),
        (44.0, -6.0, 2.8, 3.6),
        (28.0, 4.0, 3.0, 2.2),
        (25.5, -46.0, 2.4, 2.9),
        (47.0, -44.0, 3.2, 2.6),
        (42.0, 6.0, 2.2, 2.0),
    ] {
        base.ellipsoid(vec3(x, -0.3, z), vec3(rx, 0.12, rz), 9, 3, frost);
        trim.ellipsoid(
            vec3(x + rx * 0.2, -0.26, z - rz * 0.1),
            vec3(rx * 0.6, 0.06, rz * 0.55),
            8,
            3,
            0xb7d4de,
        );
    }
    halo.ellipsoid_c(
        vec3(sx, 11.55, sz + 8.8),
        Vec3::splat(1.2),
        10,
        5,
        with_alpha(ink(0x9fe6ff), 0.14),
    );
    let _ = t;
}

/// Signal Hill (VESPER RELAY HILL): rocky ridge crowned by a relay tower,
/// radome, bunker and secondary masts.
fn relay_hill(base: &mut Batch, trim: &mut Batch, glow: &mut Batch, halo: &mut Batch, t: &Theme) {
    // Ridge and summit plateau outside the north perimeter.
    let stone = 0x6f5a58;
    let dark = 0x54454a;
    for (x, z, rx, ry, rz, c) in [
        (-32.0f32, -70.0f32, 16.0f32, 6.5f32, 12.0f32, 0x665354u32),
        (-14.0, -68.0, 15.0, 8.2, 12.0, stone),
        (4.0, -70.0, 18.0, 9.2, 13.0, 0x76605e),
        (22.0, -69.0, 15.0, 8.0, 12.0, stone),
        (38.0, -72.0, 15.0, 6.8, 11.0, 0x665354),
        (2.0, -62.0, 12.0, 4.4, 8.0, dark),
        (-6.0, -65.0, 11.0, 5.6, 9.0, 0x7d6661),
    ] {
        base.ellipsoid(vec3(x, 0., z), vec3(rx, ry, rz), 14, 6, c);
    }
    // Rock plinth under the summit deck.
    base.brick(vec3(0., 4.45, -68.0), vec3(14.4, 8.9, 7.2), 0x5b4a4e);
    // Summit deck.
    base.brick(vec3(0., 9.0, -68.0), vec3(15.0, 0.8, 7.6), 0x6a666a);
    base.brick(vec3(0., 9.42, -68.0), vec3(15.6, 0.14, 8.2), 0x4e4c54);
    // Operations bunker with teal windows.
    base.brick(vec3(-1.0, 10.1, -70.2), vec3(7.6, 1.9, 3.8), 0x7d6c70);
    base.brick(vec3(-1.0, 11.14, -70.2), vec3(8.0, 0.28, 4.2), 0x4c4349);
    for j in 0..4 {
        glow.brick(
            vec3(-3.6 + j as f32 * 1.8, 10.35, -68.28),
            vec3(1.1, 0.46, 0.05),
            0x7ddbc9,
        );
    }
    trim.beam(
        vec3(2.8, 11.2, -70.2),
        vec3(2.8, 15.6, -70.2),
        0.1,
        0.1,
        0x8a8f92,
    );
    glow.ellipsoid(vec3(2.8, 15.72, -70.2), Vec3::splat(0.16), 8, 4, 0xff5a45);
    // Radome on a short tower.
    let rx = -5.6;
    let rz = -66.6;
    base.drum(vec3(rx, 9.4, rz), vec2(1.5, 1.5), 2.3, 0.9, 12, 0x77737a);
    for j in 0..3 {
        trim.beam(
            vec3(rx + 1.25, 9.6 + j as f32 * 0.7, rz + 1.0),
            vec3(rx + 0.95, 11.3, rz + 1.0),
            0.12,
            0.12,
            0x4a474f,
        );
    }
    base.ellipsoid(vec3(rx, 13.6, rz), Vec3::splat(2.5), 16, 8, 0xd8d5d2);
    trim.drum(vec3(rx, 11.2, rz), vec2(2.52, 2.52), 0.14, 1., 16, 0x9c9798);
    trim.drum(vec3(rx, 13.5, rz), vec2(2.54, 2.54), 0.1, 1., 16, 0xb0aaab);
    glow.ellipsoid(vec3(rx, 16.18, rz), Vec3::splat(0.14), 8, 4, 0xff5a45);
    // Main relay tower with stacked antenna bays.
    let tx = 4.8;
    let tz = -68.2;
    let legs = 1.5f32;
    let top = 28.5f32;
    for sx in [-1.0f32, 1.0] {
        for sz in [-1.0f32, 1.0] {
            let a = vec3(tx + sx * legs, 9.4, tz + sz * legs);
            let b = vec3(tx + sx * 0.42, top, tz + sz * 0.42);
            base.beam(a, b, 0.18, 0.18, 0x8d847e);
        }
    }
    for i in 0..7 {
        let y0 = 9.4 + (top - 9.4) * i as f32 / 7.;
        let y1 = 9.4 + (top - 9.4) * (i + 1) as f32 / 7.;
        let w0 = legs * (1. - 0.72 * i as f32 / 7.);
        let w1 = legs * (1. - 0.72 * (i + 1) as f32 / 7.);
        for (ax, az) in [(1.0f32, 0.0f32), (0.0f32, 1.0f32)] {
            trim.beam(
                vec3(tx - w0 * ax, y0, tz - w0 * az),
                vec3(tx + w1 * ax, y1, tz + w1 * az),
                0.09,
                0.09,
                0x6f6864,
            );
            trim.beam(
                vec3(tx + w0 * ax, y0, tz - w0 * az),
                vec3(tx - w1 * ax, y1, tz + w1 * az),
                0.09,
                0.09,
                0x6f6864,
            );
        }
    }
    // Antenna bays and a large dish slung on the tower.
    for (i, y) in [14.5f32, 18.8, 23.0].iter().enumerate() {
        let w = 2.6 - i as f32 * 0.5;
        trim.beam(
            vec3(tx - w, *y, tz),
            vec3(tx + w, *y, tz),
            0.16,
            0.16,
            0x9a938c,
        );
        for k in 0..3 {
            let ax = tx - w + 0.5 + k as f32 * (w * 2. - 1.0) / 2.;
            base.drum(vec3(ax, *y, tz), vec2(0.18, 0.18), 1.5, 0.9, 8, 0xb9b2aa);
            glow.brick(vec3(ax, *y + 1.55, tz), vec3(0.22, 0.16, 0.22), 0x7ddbc9);
        }
    }
    // Dish reflector facing the valley.
    let dish = vec3(tx - 1.9, 20.2, tz + 1.4);
    let q = Quat::from_rotation_x(0.35) * Quat::from_rotation_y(0.4);
    let rim = |j: usize| {
        let a = j as f32 * std::f32::consts::TAU / 12.;
        dish + q * vec3(a.cos() * 1.25, a.sin() * 1.25, 0.38)
    };
    for j in 0..12 {
        let p0 = rim(j);
        let p1 = rim(j + 1);
        trim.beam(p0, p1, 0.08, 0.08, 0x9fa4a0);
        trim.beam(dish, dish + (p0 - dish) * 0.85, 0.045, 0.045, 0x8b8f8c);
    }
    glow.ellipsoid(
        dish + q * vec3(0., 0., 0.55),
        Vec3::splat(0.22),
        8,
        4,
        0x7ddbc9,
    );
    // Tower cap and beacon.
    base.cone(
        vec3(tx, top, tz),
        vec3(tx, top + 4.2, tz),
        0.55,
        10,
        0x8d847e,
    );
    glow.ellipsoid(vec3(tx, top + 4.45, tz), Vec3::splat(0.3), 10, 5, 0xff5a45);
    halo.ellipsoid_c(
        vec3(tx, top + 4.45, tz),
        Vec3::splat(1.3),
        10,
        5,
        with_alpha(ink(0xff5a45), 0.16),
    );
    props::fence_run(
        base,
        trim,
        vec3(-12., 1., -60.),
        vec3(12., 1., -60.),
        1.8,
        0x69787c,
    );
    props::horn(base, trim, vec3(-17., 9., -64.5), 0.4, 0x8c9795);
    // Secondary masts flanking the ridge.
    props::mast(base, trim, glow, vec3(-17.0, 2.2, -64.5), 16.0, 0);
    props::mast(base, trim, glow, vec3(19.0, 2.0, -65.5), 19.0, 0);
    props::mast(base, trim, glow, vec3(31.0, 1.2, -68.0), 13.0, 0);
    // Cables down the ridge toward the yard.
    trim.cable(
        vec3(tx - 1.0, 13.8, tz + 1.4),
        vec3(19.0, 12.0, -65.5),
        3.2,
        0.06,
        0x2c2a30,
        10,
    );
    trim.cable(
        vec3(tx - 1.0, 18.0, tz + 1.4),
        vec3(-17.0, 10.5, -64.5),
        3.6,
        0.06,
        0x2c2a30,
        10,
    );
    let _ = t;
}

fn quay(base: &mut Batch, trim: &mut Batch, glow: &mut Batch, halo: &mut Batch, t: &Theme) {
    // Gantry cranes beyond the north wall.
    for (i, x) in [-27.0f32, -3.0, 25.0].iter().enumerate() {
        props::crane(base, trim, glow, *x, -64.0, 1.08, t, i as i32 + 1);
    }
    // Moored freighter in the basin to the east.
    let sx = 36.0;
    let sz = -21.0;
    // Hull
    base.brick(vec3(sx, 0.95, sz), vec3(9.0, 2.6, 38.0), 0x2c3e4a);
    base.brick(vec3(sx, 2.32, sz), vec3(9.4, 0.22, 38.4), 0x7c4a3d);
    base.brick(vec3(sx, -0.35, sz), vec3(8.4, 0.5, 37.4), 0x1d2c36);
    for z in [-39.0, -3.0] {
        base.cone(
            vec3(sx, 1.0, z),
            vec3(sx, 1.0, z + if z < -20. { -2.6 } else { 2.6 }),
            3.2,
            8,
            0x2c3e4a,
        );
    }
    // Deck houses and container stacks
    base.brick(vec3(sx, 3.35, sz + 13.0), vec3(7.6, 2.1, 8.4), 0xd8d2bd);
    base.brick(vec3(sx, 4.65, sz + 13.0), vec3(8.0, 0.5, 8.8), 0x5b6a70);
    base.brick(vec3(sx, 5.6, sz + 12.2), vec3(6.2, 1.5, 5.6), 0xcac3ab);
    base.brick(vec3(sx, 6.5, sz + 12.2), vec3(6.7, 0.22, 6.1), 0x4c5a60);
    for i in 0..5 {
        glow.brick(
            vec3(sx - 2.6 + i as f32 * 1.3, 5.55, sz + 15.02),
            vec3(0.82, 0.5, 0.04),
            0xffd892,
        );
    }
    for i in 0..4 {
        glow.brick(
            vec3(sx - 2.1 + i as f32 * 1.4, 4.0, sz + 17.23),
            vec3(0.8, 0.45, 0.04),
            0xffcf86,
        );
    }
    base.brick(
        vec3(sx + 1.5, 7.7, sz + 11.0),
        vec3(1.5, 2.2, 1.7),
        0x3b464c,
    );
    base.brick(
        vec3(sx + 1.5, 8.88, sz + 11.0),
        vec3(1.6, 0.16, 1.8),
        0x232b2f,
    );
    trim.beam(
        vec3(sx + 1.5, 8.9, sz + 11.0),
        vec3(sx + 1.5, 11.2, sz + 11.0),
        0.12,
        0.12,
        0x6b7477,
    );
    glow.brick(
        vec3(sx + 1.5, 11.28, sz + 11.0),
        vec3(0.16, 0.16, 0.16),
        0xff6a4d,
    );
    // Deck container rows
    let cols = [0x9b5847, 0x466f7a, 0x8a7a4e, 0x5a6f55];
    for row in 0..2 {
        for j in 0..5 {
            let cx = sx - 2.4 + row as f32 * 4.7;
            let cz = sz - 16.0 + j as f32 * 5.2;
            for lvl in 0..2 {
                let c = cols[(row + j + lvl) % cols.len()];
                base.brick(
                    vec3(cx, 2.95 + lvl as f32 * 2.62, cz),
                    vec3(4.2, 2.5, 4.9),
                    c,
                );
                for k in 0..7 {
                    trim.brick(
                        vec3(
                            cx - 1.9 + k as f32 * 0.63,
                            2.95 + lvl as f32 * 2.62,
                            cz + 2.47,
                        ),
                        vec3(0.16, 2.3, 0.05),
                        props::shade_u32(c, 0.78),
                    );
                }
            }
        }
    }
    // Mooring lines to the quay bollards.
    for z in [-34.0, -10.0] {
        base.cable(
            vec3(20.0, 0.85, z),
            vec3(sx - 4.6, 2.35, z + 2.5),
            0.5,
            0.045,
            0x9d8d6c,
            8,
        );
    }
    // Warehouse roofs along the west side.
    for (i, z) in [-44.0f32, -20.0, 2.0].iter().enumerate() {
        let x = -27.5;
        base.brick(vec3(x, 2.4, *z), vec3(12.0, 4.8, 16.0), 0x5d6f77);
        base.brick(vec3(x, 4.95, *z), vec3(12.4, 0.3, 16.4), 0x3d4b52);
        for j in 0..4 {
            let sz = *z - 5.4 + j as f32 * 3.6;
            trim.obox(
                vec3(x + 1.5, 5.55, sz),
                vec3(5.2, 0.16, 2.6),
                Quat::from_rotation_z(0.18),
                0x6f858c,
            );
            if (i + j) % 2 == 0 {
                glow.brick(vec3(x - 3.2, 5.5, sz), vec3(1.1, 0.12, 2.2), 0xd7b784);
            }
        }
        for j in 0..3 {
            glow.brick(
                vec3(x + 6.03, 3.4, *z - 4.2 + j as f32 * 4.2),
                vec3(0.04, 0.7, 1.6),
                0xf0c684,
            );
        }
    }
    // Lighthouse on the breakwater.
    let lx = 62.0;
    let lz = -68.0;
    base.drum(vec3(lx, -0.4, lz), vec2(1.7, 1.7), 9.0, 0.72, 14, 0xe4dfd0);
    for i in 0..4 {
        trim.drum(
            vec3(lx, 0.4 + i as f32 * 2.3, lz),
            vec2(1.72 - i as f32 * 0.12, 1.72 - i as f32 * 0.12),
            1.0,
            0.86,
            14,
            0xa8503f,
        );
    }
    glow.drum(vec3(lx, 8.6, lz), vec2(1.15, 1.15), 1.1, 1., 12, 0xffe6a8);
    base.cone(vec3(lx, 9.7, lz), vec3(lx, 11.4, lz), 1.5, 12, 0x3a474d);
    halo.cone_c(
        vec3(lx, 9.2, lz),
        vec3(lx + 26.0, 7.5, lz + 10.0),
        3.4,
        12,
        with_alpha(ink(0xffe2a8), 0.07),
    );
    halo.ellipsoid_c(
        vec3(lx, 9.15, lz),
        vec3(1.9, 1.9, 1.9),
        10,
        5,
        with_alpha(ink(0xffe2a8), 0.14),
    );
}

fn array(base: &mut Batch, trim: &mut Batch, glow: &mut Batch, halo: &mut Batch, t: &Theme) {
    // Three large relay dishes outside the perimeter.
    for (i, (x, z, r)) in [
        (-27.0f32, -58.0f32, 3.6f32),
        (-2.0, -62.0, 4.0),
        (24.0, -59.0, 3.4),
    ]
    .iter()
    .enumerate()
    {
        let yaw = [-0.5f32, 0.15, 0.65][i];
        static_dish(
            base,
            trim,
            glow,
            vec3(*x, 0., *z),
            9.5,
            *r,
            yaw,
            0.72 + i as f32 * 0.05,
        );
    }
    // Communications mast with red beacon.
    props::mast(base, trim, glow, vec3(-23.5, 0., -40.0), 23.0, 0);
    props::mast(base, trim, glow, vec3(23.5, 0., -12.0), 15.0, 0);
    // Fuel storage tanks.
    for (x, z, r, h) in [(-27.0, -14.0, 3.6, 5.4), (-28.0, -3.0, 2.8, 4.4)] {
        base.drum(vec3(x, 0., z), vec2(r, r), h, 1., 16, 0xb9ad93);
        base.drum(
            vec3(x, h, z),
            vec2(r * 1.02, r * 1.02),
            0.28,
            0.86,
            16,
            0x8e8168,
        );
        for j in 0..3 {
            trim.drum(
                vec3(x, 0.6 + j as f32 * 1.5, z),
                vec2(r + 0.04, r + 0.04),
                0.12,
                1.,
                16,
                0x6f6a5c,
            );
        }
        trim.beam(
            vec3(x, h + 0.2, z),
            vec3(x, h + 0.9, z),
            0.16,
            0.16,
            0x5a6468,
        );
    }
    props::pipe_run(
        base,
        trim,
        &[
            vec3(-26.4, 0.8, -14.0),
            vec3(-22.5, 0.8, -14.0),
            vec3(-22.5, 0.8, -10.0),
        ],
        0.16,
        0x8b7a5e,
    );
    // Solar field to the east beyond the wall.
    for i in 0..7 {
        props::solar_panel(base, trim, vec3(24.0, 0., 2.0 - i as f32 * 5.4), 0.1);
    }
    // Control bunker roof antennas.
    let _ = halo;
    let _ = glow;
    let _ = t;
}

#[allow(clippy::too_many_arguments)]
fn static_dish(
    base: &mut Batch,
    trim: &mut Batch,
    glow: &mut Batch,
    p: Vec3,
    tower_h: f32,
    radius: f32,
    yaw: f32,
    tilt: f32,
) {
    // Lattice tower
    let legs = 1.5;
    for sx in [-1., 1.] {
        for sz in [-1., 1.] {
            let a = p + vec3(sx * legs, 0., sz * legs);
            let b = p + vec3(sx * legs * 0.42, tower_h, sz * legs * 0.42);
            base.beam(a, b, 0.16, 0.16, 0xb8ac96);
        }
    }
    for i in 0..5 {
        let y = tower_h * i as f32 / 5.2;
        let w = legs * (1. - 0.58 * i as f32 / 5.);
        for (ax, az) in [(1., 0.), (0., 1.)] {
            trim.beam(
                p + vec3(-w * ax, y, -w * az),
                p + vec3(w * ax, y + tower_h / 6., w * az),
                0.09,
                0.09,
                0x8b7a66,
            );
        }
    }
    trim.brick(p + Vec3::Y * tower_h, vec3(1.5, 0.3, 1.5), 0x5f6662);
    // Dish bowl facing yaw/tilt (toward the sky and outward).
    let center = p + Vec3::Y * (tower_h + 1.4);
    let dir = vec3(yaw.sin() * tilt.cos(), tilt.sin(), -yaw.cos() * tilt.cos()).normalize();
    let up = vec3(0.3, 1., 0.15);
    let right = dir.cross(up).normalize_or_zero();
    let down = right.cross(dir);
    // Build bowl as stacked rings around the axis, apex at the back.
    let rings = 4usize;
    let sides = 16usize;
    for r in 0..rings {
        let t0 = r as f32 / rings as f32;
        let t1 = (r + 1) as f32 / rings as f32;
        let rad0 = radius * t0;
        let rad1 = radius * t1;
        let z0 = radius * 0.34 * (t0 * t0);
        let z1 = radius * 0.34 * (t1 * t1);
        for j in 0..sides {
            let a0 = j as f32 * std::f32::consts::TAU / sides as f32;
            let a1 = (j + 1) as f32 * std::f32::consts::TAU / sides as f32;
            let point = |rad: f32, zz: f32, a: f32| {
                center + dir * zz + right * (a.cos() * rad) + down * (a.sin() * rad)
            };
            let pts = [
                point(rad0, z0, a0),
                point(rad1, z1, a0),
                point(rad1, z1, a1),
                point(rad0, z0, a1),
            ];
            let c = if (r + j) % 2 == 0 { 0x9fabb0 } else { 0x8d999f };
            let mid = (pts[0] + pts[1] + pts[2] + pts[3]) * 0.25;
            let radial = (right * a0.cos() + down * a0.sin()) * (0.25 + t0 * 0.4);
            let normal = (dir - radial).normalize();
            let col = base.lighting.shade(ink(c), mid, normal);
            base.quad(pts, [col; 4]);
        }
    }
    // Thick rim ring.
    for j in 0..sides {
        let a0 = j as f32 * std::f32::consts::TAU / sides as f32;
        let a1 = (j + 1) as f32 * std::f32::consts::TAU / sides as f32;
        let p0 = center + dir * (radius * 0.34) + (right * a0.cos() + down * a0.sin()) * radius;
        let p1 = center + dir * (radius * 0.34) + (right * a1.cos() + down * a1.sin()) * radius;
        trim.beam(p0, p1, 0.16, 0.16, 0x59646a);
    }
    // Hub and back ribs.
    trim.ellipsoid(
        center - dir * 0.12,
        Vec3::splat(radius * 0.16),
        10,
        5,
        0x5c6462,
    );
    // Feed horn on three struts.
    let feed = center + dir * (radius * 1.02);
    base.cone(
        center + dir * (radius * 0.26),
        feed,
        radius * 0.16,
        10,
        0x6a6f6c,
    );
    trim.ellipsoid(feed, Vec3::splat(radius * 0.1), 8, 4, 0x4b5352);
    glow.ellipsoid(
        feed + dir * 0.06,
        Vec3::splat(radius * 0.055),
        8,
        4,
        0x7ddbc9,
    );
    for j in 0..3 {
        let a = j as f32 * std::f32::consts::TAU / 3. + 0.4;
        let rim = center + dir * (radius * 0.34) + (right * a.cos() + down * a.sin()) * radius;
        trim.beam(rim, feed, 0.085, 0.085, 0x8a8f88);
    }
}

fn floodgate(base: &mut Batch, trim: &mut Batch, glow: &mut Batch, halo: &mut Batch, t: &Theme) {
    let z = -66.0;
    let concrete = 0x5a666e;
    let dark = 0x3b464e;
    // Twin gate towers
    for x in [-13.5f32, 7.5] {
        base.brick(vec3(x, 7.0, z), vec3(7.0, 14.0, 8.0), concrete);
        base.brick(vec3(x, 14.3, z), vec3(7.6, 0.6, 8.6), dark);
        base.brick(vec3(x, 2.0, z + 4.2), vec3(5.2, 4.0, 0.8), 0x4a565e);
        for j in 0..5 {
            trim.brick(
                vec3(x, 2.2 + j as f32 * 2.4, z + 4.05),
                vec3(6.4, 0.12, 0.1),
                dark,
            );
        }
        // Gate slot guides
        for side in [-1., 1.] {
            trim.beam(
                vec3(x + side * 3.2, 0., z + 4.25),
                vec3(x + side * 3.2, 13.5, z + 4.25),
                0.28,
                0.4,
                0x2f383f,
            );
        }
        // Counterweight and chain
        trim.brick(vec3(x, 11.4, z + 5.0), vec3(1.5, 2.2, 0.9), 0x343e45);
        trim.beam(
            vec3(x, 12.5, z + 5.0),
            vec3(x, 14.2, z + 5.0),
            0.14,
            0.14,
            0x707a7d,
        );
        glow.ellipsoid(vec3(x, 15.0, z + 3.6), Vec3::splat(0.3), 10, 5, 0xff5a45);
        halo.ellipsoid_c(
            vec3(x, 15.0, z + 3.6),
            Vec3::splat(1.1),
            10,
            5,
            with_alpha(ink(0xff5a45), 0.16),
        );
        // Lit control cabin window
        glow.brick(vec3(x + 1.4, 9.0, z + 4.07), vec3(1.8, 1.1, 0.05), 0xffd28a);
        trim.brick(
            vec3(x + 1.4, 9.0, z + 4.09),
            vec3(0.08, 1.1, 0.04),
            0x2a3338,
        );
    }
    // Sluice gate panel between the towers
    let gx = -3.0;
    base.brick(vec3(gx, 4.4, z + 0.5), vec3(13.6, 8.8, 0.8), 0x33434d);
    for j in 0..7 {
        trim.beam(
            vec3(gx - 6.2 + j as f32 * 2.06, 0.2, z + 1.0),
            vec3(gx - 6.2 + j as f32 * 2.06, 8.6, z + 1.0),
            0.3,
            0.26,
            0x465963,
        );
    }
    for y in [1.2, 4.4, 7.6] {
        trim.brick(vec3(gx, y, z + 1.02), vec3(13.4, 0.34, 0.22), 0x52666f);
    }
    // Top walkway bridge and hoist frame
    base.brick(vec3(gx, 14.4, z), vec3(24.0, 0.6, 3.0), concrete);
    trim.brick(vec3(gx, 14.75, z + 1.4), vec3(24.0, 0.12, 0.12), 0x7d8a8e);
    trim.brick(vec3(gx, 15.25, z + 1.4), vec3(24.0, 0.1, 0.1), 0x7d8a8e);
    for j in 0..11 {
        trim.brick(
            vec3(gx - 11.5 + j as f32 * 2.3, 15.0, z + 1.4),
            vec3(0.12, 1.0, 0.12),
            0x6c7a80,
        );
    }
    // Portal crane on the bridge
    for side in [-1., 1.] {
        base.beam(
            vec3(gx + side * 2.2, 14.7, z),
            vec3(gx + side * 1.2, 20.0, z),
            0.3,
            0.3,
            0xc08d55,
        );
    }
    base.beam(
        vec3(gx - 1.4, 20.0, z),
        vec3(gx + 12.0, 21.6, z),
        0.24,
        0.34,
        0xc08d55,
    );
    trim.beam(
        vec3(gx + 6.0, 20.8, z),
        vec3(gx + 6.0, 12.5, z),
        0.06,
        0.06,
        0x262e32,
    );
    trim.brick(vec3(gx + 6.0, 12.4, z), vec3(1.4, 0.7, 1.0), 0x4a4238);
    // Stair tower and pipes on the left tower
    for j in 0..10 {
        trim.brick(
            vec3(-17.6, 0.8 + j as f32 * 1.35, z + 3.0),
            vec3(1.3, 0.12, 1.1),
            0x6a777d,
        );
    }
    props::pipe_run(
        base,
        trim,
        &[
            vec3(-19.0, 2.6, z + 4.4),
            vec3(-13.0, 2.6, z + 4.4),
            vec3(-13.0, 2.6, z + 9.0),
        ],
        0.28,
        0x58676e,
    );
    props::pipe_run(
        base,
        trim,
        &[vec3(-19.0, 3.5, z + 4.4), vec3(2.0, 3.5, z + 4.4)],
        0.2,
        0x6f7c80,
    );
    // Distant floodgate spillway walls
    for side in [-1., 1.] {
        base.brick(
            vec3(-3.0 + side * 26.0, 3.0, z - 6.0),
            vec3(2.4, 6.0, 30.0),
            0x3d4a56,
        );
    }
    // Giant storage tanks west
    for (x, z) in [(-30.0f32, -30.0f32), (-32.0, -47.0)] {
        base.drum(vec3(x, 0., z), vec2(4.6, 4.6), 8.5, 1., 18, 0x596770);
        base.drum(vec3(x, 8.5, z), vec2(4.75, 4.75), 0.45, 0.82, 18, 0x44525b);
        glow.ellipsoid(vec3(x, 9.2, z), Vec3::splat(0.16), 6, 4, 0xff5a45);
    }
    props::pipe_run(
        base,
        trim,
        &[
            vec3(-26.0, 3.0, -30.0),
            vec3(-22.5, 3.0, -30.0),
            vec3(-22.5, 3.0, -52.0),
        ],
        0.34,
        0x4d5b63,
    );
    let _ = halo;
    let _ = t;
}

/// Animated landmarks: ferry, rotating dish, birds, pulsing beacons. `lights`
/// follows the granular environment-effects toggle so beacon halos can be
/// disabled independently from the moving geometry.
pub fn animate(id: usize, time: f32, detail: bool, lights: bool, t: &Theme) {
    let pulse = |p: Vec3, color: u32, tm: f32, speed: f32| {
        if lights {
            pulse_lamp(p, color, tm, speed);
        }
    };
    match id {
        0 => {
            gulls(time, detail);
            pulse(vec3(-8., 6.3, -34.), 0xff5a45, time, 0.6);
        }
        1 => {
            rotating_dish(time, detail, t);
            pulse(vec3(-23.5, 23.4, -40.), 0xff5a45, time * 1.4, 0.7);
            pulse(vec3(23.5, 15.4, -12.), 0xff5a45, time * 1.1 + 1., 0.7);
        }
        2 => {
            ferry(time, t);
            for (i, x) in [-13.5f32, 7.5].iter().enumerate() {
                pulse(
                    vec3(*x, 15.0, -62.4),
                    0xff5a45,
                    time * 1.6 + i as f32 * 0.9,
                    0.85,
                );
            }
            gulls(time * 0.6 + 20., detail);
        }
        3 => {
            gulls(time * 0.8 + 6., detail);
            pulse(vec3(-33.1, 11.25, -39.8), 0x9fe6ff, time * 0.7, 0.8);
            pulse(vec3(36.5, 11.7, -13.2), 0x9fe6ff, time * 0.9 + 1.2, 0.75);
            pulse(vec3(-27.5, 8.45, -57.5), 0x9fe6ff, time * 1.1 + 2.1, 0.65);
        }
        _ => {
            pulse(vec3(4.8, 33.2, -68.2), 0xff5a45, time * 1.5, 0.85);
            pulse(vec3(4.8, 29.2, -68.2), 0x7ddbc9, time * 1.1 + 0.8, 0.7);
            pulse(vec3(-5.6, 16.4, -66.6), 0xff5a45, time * 0.9 + 1.8, 0.6);
            pulse(vec3(-17.0, 18.5, -64.5), 0xff5a45, time * 1.3 + 2.6, 0.75);
            pulse(vec3(19.0, 21.4, -65.5), 0xff5a45, time * 1.2 + 0.4, 0.75);
            pulse(vec3(31.0, 14.5, -68.0), 0xff5a45, time * 1.0 + 3.1, 0.65);
        }
    }
}

fn pulse_lamp(p: Vec3, color: u32, time: f32, speed: f32) {
    let k = ((time * speed).sin() * 0.5 + 0.5).powf(3.);
    let a = 0.12 + k * 0.5;
    let mut halo = Batch::new();
    halo.unlit = true;
    halo.ellipsoid_c(
        p,
        Vec3::splat(0.4 + k * 0.8),
        10,
        5,
        with_alpha(ink(color), a),
    );
    halo.draw();
}

fn gulls(time: f32, detail: bool) {
    if !detail {
        return;
    }
    for i in 0..4 {
        let ph = i as f32 * 1.7;
        let r = 15.0 + i as f32 * 3.5;
        let a = time * (0.14 + i as f32 * 0.025) + ph;
        let c = vec3(
            a.cos() * r - 4.,
            9.5 + (time * 0.5 + ph).sin() * 1.2,
            a.sin() * r - 24.,
        );
        let dir = vec3(-a.sin(), 0., a.cos());
        let flap = (time * 5.2 + ph * 2.).sin() * 0.55;
        let side = dir.cross(Vec3::Y);
        let tip_l = c + side * 0.85 - dir * 0.25 + Vec3::Y * flap;
        let tip_r = c - side * 0.85 - dir * 0.25 + Vec3::Y * flap;
        let col = ink(0xe8e4da);
        draw_line_3d(c, tip_l, col);
        draw_line_3d(c, tip_r, col);
        draw_line_3d(c - dir * 0.16, c + dir * 0.2, col);
    }
}

fn rotating_dish(time: f32, detail: bool, t: &Theme) {
    if !detail {
        return;
    }
    thread_local! {
        static DISH: Batch = {
            let mut b = Batch::new();
            b.lighting = crate::geometry::Lighting::default();
            let radius = 3.2f32;
            let sides = 16usize;
            for r in 0..4 {
                let t0 = r as f32 / 4.;
                let t1 = (r + 1) as f32 / 4.;
                let rad0 = radius * t0;
                let rad1 = radius * t1;
                let z0 = radius * 0.34 * t0 * t0;
                let z1 = radius * 0.34 * t1 * t1;
                for j in 0..sides {
                    let a0 = j as f32 * std::f32::consts::TAU / sides as f32;
                    let a1 = (j + 1) as f32 * std::f32::consts::TAU / sides as f32;
                    let pt = |rad: f32, zz: f32, a: f32| vec3(a.cos() * rad, a.sin() * rad, zz);
                    let pts = [pt(rad0, z0, a0), pt(rad1, z1, a0), pt(rad1, z1, a1), pt(rad0, z0, a1)];
                    let c = if r % 2 == 0 { 0x9fabb0 } else { 0x8d999f };
                    let mid = (pts[0] + pts[1] + pts[2] + pts[3]) * 0.25;
                    let col = b.lighting.shade(ink(c), mid, vec3(0., 0., 1.));
                    b.quad(pts, [col; 4]);
                }
            }
            // Rim, hub and feed struts
            for j in 0..sides {
                let a0 = j as f32 * std::f32::consts::TAU / sides as f32;
                let a1 = (j + 1) as f32 * std::f32::consts::TAU / sides as f32;
                b.beam(
                    vec3(a0.cos() * radius, a0.sin() * radius, radius * 0.34),
                    vec3(a1.cos() * radius, a1.sin() * radius, radius * 0.34),
                    0.16,
                    0.16,
                    0x6f7672,
                );
            }
            b.ellipsoid(vec3(0., 0., -0.12), Vec3::splat(radius * 0.16), 10, 5, 0x5c6462);
            for j in 0..3 {
                let a = j as f32 * std::f32::consts::TAU / 3.;
                b.beam(vec3(a.cos() * radius, a.sin() * radius, radius * 0.34), vec3(0., 0., radius * 1.02), 0.09, 0.09, 0x8a8f88);
            }
            b.cone(vec3(0., 0., radius * 0.3), vec3(0., 0., radius * 1.05), radius * 0.15, 10, 0x6a6f6c);
            b
        };
    }
    let yaw = time * 0.16 + 0.8;
    let tilt = 0.52 + (time * 0.11).sin() * 0.08;
    let base = vec3(17.0, 6.2, -49.5);
    let rot =
        Mat4::from_translation(base) * Mat4::from_rotation_y(-yaw) * Mat4::from_rotation_x(-tilt);
    thread_local! {
        static PED: Batch = {
            let mut ped = Batch::new();
            let base = vec3(17.0, 6.2, -49.5);
            ped.drum(vec3(base.x, 0., base.z), vec2(1.3, 1.3), 4.4, 0.62, 10, 0x8f8a7c);
            ped.drum(vec3(base.x, 4.4, base.z), vec2(0.7, 0.7), 1.8, 1., 10, 0x5f6662);
            ped
        };
    }
    let _ = t;
    PED.with(Batch::draw);
    crate::geometry::transformed(rot, || DISH.with(Batch::draw));
}

fn ferry_mesh() -> (Batch, Batch) {
    let mut b = Batch::new();
    let mut g = Batch::new();
    g.unlit = true;
    // Hull
    b.shell(
        vec3(0., 0.7, 7.6),
        vec3(0., 0.7, -8.4),
        vec2(2.45, 1.1),
        &[
            (0., 0.5),
            (0.05, 0.85),
            (0.3, 1.),
            (0.7, 1.),
            (0.93, 0.8),
            (1., 0.04),
        ],
        14,
        0x2f4550,
    );
    b.brick(vec3(0., 1.42, -0.4), vec3(4.1, 0.3, 11.4), 0xa86f5c);
    // Main deck cabin
    b.brick(vec3(0., 2.55, 0.2), vec3(3.5, 1.95, 8.2), 0xded8bf);
    b.brick(vec3(0., 3.58, 0.2), vec3(3.9, 0.16, 8.6), 0x5b7076);
    // Upper wheelhouse
    b.brick(vec3(0., 4.2, -1.2), vec3(2.9, 1.1, 3.4), 0xd2ccb4);
    b.brick(vec3(0., 4.82, -1.2), vec3(3.25, 0.14, 3.75), 0x44575e);
    b.brick(vec3(0., 4.24, -2.95), vec3(2.4, 0.56, 0.05), 0x2c4a58);
    // Funnel
    b.drum(
        vec3(0., 4.85, 1.2),
        vec2(0.42, 0.42),
        1.4,
        0.9,
        12,
        0xc9c3ab,
    );
    b.drum(
        vec3(0., 5.75, 1.2),
        vec2(0.44, 0.44),
        0.38,
        1.,
        12,
        0xa84e3f,
    );
    // Mast
    b.beam(
        vec3(0., 4.9, -2.4),
        vec3(0., 7.4, -2.4),
        0.09,
        0.09,
        0x8b8f84,
    );
    b.beam(
        vec3(-0.75, 6.5, -2.4),
        vec3(0.75, 6.5, -2.4),
        0.06,
        0.06,
        0x8b8f84,
    );
    // Side windows (lit)
    for side in [-1., 1.] {
        for j in 0..6 {
            g.brick(
                vec3(side * 1.77, 2.82, -3.1 + j as f32 * 1.22),
                vec3(0.04, 0.62, 0.82),
                if j % 3 == 1 { 0xffd28a } else { 0xffdf9f },
            );
            b.brick(
                vec3(side * 1.79, 2.0, -3.1 + j as f32 * 1.22),
                vec3(0.04, 0.07, 0.86),
                0x8d948c,
            );
        }
        // Railings
        b.beam(
            vec3(side * 2.0, 2.1, -5.0),
            vec3(side * 2.0, 2.1, 5.4),
            0.06,
            0.06,
            0xd7d2c2,
        );
        for j in 0..8 {
            b.beam(
                vec3(side * 2.0, 1.55, -5.0 + j as f32 * 1.48),
                vec3(side * 2.0, 2.1, -5.0 + j as f32 * 1.48),
                0.05,
                0.05,
                0xc5c0b0,
            );
        }
    }
    // Front wheelhouse windows
    for j in 0..3 {
        g.brick(
            vec3(-0.85 + j as f32 * 0.85, 4.26, -2.98),
            vec3(0.62, 0.5, 0.04),
            0xffe2a8,
        );
    }
    // Navigation lights
    g.ellipsoid(vec3(0., 7.5, -2.4), Vec3::splat(0.13), 8, 4, 0xfff2c4);
    g.ellipsoid(vec3(-0.78, 6.56, -2.4), Vec3::splat(0.11), 8, 4, 0xff5a45);
    g.ellipsoid(vec3(0.78, 6.56, -2.4), Vec3::splat(0.11), 8, 4, 0x6dffb0);
    (b, g)
}

fn ferry(time: f32, t: &Theme) {
    thread_local! {
        static FERRY: (Batch, Batch) = ferry_mesh();
    }
    // Travels down the canal alongside the quay and loops.
    let z = 6.0 - ((time * 0.9) % 76.0);
    let bob = (time * 1.1).sin() * 0.05;
    let pos = vec3(31.0, -0.35 + bob, z);
    let yaw = (time * 0.3).sin() * 0.025;
    let m = Mat4::from_translation(pos) * Mat4::from_rotation_y(yaw);
    FERRY.with(|(b, g)| {
        crate::geometry::transformed(m, || {
            b.draw();
            g.draw();
        });
    });
    // Soft wake behind the stern.
    let mut wake = Batch::new();
    wake.unlit = true;
    let wc = with_alpha(mixc(ink(t.water), WHITE, 0.45), 0.16);
    for j in 0..4 {
        let w = 2.6 + j as f32 * 1.5;
        let zz = z + 8.6 + j as f32 * 1.9;
        wake.quad(
            [
                vec3(31.0 - w, -0.28, zz),
                vec3(31.0 + w, -0.28, zz),
                vec3(31.0 + w * 0.75, -0.28, zz + 1.5),
                vec3(31.0 - w * 0.75, -0.28, zz + 1.5),
            ],
            [wc, wc, with_alpha(wc, 0.02), with_alpha(wc, 0.02)],
        );
    }
    wake.draw();
}
