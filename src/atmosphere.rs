use crate::geometry::{ink, mixc, Lighting, PointLight};
use macroquad::prelude::*;

/// Art direction and baked lighting for one mission site.
#[derive(Clone, Debug)]
pub struct Theme {
    pub sky_top: u32,
    pub sky_mid: u32,
    pub horizon: u32,
    pub sun_color: u32,
    pub sun_dir: Vec3,
    pub sun_radius: f32,
    pub cloud: u32,
    pub cloud_shadow: u32,
    pub mountain_far: u32,
    pub mountain_near: u32,
    pub key_color: u32,
    pub key_power: f32,
    pub ambient_sky: u32,
    pub ambient_ground: u32,
    pub rim: u32,
    pub fog: u32,
    pub fog_density: f32,
    pub ground: u32,
    pub paving: [f32; 3],
    pub wall: u32,
    pub structure: u32,
    pub accent: u32,
    pub lamp: u32,
    pub lamp_power: f32,
    pub water: u32,
    pub water_deep: u32,
    pub stars: f32,
    pub dust: f32,
    pub grade: [f32; 4], // lift, gain, saturation, vignette
}

pub fn theme(id: usize) -> Theme {
    match id {
        0 => Theme {
            sky_top: 0x10213e,
            sky_mid: 0x365679,
            horizon: 0xff956b,
            sun_color: 0xffe2b4,
            sun_dir: vec3(-0.46, 0.17, -0.87).normalize(),
            sun_radius: 0.055,
            cloud: 0xf7d3bd,
            cloud_shadow: 0x5d7389,
            mountain_far: 0x8fa4b3,
            mountain_near: 0x556b7d,
            key_color: 0xffd7b0,
            key_power: 0.95,
            ambient_sky: 0x8aa7bd,
            ambient_ground: 0x47565c,
            rim: 0x9fc2d8,
            fog: 0x93a8b4,
            fog_density: 0.0085,
            ground: 0x46565a,
            paving: [104., 116., 120.],
            wall: 0x5d7079,
            structure: 0x5b6f78,
            accent: 0xe9a65a,
            lamp: 0xffc978,
            lamp_power: 1.35,
            water: 0x2d5568,
            water_deep: 0x16303f,
            stars: 0.18,
            dust: 0.,
            grade: [0.015, 1.02, 1.08, 0.42],
        },
        1 => Theme {
            sky_top: 0x33567f,
            sky_mid: 0xb98a72,
            horizon: 0xffc37c,
            sun_color: 0xffe8b8,
            sun_dir: vec3(-0.42, 0.22, -0.88).normalize(),
            sun_radius: 0.07,
            cloud: 0xffd9a8,
            cloud_shadow: 0x8d6e68,
            mountain_far: 0xd8a982,
            mountain_near: 0x9c7458,
            key_color: 0xffcf8c,
            key_power: 0.95,
            ambient_sky: 0xa8968a,
            ambient_ground: 0x5c4a3c,
            rim: 0xffb070,
            fog: 0xdcb28a,
            fog_density: 0.007,
            ground: 0xa4875f,
            paving: [170., 144., 110.],
            wall: 0x9a7f62,
            structure: 0x997e66,
            accent: 0x7ddbc9,
            lamp: 0xffe0a0,
            lamp_power: 0.7,
            water: 0x3d6a70,
            water_deep: 0x1d3c44,
            stars: 0.,
            dust: 0.6,
            grade: [0.02, 1.03, 1.06, 0.38],
        },
        2 => Theme {
            sky_top: 0x050b18,
            sky_mid: 0x10203a,
            horizon: 0x2b4562,
            sun_color: 0xd9e8f6,
            sun_dir: vec3(-0.38, 0.4, -0.83).normalize(),
            sun_radius: 0.036,
            cloud: 0x3b506c,
            cloud_shadow: 0x111c2c,
            mountain_far: 0x263a52,
            mountain_near: 0x142133,
            key_color: 0xa9c8ea,
            key_power: 0.75,
            ambient_sky: 0x4a6384,
            ambient_ground: 0x1e2a38,
            rim: 0x6fa0d0,
            fog: 0x1b2b3f,
            fog_density: 0.013,
            ground: 0x27313d,
            paving: [62., 74., 90.],
            wall: 0x3e4c5c,
            structure: 0x44525f,
            accent: 0xff9d60,
            lamp: 0xffb868,
            lamp_power: 2.0,
            water: 0x1b3448,
            water_deep: 0x0a1624,
            stars: 0.95,
            dust: 0.,
            grade: [0.0, 1.05, 1.1, 0.5],
        },
        3 => Theme {
            sky_top: 0x2a3d54,
            sky_mid: 0x8097a9,
            horizon: 0xdfe4e4,
            sun_color: 0xf3f5f2,
            sun_dir: vec3(-0.32, 0.38, -0.87).normalize(),
            sun_radius: 0.045,
            cloud: 0xe9eff2,
            cloud_shadow: 0x6e8192,
            mountain_far: 0x9fb0bd,
            mountain_near: 0x5e7383,
            key_color: 0xdde9f3,
            key_power: 0.88,
            ambient_sky: 0x94a9bb,
            ambient_ground: 0x46545e,
            rim: 0xbcd6e8,
            fog: 0xc6d4de,
            fog_density: 0.011,
            ground: 0x5a6a70,
            paving: [124., 136., 140.],
            wall: 0x66787f,
            structure: 0x647880,
            accent: 0x6fd0e0,
            lamp: 0xffd9a0,
            lamp_power: 1.05,
            water: 0x3e667a,
            water_deep: 0x1c3a4a,
            stars: 0.,
            dust: 0.,
            grade: [0.02, 1.02, 1.05, 0.42],
        },
        5 => Theme {
            // Endless free-roam sector: steel-blue night washed by warm sodium lamps.
            sky_top: 0x070d1a,
            sky_mid: 0x15263a,
            horizon: 0x3d5368,
            sun_color: 0xd9e8f6,
            sun_dir: vec3(-0.34, 0.46, -0.82).normalize(),
            sun_radius: 0.038,
            cloud: 0x3d5570,
            cloud_shadow: 0x101c2b,
            mountain_far: 0x22364d,
            mountain_near: 0x111f30,
            key_color: 0xa9c8ea,
            key_power: 0.62,
            ambient_sky: 0x456080,
            ambient_ground: 0x1a2735,
            rim: 0x74a6d2,
            fog: 0x1a2b3d,
            fog_density: 0.012,
            ground: 0x232f3a,
            paving: [64., 77., 90.],
            wall: 0x4a5a66,
            structure: 0x4f5e6a,
            accent: 0xff9d60,
            lamp: 0xffb868,
            lamp_power: 1.9,
            water: 0x1b3448,
            water_deep: 0x0a1624,
            stars: 0.92,
            dust: 0.05,
            grade: [0.0, 1.04, 1.09, 0.5],
        },
        _ => Theme {
            sky_top: 0x1f2a4c,
            sky_mid: 0x7a5a86,
            horizon: 0xff9d6b,
            sun_color: 0xffc48a,
            sun_dir: vec3(-0.36, 0.15, -0.92).normalize(),
            sun_radius: 0.06,
            cloud: 0xffb98a,
            cloud_shadow: 0x5f4a66,
            mountain_far: 0x8f6a86,
            mountain_near: 0x4d3a5c,
            key_color: 0xffb27a,
            key_power: 0.82,
            ambient_sky: 0x8c7a98,
            ambient_ground: 0x40364a,
            rim: 0xff9d80,
            fog: 0xb08a96,
            fog_density: 0.009,
            ground: 0x7a5f58,
            paving: [128., 102., 98.],
            wall: 0x7a5c62,
            structure: 0x7d5e66,
            accent: 0x7ddbc9,
            lamp: 0xffc27a,
            lamp_power: 1.4,
            water: 0x3a4a6a,
            water_deep: 0x1a2440,
            stars: 0.4,
            dust: 0.3,
            grade: [0.02, 1.03, 1.08, 0.4],
        },
    }
}

pub fn lighting(t: &Theme, lights: Vec<PointLight>, blocks: &[crate::campaign::Block]) -> Lighting {
    Lighting {
        key_dir: t.sun_dir,
        key_color: scale_col(ink(t.key_color), t.key_power),
        sky: scale_col(ink(t.ambient_sky), 0.86),
        ground: scale_col(ink(t.ambient_ground), 0.9),
        rim: ink(t.rim),
        lights,
        solids: blocks.into(),
        fog: ink(t.fog),
        fog_density: t.fog_density,
    }
}

fn scale_col(c: Color, f: f32) -> Color {
    Color::new((c.r * f).min(1.), (c.g * f).min(1.), (c.b * f).min(1.), c.a)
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

/// Seamless value noise along the horizontal axis.
fn pnoise(x: f32, y: f32, period: i32, seed: u32) -> f32 {
    let xi = x.floor();
    let yi = y.floor();
    let fx = x - xi;
    let fy = y - yi;
    let sx = fx * fx * (3. - 2. * fx);
    let sy = fy * fy * (3. - 2. * fy);
    let ix = xi as i32;
    let iy = yi as i32;
    let x0 = ix.rem_euclid(period);
    let x1 = (ix + 1).rem_euclid(period);
    let a = hash2(x0, iy, seed);
    let b = hash2(x1, iy, seed);
    let c = hash2(x0, iy + 1, seed);
    let d = hash2(x1, iy + 1, seed);
    let top = a + (b - a) * sx;
    let bot = c + (d - c) * sx;
    top + (bot - top) * sy
}

fn fbm(u: f32, v: f32, seed: u32) -> f32 {
    let mut sum = 0.;
    let mut amp = 0.55;
    let mut norm = 0.;
    let mut freq = 5i32;
    let mut y = v * 4.;
    for o in 0..4 {
        sum += pnoise(u * freq as f32, y, freq, seed + o as u32 * 17) * amp;
        norm += amp;
        amp *= 0.5;
        freq *= 2;
        y *= 2.05;
    }
    sum / norm
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

pub fn bake_sky(id: usize) -> Image {
    let t = theme(id);
    let (w, h) = (1024usize, 512usize);
    let top = ink(t.sky_top);
    let mid = ink(t.sky_mid);
    let hor = ink(t.horizon);
    let sun_c = ink(t.sun_color);
    let cloud_c = ink(t.cloud);
    let cloud_s = ink(t.cloud_shadow);
    let far = ink(t.mountain_far);
    let near = ink(t.mountain_near);
    let mut px = vec![0u8; w * h * 4];
    let seed = 1337 + id as u32 * 911;
    for y in 0..h {
        let v = 1. - y as f32 / (h - 1) as f32; // 0 bottom, 1 zenith
        let elev = (v - 0.1) / 0.9 * std::f32::consts::FRAC_PI_2;
        let ce = elev.cos();
        let se = elev.sin();
        for x in 0..w {
            let u = x as f32 / w as f32;
            let a = u * std::f32::consts::TAU;
            let dir = vec3(ce * a.cos(), se, ce * a.sin());
            let sky_t = (elev.max(0.) / std::f32::consts::FRAC_PI_2).clamp(0., 1.);
            let mut c = if sky_t < 0.42 {
                mixc(hor, mid, smoothstep(0., 0.42, sky_t))
            } else {
                mixc(mid, top, smoothstep(0.42, 1., sky_t))
            };
            // Warm scatter around the low sun.
            let sd = dir.dot(t.sun_dir).max(0.);
            let scatter = sd.powf(5.) * 0.45 + sd.powf(24.) * 0.55;
            c = mixc(c, sun_c, scatter.min(0.85));
            // Layered clouds, seamless in azimuth.
            let band = smoothstep(0.02, 0.12, sky_t) * (1. - smoothstep(0.5, 0.86, sky_t));
            if band > 0.001 {
                let n = fbm(u, v * 1.6, seed);
                let n2 = fbm(u + 0.37, v * 3.1 + 0.2, seed + 99);
                let dens = smoothstep(0.47, 0.69, n * 0.62 + n2 * 0.38);
                let dens = dens * band * if id == 2 { 0.72 } else { 0.88 };
                if dens > 0.002 {
                    let lit =
                        (sd.powf(2.) * 0.85 + (1. - dens) * 0.45 + sky_t * 0.25).clamp(0., 1.);
                    let cc = mixc(cloud_s, cloud_c, lit);
                    c = mixc(c, cc, dens);
                }
            }
            // Sun or moon disc with soft halo.
            let cos_r = t.sun_radius.cos();
            let disc = smoothstep(cos_r - 0.0006, cos_r + 0.0004, sd);
            let halo = sd.powf(220.) * 0.55;
            c = mixc(c, sun_c, (halo + disc * 0.95).min(1.));
            if t.stars > 0.01 && sky_t > 0.1 {
                let s = hash2(x as i32, y as i32, seed + 7);
                if s > 0.9972 {
                    let tw = 0.55 + 0.45 * hash2(x as i32, y as i32, seed + 19);
                    let b = ((s - 0.9972) / 0.0028).min(1.) * tw;
                    c = mixc(
                        c,
                        mixc(WHITE, sun_c, 0.3),
                        (b * t.stars * smoothstep(0.1, 0.34, sky_t)).min(1.),
                    );
                }
            }
            // Mountain ridges near the horizon with aerial perspective.
            let ridge1 = 0.085
                + (a * 2. + 0.4).sin() * 0.022
                + (a * 5.3 + 1.2).sin() * 0.012
                + (a * 11.7).cos() * 0.006;
            let ridge2 = 0.045
                + (a * 3.1 + 2.1).sin() * 0.016
                + (a * 7.9 + 0.3).sin() * 0.009
                + (a * 17.3).cos() * 0.004;
            if sky_t < ridge1 {
                let depth = (ridge1 - sky_t) * 16.;
                let m = mixc(far, near, smoothstep(0., 0.9, depth).min(1.));
                c = mixc(c, m, 0.88);
            }
            if sky_t < ridge2 {
                let depth = (ridge2 - sky_t) * 22.;
                let m = mixc(
                    near,
                    scale_col(near, 0.55),
                    smoothstep(0., 0.9, depth).min(1.),
                );
                c = mixc(c, m, 0.94);
            }
            // Horizon haze.
            let haze = (1. - smoothstep(0., 0.12, sky_t)) * 0.35;
            c = mixc(c, hor, haze);
            let i = (y * w + x) * 4;
            px[i] = (c.r.clamp(0., 1.) * 255.) as u8;
            px[i + 1] = (c.g.clamp(0., 1.) * 255.) as u8;
            px[i + 2] = (c.b.clamp(0., 1.) * 255.) as u8;
            px[i + 3] = 255;
        }
    }
    Image {
        width: w as u16,
        height: h as u16,
        bytes: px,
    }
}

pub fn sky(id: usize) -> Mesh {
    let textures = [
        include_bytes!("../assets/sites/sky-0.png").as_slice(),
        include_bytes!("../assets/sites/sky-1.png").as_slice(),
        include_bytes!("../assets/sites/sky-2.png").as_slice(),
        include_bytes!("../assets/sites/sky-3.png").as_slice(),
        include_bytes!("../assets/sites/sky-4.png").as_slice(),
    ];
    let tex = Texture2D::from_file_with_format(textures[id], Some(ImageFormat::Png));
    tex.set_filter(FilterMode::Linear);
    let seg = 64usize;
    let rings = 20usize;
    let mut vertices = Vec::with_capacity((seg + 1) * (rings + 1));
    let mut indices = Vec::new();
    for r in 0..=rings {
        let v = r as f32 / rings as f32;
        let elev = (v - 0.1) / 0.9 * std::f32::consts::FRAC_PI_2;
        let (se, ce) = elev.sin_cos();
        for s in 0..=seg {
            let u = s as f32 / seg as f32;
            let a = u * std::f32::consts::TAU;
            let p = vec3(ce * a.cos() * 98., se * 98., ce * a.sin() * 98.);
            vertices.push(Vertex::new2(p, vec2(u, v), WHITE));
        }
    }
    for r in 0..rings {
        for s in 0..seg {
            let a = (r * (seg + 1) + s) as u16;
            let b = a + 1;
            let c = a + (seg + 1) as u16;
            let d = c + 1;
            indices.extend_from_slice(&[a, b, d, a, d, c]);
        }
    }
    Mesh {
        vertices,
        indices,
        texture: Some(tex),
    }
}

pub fn patina() -> Texture2D {
    thread_local! { static GRAIN: Texture2D = make_patina(); }
    GRAIN.with(Clone::clone)
}
fn make_patina() -> Texture2D {
    let n = 256usize;
    let mut bytes = Vec::with_capacity(n * n * 4);
    for y in 0..n {
        for x in 0..n {
            let fx = x as f32 / n as f32;
            let fy = y as f32 / n as f32;
            let grain = hash2(x as i32, y as i32, 77);
            let coarse = pnoise(fx * 6., fy * 6., 6, 31);
            let mid = pnoise(fx * 22., fy * 22., 22, 53);
            let streak = (fy * 90. + pnoise(fx * 9., fy * 2., 9, 11) * 4.).sin() * 0.5 + 0.5;
            let edge = (x.min(n - 1 - x).min(y.min(n - 1 - y)) as f32) / 26.;
            let border = smoothstep(0., 1., edge);
            let v = 0.93
                + (grain - 0.5) * 0.07
                + (coarse - 0.5) * 0.1
                + (mid - 0.5) * 0.05
                + (streak - 0.5) * 0.035
                - (1. - border) * 0.09;
            let b = (v.clamp(0., 1.) * 255.) as u8;
            let rust = (smoothstep(0.58, 0.84, coarse * 0.55 + mid * 0.45)
                * (1. - border * 0.76)
                * 58.) as u8;
            bytes.extend([b, b.saturating_sub(rust / 2), b.saturating_sub(rust), 255]);
        }
    }
    let tex = Texture2D::from_rgba8(n as u16, n as u16, &bytes);
    tex.set_filter(FilterMode::Linear);
    tex
}

/// Animated water surface built once and displaced every frame.
pub struct Water {
    pub mesh: Mesh,
    nx: usize,
    nz: usize,
    x0: f32,
    x1: f32,
    z0: f32,
    z1: f32,
    y: f32,
}

impl Water {
    pub fn new(x0: f32, x1: f32, z0: f32, z1: f32, y: f32, nx: usize, nz: usize) -> Self {
        let mut base = Vec::with_capacity((nx + 1) * (nz + 1));
        for j in 0..=nz {
            let z = z0 + (z1 - z0) * j as f32 / nz as f32;
            for i in 0..=nx {
                let x = x0 + (x1 - x0) * i as f32 / nx as f32;
                base.push(vec3(x, y, z));
            }
        }
        let mut indices = Vec::new();
        for j in 0..nz {
            for i in 0..nx {
                let a = (j * (nx + 1) + i) as u16;
                let b = a + 1;
                let c = a + (nx + 1) as u16;
                let d = c + 1;
                indices.extend_from_slice(&[a, c, b, b, c, d]);
            }
        }
        Self {
            mesh: Mesh {
                vertices: base
                    .iter()
                    .map(|&p| Vertex::new2(p, Vec2::ZERO, WHITE))
                    .collect(),
                indices,
                texture: None,
            },
            nx,
            nz,
            x0,
            x1,
            z0,
            z1,
            y,
        }
    }
    pub fn update(&mut self, time: f32, t: &Theme) {
        let shallow = ink(t.water);
        let deep = ink(t.water_deep);
        let sun = ink(t.sun_color);
        let (x0, x1, z0, z1, y, nx, nz) =
            (self.x0, self.x1, self.z0, self.z1, self.y, self.nx, self.nz);
        let mut k = 0;
        for j in 0..=nz {
            let wz = j as f32 / nz as f32;
            for i in 0..=nx {
                let wx = i as f32 / nx as f32;
                let x = x0 + (x1 - x0) * wx;
                let z = z0 + (z1 - z0) * wz;
                let w1 = (x * 0.42 + time * 1.35 + z * 0.18).sin();
                let w2 = (z * 0.55 - time * 1.05 + x * 0.27).sin();
                let w3 = (x * 1.25 + z * 0.9 + time * 2.2).sin();
                let wave = (w1 * 0.05 + w2 * 0.04 + w3 * 0.018) * 1.4;
                let crest = ((w1 + w2) * 0.5 + 1.).max(0.).powf(2.);
                let glint = ((w3 * 0.5 + 0.5).powi(18)) * 0.5 + crest * 0.12;
                let depth_t = (wx * 0.35 + wz * 0.2).min(1.);
                let mut c = mixc(shallow, deep, depth_t * 0.65);
                c = mixc(c, sun, (glint * 0.55).min(0.6));
                let p = vec3(x, y + wave, z);
                self.mesh.vertices[k] = Vertex::new2(p, Vec2::ZERO, c);
                k += 1;
            }
        }
    }
    pub fn draw(&self) {
        draw_mesh(&self.mesh);
    }
}
