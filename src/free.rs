//! Endless free-roam sector. The world is an unbounded grid of 26 m cells;
//! collision blocks and render meshes are generated deterministically around
//! the player, with low fortifications, shelters, lamps, puddles and cover.

use crate::{
    architecture::Architecture,
    atmosphere::{self, Theme},
    campaign::Block,
    geometry::{
        ink, mixc, transformed, with_alpha, Batch, Frustum, Lighting, PointLight, StaticLayer,
    },
    obstacles::Prop,
    props,
};
use macroquad::prelude::*;
use std::collections::HashMap;

pub const SIZE: f32 = 26.;
pub const VIEW_RADIUS: i32 = 4;
pub const SIM_RADIUS: i32 = 2;
const SEED: u32 = 0x4c4f4e47;

fn hash_u(x: i32, z: i32, salt: u32) -> u32 {
    let mut n = (x as u32)
        .wrapping_mul(0x9e37_79b1)
        .wrapping_add((z as u32).wrapping_mul(0x85eb_ca77))
        .wrapping_add((salt ^ SEED).wrapping_mul(0xc2b2_ae3d));
    n ^= n >> 15;
    n = n.wrapping_mul(0x2c1b_3c6d);
    n ^= n >> 12;
    n = n.wrapping_mul(0x297a_2d39);
    n ^ (n >> 15)
}

fn h(x: i32, z: i32, salt: u32) -> f32 {
    (hash_u(x, z, salt) & 0x00ff_ffff) as f32 / 16_777_215.
}

fn noise2(x: f32, z: f32, salt: u32) -> f32 {
    let (xi, zi) = (x.floor() as i32, z.floor() as i32);
    let (fx, fz) = (x - xi as f32, z - zi as f32);
    let (sx, sz) = (fx * fx * (3. - 2. * fx), fz * fz * (3. - 2. * fz));
    let a = hash_u(xi, zi, salt) & 0xffff;
    let b = hash_u(xi + 1, zi, salt) & 0xffff;
    let c = hash_u(xi, zi + 1, salt) & 0xffff;
    let d = hash_u(xi + 1, zi + 1, salt) & 0xffff;
    let top = a as f32 + (b as f32 - a as f32) * sx;
    let bot = c as f32 + (d as f32 - c as f32) * sx;
    (top + (bot - top) * sz) / 65535.
}

/// Grid cell containing a world position. Cells are centred on multiples of `SIZE`.
pub fn cell_of(p: Vec3) -> (i32, i32) {
    (
        (p.x / SIZE + 0.5).floor() as i32,
        (p.z / SIZE + 0.5).floor() as i32,
    )
}

pub fn cell_center(cell: (i32, i32)) -> Vec3 {
    vec3(cell.0 as f32 * SIZE, 0., cell.1 as f32 * SIZE)
}

#[derive(Clone, Copy, Debug)]
pub struct LampDef {
    pub p: Vec3,
    pub dir: f32,
    pub h: f32,
    pub color: u32,
    pub power: f32,
}

impl LampDef {
    pub fn lens(&self) -> Vec3 {
        self.p + Vec3::Y * (self.h + 0.25) + vec3(self.dir.cos() * 1.75, 0., self.dir.sin() * 1.75)
    }
}

#[derive(Clone)]
pub struct ChunkData {
    pub coord: (i32, i32),
    pub structures: Vec<Block>,
    pub props: Vec<Prop>,
    pub blocks: Vec<Block>,
    pub lamps: Vec<LampDef>,
    pub masts: Vec<(Vec3, f32)>,
}

fn overlap(a: &Block, b: &Block, pad: f32) -> bool {
    (a.p.x - b.p.x).abs() < (a.size.x + b.size.x) * 0.5 + pad
        && (a.p.z - b.p.z).abs() < (a.size.z + b.size.z) * 0.5 + pad
        && (a.p.y - b.p.y).abs() < (a.size.y + b.size.y) * 0.5 + pad
}

fn blocked(blocks: &[Block], cand: &Block, pad: f32) -> bool {
    blocks.iter().any(|b| overlap(b, cand, pad))
}

fn inside_chunk(b: &Block, cx: f32, cz: f32, margin: f32) -> bool {
    let half = SIZE * 0.5 - margin;
    (b.p.x - b.size.x * 0.5) >= cx - half
        && (b.p.x + b.size.x * 0.5) <= cx + half
        && (b.p.z - b.size.z * 0.5) >= cz - half
        && (b.p.z + b.size.z * 0.5) <= cz + half
}

// Only actual walls should also be drawn as
// concrete structures, or crates and drums acquire a second solid mesh.
pub const COVER_WALL: u8 = 6;
fn wall(x: f32, z: f32, w: f32, h: f32, d: f32) -> Block {
    Block {
        p: vec3(x, h * 0.5, z),
        size: vec3(w, h, d),
        kind: COVER_WALL,
    }
}

fn origin_chunk() -> ChunkData {
    let mut structures = Vec::new();
    let mut blocks = Vec::new();
    let mut props = Vec::new();
    let mut lamps = Vec::new();
    let mut masts = Vec::new();

    // Low concrete corner cover ahead-left of the insertion point.
    for b in [
        // Broad low caps give a landing zone when approaching from spawn.
        wall(-3.7, 0.6, 3.2, 0.94, 1.24),
        wall(4.4, -2.4, 3.6, 1.03, 1.28),
        wall(6.7, 5.2, 1.12, 0.98, 3.4),
        wall(-4.9, -8.7, 4.5, 1.24, 0.56),
        wall(-6.87, -7.1, 0.56, 1.24, 2.6),
        // Two more waist-high cover lines further down the lane.
        wall(-6.6, -10.6, 4.0, 1.12, 0.56),
        wall(-10.2, -9.0, 0.56, 1.12, 2.8),
    ] {
        structures.push(b);
        blocks.push(b);
    }
    let lane_crate = Prop::Crate(vec3(5.2, 0., -11.5), 0.66, 0.2, 0x8a7450);
    blocks.push(lane_crate.collider());
    props.push(lane_crate);
    // Bunker shelter behind the player, lit windows giving the start some depth.
    let shelter = Block {
        p: vec3(-8.3, 1.6, 8.3),
        size: vec3(6.2, 3.2, 4.2),
        kind: 1,
    };
    structures.push(shelter);
    blocks.push(shelter);

    // Sandbag line ahead-right, with a pair of stacked crates in the middle.
    for j in 0..5 {
        let x = 2.9 + j as f32 * 0.72;
        let z = -8.9 + if j % 2 == 0 { 0.06 } else { -0.06 };
        let c = if j % 2 == 0 { 0xb19a74 } else { 0xa48e6a };
        let p = Prop::Crate(
            vec3(x, 0., z),
            0.58,
            0.12 * if j % 2 == 0 { 1. } else { -1. },
            c,
        );
        blocks.push(p.collider());
        props.push(p);
    }
    let top = Prop::Crate(vec3(3.7, 0.58, -8.9), 0.52, 0.2, 0x9c8866);
    blocks.push(top.collider());
    props.push(top);

    // Mid crates and edge barrels.
    for (x, z, s, y, c) in [
        (0.3, -11.4, 0.78, 0., 0x8a7450),
        (1.1, -11.35, 0.7, 0., 0x7d6a48),
        (0.75, -11.4, 0.58, 0.76, 0x947c55),
        (-3.7, -6.5, 0.66, 0., 0x8a7450),
    ] {
        let p = Prop::Crate(vec3(x, y, z), s, 0.1, c);
        blocks.push(p.collider());
        props.push(p);
    }
    for (x, z, c) in [
        (-1.9, -9.5, 0x6b4b3c),
        (7.4, -8.2, 0x445f6a),
        (6.9, -10.1, 0x4e6a58),
    ] {
        let p = Prop::Barrel(vec3(x, 0., z), c);
        blocks.push(p.collider());
        props.push(p);
    }
    let sign = Prop::Sign(vec3(7.6, 0., -9.0), 0.35);
    blocks.push(sign.collider());
    props.push(sign);

    for (lx, lz, dir, hgt) in [(-9.6, 2.8, 0.55, 5.4), (9.4, -3.8, 2.55, 5.6)] {
        let l = LampDef {
            p: vec3(lx, 0., lz),
            dir,
            h: hgt,
            color: 0xffb868,
            power: 1.85,
        };
        blocks.push(Block::obstacle(l.p, vec3(0.28, l.h, 0.28)));
        lamps.push(l);
    }
    let mast = vec3(10.2, 0., 8.8);
    blocks.push(Block::obstacle(mast, vec3(0.24, 9.0, 0.24)));
    masts.push((mast, 9.0));

    ChunkData {
        coord: (0, 0),
        structures,
        props,
        blocks,
        lamps,
        masts,
    }
}

/// Deterministic content of one 26 m cell. Every cell contains at least one
/// low fortification, most contain a shelter or container and a lamp.
pub fn generate(cx: i32, cz: i32) -> ChunkData {
    if cx == 0 && cz == 0 {
        return origin_chunk();
    }
    let c = cell_center((cx, cz));
    let rnd = |salt: u32| h(cx, cz, salt);
    let pick = |salt: u32, n: u32| (hash_u(cx, cz, salt) % n) as usize;

    let mut structures: Vec<Block> = Vec::new();
    let mut props: Vec<Prop> = Vec::new();
    let mut blocks: Vec<Block> = Vec::new();
    let mut lamps: Vec<LampDef> = Vec::new();
    let mut masts: Vec<(Vec3, f32)> = Vec::new();

    // ---- Major structure: shelter or freight container ----------------------
    let major_roll = pick(1, 100);
    if major_roll < 24 {
        let w = 5.4 + rnd(2) * 2.6;
        let d = 4.4 + rnd(3) * 2.2;
        let hgt = 3.0 + rnd(4) * 1.0;
        let x = c.x + (rnd(5) - 0.5) * 7.5;
        let z = c.z + (rnd(6) - 0.5) * 7.5;
        let b = Block {
            p: vec3(x, hgt * 0.5, z),
            size: vec3(w, hgt, d),
            kind: 1,
        };
        if inside_chunk(&b, c.x, c.z, 2.4) {
            structures.push(b);
            blocks.push(b);
        }
    } else if major_roll < 40 {
        let along_x = pick(7, 2) == 0;
        let size = if along_x {
            vec3(6.2, 2.6, 2.5)
        } else {
            vec3(2.5, 2.6, 6.2)
        };
        let x = c.x + (rnd(8) - 0.5) * 10.5;
        let z = c.z + (rnd(9) - 0.5) * 10.5;
        let b = Block {
            p: vec3(x, 1.3, z),
            size,
            kind: 0,
        };
        if inside_chunk(&b, c.x, c.z, 2.0) {
            structures.push(b);
            blocks.push(b);
        }
    }

    // ---- Low fortification / cover line -------------------------------------
    let cover_roll = pick(20, 4);
    for attempt in 0..7u32 {
        let salt = 21 + attempt * 7;
        let px = c.x + (rnd(salt) - 0.5) * 15.2;
        let pz = c.z + (rnd(salt + 1) - 0.5) * 15.2;
        let turned = pick(salt + 2, 2) == 0;
        let mut c_blocks: Vec<Block> = Vec::new();
        let mut c_props: Vec<Prop> = Vec::new();
        match cover_roll {
            0 => {
                // Straight concrete barrier with a crate and barrel at the ends.
                let len = 3.6 + rnd(salt + 3) * 1.8;
                let ht = 1.1 + rnd(salt + 4) * 0.2;
                let size = if turned {
                    vec3(0.56, ht, len)
                } else {
                    vec3(len, ht, 0.56)
                };
                c_blocks.push(wall(px, pz, size.x, size.y, size.z));
                let off = len * 0.5 + 0.72;
                let (ax, az) = if turned { (0., off) } else { (off, 0.) };
                let bp = Prop::Barrel(vec3(px + ax, 0., pz + az), 0x6b4b3c);
                c_blocks.push(bp.collider());
                c_props.push(bp);
                let cp = Prop::Crate(vec3(px - ax, 0., pz - az), 0.66, 0.2, 0x8a7450);
                c_blocks.push(cp.collider());
                c_props.push(cp);
            }
            1 => {
                // L-shaped corner bunker with a crate tucked inside.
                let a = 3.4 + rnd(salt + 3) * 1.0;
                let b_len = 2.7 + rnd(salt + 4) * 0.8;
                let ht = 1.16 + rnd(salt + 5) * 0.16;
                c_blocks.push(wall(px, pz, a, ht, 0.56));
                c_blocks.push(wall(
                    px + a * 0.5 - 0.28,
                    pz + b_len * 0.5 - 0.28,
                    0.56,
                    ht,
                    b_len,
                ));
                let cp = Prop::Crate(vec3(px - a * 0.22, 0., pz + 0.8), 0.68, 0.15, 0x8a7450);
                c_blocks.push(cp.collider());
                c_props.push(cp);
            }
            2 => {
                // Sandbag line: staggered crates, with one raised step.
                let n = 4 + pick(salt + 3, 3);
                let step = 0.68;
                let mid = (n as f32 - 1.) * 0.5;
                for j in 0..n {
                    let t = j as f32 - mid;
                    let (x, z) = if turned {
                        (px + if j % 2 == 0 { 0.05 } else { -0.05 }, pz + t * step)
                    } else {
                        (px + t * step, pz + if j % 2 == 0 { 0.05 } else { -0.05 })
                    };
                    let col = if j % 2 == 0 { 0xb19a74 } else { 0xa48e6a };
                    let p = Prop::Crate(vec3(x, 0., z), 0.58, 0.08, col);
                    c_blocks.push(p.collider());
                    c_props.push(p);
                }
                let (tx, tz) = if turned {
                    (px, pz - (mid - 0.5) * step)
                } else {
                    (px - (mid - 0.5) * step, pz)
                };
                let p = Prop::Crate(vec3(tx, 0.58, tz), 0.5, -0.12, 0x9c8866);
                c_blocks.push(p.collider());
                c_props.push(p);
            }
            _ => {
                // Steel dumpster flanked by crates: waist-high firing cover.
                let yaw = if turned { 1.57 } else { 0.0 };
                let dp = Prop::Dumpster(vec3(px, 0., pz), yaw, 0x3e5a66);
                c_blocks.push(dp.collider());
                c_props.push(dp);
                let off = if turned {
                    vec3(0., 1.65, 0.)
                } else {
                    vec3(1.65, 0., 0.)
                };
                let cp = Prop::Crate(vec3(px + off.x, 0., pz + off.z), 0.7, 0.18, 0x7d6a48);
                c_blocks.push(cp.collider());
                c_props.push(cp);
                let cp2 = Prop::Crate(
                    vec3(px + off.x * 0.72, 0., pz + off.z * 0.72),
                    0.56,
                    0.4,
                    0x8a7450,
                );
                c_blocks.push(cp2.collider());
                c_props.push(cp2);
            }
        }
        let fits = c_blocks.iter().all(|b| inside_chunk(b, c.x, c.z, 1.6));
        let clear = c_blocks.iter().all(|b| !blocked(&blocks, b, 1.35));
        if fits && clear {
            blocks.extend(c_blocks.iter().copied());
            structures.extend(c_blocks.into_iter().filter(|b| b.kind == COVER_WALL));
            props.extend(c_props);
            break;
        }
    }

    // ---- Second low cover piece ---------------------------------------------
    // Every cell gets two fortification clusters whenever space allows, so the
    // yard always offers several waist-high firing positions to fight around.
    for attempt in 0..8u32 {
        let salt = 250 + attempt * 7;
        let px = c.x + (rnd(salt) - 0.5) * 15.6;
        let pz = c.z + (rnd(salt + 1) - 0.5) * 15.6;
        let roll = pick(salt + 2, 4);
        let turned = pick(salt + 3, 2) == 0;
        let mut c_blocks: Vec<Block> = Vec::new();
        let mut c_props: Vec<Prop> = Vec::new();
        match roll {
            0 | 1 => {
                // Concrete barrier line with a flanking barrel.
                let len = 3.0 + rnd(salt + 4) * 1.4;
                let ht = 1.08 + rnd(salt + 5) * 0.16;
                let size = if turned {
                    vec3(0.54, ht, len)
                } else {
                    vec3(len, ht, 0.54)
                };
                c_blocks.push(wall(px, pz, size.x, size.y, size.z));
                let off = len * 0.5 + 0.7;
                let (ax, az) = if turned { (0., off) } else { (off, 0.) };
                let bp = Prop::Barrel(vec3(px + ax, 0., pz + az), 0x445f6a);
                c_blocks.push(bp.collider());
                c_props.push(bp);
            }
            2 => {
                // Low L-shaped sandbag corner.
                let a = 2.6 + rnd(salt + 4) * 0.8;
                let b_len = 2.0 + rnd(salt + 5) * 0.6;
                let ht = 1.06;
                c_blocks.push(wall(px, pz, a, ht, 0.56));
                c_blocks.push(wall(
                    px - a * 0.5 + 0.28,
                    pz - b_len * 0.5 + 0.28,
                    0.56,
                    ht,
                    b_len,
                ));
                let cp = Prop::Crate(vec3(px + a * 0.22, 0., pz - 0.72), 0.64, 0.25, 0x8a7450);
                c_blocks.push(cp.collider());
                c_props.push(cp);
            }
            _ => {
                // Steel dumpster with a crate stacked on its lid.
                let yaw = if turned { 1.57 } else { 0.0 };
                let dp = Prop::Dumpster(vec3(px, 0., pz), yaw, 0x48626a);
                c_blocks.push(dp.collider());
                c_props.push(dp);
                let cp = Prop::Crate(vec3(px + 0.2, 1.18, pz), 0.5, 0.3, 0x9c8866);
                c_blocks.push(cp.collider());
                c_props.push(cp);
            }
        }
        let fits = c_blocks.iter().all(|b| inside_chunk(b, c.x, c.z, 1.6));
        let clear = c_blocks.iter().all(|b| !blocked(&blocks, b, 1.15));
        if fits && clear {
            blocks.extend(c_blocks.iter().copied());
            structures.extend(c_blocks.into_iter().filter(|b| b.kind == COVER_WALL));
            props.extend(c_props);
            break;
        }
    }

    // Two wide, climbable emplacements along separate approaches. Keep
    // the middle of the seam open for patrols moving between cells.
    let first = pick(401, 4);
    for lane in 0..2 {
        for attempt in 0..12 {
            let face = (first + lane * 2 + attempt / 3) % 4;
            let salt = 420 + (lane * 12 + attempt) as u32 * 4;
            let along = (rnd(salt) - 0.5) * 16.;
            let across = if face < 2 { -1. } else { 1. } * (9.25 + rnd(salt + 1) * 1.25);
            let len = 2.65 + rnd(salt + 2) * 1.2;
            let ht = 0.88 + rnd(salt + 3) * 0.16;
            let b = if face % 2 == 0 {
                wall(c.x + across, c.z + along, 1.18, ht, len)
            } else {
                wall(c.x + along, c.z + across, len, ht, 1.18)
            };
            if inside_chunk(&b, c.x, c.z, 1.55) && !blocked(&blocks, &b, 1.22) {
                structures.push(b);
                blocks.push(b);
                break;
            }
        }
    }

    // ---- Scattered usable cover props --------------------------------------
    let clutter = 2 + pick(60, 3);
    for k in 0..clutter {
        let salt = 300 + k as u32 * 9;
        for attempt in 0..5u32 {
            let s = salt + attempt * 3;
            let x = c.x + (rnd(s) - 0.5) * 17.6;
            let z = c.z + (rnd(s + 1) - 0.5) * 17.6;
            let kind = pick(s + 2, 7);
            let prop = match kind {
                0 => Prop::Barrel(
                    vec3(x, 0., z),
                    [0x7d4a3a, 0x445f6a, 0x4e6a58][pick(s + 3, 3)],
                ),
                1 => Prop::Crate(
                    vec3(x, 0., z),
                    0.62 + rnd(s + 3) * 0.16,
                    rnd(s + 4) + 0.2,
                    [0x8a7450, 0x7d6a48, 0x947c55][pick(s + 5, 3)],
                ),
                2 => Prop::Pallet(vec3(x, 0., z), rnd(s + 3) * 1.5),
                3 => Prop::Cooler(vec3(x, 0., z), rnd(s + 3) * 3., 0x77858a),
                4 => Prop::Rock(vec3(x, 0., z), 0.38 + rnd(s + 3) * 0.22, 0x6f6258),
                _ => Prop::Crate(vec3(x, 0., z), 0.58, rnd(s + 4) + 0.1, 0x8a7450),
            };
            let col = prop.collider();
            if inside_chunk(&col, c.x, c.z, 1.5) && !blocked(&blocks, &col, 0.95) {
                blocks.push(col);
                props.push(prop);
                break;
            }
        }
    }

    // ---- Street lamps cast warm pools over the concrete --------------------
    if pick(90, 10) < 7 {
        for attempt in 0..6u32 {
            let s = 91 + attempt * 5;
            let lx = c.x + (rnd(s) - 0.5) * 19.4;
            let lz = c.z + (rnd(s + 1) - 0.5) * 19.4;
            let ht = 5.0 + rnd(s + 2) * 0.8;
            let col = Block::obstacle(vec3(lx, 0., lz), vec3(0.28, ht, 0.28));
            if inside_chunk(&col, c.x, c.z, 2.3) && !blocked(&blocks, &col, 1.05) {
                let dir = (c.z - lz).atan2(c.x - lx) + (rnd(s + 3) - 0.5) * 0.7;
                let lamp = LampDef {
                    p: vec3(lx, 0., lz),
                    dir,
                    h: ht,
                    color: if pick(s + 4, 5) == 0 {
                        0x74d8d2
                    } else {
                        0xffb868
                    },
                    power: 1.75,
                };
                blocks.push(col);
                lamps.push(lamp);
                break;
            }
        }
    }

    // ---- Occasional relay mast for the skyline -----------------------------
    if pick(120, 9) == 0 {
        for attempt in 0..4u32 {
            let s = 121 + attempt * 3;
            let mx = c.x + (rnd(s) - 0.5) * 17.4;
            let mz = c.z + (rnd(s + 1) - 0.5) * 17.4;
            let mh = 7.0 + rnd(s + 2) * 3.0;
            let col = Block::obstacle(vec3(mx, 0., mz), vec3(0.24, mh, 0.24));
            if inside_chunk(&col, c.x, c.z, 2.0) && !blocked(&blocks, &col, 1.3) {
                blocks.push(col);
                masts.push((vec3(mx, 0., mz), mh));
                break;
            }
        }
    }

    ChunkData {
        coord: (cx, cz),
        structures,
        props,
        blocks,
        lamps,
        masts,
    }
}

/// Collision blocks for the simulated neighborhood around a position.
pub fn blocks_around(p: Vec3) -> Vec<Block> {
    let cell = cell_of(p);
    let mut out = Vec::new();
    for dz in -SIM_RADIUS..=SIM_RADIUS {
        for dx in -SIM_RADIUS..=SIM_RADIUS {
            out.extend(generate(cell.0 + dx, cell.1 + dz).blocks);
        }
    }
    out
}

struct ChunkView {
    ground: crate::damage::Ground,
    crates: crate::damage::Crates,
    base: Architecture,
    trim: Architecture,
    glow: StaticLayer,
    halo: StaticLayer,
    lights: Vec<PointLight>,
    glows: Vec<(Vec3, f32, Color)>,
}

fn build_ground(data: &ChunkData, theme: &Theme, grain: &Texture2D, light: &Lighting) -> Mesh {
    let c = cell_center(data.coord);
    let n = 8usize;
    let step = SIZE / n as f32;
    let base = Color::new(
        theme.paving[0] / 255.,
        theme.paving[1] / 255.,
        theme.paving[2] / 255.,
        1.,
    );
    let mut vertices: Vec<Vertex> = Vec::new();
    let mut indices: Vec<u16> = Vec::new();
    for j in 0..=n {
        for i in 0..=n {
            let x = c.x - SIZE * 0.5 + i as f32 * step;
            let z = c.z - SIZE * 0.5 + j as f32 * step;
            let gx = data.coord.0 * n as i32 + i as i32;
            let gz = data.coord.1 * n as i32 + j as i32;
            let tone = 0.86 + (hash_u(gx, gz, 211) & 255) as f32 / 255. * 0.24;
            let col = Color::new(
                (base.r * tone).min(1.),
                (base.g * tone).min(1.),
                (base.b * tone).min(1.),
                1.,
            );
            let lit = light.shade(col, vec3(x, 0.02, z), Vec3::Y);
            vertices.push(Vertex::new2(vec3(x, 0., z), vec2(i as f32, j as f32), lit));
        }
    }
    for j in 0..n {
        for i in 0..n {
            let a = (j * (n + 1) + i) as u16;
            let b = a + 1;
            let d = a + (n + 1) as u16;
            let e = d + 1;
            indices.extend_from_slice(&[a, d, b, b, d, e]);
        }
    }
    // Puddles reflecting the night sky and lamp spill.
    let reflect = mixc(ink(theme.horizon), ink(theme.sky_mid), 0.42);
    for j in 0..n {
        for i in 0..n {
            let gx = data.coord.0 * n as i32 + i as i32;
            let gz = data.coord.1 * n as i32 + j as i32;
            let pn = noise2(gx as f32 * 0.34 + 0.5, gz as f32 * 0.34 + 0.5, 331);
            if pn < 0.63 {
                continue;
            }
            let x0 = c.x - SIZE * 0.5 + i as f32 * step;
            let z0 = c.z - SIZE * 0.5 + j as f32 * step;
            let inset = 0.16 + (1. - pn) * 0.5 + (hash_u(gx, gz, 337) & 63) as f32 / 255.;
            let (ax, bx) = (x0 + inset, x0 + step - inset * 0.8);
            let (az, bz) = (z0 + inset, z0 + step - inset * 0.8);
            let refl = light.shade(
                reflect,
                vec3((ax + bx) * 0.5, 0.02, (az + bz) * 0.5),
                Vec3::Y,
            );
            let col = mixc(refl, ink(theme.fog), 0.22);
            let at = vertices.len() as u16;
            let uv = |u: f32, v: f32| {
                vec2(
                    (gx as f32 + u * 0.5) * 1.37 + u * 0.22,
                    (gz as f32 + v * 0.5) * 1.37 + v * 0.22,
                )
            };
            for (px, pz, u, v) in [
                (ax, az, 0., 0.),
                (bx, az, 1., 0.),
                (bx, bz, 1., 1.),
                (ax, bz, 0., 1.),
            ] {
                vertices.push(Vertex::new2(vec3(px, 0.008, pz), uv(u, v), col));
            }
            indices.extend_from_slice(&[at, at + 1, at + 2, at, at + 2, at + 3]);
        }
    }
    // Worn patrol-lane dashes along every third row; world aligned across cells.
    if data.coord.1.rem_euclid(3) == 0 {
        let lane_z = c.z + 2.4;
        let paint = mixc(base, ink(0xd8c58c), 0.55);
        let color = light.shade(paint, vec3(c.x, 0.015, lane_z), Vec3::Y);
        let period = 3.2f32;
        let start = ((c.x - SIZE * 0.5) / period).floor() * period;
        let mut x = start;
        while x < c.x + SIZE * 0.5 {
            let (x0, x1) = (
                x.max(c.x - SIZE * 0.5 + 0.8),
                (x + 1.8).min(c.x + SIZE * 0.5 - 0.8),
            );
            if x1 > x0 && noise2(x * 0.21, data.coord.1 as f32 * 0.7, 419) > 0.34 {
                let at = vertices.len() as u16;
                for (px, pz, u, v) in [
                    (x0, lane_z - 0.075, 0., 0.),
                    (x1, lane_z - 0.075, 1., 0.),
                    (x1, lane_z + 0.075, 1., 0.12),
                    (x0, lane_z + 0.075, 0., 0.12),
                ] {
                    vertices.push(Vertex::new2(
                        vec3(px, 0.012, pz),
                        vec2(px * 0.3, pz * 0.3 + v + u * 0.1),
                        color,
                    ));
                }
                indices.extend_from_slice(&[at, at + 1, at + 2, at, at + 2, at + 3]);
            }
            x += period;
        }
    }
    Mesh {
        vertices,
        indices,
        texture: Some(grain.clone()),
    }
}

fn build_view(
    data: &ChunkData,
    theme: &Theme,
    grain: &Texture2D,
    baked_lights: Vec<PointLight>,
    baked_solids: &[Block],
) -> ChunkView {
    let lights: Vec<PointLight> = data
        .lamps
        .iter()
        .map(|l| PointLight {
            p: l.lens(),
            color: ink(l.color),
            radius: 10.5,
            power: l.power * 0.9,
        })
        .collect();
    let light = atmosphere::lighting(theme, baked_lights, baked_solids);
    let mut base = Batch::with_lighting(light.clone());
    let mut trim = Batch::with_lighting(light.clone());
    let mut glow = Batch::with_lighting(light.clone());
    glow.unlit = true;
    let mut halo = Batch::new();
    halo.unlit = true;

    let palette = [0x4a6a78u32, 0x8a5a48, 0x5c7a86, 0x7a6a4c, 0x596a5c];
    let coord_seed = data.coord.0.wrapping_mul(13) ^ data.coord.1.wrapping_mul(29);
    for (i, b) in data.structures.iter().enumerate() {
        let seed = i as i32 + coord_seed;
        match b.kind {
            0 => props::container(
                &mut base,
                &mut trim,
                &mut glow,
                b.p,
                b.size,
                palette[(i + coord_seed.unsigned_abs() as usize) % palette.len()],
                theme.accent,
                seed,
                true,
            ),
            1 => props::building(
                &mut base, &mut trim, &mut glow, b.p, b.size, theme, seed, true,
            ),
            _ => props::wall_section(&mut base, &mut trim, &mut glow, b.p, b.size, theme, seed),
        }
    }
    let mut crates = crate::damage::Crates::default();
    for prop in &data.props {
        if matches!(prop, crate::obstacles::Prop::Crate(..)) {
            crates.add(prop.collider(), &light, grain, |a, b| {
                prop.draw(a, b, &mut glow, theme.accent)
            });
        } else {
            prop.draw(&mut base, &mut trim, &mut glow, theme.accent);
        }
    }
    for &(p, hgt) in &data.masts {
        props::mast(&mut base, &mut trim, &mut glow, p, hgt, 0x56646c);
    }
    for l in &data.lamps {
        let _ = props::lamp_post(
            &mut base, &mut trim, &mut glow, &mut halo, l.p, l.dir, l.h, l.color, l.power, true,
        );
    }
    for mesh in &mut base.chunks {
        mesh.texture = Some(grain.clone());
    }
    let ground = build_ground(data, theme, grain, &light);
    let glows = data
        .lamps
        .iter()
        .map(|l| (l.lens(), 0.95, with_alpha(ink(l.color), 0.62)))
        .collect();
    ChunkView {
        ground: crate::damage::Ground::new(ground),
        crates,
        base: Architecture::new(base, Some(grain.clone())),
        trim: Architecture::new(trim, None),
        glow: StaticLayer::new(glow),
        halo: StaticLayer::new(halo),
        lights,
        glows,
    }
}

/// Streaming renderer and dynamic lighting for the endless sector.
pub struct World {
    pub theme: Theme,
    pub lighting: Lighting,
    pub glows: Vec<(Vec3, f32, Color)>,
    sky: Mesh,
    outer: Batch,
    grain: Texture2D,
    data: HashMap<(i32, i32), ChunkData>,
    light_origin: Vec3,
    chunks: HashMap<(i32, i32), ChunkView>,
    cell: (i32, i32),
}

impl World {
    pub fn new() -> Self {
        let theme = atmosphere::theme(5);
        let sky = atmosphere::sky(2);
        let grain = atmosphere::patina();
        let mut outer = Batch::new();
        outer.unlit = true;
        let ground = mixc(ink(theme.ground), ink(theme.fog), 0.34);
        outer.quad(
            [
                vec3(-340., -0.45, -340.),
                vec3(340., -0.45, -340.),
                vec3(340., -0.45, 340.),
                vec3(-340., -0.45, 340.),
            ],
            [ground; 4],
        );
        Self {
            lighting: atmosphere::lighting(&theme, Vec::new(), &[]),
            theme,
            glows: Vec::new(),
            sky,
            outer,
            grain,
            data: HashMap::new(),
            light_origin: Vec3::splat(f32::INFINITY),
            chunks: HashMap::new(),
            cell: (i32::MIN, i32::MIN),
        }
    }

    /// Build any missing visible cells, then refresh dynamic lights and the
    /// collision solid set used by guard shading and effect occlusion.
    pub fn sync(&mut self, view: &Frustum, center: Vec3, blocks: &[Block]) {
        let cell = cell_of(center);
        if cell != self.cell {
            let keep = VIEW_RADIUS + 1;
            self.chunks
                .retain(|k, _| (k.0 - cell.0).abs().max((k.1 - cell.1).abs()) <= keep);
            self.data
                .retain(|k, _| (k.0 - cell.0).abs().max((k.1 - cell.1).abs()) <= keep);
            self.light_origin = Vec3::splat(f32::INFINITY);
            self.cell = cell;
        }
        let extent = vec3(SIZE * 0.5 + 2., 9., SIZE * 0.5 + 2.);
        // Build missing visible cells nearest-first and cap how many meshes are
        // uploaded in one frame so a fast turn or a cell crossing never stalls
        // the frame. Far cells fill in over the next few frames.
        let mut pending: Vec<((i32, i32), f32)> = Vec::new();
        for dz in -VIEW_RADIUS..=VIEW_RADIUS {
            for dx in -VIEW_RADIUS..=VIEW_RADIUS {
                let key = (cell.0 + dx, cell.1 + dz);
                if self.chunks.contains_key(&key) {
                    continue;
                }
                let c = cell_center(key);
                if !view.intersects(vec3(c.x, 4., c.z), extent) {
                    continue;
                }
                pending.push((key, c.distance_squared(center)));
            }
        }
        pending.sort_by(|a, b| a.1.total_cmp(&b.1));
        let budget = if self.chunks.is_empty() { 6 } else { 2 };
        for &(key, _) in pending.iter().take(budget) {
            // Bake against neighbouring lamps and solids so light pools
            // and shadows continue seamlessly across chunk seams.
            let mut baked_lights = Vec::new();
            let mut baked_solids = Vec::new();
            for nz in -1..=1 {
                for nx in -1..=1 {
                    let near = self
                        .data
                        .entry((key.0 + nx, key.1 + nz))
                        .or_insert_with_key(|&(x, z)| generate(x, z));
                    for l in &near.lamps {
                        baked_lights.push(PointLight {
                            p: l.lens(),
                            color: ink(l.color),
                            radius: 10.5,
                            power: l.power * 0.9,
                        });
                    }
                    baked_solids.extend_from_slice(&near.blocks);
                }
            }
            let chunk = build_view(
                &self.data[&key],
                &self.theme,
                &self.grain,
                baked_lights,
                &baked_solids,
            );
            self.chunks.insert(key, chunk);
        }
        if self.lighting.solids.as_ref() != blocks {
            self.lighting.solids = blocks.into();
        }
        if pending.is_empty() && self.light_origin.distance_squared(center) < 0.25 {
            return;
        }
        self.light_origin = center;
        self.lighting.lights.clear();
        self.glows.clear();
        for (key, chunk) in &self.chunks {
            if (key.0 - cell.0).abs().max((key.1 - cell.1).abs()) > 2 {
                continue;
            }
            self.lighting.lights.extend_from_slice(&chunk.lights);
            self.glows.extend_from_slice(&chunk.glows);
        }
        self.lighting.lights.sort_unstable_by(|a, b| {
            a.p.distance_squared(center)
                .total_cmp(&b.p.distance_squared(center))
        });
        self.lighting.lights.truncate(10);
    }

    pub fn draw(
        &mut self,
        view: &Frustum,
        center: Vec3,
        damage: &crate::damage::Damage,
        p: &crate::profile::Profile,
        projection: Mat4,
        rt: &RenderTarget,
    ) {
        let detail = p.fx & crate::profile::FX_TEXTURES != 0;
        let glow = p.fx & crate::profile::FX_ATMOSPHERE != 0;
        let scene = crate::surfaces::Scene::new(
            projection,
            center + Vec3::Y * 1.55,
            &self.lighting,
            p,
            true,
        );
        transformed(Mat4::from_translation(center), || draw_mesh(&self.sky));
        transformed(Mat4::from_translation(vec3(center.x, 0., center.z)), || {
            self.outer.draw()
        });
        let extent = vec3(SIZE * 0.5 + 2., 9., SIZE * 0.5 + 2.);
        let visible = |key: &(i32, i32)| {
            let c = cell_center(*key);
            view.intersects(vec3(c.x, 4., c.z), extent)
        };
        scene.road(|| {
            for (key, chunk) in &mut self.chunks {
                if visible(key) {
                    chunk.ground.draw(&damage.craters);
                }
            }
        });
        let chunks = self
            .chunks
            .iter()
            .filter(|(key, _)| visible(key))
            .map(|(_, c)| c);
        Architecture::draw(
            chunks
                .clone()
                .flat_map(|c| std::iter::once(&c.base).chain(detail.then_some(&c.trim))),
            view,
            &scene,
            rt,
        );
        for chunk in chunks {
            chunk.crates.draw(view, detail, damage);
        }
        if glow {
            for (key, chunk) in &self.chunks {
                if visible(key) {
                    chunk.glow.draw(view);
                }
            }
            for (key, chunk) in &self.chunks {
                if visible(key) {
                    chunk.halo.draw(view);
                }
            }
        }
    }
}
