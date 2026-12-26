use crate::{
    atmosphere::{self, Theme, Water},
    campaign::*,
    geometry::*,
    props, yard,
};
use macroquad::prelude::*;

pub struct Environment {
    pub base: Batch,
    pub trim: Batch,
    pub glow: Batch,
    pub halo: Batch,
    pub signs: Vec<Mesh>,
    pub paving: Mesh,
    pub sky: Mesh,
    pub water: Option<Water>,
    pub theme: Theme,
    pub lighting: Lighting,
    pub glows: Vec<(Vec3, f32, Color)>,
}

impl Environment {
    pub fn update(&mut self, time: f32) {
        if let Some(w) = &mut self.water {
            w.update(time, &self.theme);
        }
    }
}

struct Lamp {
    p: Vec3,
    dir: f32,
    h: f32,
    color: u32,
    power: f32,
    lit: bool,
}

fn lamps(id: usize) -> Vec<Lamp> {
    let t = atmosphere::theme(id);
    let lit = id != 1;
    let mut v = Vec::new();
    for i in 0..10 {
        let side = if i % 2 == 0 { 1.0f32 } else { -1.0 };
        let x = side * 17.3;
        let z = 4.0 - (i / 2) as f32 * 13.0;
        let dir = if side > 0. { std::f32::consts::PI } else { 0. };
        v.push(Lamp {
            p: vec3(x, 0., z),
            dir,
            h: 6.0,
            color: t.lamp,
            power: t.lamp_power,
            lit,
        });
    }
    // Two low bollard lights flanking the objective console.
    for x in [-8.5f32, -1.5] {
        v.push(Lamp {
            p: vec3(x, 0., -49.0),
            dir: if x < -5. { 0.4 } else { -0.4 },
            h: 3.4,
            color: t.lamp,
            power: t.lamp_power * 0.8,
            lit,
        });
    }
    v
}

fn block_color(id: usize, i: usize) -> u32 {
    match id {
        0 => [0x9a5b48, 0x3f6d78, 0x8b7a4f, 0x4f6079, 0x7a4b3d][i % 5],
        1 => [0xa08562, 0x8e7557, 0x9b7e5c, 0x7e6a55][i % 4],
        2 => [0x4c5f6e, 0x7a4f44, 0x3f626b, 0x5c5a52][i % 4],
        3 => [0x4a6a78, 0x8a5a48, 0x5c7a86, 0x7a6a4c][i % 4],
        _ => [0x8a6a5a, 0x6f5a6a, 0x9a7a62, 0x5c6478][i % 4],
    }
}

pub fn build(id: usize, map: &Site) -> Environment {
    let t = atmosphere::theme(id);
    let lamps = lamps(id);
    let lights: Vec<PointLight> = lamps
        .iter()
        .filter(|l| l.lit)
        .map(|l| PointLight {
            p: l.p + Vec3::Y * (l.h + 0.1) + vec3(l.dir.cos() * 1.7, 0., l.dir.sin() * 1.7),
            color: ink(l.color),
            radius: 10.5,
            power: l.power * 0.85,
        })
        .collect();
    let light = atmosphere::lighting(&t, lights);
    let mut base = Batch::with_lighting(light.clone());
    let mut trim = Batch::with_lighting(light.clone());
    let mut glow = Batch::with_lighting(light.clone());
    glow.unlit = true;
    let mut halo = Batch::new();
    halo.unlit = true;

    // ---- Terrain -----------------------------------------------------------
    let water_side = id != 1 && id != 4;
    // Ground strips around the detailed paving plane avoid overdraw.
    base.brick(vec3(-52., -0.18, -24.), vec3(66., 0.36, 80.), t.ground);
    let east_x = if water_side { 19.6 } else { 52. };
    let east_w = if water_side { 1.2 } else { 66. };
    base.brick(vec3(east_x, -0.18, -24.), vec3(east_w, 0.36, 80.), t.ground);
    base.brick(vec3(0., -0.18, -59.), vec3(38., 0.36, 10.), t.ground);
    base.brick(vec3(0., -0.18, 12.), vec3(38., 0.36, 8.), t.ground);
    if water_side {
        // Quay wall dropping into the basin
        base.brick(
            vec3(19.95, -0.55, -22.),
            vec3(0.7, 1.5, 176.),
            props::shade_u32(t.wall, 0.55),
        );
        base.brick(
            vec3(19.4, 0.015, -22.),
            vec3(1.05, 0.09, 64.4),
            props::shade_u32(t.wall, 1.05),
        );
        for j in 0..28 {
            let z = -53.6 + j as f32 * 2.3;
            trim.brick(
                vec3(19.42, 0.07, z),
                vec3(0.92, 0.03, 0.09),
                props::shade_u32(t.wall, 0.62),
            );
        }
        // Old tyres hanging on the quay face
        for z in [-38.0f32, -18.0, 2.0] {
            trim.ellipsoid(
                vec3(20.28, -0.12, z),
                vec3(0.16, 0.34, 0.34),
                10,
                5,
                0x1f2426,
            );
            trim.ellipsoid(vec3(20.3, -0.12, z), vec3(0.1, 0.17, 0.17), 8, 4, 0x394347);
        }
        // Mooring bollards and sagging ropes along the quay.
        for (i, z) in [-45.0f32, -30.0, -15.0, 0.0].iter().enumerate() {
            props::bollard(&mut base, &mut trim, vec3(18.55, 0., *z));
            if i < 3 {
                trim.cable(
                    vec3(18.55, 0.52, *z),
                    vec3(18.55, 0.52, *z + 15.0),
                    1.05,
                    0.045,
                    0x8c7d60,
                    8,
                );
            }
        }
    } else {
        // Desert drifts piling against the perimeter walls.
        for j in 0..24 {
            let z = -52. + j as f32 * 2.6;
            trim.ellipsoid(
                vec3(-18.6 + (j as f32 * 0.7).sin() * 0.15, 0.02, z),
                vec3(0.55, 0.22, 1.7),
                8,
                4,
                0xb5946b,
            );
            trim.ellipsoid(
                vec3(18.6, 0.02, z + 1.2),
                vec3(0.5, 0.2, 1.6),
                8,
                4,
                0xb5946b,
            );
        }
        for j in 0..12 {
            let x = -17. + j as f32 * 3.1;
            trim.ellipsoid(vec3(x, 0.02, 7.6), vec3(1.8, 0.2, 0.5), 8, 4, 0xb5946b);
            trim.ellipsoid(
                vec3(x + 1.2, 0.02, -53.6),
                vec3(1.8, 0.2, 0.5),
                8,
                4,
                0xb5946b,
            );
        }
    }

    // ---- Perimeter & structures (collision blocks) -------------------------
    for (i, v) in map.blocks.iter().enumerate() {
        let p = v.p;
        let s = v.size;
        match v.kind {
            0 => props::container(
                &mut base,
                &mut trim,
                &mut glow,
                p,
                s,
                block_color(id, i),
                t.accent,
                i as i32 + id as i32 * 17,
                id != 1,
            ),
            1 => props::building(
                &mut base,
                &mut trim,
                &mut glow,
                p,
                s,
                &t,
                i as i32 + id as i32 * 31,
                true,
            ),
            2 => props::crate_stack(&mut base, &mut trim, p, s, &t, i as i32),
            _ => props::wall_section(&mut base, &mut trim, &mut glow, p, s, &t, i as i32),
        }
    }

    // ---- Street lamps ------------------------------------------------------
    for l in &lamps {
        props::lamp_post(
            &mut base, &mut trim, &mut glow, &mut halo, l.p, l.dir, l.h, l.color, l.power, l.lit,
        );
    }

    // ---- Site dressing -----------------------------------------------------
    match id {
        0 => {
            // Stacked containers and warehouses outside the west wall.
            for (i, z) in [-46.0f32, -37.0, -28.0, -12.0].iter().enumerate() {
                for lvl in 0..(2 + (i % 2)) {
                    let c = block_color(id, i + lvl);
                    props::container(
                        &mut base,
                        &mut trim,
                        &mut glow,
                        vec3(-25.5, 1.35 + lvl as f32 * 2.72, *z),
                        vec3(2.5, 2.6, 7.4),
                        c,
                        t.accent,
                        i as i32 * 5 + lvl as i32,
                        false,
                    );
                }
            }
            for (i, z) in [1.0f32, 12.0].iter().enumerate() {
                props::container(
                    &mut base,
                    &mut trim,
                    &mut glow,
                    vec3(-26.0, 1.4 + i as f32 * 2.72, *z),
                    vec3(7.4, 2.6, 2.6),
                    0x3f6d78,
                    t.accent,
                    30 + i as i32,
                    false,
                );
            }
            // Fish crates, nets and pallets along the quay.
            props::crate_small(
                &mut base,
                &mut trim,
                vec3(18.1, 0., -10.2),
                0.72,
                0.2,
                0x8a7450,
            );
            props::crate_small(
                &mut base,
                &mut trim,
                vec3(18.15, 0., -11.1),
                0.62,
                -0.15,
                0x7d6a48,
            );
            props::crate_small(
                &mut base,
                &mut trim,
                vec3(18.1, 0.72, -10.5),
                0.55,
                0.5,
                0x947c55,
            );
            props::pallet(&mut base, vec3(17.6, 0., -24.5), 0.2);
            props::pallet(&mut base, vec3(17.7, 0.16, -24.55), 0.15);
            props::barrel(&mut base, &mut trim, vec3(18.0, 0., -36.5), 0x7d4a3a);
            props::barrel(&mut base, &mut trim, vec3(17.4, 0., -37.2), 0x445f6a);
            props::barrel(&mut base, &mut trim, vec3(18.0, 0., -4.0), 0x4e6a58);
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
                props::cactus(&mut base, vec3(x, 0., z), h, 0x5c7a58);
            }
            for (x, z, s, c) in [
                (-16.9f32, -12.0f32, 0.6f32, 0x9b8568u32),
                (17.0, -6.0, 0.45, 0x8f7b60),
                (-17.1, -35.0, 0.5, 0xa08a6c),
                (17.1, -29.0, 0.55, 0x978266),
                (-6.0, 7.1, 0.5, 0x9b8568),
                (3.0, 7.2, 0.42, 0x8f7b60),
            ] {
                props::rock(&mut base, vec3(x, 0., z), s, c, x as i32);
            }
            for (x, z, s) in [
                (-17.2f32, -19.0f32, 0.55f32),
                (17.2, -33.0, 0.6),
                (-17.0, -46.0, 0.5),
                (6.5, 6.9, 0.55),
                (-13.0, 6.9, 0.6),
                (17.0, -2.5, 0.48),
            ] {
                props::shrub(&mut base, vec3(x, 0., z), s, 0x8a7a52);
            }
            // Outside the walls: scattered cacti, rocks and solar field.
            for j in 0..26 {
                let a = j as f32 * 2.399;
                let r = 24. + (j as f32 * 7.3).sin().abs() * 12.;
                let x = a.cos() * r;
                let z = -22. + a.sin() * r;
                if x.abs() < 22. && z > -58. && z < 11. {
                    continue;
                }
                if j % 3 == 0 {
                    props::rock(
                        &mut base,
                        vec3(x, 0., z),
                        0.9 + (j as f32).sin().abs() * 1.2,
                        0x978266,
                        j,
                    );
                } else {
                    props::cactus(
                        &mut base,
                        vec3(x, 0., z),
                        2.0 + (j as f32 * 1.7).sin().abs() * 1.8,
                        0x5a7655,
                    );
                }
            }
            // Sandbags near the relay console.
            for j in 0..7 {
                let x = -9.6 + j as f32 * 1.15;
                props::crate_small(
                    &mut base,
                    &mut trim,
                    vec3(x, 0., -51.6),
                    0.52,
                    0.1,
                    0xb19a74,
                );
                if j % 2 == 0 {
                    props::crate_small(
                        &mut base,
                        &mut trim,
                        vec3(x + 0.2, 0.52, -51.65),
                        0.46,
                        -0.1,
                        0xa48e6a,
                    );
                }
            }
        }
        2 => {
            // Industrial clutter on the floodgate apron.
            props::pipe_run(
                &mut base,
                &mut trim,
                &[vec3(-18.35, 2.5, -52.0), vec3(-18.35, 2.5, 6.0)],
                0.22,
                0x55646c,
            );
            props::pipe_run(
                &mut base,
                &mut trim,
                &[vec3(-18.35, 1.5, -52.0), vec3(-18.35, 1.5, 6.0)],
                0.14,
                0x6c7a80,
            );
            for (x, z, c) in [
                (17.9f32, -9.0f32, 0x3f5d70u32),
                (18.0, -9.8, 0x3f5d70),
                (18.0, -26.0, 0x7a4f42),
                (-17.9, -21.0, 0x4a5c66),
                (18.0, -43.0, 0x3f5d70),
            ] {
                props::barrel(&mut base, &mut trim, vec3(x, 0., z), c);
            }
            props::dumpster(&mut base, &mut trim, vec3(17.1, 0., -50.6), 1.57, 0x3e5a5f);
            props::dumpster(&mut base, &mut trim, vec3(-17.1, 0., -8.5), 1.57, 0x55493f);
            // Emergency beacons on low bollards near the objective.
            for x in [-8.5f32, -1.5] {
                glow.ellipsoid(vec3(x, 3.44, -49.0), Vec3::splat(0.11), 8, 4, t.accent);
            }
        }
        3 => {
            // Frozen depot: stacked pallets, blue drums and cold-store crates.
            for (i, z) in [-40.0f32, -24.0, -8.0].iter().enumerate() {
                props::container(
                    &mut base,
                    &mut trim,
                    &mut glow,
                    vec3(24.5, 1.35, *z),
                    vec3(6.8, 2.6, 2.5),
                    0x4a6a78,
                    t.accent,
                    40 + i as i32,
                    false,
                );
            }
            for (x, z, c) in [
                (17.9f32, -15.0f32, 0x3f5d70u32),
                (18.0, -15.9, 0x3f5d70),
                (-17.9, -11.0, 0x4a6c7a),
                (-17.8, -33.0, 0x3f5d70),
            ] {
                props::barrel(&mut base, &mut trim, vec3(x, 0., z), c);
            }
            props::dumpster(&mut base, &mut trim, vec3(-17.0, 0., -50.4), 1.57, 0x48606a);
            props::pallet(&mut base, vec3(-17.6, 0., -22.4), 0.1);
            props::crate_small(
                &mut base,
                &mut trim,
                vec3(-17.7, 0., -23.0),
                0.7,
                0.2,
                0x8a7450,
            );
        }
        _ => {
            // Relay hill: rock outcrops, scrub and antenna crates.
            for (x, z, sz, c) in [
                (-17.0f32, -6.0f32, 0.7f32, 0x7a6258u32),
                (17.0, -22.0, 0.85, 0x6f5a56),
                (-17.0, -30.0, 0.6, 0x86695e),
                (16.8, -44.0, 0.75, 0x745e5a),
                (-4.0, 7.0, 0.65, 0x7a6258),
                (6.0, 7.0, 0.55, 0x6f5a56),
            ] {
                props::rock(&mut base, vec3(x, 0., z), sz, c, x as i32);
            }
            for (x, z, sz) in [
                (-17.2f32, -15.0f32, 0.5f32),
                (17.2, -34.0, 0.55),
                (-10.0, 6.9, 0.5),
            ] {
                props::shrub(&mut base, vec3(x, 0., z), sz, 0x7a6a5a);
            }
            for j in 0..18 {
                let a = j as f32 * 2.399;
                let r = 25. + (j as f32 * 6.1).sin().abs() * 12.;
                let x = a.cos() * r;
                let z = -22. + a.sin() * r;
                if x.abs() < 21.5 && z > -58. && z < 11. {
                    continue;
                }
                props::rock(
                    &mut base,
                    vec3(x, 0., z),
                    1.0 + (j as f32).sin().abs() * 1.6,
                    0x6f5a56,
                    j,
                );
            }
            props::crate_small(
                &mut base,
                &mut trim,
                vec3(-17.6, 0., -44.0),
                0.72,
                0.1,
                0x8a7450,
            );
            props::pallet(&mut base, vec3(17.6, 0., -6.2), 0.2);
        }
    }

    // ---- Shared yard clutter along the walls -------------------------------
    props::barrel(&mut base, &mut trim, vec3(-17.8, 0., -2.0), 0x6b4b3c);
    props::crate_small(
        &mut base,
        &mut trim,
        vec3(-17.9, 0., -16.2),
        0.78,
        0.15,
        0x8a7450,
    );
    props::pallet(&mut base, vec3(-17.8, 0., -29.2), 0.05);
    props::ac_unit(
        &mut base,
        &mut trim,
        vec3(-17.75, 0., -44.6),
        1.57,
        0x77858a,
    );
    props::barrel(&mut base, &mut trim, vec3(17.9, 0., -7.4), 0x4e6a58);
    props::crate_small(
        &mut base,
        &mut trim,
        vec3(17.95, 0., -20.2),
        0.7,
        0.3,
        0x7d6a48,
    );
    props::pallet(&mut base, vec3(17.85, 0., -32.8), -0.1);
    props::crate_small(
        &mut base,
        &mut trim,
        vec3(-15.4, 0., -52.5),
        0.8,
        0.1,
        0x8a7450,
    );
    props::barrel(&mut base, &mut trim, vec3(-14.5, 0., -52.6), 0x6b4b3c);
    props::dumpster(&mut base, &mut trim, vec3(11.4, 0., -52.4), 0., 0x40575b);
    props::ac_unit(&mut base, &mut trim, vec3(7.6, 0., -52.75), 0., 0x77858a);
    props::traffic_cone(&mut base, &mut trim, vec3(-3.2, 0., 6.4));
    props::traffic_cone(&mut base, &mut trim, vec3(-2.2, 0., 6.6));
    props::traffic_cone(&mut base, &mut trim, vec3(4.0, 0., -46.5));
    props::traffic_cone(&mut base, &mut trim, vec3(-12.0, 0., -46.8));
    props::crate_small(&mut base, &mut trim, vec3(8.2, 0., 6.7), 0.7, 0.2, 0x8a7450);
    props::pallet(&mut base, vec3(10.6, 0., 6.6), 0.1);
    props::sign_board(
        &mut base,
        &mut trim,
        &mut glow,
        vec3(5.2, 0., 4.6),
        0.25,
        0x2c4a52,
        t.accent,
        true,
    );
    props::sign_board(
        &mut base,
        &mut trim,
        &mut glow,
        vec3(-16.6, 0., -34.5),
        1.45,
        0x2c4a52,
        t.accent,
        true,
    );

    // ---- Skyline and distant industry --------------------------------------
    skyline(&mut base, &mut trim, &mut glow, &t, id);
    crate::landmarks::structures(id, &mut base, &mut trim, &mut glow, &mut halo, &t);

    // ---- Paving texture with baked shadows, puddles and lamp pools ---------
    let paving = yard::paving(id);
    let grain = atmosphere::patina();
    for mesh in &mut base.chunks {
        mesh.texture = Some(grain.clone());
    }
    let water = if water_side {
        Some(Water::new(19.7, 92.0, -82.0, 16.0, -0.34, 26, 36))
    } else {
        None
    };
    let mut glows: Vec<(Vec3, f32, Color)> = Vec::new();
    for l in &lamps {
        if l.lit {
            let lens =
                l.p + Vec3::Y * (l.h + 0.08) + vec3(l.dir.cos() * 1.75, 0., l.dir.sin() * 1.75);
            glows.push((lens, 0.95, with_alpha(ink(l.color), 0.62)));
        }
    }
    glows.push((
        map.console + vec3(0., 1.15, -0.4),
        0.75,
        with_alpha(ink(t.accent), 0.55),
    ));
    glows.push((
        map.exit + vec3(0., 1.55, 0.),
        1.1,
        with_alpha(ink(0x83ffbd), 0.7),
    ));
    Environment {
        base,
        trim,
        glow,
        halo,
        signs: yard::signage(map, id),
        paving,
        sky: atmosphere::sky(id),
        water,
        theme: t,
        lighting: light,
        glows,
    }
}

fn skyline(base: &mut Batch, trim: &mut Batch, glow: &mut Batch, t: &Theme, id: usize) {
    let fog = ink(t.fog);
    let wall = ink(t.wall);
    let lit = id != 1;
    if id == 1 || id == 4 {
        // Mesa formations on the desert horizon.
        for j in 0..6 {
            let a = 0.5 + j as f32 * 0.92;
            let r = 118. + (j as f32 * 2.3).sin() * 8.;
            let x = a.cos() * r;
            let z = -22. + a.sin() * r;
            let h = 10. + (j as f32 * 1.7).sin().abs() * 8.;
            let c = mixc(ink(t.mountain_near), fog, 0.52);
            let u = ((c.r * 255.) as u32) << 16 | ((c.g * 255.) as u32) << 8 | (c.b * 255.) as u32;
            base.brick(vec3(x, h * 0.5, z), vec3(34. + j as f32 * 2., h, 22.), u);
            base.brick(vec3(x + 8., h * 0.34, z + 4.), vec3(20., h * 0.68, 26.), u);
        }
        let _ = wall;
        return;
    }
    for i in 0..38 {
        let a = i as f32 * 0.1653 + 0.1;
        let r = 62. + (i as f32 * 3.7).sin().abs() * 14.;
        let x = a.cos() * r;
        let z = -22. + a.sin() * r;
        if z > -5. && x > 18. && x < 44. {
            // keep the basin open for the freighter and ferry
            continue;
        }
        let h = 5. + ((i as f32 * 1.91).sin().abs()) * 15.;
        let w = 5. + ((i as f32 * 0.73).cos().abs()) * 5.;
        let c = mixc(mixc(wall, ink(t.structure), (i % 3) as f32 * 0.3), fog, 0.3);
        let u = ((c.r * 255.) as u32) << 16 | ((c.g * 255.) as u32) << 8 | (c.b * 255.) as u32;
        base.brick(vec3(x, h * 0.5, z), vec3(w, h, w * 0.8), u);
        // Roof plant
        trim.brick(
            vec3(x + w * 0.15, h + 0.5, z),
            vec3(w * 0.3, 1.0, w * 0.25),
            u,
        );
        if lit {
            let cols = 3usize;
            let rows = (h / 2.2) as usize;
            for r in 0..rows {
                for k in 0..cols {
                    if (i * 7 + r * 3 + k * 5) % 7 == 0 {
                        continue;
                    }
                    let wx = x - w * 0.3 + k as f32 * w * 0.3;
                    let wy = 1.6 + r as f32 * 2.2;
                    let toward = vec3(-x, 0., -22. - z).normalize_or_zero() * (w * 0.42);
                    let cw = if (i + r + k) % 3 == 0 {
                        0xffd28a
                    } else {
                        0xffe6b8
                    };
                    glow.brick(vec3(wx, wy, z) + toward, vec3(0.8, 0.6, 0.05), cw);
                }
            }
        }
    }
    // Distant chimneys with red beacons.
    for (x, z, h) in [
        (-58.0f32, -48.0f32, 24.0f32),
        (56.0, -52.0, 20.0),
        (-40.0, -76.0, 28.0),
    ] {
        let c = mixc(ink(t.wall), fog, 0.35);
        let u = ((c.r * 255.) as u32) << 16 | ((c.g * 255.) as u32) << 8 | (c.b * 255.) as u32;
        base.drum(vec3(x, 0., z), vec2(2.0, 2.0), h, 0.55, 10, u);
        glow.ellipsoid(vec3(x, h + 0.4, z), Vec3::splat(0.3), 8, 4, 0xff5a45);
    }
}

pub fn bake_surfaces(dir: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    for id in 0..crate::profile::MISSIONS {
        let lamps = lamps(id);
        let ground_lights: Vec<PointLight> = lamps
            .iter()
            .filter(|l| l.lit)
            .map(|l| PointLight {
                p: vec3(l.p.x, 0., l.p.z),
                color: ink(l.color),
                radius: 9.5,
                power: l.power,
            })
            .collect();

        let yard = yard::bake_paving(
            &crate::campaign::site(id),
            id,
            &atmosphere::theme(id),
            &ground_lights,
        );
        for (name, img) in [("sky", atmosphere::bake_sky(id)), ("yard", yard)] {
            image::save_buffer(
                dir.join(format!("{name}-{id}.png")),
                &img.bytes,
                img.width.into(),
                img.height.into(),
                image::ColorType::Rgba8,
            )
            .map_err(std::io::Error::other)?;
        }
    }
    Ok(())
}
