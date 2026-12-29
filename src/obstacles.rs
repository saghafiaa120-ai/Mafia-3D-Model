use crate::{campaign::Block, geometry::Batch, props};
use macroquad::prelude::*;

#[derive(Clone, Copy)]
pub enum Prop {
    Barrel(Vec3, u32),
    Crate(Vec3, f32, f32, u32),
    Pallet(Vec3, f32),
    Rock(Vec3, f32, u32),
    Cactus(Vec3, f32, u32),
    Dumpster(Vec3, f32, u32),
    Cooler(Vec3, f32, u32),
    Sign(Vec3, f32),
    Cone(Vec3),
}

use Prop::*;

impl Prop {
    pub fn draw(self, base: &mut Batch, trim: &mut Batch, glow: &mut Batch, accent: u32) {
        match self {
            Barrel(p, c) => props::barrel(base, trim, p, c),
            Crate(p, size, yaw, c) => props::crate_small(base, trim, p, size, yaw, c),
            Pallet(p, yaw) => props::pallet(base, p, yaw),
            Rock(p, size, c) => props::rock(base, p, size, c, p.x as i32),
            Cactus(p, h, c) => props::cactus(base, p, h, c),
            Dumpster(p, yaw, c) => props::dumpster(base, trim, p, yaw, c),
            Cooler(p, yaw, c) => props::ac_unit(base, trim, p, yaw, c),
            Sign(p, yaw) => props::sign_board(base, trim, glow, p, yaw, 0x2c4a52, accent, true),
            Cone(p) => props::traffic_cone(base, trim, p),
        }
    }

    pub fn collider(&self) -> Block {
        let (p, size, yaw) = match *self {
            Barrel(p, _) => (p, vec3(0.58, 0.9, 0.58), 0.),
            Crate(p, s, y, _) => (p, Vec3::splat(s), y),
            Pallet(p, y) => (p, vec3(1.15, 0.1625, 1.05), y),
            Rock(p, s, _) => (p, vec3(1.75, 0.83, 1.4) * s, 0.),
            Cactus(p, h, _) => (p, vec3(0.32, h, 0.32), 0.),
            Dumpster(p, y, _) => (p, vec3(1.9, 1.18, 1.1), y),
            Cooler(p, y, _) => (p, vec3(1.1, 0.83, 0.54), y),
            Sign(p, y) => (p, vec3(0.09, 2.2, 0.09), y),
            Cone(p) => (p, vec3(0.32, 0.72, 0.32), 0.),
        };
        let (sin, cos) = yaw.sin_cos();
        let extent = size * cos.abs() + size.zyx() * sin.abs();
        let mut block = Block::obstacle(p, vec3(extent.x, size.y, extent.z));
        if matches!(self, Crate(..)) {
            block.kind = crate::damage::CRATE;
        }
        block
    }
}

pub fn placements(id: usize) -> Vec<Prop> {
    let mut items = Vec::new();
    match id {
        0 => {
            // Fish crates, nets and pallets along the quay.
            items.push(Crate(vec3(18.1, 0., -10.2), 0.72, 0.2, 0x8a7450));
            items.push(Crate(vec3(18.15, 0., -11.1), 0.62, -0.15, 0x7d6a48));
            items.push(Crate(vec3(18.1, 0.72, -10.5), 0.55, 0.5, 0x947c55));
            items.push(Pallet(vec3(17.6, 0., -24.5), 0.2));
            items.push(Pallet(vec3(17.7, 0.16, -24.55), 0.15));
            items.push(Barrel(vec3(18.0, 0., -36.5), 0x7d4a3a));
            items.push(Barrel(vec3(17.4, 0., -37.2), 0x445f6a));
            items.push(Barrel(vec3(18.0, 0., -4.0), 0x4e6a58));
        }
        1 => {
            // Desert flora, rocks and sandbags around the yard edges.
            for (x, z, h) in [
                (-17.6f32, -4.6f32, 2.4f32),
                (17.4, -14.5, 2.9),
                (-17.5, -25.4, 2.1),
                (17.5, -41.0, 2.6),
                (-9.5, 7.0, 1.9),
                (9.5, 7.0, 2.2),
            ] {
                items.push(Cactus(vec3(x, 0., z), h, 0x5c7a58));
            }
            for (x, z, s, c) in [
                (-16.9f32, -12.0f32, 0.6f32, 0x9b8568u32),
                (17.0, -6.0, 0.45, 0x8f7b60),
                (-17.1, -35.0, 0.5, 0xa08a6c),
                (17.1, -29.0, 0.55, 0x978266),
                (-6.0, 7.1, 0.5, 0x9b8568),
                (3.0, 7.2, 0.42, 0x8f7b60),
            ] {
                items.push(Rock(vec3(x, 0., z), s, c));
            }
            // Sandbags near the relay console.
            for j in 0..7 {
                let x = -9.6 + j as f32 * 1.15;
                items.push(Crate(vec3(x, 0., -51.6), 0.52, 0.1, 0xb19a74));
                if j % 2 == 0 {
                    items.push(Crate(vec3(x + 0.2, 0.52, -51.65), 0.46, -0.1, 0xa48e6a));
                }
            }
        }
        2 => {
            for (x, z, c) in [
                (17.9f32, -9.0f32, 0x3f5d70u32),
                (18.0, -9.8, 0x3f5d70),
                (18.0, -26.0, 0x7a4f42),
                (-17.9, -21.0, 0x4a5c66),
                (18.0, -43.0, 0x3f5d70),
            ] {
                items.push(Barrel(vec3(x, 0., z), c));
            }
            items.push(Dumpster(vec3(17.1, 0., -50.6), 1.57, 0x3e5a5f));
            items.push(Dumpster(vec3(-17.1, 0., -8.5), 1.57, 0x55493f));
        }
        3 => {
            for (x, z, c) in [
                (17.9f32, -15.0f32, 0x3f5d70u32),
                (18.0, -15.9, 0x3f5d70),
                (-17.9, -11.0, 0x4a6c7a),
                (-17.8, -33.0, 0x3f5d70),
            ] {
                items.push(Barrel(vec3(x, 0., z), c));
            }
            items.push(Dumpster(vec3(-17.0, 0., -50.4), 1.57, 0x48606a));
            items.push(Pallet(vec3(-17.6, 0., -22.4), 0.1));
            items.push(Crate(vec3(-17.7, 0., -23.0), 0.7, 0.2, 0x8a7450));
        }
        4 => {
            // Relay hill: rock outcrops, scrub and antenna crates.
            for (x, z, sz, c) in [
                (-17.0f32, -6.0f32, 0.7f32, 0x7a6258u32),
                (17.0, -22.0, 0.85, 0x6f5a56),
                (-17.0, -30.0, 0.6, 0x86695e),
                (16.8, -44.0, 0.75, 0x745e5a),
                (-4.0, 7.0, 0.65, 0x7a6258),
                (6.0, 7.0, 0.55, 0x6f5a56),
            ] {
                items.push(Rock(vec3(x, 0., z), sz, c));
            }
            items.push(Crate(vec3(-17.6, 0., -44.0), 0.72, 0.1, 0x8a7450));
            items.push(Pallet(vec3(17.6, 0., -6.2), 0.2));
        }
        _ => unreachable!(),
    }
    // ---- Shared yard clutter along the walls -------------------------------
    items.push(Barrel(vec3(-17.8, 0., -2.0), 0x6b4b3c));
    items.push(Crate(vec3(-17.9, 0., -16.2), 0.78, 0.15, 0x8a7450));
    items.push(Pallet(vec3(-17.8, 0., -29.2), 0.05));
    items.push(Cooler(vec3(-17.75, 0., -44.6), 1.57, 0x77858a));
    items.push(Barrel(vec3(17.9, 0., -7.4), 0x4e6a58));
    items.push(Crate(vec3(17.95, 0., -20.2), 0.7, 0.3, 0x7d6a48));
    items.push(Pallet(vec3(17.85, 0., -32.8), -0.1));
    items.push(Crate(vec3(-15.4, 0., -52.5), 0.8, 0.1, 0x8a7450));
    items.push(Barrel(vec3(-14.5, 0., -52.6), 0x6b4b3c));
    items.push(Dumpster(vec3(11.4, 0., -52.4), 0., 0x40575b));
    items.push(Cooler(vec3(7.6, 0., -52.75), 0., 0x77858a));
    items.push(Cone(vec3(-3.2, 0., 6.4)));
    items.push(Cone(vec3(-2.2, 0., 6.6)));
    items.push(Cone(vec3(5.2, 0., -46.5)));
    items.push(Cone(vec3(-12.0, 0., -46.8)));
    items.push(Crate(vec3(8.2, 0., 6.7), 0.7, 0.2, 0x8a7450));
    items.push(Pallet(vec3(10.6, 0., 6.6), 0.1));
    items.push(Sign(vec3(5.2, 0., 4.6), 0.25));
    items.push(Sign(vec3(-16.6, 0., -34.5), 1.45));

    items
}
