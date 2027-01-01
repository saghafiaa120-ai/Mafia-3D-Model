use crate::customization::{self, WeaponCustom};
use crate::geometry::*;
use crate::hands::Grip;
use crate::motion::two_bone_ik;
use crate::sim::*;
use macroquad::prelude::*;

const TORSO: u8 = 0;
const HEAD: u8 = 1;
const UARM_L: u8 = 2;
const FARM_L: u8 = 3;
const UARM_R: u8 = 4;
const FARM_R: u8 = 5;
const THIGH_L: u8 = 6;
const SHIN_L: u8 = 7;
const FOOT_L: u8 = 8;
const THIGH_R: u8 = 9;
const SHIN_R: u8 = 10;
const FOOT_R: u8 = 11;
const WEAPON: u8 = 12;
const BONES: usize = 13;

const CLOTH: u32 = 0x5e6c65;
const CLOTH_D: u32 = 0x4b5852;
const ARMOR: u32 = 0x3a4846;
const ARMOR_L: u32 = 0x4c5b58;
const STRAP: u32 = 0x2a3332;
const BOOT: u32 = 0x252c2d;
const GLOVE: u32 = 0x2b3335;
const ACCENT: u32 = 0xc59162;

fn basis(origin: Vec3, down: Vec3, forward: Vec3) -> Mat4 {
    let y = (-down).normalize_or_zero();
    let y = if y.length_squared() < 0.5 { Vec3::Y } else { y };
    let f = (-forward).normalize_or_zero();
    let mut z = f - y * f.dot(y);
    if z.length_squared() < 1e-4 {
        z = if y.y.abs() < 0.9 {
            Vec3::Y.cross(y)
        } else {
            Vec3::X
        };
    }
    let z = z.normalize();
    let x = y.cross(z).normalize();
    Mat4::from_cols(x.extend(0.), y.extend(0.), z.extend(0.), origin.extend(1.))
}

fn guard_model() -> Model {
    let mut m = Model::new();
    // ---------------- Torso (bone 0, origin at waist) ----------------
    m.ellipsoid(
        TORSO,
        vec3(0., -0.04, 0.),
        vec3(0.195, 0.135, 0.14),
        12,
        6,
        CLOTH,
    );
    m.boxc(TORSO, vec3(0., 0.02, 0.), vec3(0.39, 0.07, 0.27), STRAP);
    m.boxc(
        TORSO,
        vec3(0., 0.02, -0.125),
        vec3(0.07, 0.05, 0.03),
        0x9aa08a,
    );
    for x in [-0.125, 0.125] {
        m.boxc(
            TORSO,
            vec3(x, 0.005, -0.12),
            vec3(0.085, 0.09, 0.06),
            CLOTH_D,
        );
    }
    m.boxc(
        TORSO,
        vec3(0.155, -0.01, 0.09),
        vec3(0.07, 0.12, 0.09),
        0x3a4341,
    );
    // Torso shell with broad shoulders
    m.shell(
        TORSO,
        vec3(0., 0.03, 0.),
        vec3(0., 0.47, 0.),
        vec2(0.215, 0.15),
        &[
            (0., 0.85),
            (0.25, 1.0),
            (0.55, 1.05),
            (0.8, 1.12),
            (1., 0.92),
        ],
        14,
        CLOTH,
    );
    // Plate carrier
    m.shell(
        TORSO,
        vec3(0., 0.10, -0.005),
        vec3(0., 0.42, -0.01),
        vec2(0.222, 0.165),
        &[(0., 0.9), (0.2, 1.0), (0.8, 1.05), (1., 0.82)],
        12,
        ARMOR,
    );
    for x in [-0.105, 0.0, 0.105] {
        m.boxc(
            TORSO,
            vec3(x, 0.17, -0.152),
            vec3(0.085, 0.11, 0.045),
            ARMOR_L,
        );
    }
    for x in [-0.14, -0.05, 0.04, 0.13] {
        m.boxc(
            TORSO,
            vec3(x, 0.29, -0.158),
            vec3(0.07, 0.085, 0.04),
            0x33403f,
        );
    }
    m.boxc(
        TORSO,
        vec3(-0.075, 0.375, -0.158),
        vec3(0.085, 0.045, 0.02),
        ACCENT,
    );
    // Chest radio
    m.boxc(
        TORSO,
        vec3(0.105, 0.36, -0.155),
        vec3(0.06, 0.11, 0.035),
        0x2c3536,
    );
    m.shell(
        TORSO,
        vec3(0.128, 0.42, -0.14),
        vec3(0.14, 0.53, -0.115),
        vec2(0.009, 0.009),
        &[(0., 1.), (1., 0.65)],
        6,
        0x1f2628,
    );
    for side in [-1.0f32, 1.0] {
        m.shell(
            TORSO,
            vec3(side * 0.11, 0.46, -0.1),
            vec3(side * 0.13, 0.3, -0.158),
            vec2(0.036, 0.018),
            &[(0., 1.), (1., 1.)],
            6,
            ARMOR_L,
        );
        m.ellipsoid(
            TORSO,
            vec3(side * 0.245, 0.445, 0.),
            vec3(0.092, 0.078, 0.1),
            10,
            5,
            ARMOR,
        );
        m.boxc(
            TORSO,
            vec3(side * 0.275, 0.44, -0.055),
            vec3(0.022, 0.066, 0.075),
            ACCENT,
        );
    }
    // Backpack and bedroll
    m.boxc(TORSO, vec3(0., 0.27, 0.15), vec3(0.26, 0.3, 0.12), 0x3c4845);
    m.boxc(
        TORSO,
        vec3(0., 0.31, 0.215),
        vec3(0.16, 0.12, 0.03),
        ARMOR_L,
    );
    m.shell(
        TORSO,
        vec3(-0.1, 0.44, 0.15),
        vec3(0.1, 0.44, 0.15),
        vec2(0.055, 0.055),
        &[(0., 0.5), (0.2, 1.), (0.8, 1.), (1., 0.5)],
        8,
        CLOTH_D,
    );
    m.shell(
        TORSO,
        vec3(0., 0.455, 0.),
        vec3(0., 0.53, 0.),
        vec2(0.102, 0.097),
        &[(0., 1.), (0.6, 0.95), (1., 0.85)],
        10,
        0x2f3a38,
    );

    // ---------------- Head (bone 1, origin at neck base) ----------------
    m.shell(
        HEAD,
        vec3(0., -0.05, 0.),
        vec3(0., 0.06, 0.),
        vec2(0.066, 0.066),
        &[(0., 1.), (1., 0.92)],
        10,
        0x2b3433,
    );
    // Helmet
    m.shell(
        HEAD,
        vec3(0., 0.199, 0.008),
        vec3(0., 0.347, 0.016),
        vec2(0.142, 0.151),
        &[
            (0., 0.98),
            (0.14, 1.),
            (0.40, 0.96),
            (0.65, 0.80),
            (0.84, 0.58),
            (0.96, 0.31),
            (1., 0.08),
        ],
        24,
        CLOTH,
    );
    m.shell(
        HEAD,
        vec3(0., 0.19, 0.008),
        vec3(0., 0.205, 0.008),
        vec2(0.143, 0.153),
        &[(0., 0.98), (0.35, 1.), (1., 1.)],
        24,
        0x35403c,
    );
    m.boxc(
        HEAD,
        vec3(0., 0.338, 0.02),
        vec3(0.042, 0.03, 0.21),
        ARMOR_L,
    );
    m.boxc(
        HEAD,
        vec3(0., 0.3, -0.148),
        vec3(0.062, 0.05, 0.035),
        0x28312f,
    );
    for side in [-1.0f32, 1.0] {
        m.boxc(
            HEAD,
            vec3(side * 0.125, 0.25, 0.0),
            vec3(0.022, 0.045, 0.12),
            ARMOR_L,
        );
    }
    for side in [-1., 1.] {
        let eye = vec3(side * 0.0348, 0.167, -0.084);
        m.ellipsoid(HEAD, eye, vec3(0.013, 0.012, 0.012), 10, 5, 0xb7aa93);
        m.ellipsoid(
            HEAD,
            eye - Vec3::Z * 0.011,
            vec3(0.0058, 0.0058, 0.002),
            10,
            4,
            0x453b31,
        );
    }
    // Tinted goggles stowed on the helmet leave the scanned face visible.
    m.boxc(
        HEAD,
        vec3(0., 0.246, -0.143),
        vec3(0.183, 0.048, 0.026),
        STRAP,
    );
    for side in [-1., 1.] {
        m.ellipsoid(
            HEAD,
            vec3(side * 0.047, 0.246, -0.161),
            vec3(0.043, 0.024, 0.011),
            12,
            4,
            0x59716c,
        );
        m.ellipsoid(
            HEAD,
            vec3(side * 0.114, 0.157, 0.014),
            vec3(0.029, 0.048, 0.045),
            10,
            5,
            0x455448,
        );
        m.shell(
            HEAD,
            vec3(side * 0.11, 0.175, 0.01),
            vec3(side * 0.075, 0.071, -0.062),
            vec2(0.013, 0.008),
            &[(0., 1.), (1., 1.)],
            6,
            STRAP,
        );
    }
    m.shell(
        HEAD,
        vec3(0., 0.005, 0.),
        vec3(0., 0.08, -0.003),
        vec2(0.102, 0.089),
        &[
            (0., 0.81),
            (0.18, 1.08),
            (0.4, 0.97),
            (0.57, 1.04),
            (1., 0.77),
        ],
        16,
        CLOTH_D,
    );
    m.shell(
        HEAD,
        vec3(0.13, 0.19, 0.02),
        vec3(0.158, 0.47, 0.055),
        vec2(0.007, 0.007),
        &[(0., 1.), (1., 0.65)],
        6,
        0x1f2628,
    );

    // ---------------- Arms ----------------
    for (uarm, farm, side) in [(UARM_L, FARM_L, -1.0f32), (UARM_R, FARM_R, 1.0)] {
        m.ellipsoid(
            uarm,
            vec3(0., 0.0, 0.),
            vec3(0.08, 0.086, 0.086),
            10,
            5,
            ARMOR,
        );
        m.shell(
            uarm,
            vec3(0., 0.02, 0.),
            vec3(0., -0.28, 0.),
            vec2(0.078, 0.082),
            &[(0., 0.95), (0.15, 1.), (0.8, 0.92), (1., 0.84)],
            10,
            CLOTH,
        );
        m.shell(
            uarm,
            vec3(0., -0.128, 0.),
            vec3(0., -0.155, 0.),
            vec2(0.080, 0.084),
            &[(0., 1.), (1., 1.)],
            12,
            CLOTH_D,
        );
        m.boxc(
            uarm,
            vec3(side * 0.062, -0.14, 0.),
            vec3(0.025, 0.07, 0.07),
            ACCENT,
        );
        m.ellipsoid(
            farm,
            vec3(0., 0.0, 0.03),
            vec3(0.068, 0.072, 0.064),
            9,
            5,
            ARMOR,
        );
        m.shell(
            farm,
            vec3(0., 0.02, 0.),
            vec3(0., -0.24, 0.),
            vec2(0.062, 0.059),
            &[(0., 0.98), (0.25, 1.0), (0.85, 0.86), (1., 0.84)],
            10,
            CLOTH,
        );
        m.shell(
            farm,
            vec3(0., -0.2, 0.),
            vec3(0., -0.255, 0.),
            vec2(0.066, 0.062),
            &[(0., 1.), (1., 0.95)],
            10,
            ARMOR_L,
        );
        // Glove
        m.ellipsoid(
            farm,
            vec3(0., -0.3, 0.),
            vec3(0.054, 0.068, 0.058),
            10,
            5,
            STRAP,
        );
        m.boxc(
            farm,
            vec3(0., -0.35, -0.02),
            vec3(0.095, 0.06, 0.078),
            GLOVE,
        );
        m.boxc(
            farm,
            vec3(side * 0.035, -0.3, -0.035),
            vec3(0.026, 0.06, 0.03),
            GLOVE,
        );
    }

    // ---------------- Legs ----------------
    for (thigh, shin, foot, side) in [
        (THIGH_L, SHIN_L, FOOT_L, -1.0f32),
        (THIGH_R, SHIN_R, FOOT_R, 1.0),
    ] {
        m.shell(
            thigh,
            vec3(0., 0.02, 0.),
            vec3(0., -0.42, 0.),
            vec2(0.112, 0.116),
            &[
                (0., 0.86),
                (0.16, 1.04),
                (0.35, 1.),
                (0.48, 0.94),
                (0.52, 0.99),
                (0.73, 0.89),
                (0.81, 0.95),
                (0.88, 0.83),
                (0.92, 0.9),
                (1., 0.8),
            ],
            12,
            CLOTH,
        );
        m.boxc(
            thigh,
            vec3(side * 0.098, -0.24, 0.0),
            vec3(0.038, 0.15, 0.12),
            CLOTH_D,
        );
        m.shell(
            thigh,
            vec3(0., -0.347, 0.),
            vec3(0., -0.374, 0.),
            vec2(0.104, 0.112),
            &[(0., 1.), (1., 1.)],
            12,
            STRAP,
        );
        m.boxc(
            thigh,
            vec3(0., -0.18, -0.09),
            vec3(0.12, 0.17, 0.02),
            ARMOR_L,
        );
        // Knee pad and shin
        m.ellipsoid(
            shin,
            vec3(0., 0.005, -0.046),
            vec3(0.084, 0.096, 0.074),
            10,
            5,
            ARMOR,
        );
        m.boxc(
            shin,
            vec3(0., 0.005, -0.096),
            vec3(0.112, 0.13, 0.03),
            ARMOR_L,
        );
        m.shell(
            shin,
            vec3(0., 0.01, 0.),
            vec3(0., -0.36, 0.),
            vec2(0.088, 0.092),
            &[(0., 0.95), (0.2, 1.), (0.85, 0.8), (1., 0.76)],
            12,
            CLOTH,
        );
        m.boxc(
            shin,
            vec3(0., -0.19, -0.074),
            vec3(0.11, 0.24, 0.038),
            ARMOR_L,
        );
        m.shell(
            shin,
            vec3(0., -0.33, 0.),
            vec3(0., -0.415, 0.),
            vec2(0.078, 0.084),
            &[(0., 0.92), (0.5, 1.), (1., 0.96)],
            10,
            BOOT,
        );
        // Boot
        m.ellipsoid(
            foot,
            vec3(0., -0.008, 0.012),
            vec3(0.07, 0.082, 0.094),
            10,
            5,
            BOOT,
        );
        m.ellipsoid(
            foot,
            vec3(0., -0.038, -0.118),
            vec3(0.072, 0.058, 0.13),
            10,
            5,
            BOOT,
        );
        m.boxc(
            foot,
            vec3(0., -0.076, -0.045),
            vec3(0.132, 0.032, 0.325),
            0x15191a,
        );
        m.boxc(
            foot,
            vec3(0., -0.048, -0.2),
            vec3(0.12, 0.058, 0.062),
            0x333a3a,
        );
        m.boxc(
            foot,
            vec3(0., -0.02, -0.07),
            vec3(0.122, 0.03, 0.04),
            0x1f2526,
        );
    }

    // ---------------- Rifle (bone 12, origin at grip, barrel toward -Z) ----------------
    m.boxc(
        WEAPON,
        vec3(0., 0.025, -0.10),
        vec3(0.052, 0.075, 0.40),
        0x394347,
    );
    m.boxc(
        WEAPON,
        vec3(0., 0.068, -0.14),
        vec3(0.038, 0.014, 0.34),
        0x2a3235,
    );
    m.shell(
        WEAPON,
        vec3(0., 0.03, -0.28),
        vec3(0., 0.03, -0.60),
        vec2(0.032, 0.038),
        &[(0., 1.), (0.1, 1.05), (0.9, 1.05), (1., 0.95)],
        8,
        0x2f383b,
    );
    for j in 0..5 {
        m.boxc(
            WEAPON,
            vec3(0., 0.07, -0.32 - j as f32 * 0.055),
            vec3(0.04, 0.012, 0.028),
            0x232a2c,
        );
    }
    m.shell(
        WEAPON,
        vec3(0., 0.03, -0.60),
        vec3(0., 0.03, -0.76),
        vec2(0.017, 0.017),
        &[(0., 1.), (1., 1.)],
        8,
        0x262d30,
    );
    m.shell(
        WEAPON,
        vec3(0., 0.03, -0.76),
        vec3(0., 0.03, -0.84),
        vec2(0.028, 0.028),
        &[(0., 1.), (0.2, 1.05), (0.8, 1.05), (1., 0.9)],
        8,
        0x3a4447,
    );
    m.shell(
        WEAPON,
        vec3(0., 0.01, 0.10),
        vec3(0., -0.02, 0.36),
        vec2(0.036, 0.05),
        &[(0., 0.9), (0.2, 1.), (0.85, 0.95), (1., 1.1)],
        8,
        0x333c40,
    );
    m.boxc(
        WEAPON,
        vec3(0., -0.025, 0.38),
        vec3(0.058, 0.13, 0.04),
        0x242b2d,
    );
    m.shell(
        WEAPON,
        vec3(0., -0.02, 0.02),
        vec3(0., -0.115, 0.05),
        vec2(0.026, 0.036),
        &[(0., 1.), (0.5, 0.95), (1., 1.05)],
        8,
        0x252d2f,
    );
    m.boxc(
        WEAPON,
        vec3(0., -0.045, -0.055),
        vec3(0.02, 0.012, 0.09),
        0x252d2f,
    );
    m.shell(
        WEAPON,
        vec3(0., -0.03, -0.16),
        vec3(0., -0.19, -0.185),
        vec2(0.026, 0.042),
        &[(0., 1.), (0.15, 1.02), (0.85, 1.0), (1., 0.92)],
        8,
        0x2c3437,
    );
    m.boxc(
        WEAPON,
        vec3(0., 0.075, -0.02),
        vec3(0.035, 0.03, 0.05),
        0x232a2c,
    );
    m.boxc(
        WEAPON,
        vec3(0., 0.082, -0.52),
        vec3(0.012, 0.035, 0.02),
        0x232a2c,
    );
    m.shell(
        WEAPON,
        vec3(0., 0.095, -0.06),
        vec3(0., 0.095, -0.2),
        vec2(0.026, 0.026),
        &[(0., 1.), (0.1, 1.1), (0.9, 1.1), (1., 1.)],
        8,
        0x2a3235,
    );
    m.shell(
        WEAPON,
        vec3(0., -0.02, -0.34),
        vec3(0., -0.10, -0.33),
        vec2(0.024, 0.028),
        &[(0., 1.), (1., 1.)],
        8,
        0x252d2f,
    );
    m.boxc(
        WEAPON,
        vec3(0.03, 0.0, 0.14),
        vec3(0.01, 0.03, 0.04),
        0x1f2628,
    );
    m
}

// Keep the full face for close encounters. At distance, collapse vertices
// within a centimetre cell and retain UV seams between texture islands.
fn compact_face(mesh: &Mesh, face_start: usize, first_index: usize) -> Mesh {
    let mut vertices = mesh.vertices[..face_start].to_vec();
    let mut indices = mesh.indices[..first_index].to_vec();
    let mut cells = std::collections::HashMap::new();
    let mut remap = Vec::new();
    for vertex in &mesh.vertices[face_start..] {
        let cell = (vertex.position * 100.).round().as_ivec3();
        let island = (vertex.uv * 16.).floor().as_ivec2();
        let index = cells.entry((cell, island)).or_insert_with(|| {
            let id = vertices.len() as u16;
            let mut v = *vertex;
            v.position = cell.as_vec3() * 0.01;
            vertices.push(v);
            id
        });
        remap.push(*index);
    }
    for tri in mesh.indices[first_index..].as_chunks::<3>().0 {
        let [a, b, c] = [tri[0], tri[1], tri[2]].map(|i| remap[i as usize - face_start]);
        if a != b && b != c && a != c {
            indices.extend_from_slice(&[a, b, c]);
        }
    }
    Mesh {
        vertices,
        indices,
        texture: mesh.texture.clone(),
    }
}

// At a distance of 23 m a 3 cm cell projects to less than one pixel
// at 720p. Never weld different bones or cross the face/cloth UV boundary.
fn far_guard(mesh: &Mesh) -> Mesh {
    let mut cells = std::collections::HashMap::new();
    let mut vertices = Vec::new();
    let remap: Vec<u16> = mesh
        .vertices
        .iter()
        .map(|v| {
            let cell = (v.position * 32.).round().as_ivec3();
            let material = if v.uv.x < 0.5 {
                0
            } else if v.uv.x > 0.99 {
                1
            } else {
                2
            };
            *cells
                .entry((cell, v.normal.w as u8, material))
                .or_insert_with(|| {
                    let i = vertices.len() as u16;
                    vertices.push(*v);
                    i
                })
        })
        .collect();
    let mut indices = Vec::new();
    for tri in mesh.indices.as_chunks::<3>().0 {
        let [a, b, c] = tri.map(|i| remap[i as usize]);
        if a != b && b != c && a != c {
            indices.extend_from_slice(&[a, b, c]);
        }
    }
    Mesh {
        vertices,
        indices,
        texture: mesh.texture.clone(),
    }
}

struct GuardCache {
    model: Model,
    gpu: Option<(crate::rig::Program, [crate::rig::Rig; 3])>,
    fallback: Skin,
    uv: Vec<Vec2>,
}
impl GuardCache {
    fn new() -> Self {
        let mut model = guard_model();
        let mut uv = Vec::with_capacity(model.pos.len());
        for i in 0..model.pos.len() {
            let c = model.col[i];
            let p = model.pos[i];
            let n = model.nrm[i];
            if c == ink(CLOTH) || c == ink(CLOTH_D) || c == ink(ARMOR_L) {
                // Local coordinates keep the fabric weave attached to the rig.
                let u = 0.5 + (p.x * 1.35 + p.z * 0.65).clamp(-0.49, 0.49);
                uv.push(vec2(
                    0.507 + u * 0.48,
                    (0.48 + p.y * 0.88 + n.z * 0.05).clamp(0.01, 0.98),
                ));
                model.col[i] = if c == ink(CLOTH) {
                    WHITE
                } else {
                    ink(0xb7b9aa)
                };
            } else {
                uv.push(vec2(0.997, 0.997));
            }
        }
        let bytes = include_bytes!("../assets/watch-face.bin");
        let mut at = 0;
        let mut word = || {
            let w = bytes[at..at + 4].try_into().unwrap();
            at += 4;
            w
        };
        let count = u32::from_le_bytes(word()) as usize;
        let indices = u32::from_le_bytes(word()) as usize;
        let base = model.pos.len() as u16;
        for _ in 0..count {
            let [x, y, z, nx, ny, nz, u, v] = std::array::from_fn(|_| f32::from_le_bytes(word()));
            model.pos.push(vec3(x, y, z));
            model.nrm.push(vec3(nx, ny, nz));
            model.col.push(WHITE);
            model.bone.push(HEAD);
            uv.push(vec2(u, v));
        }
        model.idx.extend(
            bytes[at..]
                .as_chunks::<2>()
                .0
                .iter()
                .take(indices)
                .map(|w| base + u16::from_le_bytes([w[0], w[1]])),
        );
        let atlas = Texture2D::from_file_with_format(
            include_bytes!("../assets/watch-atlas.png"),
            Some(ImageFormat::Png),
        );
        let mesh = model.skinned_mesh(&uv, atlas.clone());
        let distant = compact_face(&mesh, base as usize, model.idx.len() - indices);
        let gpu = crate::guard_shader::material().map(|program| {
            let rigs = [
                program.upload(&mesh),
                program.upload(&distant),
                program.upload(&far_guard(&distant)),
            ];
            (program, rigs)
        });
        if gpu.is_some() {
            model = Model::new();
            uv = vec![];
        }
        let mut fallback = Skin::new(&model);
        fallback.mesh.texture = Some(atlas);
        Self {
            model,
            uv,
            gpu,
            fallback,
        }
    }
}
thread_local! {
    static GUARDS: std::cell::RefCell<GuardCache> = std::cell::RefCell::new(GuardCache::new());
    static SHADOW: Mesh = shadow_mesh();
}

fn shadow_mesh() -> Mesh {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    let seg = 18usize;
    vertices.push(Vertex::new2(
        Vec3::ZERO,
        Vec2::ZERO,
        Color::new(0., 0., 0., 0.44),
    ));
    for i in 0..=seg {
        let a = i as f32 / seg as f32 * std::f32::consts::TAU;
        vertices.push(Vertex::new2(
            vec3(a.cos(), 0., a.sin()),
            Vec2::ZERO,
            Color::new(0., 0., 0., 0.),
        ));
    }
    for i in 1..=seg {
        indices.extend_from_slice(&[0, i as u16 + 1, i as u16]);
    }
    Mesh {
        vertices,
        indices,
        texture: None,
    }
}

fn draw_shadow(center: Vec3, rx: f32, rz: f32, rot: f32) {
    let m = Mat4::from_translation(center)
        * Mat4::from_rotation_y(rot)
        * Mat4::from_scale(vec3(rx, 1., rz));
    transformed(m, || SHADOW.with(draw_mesh));
}

fn smooth01(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn clamp_reach(root: Vec3, target: Vec3, max: f32) -> Vec3 {
    let d = target - root;
    let l = d.length();
    if l > max && l > 0.0001 {
        root + d / l * max
    } else {
        target
    }
}

pub struct GuardPose {
    pub bones: [Mat4; BONES],
    pub shadow_center: Vec3,
    pub shadow_rx: f32,
    pub shadow_rz: f32,
    pub shadow_rot: f32,
}

/// Pure skeletal pose for a guard (also exercised by tests).
pub fn guard_pose(e: &Guard, time: f32) -> GuardPose {
    let forward = vec3(e.yaw.sin(), 0., -e.yaw.cos());
    let right = forward.cross(Vec3::Y);
    let dead = e.hp <= 0.;
    let dead_t = if dead { e.dead_t } else { 0. };
    let fall = smooth01(dead_t / 0.72);
    // Bodies sink into the ground just before they are removed at 3 seconds.
    let sink = if dead {
        smooth01((dead_t - 2.3) / 0.65)
    } else {
        0.
    };
    let shadow_scale = (1. + fall * 0.55) * (1. - sink * 0.75);
    let shadow_center = e.p
        + vec3(0.05, 0.014, 0.03)
        + if dead {
            forward
                * (if e.death == 1 {
                    0.45
                } else if e.death == 0 {
                    -0.45
                } else {
                    0.
                })
                * fall
        } else {
            Vec3::ZERO
        };
    let breath = (time * 2.1 + e.idle_seed).sin();
    let speed_k = (e.speed / 2.6).clamp(0., 1.);
    let hit_k = smooth01(e.hit_t / 0.34);
    let turn = (e.turn * 0.018).clamp(-0.115, 0.115) * (1. - fall);
    let service = (std::f32::consts::PI * (e.service / 0.54).clamp(0., 1.))
        .sin()
        .powi(2)
        * (1. - fall);
    let hit_local = Quat::from_rotation_y(e.yaw) * e.hit_dir;
    let bob = (e.stride.leg_lift(0) + e.stride.leg_lift(1)) * 0.11;
    let collapse = if dead {
        smooth01(dead_t / 0.5) * 0.36
    } else {
        0.
    };
    let mid = (e.stride.feet[0] + e.stride.feet[1]) * 0.5;
    let shift =
        vec3(mid.x - e.p.x, 0., mid.z - e.p.z).clamp_length_max(0.12) * (0.25 * (1. - fall));
    let mut hip = e.p
        + Vec3::Y * (0.878 + bob - collapse - speed_k * 0.03 + breath * 0.004 * (1. - e.aim * 0.5))
        + shift;
    if dead {
        hip = hip.lerp(e.p + Vec3::Y * 0.3, fall * 0.65);
    }
    let lean = 0.04 + speed_k * 0.11 + e.aim * 0.05 + e.kick * 0.02 + hit_local.z * hit_k * 0.38;
    let twist = -turn
        + e.stride.stride_phase.sin() * 0.1 * speed_k * (1. - e.aim * 0.65)
        + e.look.x * 0.12
        + e.aim * 0.1;
    let sway = turn * 0.42
        + e.stride.stride_phase.cos() * 0.04 * speed_k
        + (time * 0.7 + e.idle_seed).sin() * 0.012 * (1. - e.aim)
        - hit_local.x * hit_k * 0.32;
    hip.y -= 0.078 * hit_k * hit_local.y.abs() + 0.025 * service;
    let root_q = Quat::from_rotation_y(-e.yaw + twist)
        * Quat::from_rotation_x(-(lean + breath * 0.009))
        * Quat::from_rotation_z(sway);
    let torso = Mat4::from_rotation_translation(root_q, hip);
    let mut bones = [Mat4::IDENTITY; BONES];
    bones[TORSO as usize] = torso;

    // ---- Legs: foot-planted two-bone IK ----
    let fwd_yaw = vec3(e.yaw.sin(), 0., -e.yaw.cos());
    let right_yaw = fwd_yaw.cross(Vec3::Y);
    for (leg, thigh, shin, foot, side) in [
        (0usize, THIGH_L, SHIN_L, FOOT_L, -1.0f32),
        (1, THIGH_R, SHIN_R, FOOT_R, 1.0),
    ] {
        let hip_joint = hip + Quat::from_rotation_y(-e.yaw) * vec3(side * 0.112, -0.02, 0.);
        let ankle_target = e.stride.feet[leg] + Vec3::Y * 0.092;
        let reach = 0.43 + 0.42 - 0.008;
        let ankle = clamp_reach(hip_joint, ankle_target, reach);
        let pole = fwd_yaw + right_yaw * (side * 0.16);
        let knee = two_bone_ik(hip_joint, ankle, 0.43, 0.42, pole);
        let tdir = (knee - hip_joint).normalize_or_zero();
        let sdir = (ankle - knee).normalize_or_zero();
        bones[thigh as usize] = basis(hip_joint, tdir, fwd_yaw);
        bones[shin as usize] = basis(knee, sdir, fwd_yaw);
        let roll = e.stride.foot_roll(leg);
        let toe_out = side * 0.12;
        let foot_q = Quat::from_rotation_y(-e.yaw + toe_out) * Quat::from_rotation_x(-roll);
        bones[foot as usize] = Mat4::from_rotation_translation(foot_q, ankle);
    }

    // ---- Head ----
    let head_local = Mat4::from_translation(vec3(0., 0.5, 0.))
        * Mat4::from_rotation_y(e.look.x)
        * Mat4::from_rotation_x(e.look.y)
        * Mat4::from_rotation_z(if dead {
            fall * 0.5
        } else {
            (time * 0.5 + e.idle_seed).sin() * 0.02
        });
    bones[HEAD as usize] = torso * head_local;

    // ---- Weapon and two-handed arm IK ----
    let aim = smooth01(e.aim) * (1. - service * 0.44) * (1. - hit_k * 0.35);
    // Low-ready carry: rifle hangs across the right hip, muzzle down and forward.
    let low_pos = vec3(0.19, 0.075, -0.1);
    let low_rot =
        Quat::from_rotation_y(0.72) * Quat::from_rotation_x(-0.95) * Quat::from_rotation_z(0.12);
    let aim_pos = vec3(0.105, 0.325, -0.15);
    let aim_rot =
        Quat::from_rotation_y(-0.03) * Quat::from_rotation_x(0.015) * Quat::from_rotation_z(-0.05);
    let w_sway = vec3(
        (e.stride.stride_phase * 0.5).sin() * 0.012 * speed_k * (1. - aim),
        breath * 0.004 * (1. - aim * 0.6),
        0.,
    );
    let w_pos = low_pos.lerp(aim_pos, aim) + w_sway + vec3(0., 0., e.kick * 0.06);
    let w_rot = low_rot.slerp(aim_rot, aim)
        * Quat::from_rotation_z(service * 0.45)
        * Quat::from_rotation_x(e.look.y * aim - 0.09 * hit_k)
        * Quat::from_rotation_x(-e.kick * 0.07)
        * Quat::from_rotation_z((time * 1.4 + e.idle_seed).sin() * 0.012 * (1. - aim * 0.8));
    let weapon_world = torso * Mat4::from_rotation_translation(w_rot, w_pos);
    bones[WEAPON as usize] = weapon_world;

    let hand_r = weapon_world.transform_point3(vec3(0.005, -0.07, 0.075));
    let hand_l = weapon_world
        .transform_point3(vec3(-0.01, -0.055, -0.29).lerp(vec3(-0.04, -0.119, -0.115), service));
    let flail = if dead { smooth01(dead_t / 0.45) } else { 0. };
    let limp_r = hip + root_q * vec3(0.44, -0.02, -0.14);
    let limp_l = hip + root_q * vec3(-0.44, -0.02, -0.18);
    let hand_r = hand_r.lerp(limp_r, flail);
    let hand_l = hand_l.lerp(limp_l, flail);
    for (uarm, farm, side, target) in [
        (UARM_L, FARM_L, -1.0f32, hand_l),
        (UARM_R, FARM_R, 1.0, hand_r),
    ] {
        let shoulder = torso.transform_point3(vec3(side * 0.25, 0.45, -0.02 * aim));
        let pole = root_q * vec3(side * 0.6, -1.0, 0.35);
        let max = 0.3 + 0.285 - 0.006;
        let target = clamp_reach(shoulder, target, max);
        let elbow = two_bone_ik(shoulder, target, 0.3, 0.285, pole);
        let udir = (elbow - shoulder).normalize_or_zero();
        let fdir = (target - elbow).normalize_or_zero();
        bones[uarm as usize] = basis(shoulder, udir, -pole);
        bones[farm as usize] = basis(elbow, fdir, -pole);
    }

    // ---- Death: collapse away from the shot along the body's own axes ----
    if dead {
        let ang = fall * 1.45
            + if dead_t > 0.72 {
                let k = dead_t - 0.72;
                (k * 21.).sin() * (-k * 9.).exp() * 0.07
            } else {
                0.
            };
        let lift = fall * 0.15 - sink * 0.7;
        let (pivot, rot) = match e.death {
            0 => (e.p - forward * 0.12, Mat4::from_axis_angle(right, ang)),
            1 => (e.p + forward * 0.2, Mat4::from_axis_angle(right, -ang)),
            _ => {
                let sgn = if e.hit_dir.dot(right) >= 0. {
                    1.0f32
                } else {
                    -1.0
                };
                (
                    e.p + right * (sgn * 0.16),
                    Mat4::from_axis_angle(forward, sgn * ang),
                )
            }
        };
        let d =
            Mat4::from_translation(pivot + Vec3::Y * lift) * rot * Mat4::from_translation(-pivot);
        for (i, b) in bones.iter_mut().enumerate() {
            if i != WEAPON as usize {
                *b = d * *b;
            }
        }
        // The rifle drops from the hands and clatters onto the ground.
        let start = weapon_world.w_axis.truncate();
        let t = (dead_t - 0.06).clamp(0., 0.6);
        let vel = forward * (if e.death == 0 { -0.8 } else { 1.5 }) + right * 0.7 + Vec3::Y * 1.5;
        let mut wp = start + vel * t + Vec3::Y * (-4.9 * t * t);
        if wp.y < e.p.y + 0.055 {
            wp.y = e.p.y + 0.055;
        }
        let flat = Quat::from_rotation_y(e.yaw + 1.1) * Quat::from_rotation_z(1.35);
        let spin = Quat::from_axis_angle(
            vec3(1., 0.3, 0.2).normalize(),
            t * 6. * if e.death == 1 { 1. } else { -1. },
        );
        bones[WEAPON as usize] = Mat4::from_rotation_translation(spin * flat, wp);
    }
    GuardPose {
        bones,
        shadow_center,
        shadow_rx: 0.46 * shadow_scale,
        shadow_rz: 0.32 + fall * 0.45,
        shadow_rot: -e.yaw,
    }
}

/// Intersect the actual animated bone frames, so leaning, stepping and recoil
/// affect bullet contacts exactly where the figure is rendered.
pub fn hit_pose(e: &Guard, time: f32, eye: Vec3, dir: Vec3) -> Option<(f32, f32)> {
    let pose = guard_pose(e, time);
    let shapes = [
        (HEAD, vec3(0., 0.17, 0.), vec3(0.134, 0.17, 0.143)),
        (TORSO, vec3(0., 0.21, 0.), vec3(0.26, 0.35, 0.18)),
        (THIGH_L, vec3(0., -0.18, 0.), vec3(0.112, 0.26, 0.12)),
        (THIGH_R, vec3(0., -0.18, 0.), vec3(0.112, 0.26, 0.12)),
        (SHIN_L, vec3(0., -0.18, 0.), vec3(0.094, 0.25, 0.10)),
        (SHIN_R, vec3(0., -0.18, 0.), vec3(0.094, 0.25, 0.10)),
        (UARM_L, vec3(0., -0.12, 0.), vec3(0.092, 0.19, 0.095)),
        (UARM_R, vec3(0., -0.12, 0.), vec3(0.092, 0.19, 0.095)),
        (FARM_L, vec3(0., -0.15, 0.), vec3(0.074, 0.21, 0.08)),
        (FARM_R, vec3(0., -0.15, 0.), vec3(0.074, 0.21, 0.08)),
        (FOOT_L, vec3(0., -0.04, -0.063), vec3(0.08, 0.068, 0.18)),
        (FOOT_R, vec3(0., -0.04, -0.063), vec3(0.08, 0.068, 0.18)),
    ];
    shapes
        .into_iter()
        .filter_map(|(id, center, r)| {
            let inv = pose.bones[id as usize].inverse();
            let o = (inv.transform_point3(eye) - center) / r;
            let d = inv.transform_vector3(dir) / r;
            let a = d.length_squared();
            let b = o.dot(d);
            let c = o.length_squared() - 1.;
            let h = b * b - a * c;
            if h < 0. {
                return None;
            }
            let far = (-b + h.sqrt()) / a;
            (far >= 0.).then(|| {
                (
                    ((-b - h.sqrt()) / a).max(0.),
                    if id == HEAD { 2. } else { 1. },
                )
            })
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
}
/// Draw one articulated guard. Passing `shadows = false` (Low preset or the
/// shadows override) skips the contact blob and keeps the figure readable.
pub fn guard(
    e: &Guard,
    time: f32,
    frame: &crate::rig::View,
    lighting: &Lighting,
    projection_scale: f32,
    shadows: bool,
) {
    let view = frame.eye;
    let pose = guard_pose(e, time);
    if shadows {
        if view.distance_squared(e.p) < 16. * 16. && e.hp > 0. {
            let dir = lighting.key_dir;
            let cast = vec3(-dir.x, 0., -dir.z).normalize_or_zero();
            draw_shadow(
                pose.shadow_center + cast * 0.36,
                0.23,
                0.68,
                cast.x.atan2(cast.z),
            );
            for foot in e.stride.feet {
                if foot.y - e.p.y < 0.08 {
                    draw_shadow(foot + Vec3::Y * 0.012, 0.12, 0.22, -e.yaw);
                }
            }
        }
        draw_shadow(
            pose.shadow_center,
            pose.shadow_rx,
            pose.shadow_rz,
            pose.shadow_rot,
        );
    }
    GUARDS.with(|cell| {
        let mut cache = cell.borrow_mut();
        let cache = &mut *cache;
        let offset = if e.idle_seed.rem_euclid(3.46) > 1.72 {
            0.5
        } else {
            0.
        };
        if let Some((program, rigs)) = &cache.gpu {
            let d = view.distance_squared(e.p) * projection_scale * projection_scale;
            let level = usize::from(d > 16. * 16.) + usize::from(d > 23. * 23.);
            crate::guard_shader::draw(
                program,
                &rigs[level],
                pose.bones,
                lighting,
                e.p,
                frame,
                offset,
            );
        } else {
            cache
                .fallback
                .pose(&cache.model, &pose.bones, lighting, view);
            for (v, &uv) in cache.fallback.mesh.vertices.iter_mut().zip(&cache.uv) {
                v.uv = uv
                    + if uv.x < 0.5 {
                        vec2(0., offset)
                    } else {
                        Vec2::ZERO
                    };
            }
            cache.fallback.draw();
        }
    });
}

// ============================================================================
// First-person viewmodel
// ============================================================================
const V_WEAPON: u8 = 0;
const V_MAG: u8 = 1;
const V_LARM: u8 = 2;
const V_LFORE: u8 = 3;
const V_RARM: u8 = 4;
const V_RFORE: u8 = 5;
const V_LHAND: u8 = 6;
const V_RHAND: u8 = 7;
const V_INJ: u8 = 8;
const V_BOLT: u8 = 9;
const V_FEED: u8 = 10;
const VBONES: usize = 11;

const SLEEVE: u32 = 0x2c3c55;
const CUFF: u32 = 0xa8a294;
/// Height of each weapon's sight line in weapon-local space.
const VM_SIGHT_Y: [f32; GUN_COUNT] = [0.09, 0.087, 0.125, 0.0, 0.0, 0.0, 0.105, 0.108];
/// Forward offset of the weapon in full ADS (camera space, negative = forward).
const VM_ADS_Z: f32 = -0.62;
/// Wrist anchor for the support hand wrapped around the shotgun pump.
const SHOTGUN_SUPPORT: Vec3 = Vec3::new(-0.076, -0.035, -0.404);
const SHOTGUN_WRIST: Vec3 = Vec3::new(0.049, -0.052, 0.121);
/// Rearward travel of the pump fore-end during the pump cycle.
const SHOTGUN_PUMP_TRAVEL: f32 = 0.105;

fn shotgun_pump(bolt: f32) -> f32 {
    let cycle = (0.68 - bolt).clamp(0., 0.68);
    let back = smooth01((cycle - 0.18) / 0.12);
    let home = smooth01((cycle - 0.30) / 0.12);
    (back - home).clamp(0., 1.)
}

fn gun_into(m: &mut Model, id: usize) {
    let metal = 0x39464d;
    let dark = 0x232b2e;
    let rail = 0x2c3538;
    if id == 1 {
        // Finch sidearm
        let slide = 0x3f4c53;
        m.boxc(
            V_BOLT,
            vec3(0., 0.045, -0.10),
            vec3(0.042, 0.05, 0.24),
            slide,
        );
        for j in 0..5 {
            m.boxc(
                V_BOLT,
                vec3(0., 0.066, 0.02 - j as f32 * 0.026),
                vec3(0.034, 0.012, 0.014),
                rail,
            );
        }
        m.boxc(
            V_WEAPON,
            vec3(0., 0.008, -0.09),
            vec3(0.038, 0.036, 0.2),
            dark,
        );
        m.shell(
            V_WEAPON,
            vec3(0., 0.04, -0.21),
            vec3(0., 0.04, -0.275),
            vec2(0.014, 0.014),
            &[(0., 1.), (1., 1.)],
            8,
            0x262e31,
        );
        // Close the gap between the receiver and the raked grip. The
        // seated round stays inside this bridge while the slide cycles.
        m.boxc(
            V_WEAPON,
            vec3(0., -0.006, 0.021),
            vec3(0.042, 0.049, 0.095),
            dark,
        );
        m.obox(
            V_WEAPON,
            vec3(0., 0.006, 0.060),
            vec3(0.039, 0.016, 0.041),
            Quat::from_rotation_x(-0.15),
            0x30393c,
        );
        let rake = Quat::from_rotation_x(-0.322);
        let spine = vec3(0., -0.074, 0.047);
        m.obox(V_WEAPON, spine, vec3(0.044, 0.116, 0.064), rake, 0x252d30);
        for side in [-1., 1.] {
            let panel = spine + Vec3::X * side * 0.021;
            m.obox(V_WEAPON, panel, vec3(0.006, 0.096, 0.057), rake, 0x44332a);
            for y in [-0.035, 0.035] {
                m.ellipsoid(
                    V_WEAPON,
                    panel + rake * vec3(side * 0.003, y, 0.),
                    vec3(0.0015, 0.004, 0.004),
                    8,
                    4,
                    0x687075,
                );
            }
        }
        for i in 0..7 {
            let at = spine + rake * vec3(0., -0.039 + i as f32 * 0.012, 0.032);
            m.obox(V_WEAPON, at, vec3(0.037, 0.003, 0.003), rake, 0x354044);
        }
        m.boxc(
            V_WEAPON,
            vec3(0., -0.036, -0.035),
            vec3(0.014, 0.007, 0.079),
            dark,
        );
        m.obox(
            V_WEAPON,
            vec3(0., -0.022, -0.072),
            vec3(0.014, 0.032, 0.008),
            Quat::from_rotation_x(0.16),
            dark,
        );
        m.obox(
            V_WEAPON,
            vec3(0., -0.019, -0.021),
            vec3(0.008, 0.021, 0.007),
            Quat::from_rotation_x(-0.31),
            metal,
        );
        // A notched rear sight, fibre inserts, stepped rear plate and slide cuts.
        for side in [-1., 1.] {
            m.boxc(
                V_BOLT,
                vec3(side * 0.013, 0.08, 0.018),
                vec3(0.012, 0.018, 0.021),
                dark,
            );
            m.boxc(
                V_BOLT,
                vec3(side * 0.012, 0.085, 0.029),
                vec3(0.0035, 0.0035, 0.002),
                0x92f2dc,
            );
            for j in 0..7 {
                m.obox(
                    V_BOLT,
                    vec3(side * 0.021, 0.048, 0.009 - j as f32 * 0.008),
                    vec3(0.003, 0.036, 0.004),
                    Quat::from_rotation_x(0.24),
                    0x20272c,
                );
            }
        }
        m.boxc(
            V_BOLT,
            vec3(0., 0.046, 0.021),
            vec3(0.031, 0.037, 0.004),
            dark,
        );
        m.boxc(
            V_BOLT,
            vec3(0., 0.046, 0.024),
            vec3(0.024, 0.031, 0.003),
            0x566268,
        );
        m.boxc(
            V_BOLT,
            vec3(0., 0.078, -0.2),
            vec3(0.007, 0.018, 0.018),
            dark,
        );
        m.boxc(
            V_BOLT,
            vec3(0., 0.084, -0.19),
            vec3(0.004, 0.005, 0.003),
            0xffbd54,
        );
        m.boxc(
            V_BOLT,
            vec3(0.03, 0.048, -0.06),
            vec3(0.012, 0.02, 0.05),
            0x6b7579,
        );
        m.shell(
            V_WEAPON,
            vec3(0., -0.005, -0.19),
            vec3(0., -0.005, -0.23),
            vec2(0.016, 0.016),
            &[(0., 1.), (1., 1.)],
            8,
            0x5d6a6e,
        );
    } else if id == 2 {
        // Meridian SR
        let chassis = 0x605641;
        m.boxc(
            V_WEAPON,
            vec3(0., 0.03, -0.12),
            vec3(0.05, 0.07, 0.42),
            metal,
        );
        m.boxc(
            V_WEAPON,
            vec3(0., 0.072, -0.14),
            vec3(0.036, 0.012, 0.36),
            rail,
        );
        m.shell(
            V_WEAPON,
            vec3(0., 0.03, -0.33),
            vec3(0., 0.03, -0.72),
            vec2(0.03, 0.036),
            &[(0., 1.), (0.1, 1.06), (0.9, 1.04), (1., 0.95)],
            8,
            chassis,
        );
        m.shell(
            V_WEAPON,
            vec3(0., 0.03, -0.72),
            vec3(0., 0.03, -0.9),
            vec2(0.016, 0.016),
            &[(0., 1.), (1., 1.)],
            8,
            0x262e31,
        );
        m.shell(
            V_WEAPON,
            vec3(0., 0.03, -0.9),
            vec3(0., 0.03, -0.97),
            vec2(0.026, 0.026),
            &[(0., 1.), (0.2, 1.06), (0.8, 1.06), (1., 0.9)],
            8,
            0x3a4447,
        );
        m.shell(
            V_WEAPON,
            vec3(0., 0.01, 0.08),
            vec3(0., -0.03, 0.4),
            vec2(0.036, 0.055),
            &[(0., 0.9), (0.2, 1.), (0.85, 0.92), (1., 1.12)],
            8,
            chassis,
        );
        m.boxc(
            V_WEAPON,
            vec3(0., -0.035, 0.42),
            vec3(0.06, 0.14, 0.045),
            dark,
        );
        m.shell(
            V_WEAPON,
            vec3(0., -0.02, 0.02),
            vec3(0., -0.115, 0.05),
            vec2(0.026, 0.036),
            &[(0., 1.), (0.5, 0.95), (1., 1.05)],
            8,
            0x2b3336,
        );
        m.boxc(
            V_WEAPON,
            vec3(0., -0.045, -0.055),
            vec3(0.02, 0.012, 0.09),
            dark,
        );
        // Floating barrel shroud, vent slots and the receiver's bolt race.
        for j in 0..9 {
            let z = -0.355 - j as f32 * 0.04;
            m.boxc(
                V_WEAPON,
                vec3(0., 0.068, z),
                vec3(0.031, 0.008, 0.023),
                rail,
            );
            m.obox(
                V_WEAPON,
                vec3(-0.031, 0.029, z),
                vec3(0.004, 0.022, 0.019),
                Quat::from_rotation_x(0.34),
                dark,
            );
        }
        m.shell(
            V_WEAPON,
            vec3(0., 0.04, 0.109),
            vec3(0., 0.04, -0.305),
            vec2(0.032, 0.03),
            &[(0., 0.83), (0.06, 1.), (0.91, 1.), (1., 0.93)],
            14,
            0x353c3e,
        );
        m.boxc(
            V_WEAPON,
            vec3(-0.031, 0.027, -0.119),
            vec3(0.009, 0.039, 0.33),
            chassis,
        );
        m.boxc(
            V_WEAPON,
            vec3(-0.036, 0.029, -0.091),
            vec3(0.003, 0.021, 0.195),
            dark,
        );
        for z in [0.026, -0.217, -0.251] {
            m.shell(
                V_WEAPON,
                vec3(-0.035, 0.027, z),
                vec3(-0.038, 0.027, z),
                vec2(0.006, 0.006),
                &[(0., 1.), (1., 0.87)],
                8,
                0x191f21,
            );
        }
        m.shell(
            V_WEAPON,
            vec3(0., 0.038, 0.12),
            vec3(0., 0.013, 0.345),
            vec2(0.035, 0.028),
            &[(0., 0.6), (0.12, 1.), (0.92, 1.), (1., 0.73)],
            12,
            0x343a3b,
        );
        for z in [0.115, 0.154] {
            m.boxc(
                V_WEAPON,
                vec3(-0.033, 0.012, z),
                vec3(0.007, 0.066, 0.017),
                0x212729,
            );
        }
        // Coated rear element. Full magnification switches to the optical view.
        m.shell(
            V_WEAPON,
            vec3(0., 0.125, -0.067),
            vec3(0., 0.125, -0.06),
            vec2(0.028, 0.028),
            &[(0., 1.), (0.48, 0.96), (1., 0.4)],
            24,
            0x1b4955,
        );
        for z in [-0.072, -0.094, -0.213] {
            m.shell(
                V_WEAPON,
                vec3(0., 0.125, z),
                vec3(0., 0.125, z - 0.007),
                vec2(0.036, 0.036),
                &[(0., 0.95), (0.22, 1.), (1., 1.)],
                20,
                0x424e51,
            );
        }
        // Graduated elevation turret and windage knob.
        for axis in [Vec3::Y, -Vec3::X] {
            let at = vec3(0., 0.125, -0.143);
            m.shell(
                V_WEAPON,
                at + axis * 0.028,
                at + axis * 0.056,
                vec2(0.019, 0.019),
                &[(0., 0.75), (0.4, 0.75), (0.48, 1.), (0.92, 1.), (1., 0.9)],
                12,
                0x41494b,
            );
            m.shell(
                V_WEAPON,
                at + axis * 0.039,
                at + axis * 0.041,
                vec2(0.0195, 0.0195),
                &[(0., 1.), (1., 1.)],
                12,
                0xb49260,
            );
            m.boxc(
                V_WEAPON,
                at + axis * 0.049 + Vec3::Z * 0.019,
                vec3(0.003, 0.003, 0.002),
                0xeee2cb,
            );
        }
        // Eyepiece housing around the lens.
        let scope_r = 0.03f32;
        for j in 0..12 {
            let a = j as f32 * std::f32::consts::TAU / 12.;
            let p = vec3(a.cos() * scope_r, 0.125 + a.sin() * scope_r, -0.15);
            m.obox(
                V_WEAPON,
                p,
                vec3(0.008, 0.019, 0.21),
                Quat::from_rotation_z(a),
                dark,
            );
        }
        // Eyepiece and objective rims, open through the middle.
        for z in [-0.05, -0.25] {
            for j in 0..12 {
                let a = j as f32 * std::f32::consts::TAU / 12.;
                let p = vec3(a.cos() * 0.034, 0.125 + a.sin() * 0.034, z);
                m.obox(
                    V_WEAPON,
                    p,
                    vec3(0.009, 0.022, 0.022),
                    Quat::from_rotation_z(a),
                    0x1a2124,
                );
            }
        }
        for z in [-0.09, -0.2] {
            m.boxc(V_WEAPON, vec3(0., 0.085, z), vec3(0.03, 0.05, 0.035), rail);
        }
        m.boxc(
            V_WEAPON,
            vec3(0.03, 0.03, 0.0),
            vec3(0.014, 0.035, 0.03),
            0x4a5559,
        );
        m.shell(
            V_WEAPON,
            vec3(0., -0.02, -0.42),
            vec3(0., -0.11, -0.41),
            vec2(0.024, 0.028),
            &[(0., 1.), (1., 1.)],
            8,
            0x252d2f,
        );
    } else {
        // Vesper carbine
        let body = 0x36434a;
        m.shell(
            V_WEAPON,
            vec3(0., 0.02, 0.12),
            vec3(0., 0.02, -0.32),
            vec2(0.03, 0.042),
            &[(0., 0.9), (0.08, 1.), (0.8, 1.02), (1., 0.95)],
            10,
            body,
        );
        // A padded, tapered silhouette and an inset cheek panel catch grazing light.
        m.shell(
            V_WEAPON,
            vec3(0., 0.021, 0.09),
            vec3(0., -0.007, 0.32),
            vec2(0.034, 0.051),
            &[
                (0., 0.56),
                (0.16, 0.74),
                (0.43, 0.91),
                (0.82, 1.),
                (1., 0.98),
            ],
            12,
            0x485453,
        );
        m.shell(
            V_WEAPON,
            vec3(0., -0.008, 0.31),
            vec3(0., -0.009, 0.331),
            vec2(0.036, 0.058),
            &[(0., 0.91), (0.25, 1.), (0.76, 1.), (1., 0.89)],
            14,
            0x303b3c,
        );
        for j in -2..=2 {
            let width = 0.052 - 0.005 * (j as f32).abs();
            m.boxc(
                V_WEAPON,
                vec3(0., -0.009 + j as f32 * 0.015, 0.331),
                vec3(width, 0.003, 0.0016),
                0x52605f,
            );
        }
        m.shell(
            V_WEAPON,
            vec3(0., 0.039, 0.085),
            vec3(0., 0.033, 0.233),
            vec2(0.026, 0.021),
            &[(0., 0.77), (0.16, 1.), (0.85, 1.), (1., 0.76)],
            12,
            0x515e5c,
        );
        m.boxc(
            V_WEAPON,
            vec3(0., 0.058, -0.14),
            vec3(0.036, 0.014, 0.36),
            rail,
        );
        for j in 0..8 {
            m.boxc(
                V_WEAPON,
                vec3(0., 0.07, 0.02 - j as f32 * 0.045),
                vec3(0.042, 0.01, 0.022),
                rail,
            );
        }
        m.shell(
            V_WEAPON,
            vec3(0., 0.03, -0.3),
            vec3(0., 0.03, -0.56),
            vec2(0.031, 0.038),
            &[(0., 1.), (0.12, 1.05), (0.88, 1.05), (1., 0.94)],
            10,
            0x29343a,
        );
        for side in [-1.0f32, 1.0] {
            for j in 0..4 {
                m.boxc(
                    V_WEAPON,
                    vec3(side * 0.036, 0.03, -0.34 - j as f32 * 0.055),
                    vec3(0.012, 0.03, 0.032),
                    dark,
                );
            }
        }
        m.shell(
            V_WEAPON,
            vec3(0., 0.03, -0.56),
            vec3(0., 0.03, -0.74),
            vec2(0.016, 0.016),
            &[(0., 1.), (1., 1.)],
            8,
            0x262e31,
        );
        m.shell(
            V_WEAPON,
            vec3(0., 0.03, -0.74),
            vec3(0., 0.03, -0.82),
            vec2(0.028, 0.028),
            &[(0., 1.), (0.2, 1.06), (0.8, 1.06), (1., 0.9)],
            8,
            0x3a4447,
        );
        m.shell(
            V_WEAPON,
            vec3(0., -0.02, 0.02),
            vec3(0., -0.115, 0.05),
            vec2(0.026, 0.036),
            &[(0., 1.), (0.5, 0.95), (1., 1.05)],
            8,
            0x252d2f,
        );
        m.boxc(
            V_WEAPON,
            vec3(0., -0.045, -0.055),
            vec3(0.02, 0.012, 0.09),
            dark,
        );
        m.boxc(
            V_WEAPON,
            vec3(0., -0.022, -0.165),
            vec3(0.058, 0.075, 0.1),
            0x333d40,
        );
        // Optic: open rectangular frame centred on the aim line (0, 0.09).
        // The window interior stays transparent instead of capping the tube.
        m.boxc(
            V_WEAPON,
            vec3(0., 0.064, -0.1),
            vec3(0.028, 0.018, 0.09),
            rail,
        );
        m.boxc(
            V_WEAPON,
            vec3(0., 0.114, -0.1),
            vec3(0.038, 0.006, 0.11),
            dark,
        );
        m.boxc(
            V_WEAPON,
            vec3(0., 0.066, -0.1),
            vec3(0.038, 0.006, 0.11),
            dark,
        );
        m.boxc(
            V_WEAPON,
            vec3(-0.019, 0.09, -0.1),
            vec3(0.006, 0.054, 0.11),
            dark,
        );
        m.boxc(
            V_WEAPON,
            vec3(0.019, 0.09, -0.1),
            vec3(0.006, 0.054, 0.11),
            dark,
        );
        // Slightly wider eyepiece rim for a readable sight picture.
        m.boxc(
            V_WEAPON,
            vec3(0., 0.119, -0.045),
            vec3(0.044, 0.008, 0.014),
            0x4b565a,
        );
        m.boxc(
            V_WEAPON,
            vec3(0., 0.061, -0.045),
            vec3(0.044, 0.008, 0.014),
            0x4b565a,
        );
        m.boxc(
            V_WEAPON,
            vec3(-0.022, 0.09, -0.045),
            vec3(0.008, 0.046, 0.014),
            0x4b565a,
        );
        m.boxc(
            V_WEAPON,
            vec3(0.022, 0.09, -0.045),
            vec3(0.008, 0.046, 0.014),
            0x4b565a,
        );
        m.boxc(
            V_WEAPON,
            vec3(0., 0.121, -0.13),
            vec3(0.012, 0.004, 0.03),
            0x7de0d0,
        );
        m.boxc(
            V_WEAPON,
            vec3(0., 0.065, -0.02),
            vec3(0.03, 0.01, 0.03),
            rail,
        );
        // Reinforced optic corners, thin witness marks and a knurled dial.
        for side in [-1., 1.] {
            for sign in [-1., 1.] {
                m.obox(
                    V_WEAPON,
                    vec3(side * 0.019, 0.09 + sign * 0.025, -0.045),
                    vec3(0.009, 0.013, 0.015),
                    Quat::from_rotation_z(side * sign * std::f32::consts::FRAC_PI_4),
                    0x505c61,
                );
            }
            m.boxc(
                V_WEAPON,
                vec3(side * 0.022, 0.09, -0.0375),
                vec3(0.005, 0.002, 0.002),
                0x84f2cc,
            );
        }
        m.shell(
            V_WEAPON,
            vec3(-0.02, 0.086, -0.087),
            vec3(-0.037, 0.086, -0.087),
            vec2(0.015, 0.015),
            &[(0., 0.86), (0.32, 1.), (0.87, 1.), (1., 0.85)],
            12,
            0x545e62,
        );
        for j in 0..10 {
            let a = std::f32::consts::TAU * j as f32 / 10.;
            m.obox(
                V_WEAPON,
                vec3(-0.031, 0.086 + 0.015 * a.cos(), -0.087 + 0.015 * a.sin()),
                vec3(0.008, 0.002, 0.004),
                Quat::from_rotation_x(a),
                dark,
            );
        }
        // Machined side plate, recessed pins and exposed rail teeth.
        m.boxc(
            V_WEAPON,
            vec3(-0.029, 0.025, -0.092),
            vec3(0.007, 0.046, 0.226),
            0x22292c,
        );
        m.boxc(
            V_WEAPON,
            vec3(-0.033, 0.028, -0.089),
            vec3(0.003, 0.03, 0.205),
            0x545e60,
        );
        for z in [-0.173, -0.013] {
            m.shell(
                V_WEAPON,
                vec3(-0.034, 0.026, z),
                vec3(-0.036, 0.026, z),
                vec2(0.007, 0.007),
                &[(0., 1.), (1., 0.85)],
                8,
                0x212729,
            );
        }
        for j in 0..3 {
            m.obox(
                V_WEAPON,
                vec3(-0.035, 0.027, -0.12 + j as f32 * 0.011),
                vec3(0.0015, 0.016, 0.006),
                Quat::from_rotation_x(-0.4),
                0xdb9d47,
            );
        }
        for j in 0..8 {
            m.boxc(
                V_WEAPON,
                vec3(0., 0.067, -0.17 - j as f32 * 0.02),
                vec3(0.042, 0.007, 0.011),
                0x4e5a5f,
            );
        }
        // Angled foregrip
        m.shell(
            V_WEAPON,
            vec3(0., -0.02, -0.38),
            vec3(0., -0.095, -0.34),
            vec2(0.024, 0.028),
            &[(0., 1.), (1., 1.)],
            8,
            0x252d2f,
        );
        // Weapon light
        m.shell(
            V_WEAPON,
            vec3(0.042, 0.02, -0.4),
            vec3(0.042, 0.02, -0.52),
            vec2(0.018, 0.018),
            &[(0., 1.), (1., 1.)],
            8,
            dark,
        );
        m.boxc(
            V_WEAPON,
            vec3(0.042, 0.02, -0.523),
            vec3(0.028, 0.028, 0.008),
            0xcfd8c8,
        );
        m.boxc(
            V_WEAPON,
            vec3(0.03, 0.0, 0.14),
            vec3(0.01, 0.03, 0.04),
            0x1f2628,
        );
    }
}

fn shotgun_into(m: &mut Model) {
    let steel = 0x4a5c62;
    let dark = 0x1f2a2e;
    let polymer = 0x2e474c;
    let rib = 0x24373b;
    let brass = 0xc6944f;
    let hull = 0xa84534;
    // Shouldered polymer stock sloping down behind the receiver.
    m.shell(
        V_WEAPON,
        vec3(0., 0.028, 0.135),
        vec3(0., -0.026, 0.37),
        vec2(0.038, 0.054),
        &[(0., 0.82), (0.14, 1.), (0.82, 0.94), (1., 1.06)],
        12,
        polymer,
    );
    m.shell(
        V_WEAPON,
        vec3(0., -0.026, 0.365),
        vec3(0., -0.03, 0.405),
        vec2(0.042, 0.062),
        &[(0., 0.96), (0.35, 1.02), (0.8, 1.02), (1., 0.9)],
        12,
        dark,
    );
    // Comb and cheek pad on the stock.
    m.shell(
        V_WEAPON,
        vec3(0., 0.055, 0.14),
        vec3(0., 0.018, 0.315),
        vec2(0.025, 0.025),
        &[(0., 0.55), (0.22, 0.92), (0.85, 1.), (1., 0.7)],
        10,
        rib,
    );
    // Squared receiver with an ejection port on the inward side.
    m.boxc(
        V_WEAPON,
        vec3(0., 0.03, -0.035),
        vec3(0.075, 0.092, 0.3),
        steel,
    );
    m.boxc(
        V_WEAPON,
        vec3(0., 0.066, -0.09),
        vec3(0.062, 0.026, 0.14),
        0x3a4c51,
    );
    m.boxc(
        V_WEAPON,
        vec3(-0.038, 0.036, -0.022),
        vec3(0.008, 0.03, 0.11),
        dark,
    );
    m.boxc(
        V_WEAPON,
        vec3(-0.042, 0.036, -0.02),
        vec3(0.003, 0.012, 0.086),
        0x667a7f,
    );
    // Brass loading port under the receiver and trigger guard.
    m.boxc(
        V_WEAPON,
        vec3(0., -0.018, -0.12),
        vec3(0.046, 0.012, 0.08),
        0x5b4a32,
    );
    m.shell(
        V_WEAPON,
        vec3(0., -0.016, 0.055),
        vec3(0., -0.042, 0.072),
        vec2(0.026, 0.03),
        &[(0., 0.9), (0.4, 1.), (0.8, 0.95), (1., 1.05)],
        10,
        polymer,
    );
    m.shell(
        V_WEAPON,
        vec3(0., -0.035, 0.04),
        vec3(0., -0.125, 0.085),
        vec2(0.025, 0.032),
        &[(0., 0.9), (0.25, 1.), (0.8, 0.94), (1., 1.04)],
        10,
        dark,
    );
    m.boxc(
        V_WEAPON,
        vec3(0., -0.052, 0.004),
        vec3(0.018, 0.01, 0.09),
        dark,
    );
    m.boxc(
        V_WEAPON,
        vec3(0., -0.04, -0.036),
        vec3(0.018, 0.026, 0.008),
        dark,
    );
    // Barrel over the tubular magazine.
    m.shell(
        V_WEAPON,
        vec3(0., 0.061, -0.17),
        vec3(0., 0.061, -0.87),
        vec2(0.024, 0.024),
        &[(0., 0.92), (0.08, 1.), (0.92, 1.), (1., 0.97)],
        10,
        steel,
    );
    m.shell(
        V_WEAPON,
        vec3(0., 0.061, -0.85),
        vec3(0., 0.061, -0.89),
        vec2(0.028, 0.028),
        &[(0., 0.9), (0.25, 1.), (0.8, 1.03), (1., 0.88)],
        10,
        dark,
    );
    m.boxc(
        V_WEAPON,
        vec3(0., 0.061, -0.892),
        vec3(0.024, 0.024, 0.006),
        0x0f1416,
    );
    m.shell(
        V_WEAPON,
        vec3(0., 0.012, -0.17),
        vec3(0., 0.012, -0.79),
        vec2(0.02, 0.02),
        &[(0., 0.95), (0.06, 1.), (0.94, 1.), (1., 0.92)],
        10,
        0x3a4a50,
    );
    m.shell(
        V_WEAPON,
        vec3(0., 0.012, -0.785),
        vec3(0., 0.012, -0.81),
        vec2(0.024, 0.024),
        &[(0., 1.), (0.5, 1.04), (1., 0.86)],
        10,
        dark,
    );
    // Barrel/magazine clamp near the muzzle and a slender ventilated rib.
    m.boxc(
        V_WEAPON,
        vec3(0., 0.036, -0.74),
        vec3(0.058, 0.076, 0.03),
        dark,
    );
    m.boxc(
        V_WEAPON,
        vec3(0., 0.087, -0.53),
        vec3(0.013, 0.008, 0.64),
        rib,
    );
    for j in 0..5 {
        let z = -0.26 - j as f32 * 0.115;
        m.boxc(
            V_WEAPON,
            vec3(0., 0.08, z),
            vec3(0.024, 0.012, 0.024),
            0x3a4a50,
        );
    }
    // Notched rear sight and a brass bead front sight on the bore line.
    m.boxc(
        V_WEAPON,
        vec3(0., 0.086, 0.008),
        vec3(0.044, 0.012, 0.03),
        dark,
    );
    for s in [-1., 1.] {
        m.obox(
            V_WEAPON,
            vec3(s * 0.013, 0.106, 0.008),
            vec3(0.008, 0.024, 0.014),
            Quat::from_rotation_z(s * 0.16),
            0x5a6c70,
        );
        m.boxc(
            V_WEAPON,
            vec3(s * 0.012, 0.094, -0.83),
            vec3(0.005, 0.026, 0.022),
            dark,
        );
    }
    m.boxc(
        V_WEAPON,
        vec3(0., 0.088, -0.83),
        vec3(0.028, 0.014, 0.026),
        dark,
    );
    m.ellipsoid(
        V_WEAPON,
        vec3(0., 0.108, -0.84),
        vec3(0.007, 0.007, 0.007),
        10,
        4,
        brass,
    );
    // Side shell carrier: three red hulls with brass bases on the left side.
    for j in 0..3 {
        let z = -0.005 - j as f32 * 0.042;
        m.shell(
            V_WEAPON,
            vec3(-0.045, 0.02, z),
            vec3(-0.045, 0.072, z),
            vec2(0.009, 0.009),
            &[(0., 1.), (0.82, 1.), (1., 0.94)],
            8,
            hull,
        );
        m.shell(
            V_WEAPON,
            vec3(-0.045, 0.004, z),
            vec3(-0.045, 0.02, z),
            vec2(0.0095, 0.0095),
            &[(0., 1.), (1., 1.)],
            8,
            brass,
        );
    }
    // Padded polymer pump fore-end riding on the magazine tube (bone 9).
    m.shell(
        V_BOLT,
        vec3(0., 0.006, -0.33),
        vec3(0., 0.006, -0.565),
        vec2(0.043, 0.037),
        &[(0., 0.74), (0.1, 0.94), (0.88, 1.), (1., 0.8)],
        12,
        polymer,
    );
    for j in 0..5 {
        let z = -0.365 - j as f32 * 0.04;
        m.shell(
            V_BOLT,
            vec3(0., 0.006, z + 0.011),
            vec3(0., 0.006, z - 0.011),
            vec2(0.046, 0.041),
            &[(0., 0.9), (0.35, 1.), (1., 0.9)],
            12,
            rib,
        );
    }
    // Collar where the pump meets the magazine tube.
    m.shell(
        V_BOLT,
        vec3(0., 0.008, -0.312),
        vec3(0., 0.008, -0.33),
        vec2(0.036, 0.032),
        &[(0., 0.9), (1., 1.)],
        10,
        dark,
    );
}

// Centre the fitted wrap on the oval hilt. The wrist is turned out so
// the blade exits between the index finger and thumb.
const SWORD_WRIST: Vec3 = Vec3::new(0.044, 0.0737, 0.006);
const HILT_ROLL: f32 = -0.78;
const SWORD_TIP: Vec3 = Vec3::new(0., 0.006, -0.826);

fn sword_into(m: &mut Model, style: &WeaponCustom) {
    // Full-tang sabre with a wrapped oval grip and brass ferrules. The
    // guard is ahead of the index finger; the pommel clears the wrist.
    let (wrap_a, wrap_b, ferrule) = match style.wrap % 4 {
        0 => (0x504438, 0x302d28, 0x786146),
        1 => (0x6f5a3a, 0x3f3222, 0x9a7a45),
        2 => (0xd9d0b9, 0xbfb49a, 0xc7a46a),
        _ => (0x8f979c, 0x3b4347, 0x9aa4a8),
    };
    m.shell(
        V_WEAPON,
        vec3(0., 0., 0.108),
        vec3(0., 0.006, -0.062),
        vec2(0.018, 0.023),
        &[(0., 1.1), (0.14, 0.94), (0.54, 1.), (1., 0.92)],
        14,
        0x293034,
    );
    for j in 0..10 {
        let p = vec3(0., 0.004, 0.088 - j as f32 * 0.014);
        let d = vec3(0.0015, 0., 0.004);
        m.shell(
            V_WEAPON,
            p + d,
            p - d,
            vec2(0.0195, 0.024),
            &[(0., 0.97), (0.32, 1.), (1., 0.95)],
            12,
            if j % 2 == 0 { wrap_a } else { wrap_b },
        );
    }
    for z in [0.105, -0.052] {
        let p = vec3(0., 0.004, z);
        m.shell(
            V_WEAPON,
            p + Vec3::Z * 0.009,
            p - Vec3::Z * 0.009,
            vec2(0.023, 0.028),
            &[(0., 0.85), (0.2, 1.), (0.77, 1.), (1., 0.86)],
            16,
            ferrule,
        );
    }
    // Faceted counterweight, brass lip and flared, bevelled quillons.
    m.shell(
        V_WEAPON,
        vec3(0., 0.004, 0.105),
        vec3(0., 0.004, 0.153),
        Vec2::splat(0.031),
        &[(0., 0.75), (0.38, 1.), (0.52, 1.), (0.87, 0.58), (1., 0.16)],
        10,
        0x514139,
    );
    m.shell(
        V_WEAPON,
        vec3(0., 0.004, 0.12),
        vec3(0., 0.004, 0.13),
        Vec2::splat(0.032),
        &[(0., 0.94), (0.28, 1.), (0.78, 1.), (1., 0.9)],
        10,
        0x6a543e,
    );
    let guard = vec3(0., 0.006, -0.074);
    if style.guard % 3 == 1 {
        sword_cross_guard(m, guard);
    } else if style.guard % 3 == 2 {
        sword_cup_guard(m, guard);
    } else {
        for sign in [-1., 1.] {
            let sections = [
                (0., 0.018, 0.),
                (0.034, 0.012, 0.001),
                (0.083, 0.008, 0.006),
                (0.099, 0.015, 0.004),
                (0.108, 0.008, 0.004),
            ];
            for pair in sections.windows(2) {
                let at = |(x, h, z): (f32, f32, f32), y: f32, v: f32| {
                    guard + vec3(x * sign * 0.79, y, z + h * v)
                };
                for (u, v, c) in [
                    ((-0.013, -0.65), (-0.008, -1.), 0x99805b),
                    ((-0.008, -1.), (0.009, -1.), 0x76644b),
                    ((0.009, -1.), (0.015, -0.65), 0xc7a678),
                    ((0.015, -0.65), (0.015, 0.65), 0x483e38),
                    ((0.015, 0.65), (0.009, 1.), 0xb39462),
                    ((0.009, 1.), (-0.008, 1.), 0x705a3e),
                    ((-0.008, 1.), (-0.013, 0.65), 0xb49769),
                    ((-0.013, 0.65), (-0.013, -0.65), 0x594e41),
                ] {
                    let mut pts = [
                        at(pair[0], u.0, u.1),
                        at(pair[0], v.0, v.1),
                        at(pair[1], v.0, v.1),
                        at(pair[1], u.0, u.1),
                    ];
                    if sign < 0. {
                        pts.reverse();
                    }
                    let n = (pts[1] - pts[0]).cross(pts[2] - pts[0]).normalize();
                    m.push(V_WEAPON, &pts, &[n; 4], &[ink(c); 4]);
                }
            }
            for (x, r) in [(0.025, 0.0045), (0.052, 0.0035), (0.097, 0.006)] {
                m.ellipsoid(
                    V_WEAPON,
                    guard + vec3(x * sign * 0.79, 0.015, 0.005),
                    vec3(r, 0.002, r),
                    4,
                    4,
                    0xc3a574,
                );
            }
            m.ellipsoid(
                V_WEAPON,
                guard + vec3(0.084 * sign, 0., 0.004),
                vec3(0.005, 0.014, 0.009),
                8,
                4,
                0x9b7d55,
            );
        }
        m.ellipsoid(
            V_WEAPON,
            guard + Vec3::Y * 0.016,
            vec3(0.018, 0.007, 0.016),
            4,
            4,
            0x9c7d50,
        );
        m.ellipsoid(
            V_WEAPON,
            guard + Vec3::Y * 0.021,
            vec3(0.011, 0.006, 0.010),
            4,
            4,
            0x184044,
        );
    }
    // A continuous diamond section. Separate faces keep the honed cutting
    // edge, shallow fuller and dark spine distinct in grazing light.
    if !style.blade.is_multiple_of(3) {
        append_baked_blade(m, style.blade);
    } else {
        let sections = [
            (-0.084, 0., 0.032),
            (-0.122, 0., 0.031),
            (-0.40, 0., 0.028),
            (-0.62, 0., 0.024),
            (-0.737, 0., 0.019),
            (SWORD_TIP.z, SWORD_TIP.x, 0.0002),
        ];
        for side in [-1f32, 1.] {
            let mut last: Option<[Vec3; 6]> = None;
            for (z, x, w) in sections {
                let at = |u: f32, h: f32| vec3(x + u * w * 0.8, 0.006 + side * h * w, z);
                let row = [
                    at(-1., 0.),
                    at(-0.72, 0.16),
                    at(-0.15, 0.24),
                    at(0.18, 0.15),
                    at(0.40, 0.23),
                    at(1., 0.),
                ];
                if let Some(prev) = last {
                    for (j, tint) in [0x85939d, 0x4f5c69, 0x283241, 0x56606c, 0x8193a6]
                        .iter()
                        .enumerate()
                    {
                        let mut pts = [prev[j], prev[j + 1], row[j + 1], row[j]];
                        if side < 0. {
                            pts.reverse();
                        }
                        let normal = (pts[1] - pts[0]).cross(pts[2] - pts[0]).normalize_or_zero();
                        m.push(V_WEAPON, &pts, &[normal; 4], &[ink(*tint); 4]);
                    }
                }
                last = Some(row);
            }
        }
        // Paired inlaid chevrons run up the flats at the base of the blade.
        for sign in [-1., 1.] {
            for j in 0..5 {
                let z = -0.112 - 0.013 * j as f32;
                let x = 0.013 - j as f32 * 0.0014;
                let p = |u: f32, d: f32| vec3(sign * u, 0.0137 - u * 0.17, z - d);
                let pts = [p(0.004, 0.), p(x, 0.008), p(x, 0.0105), p(0.004, 0.0025)];
                m.push(V_WEAPON, &pts, &[Vec3::Y; 4], &[ink(0x413831); 4]);
            }
        }
    }
    m.shell(
        V_WEAPON,
        guard - Vec3::Z * 0.009,
        guard - Vec3::Z * 0.03,
        vec2(0.027, 0.012),
        &[(0., 1.1), (0.32, 1.), (1., 0.95)],
        10,
        0x615447,
    );
}

/// Straight cross guard with flared tips and a langet running onto the blade.
fn sword_cross_guard(m: &mut Model, guard: Vec3) {
    m.shell(
        V_WEAPON,
        guard + vec3(-0.112, 0., 0.),
        guard + vec3(0.112, 0., 0.),
        vec2(0.009, 0.013),
        &[
            (0., 0.72),
            (0.1, 1.05),
            (0.5, 1.15),
            (0.9, 1.05),
            (1., 0.72),
        ],
        12,
        0x766447,
    );
    for sign in [-1., 1.] {
        m.ellipsoid(
            V_WEAPON,
            guard + vec3(0.112 * sign, 0., 0.),
            vec3(0.013, 0.017, 0.015),
            8,
            5,
            0xa88a5c,
        );
        m.shell(
            V_WEAPON,
            guard + vec3(sign * 0.012, 0., -0.006),
            guard + vec3(sign * 0.02, 0., -0.038),
            vec2(0.007, 0.008),
            &[(0., 1.), (1., 0.7)],
            6,
            0x8b744f,
        );
    }
    m.shell(
        V_WEAPON,
        guard - Vec3::Z * 0.004,
        guard - Vec3::Z * 0.034,
        vec2(0.022, 0.014),
        &[(0., 0.9), (0.5, 1.15), (1., 0.7)],
        8,
        0x8c744e,
    );
    m.ellipsoid(
        V_WEAPON,
        guard + Vec3::Y * 0.018,
        vec3(0.018, 0.009, 0.014),
        6,
        4,
        0x9c7d50,
    );
}

/// Swept cup guard: a shallow bowl behind the quillons and a knuckle bow.
fn sword_cup_guard(m: &mut Model, guard: Vec3) {
    // Bowl opens toward the blade, so its wide rim sits at the guard.
    m.shell(
        V_WEAPON,
        guard + Vec3::Z * 0.058,
        guard - Vec3::Z * 0.002,
        vec2(0.037, 0.05),
        &[(0., 0.32), (0.34, 0.78), (0.74, 1.), (1., 1.04)],
        18,
        0x545b5e,
    );
    m.shell(
        V_WEAPON,
        guard - Vec3::Z * 0.002,
        guard - Vec3::Z * 0.014,
        vec2(0.041, 0.055),
        &[(0., 1.), (0.5, 1.04), (1., 0.9)],
        18,
        0xa88552,
    );
    for sign in [-1., 1.] {
        m.shell(
            V_WEAPON,
            guard + vec3(sign * 0.03, 0., 0.),
            guard + vec3(sign * 0.072, 0.008, 0.012),
            vec2(0.007, 0.008),
            &[(0., 1.1), (0.6, 1.), (1., 0.55)],
            8,
            0xa88552,
        );
    }
    // Knuckle bow sweeping from the guard toward the pommel.
    let mut last = guard + vec3(0.036, -0.002, 0.004);
    for (i, (x, y, z)) in [
        (0.052, -0.012, 0.03),
        (0.054, -0.02, 0.07),
        (0.044, -0.024, 0.105),
    ]
    .into_iter()
    .enumerate()
    {
        let p = guard + vec3(x, y + 0.006, z);
        m.shell(
            V_WEAPON,
            last,
            p,
            vec2(0.0055, 0.0055),
            &[(0., 1.), (0.5, if i == 0 { 1.1 } else { 1. }), (1., 1.)],
            8,
            0x9b7d55,
        );
        last = p;
    }
}

/// Append one of the credited Quaternius CC0 blades, decoded on first use.
fn append_baked_blade(m: &mut Model, kind: u8) {
    use std::cell::RefCell;
    thread_local! {
        #[allow(clippy::missing_const_for_thread_local)] // false positive on `const {}`
        static BLADES: RefCell<[Option<Model>; 2]> = const { RefCell::new([None, None]) };
    }
    let index = (kind as usize).clamp(1, 2) - 1;
    BLADES.with(|cell| {
        let mut cache = cell.borrow_mut();
        if cache[index].is_none() {
            let bytes: &[u8] = if index == 0 {
                include_bytes!("../assets/rapier.bin")
            } else {
                include_bytes!("../assets/claymore.bin")
            };
            cache[index] = parse_baked_mesh(bytes).map(|mut blade| {
                blade.bone.fill(V_WEAPON);
                blade
            });
        }
        if let Some(blade) = &cache[index] {
            append_model(m, blade, 0);
        }
    });
}

/// Compact mesh interchange used by the baked arms/blades: u16 vertex and
/// index counts, i16 positions in 1/30000 m, i8 normals and byte RGB.
fn parse_baked_mesh(bytes: &[u8]) -> Option<Model> {
    if bytes.len() < 4 {
        return None;
    }
    let nv = u16::from_le_bytes([bytes[0], bytes[1]]) as usize;
    let ni = u16::from_le_bytes([bytes[2], bytes[3]]) as usize;
    if bytes.len() < 4 + nv * 12 + ni * 2 {
        return None;
    }
    let mut m = Model::new();
    for i in 0..nv {
        let o = 4 + i * 12;
        let x = i16::from_le_bytes([bytes[o], bytes[o + 1]]) as f32 / 30000.;
        let y = i16::from_le_bytes([bytes[o + 2], bytes[o + 3]]) as f32 / 30000.;
        let z = i16::from_le_bytes([bytes[o + 4], bytes[o + 5]]) as f32 / 30000.;
        let n = vec3(
            bytes[o + 6] as i8 as f32 / 127.,
            bytes[o + 7] as i8 as f32 / 127.,
            bytes[o + 8] as i8 as f32 / 127.,
        )
        .normalize_or_zero();
        m.pos.push(vec3(x, y, z));
        m.nrm.push(n);
        m.col.push(Color::new(
            bytes[o + 9] as f32 / 255.,
            bytes[o + 10] as f32 / 255.,
            bytes[o + 11] as f32 / 255.,
            1.,
        ));
        m.bone.push(V_WEAPON);
    }
    let base = 4 + nv * 12;
    for i in 0..ni {
        m.idx.push(u16::from_le_bytes([
            bytes[base + i * 2],
            bytes[base + i * 2 + 1],
        ]));
    }
    Some(m)
}

/// Merge another model's geometry into `m`, optionally overriding its bone.
fn append_model(m: &mut Model, src: &Model, bone: u8) {
    let base = m.pos.len() as u16;
    m.pos.extend_from_slice(&src.pos);
    m.nrm.extend_from_slice(&src.nrm);
    m.col.extend_from_slice(&src.col);
    m.bone.extend(src.bone.iter().map(|_| bone));
    m.idx.extend(src.idx.iter().map(|i| i + base));
}

// ---------------------------------------------------------------------------
// Cosmetic attachments. Every piece mounts on the weapon bone (magazine
// extensions ride the magazine bone so reloads carry them along).
// ---------------------------------------------------------------------------
fn optic_mount(id: usize) -> Vec3 {
    match id {
        1 => vec3(0., 0.079, -0.095),
        2 => vec3(0., 0.125, -0.143),
        SHOTGUN => vec3(0., 0.094, -0.11),
        _ => vec3(0., 0.068, -0.275),
    }
}
fn muzzle_mount(id: usize) -> Vec3 {
    match id {
        1 => vec3(0., 0.04, -0.28),
        2 => vec3(0., 0.03, -0.972),
        SHOTGUN => vec3(0., 0.061, -0.894),
        _ => vec3(0., 0.03, -0.822),
    }
}
fn rail_mount(id: usize) -> Vec3 {
    match id {
        1 => vec3(0., -0.032, -0.19),
        2 => vec3(0., -0.012, -0.255),
        SHOTGUN => vec3(0., -0.03, -0.205),
        _ => vec3(0., -0.022, -0.465),
    }
}

fn optic_reflex(m: &mut Model, base: Vec3, s: f32) {
    let at = |x: f32, y: f32, z: f32| base + vec3(x, y, z) * s;
    m.boxc(
        V_WEAPON,
        at(0., 0.004, 0.),
        vec3(0.038, 0.010, 0.062) * s,
        0x20282b,
    );
    for x in [-1., 1.] {
        m.boxc(
            V_WEAPON,
            at(x * 0.017, 0.030, -0.004),
            vec3(0.006, 0.042, 0.060) * s,
            0x283134,
        );
        m.boxc(
            V_WEAPON,
            at(x * 0.021, 0.022, -0.004),
            vec3(0.004, 0.010, 0.024) * s,
            0x56666c,
        );
    }
    m.boxc(
        V_WEAPON,
        at(0., 0.051, -0.004),
        vec3(0.040, 0.006, 0.060) * s,
        0x2c3538,
    );
    m.boxc(
        V_WEAPON,
        at(0., 0.011, 0.023),
        vec3(0.032, 0.006, 0.008) * s,
        0x1d2528,
    );
    // Keep the aperture open. An opaque lens used to obscure the target.
    m.boxc(
        V_WEAPON,
        at(0., 0.030, -0.036),
        vec3(0.0045, 0.0045, 0.002) * s,
        0xe94a35,
    );
    m.boxc(
        V_WEAPON,
        at(0., 0.047, -0.036),
        vec3(0.020, 0.002, 0.002) * s,
        0x8a9a9c,
    );
}

/// Append the credited Quaternius CC0 prism scope, re-centred on the optic
/// mount. The baked mesh is authored in weapon-bone space around `SCOPE_CENTER`.
const SCOPE_CENTER: Vec3 = vec3(0., 0.121, -0.1825);
fn append_baked_scope(m: &mut Model, base: Vec3, s: f32) {
    use std::cell::RefCell;
    thread_local! {
        #[allow(clippy::missing_const_for_thread_local)] // false positive on `const {}`
        static SCOPE: RefCell<Option<Model>> = const { RefCell::new(None) };
    }
    SCOPE.with(|cell| {
        let mut cache = cell.borrow_mut();
        if cache.is_none() {
            *cache = parse_baked_mesh(include_bytes!("../assets/scope.bin")).map(|mut scope| {
                scope.bone.fill(V_WEAPON);
                scope
            });
        }
        let Some(src) = cache.as_ref() else {
            return;
        };
        let mount = base + vec3(0., 0.050, 0.) * s;
        let first = m.pos.len() as u16;
        for i in 0..src.pos.len() {
            m.pos.push(mount + (src.pos[i] - SCOPE_CENTER) * s);
            m.nrm.push(src.nrm[i]);
            m.col.push(src.col[i]);
            m.bone.push(V_WEAPON);
        }
        m.idx.extend(src.idx.iter().map(|i| i + first));
    });
}

fn optic_prism(m: &mut Model, base: Vec3, s: f32) {
    let at = |x: f32, y: f32, z: f32| base + vec3(x, y, z) * s;
    // Rail clamps under the baked scope body.
    for z in [-0.046, 0.046] {
        m.boxc(
            V_WEAPON,
            at(0., 0.008, z),
            vec3(0.030, 0.014, 0.020) * s,
            0x1f272a,
        );
        m.boxc(
            V_WEAPON,
            at(0., 0.002, z),
            vec3(0.038, 0.006, 0.028) * s,
            0x2a3337,
        );
    }
    append_baked_scope(m, base, s);
    // Adjuster caps keep a small brass signature at the rear of the tube.
    m.boxc(
        V_WEAPON,
        at(0., 0.095, 0.004),
        vec3(0.016, 0.003, 0.004) * s,
        0xd9b06a,
    );
}

fn scope_hood(m: &mut Model) {
    let c = vec3(0., 0.125, 0.);
    m.shell(
        V_WEAPON,
        c + vec3(0., 0., -0.25),
        c + vec3(0., 0., -0.355),
        vec2(0.036, 0.036),
        &[(0., 0.94), (0.08, 1.04), (0.9, 1.04), (1., 1.0)],
        16,
        0x1d2529,
    );
    m.shell(
        V_WEAPON,
        c + vec3(0., 0., -0.355),
        c + vec3(0., 0., -0.362),
        vec2(0.0365, 0.0365),
        &[(0., 1.), (1., 1.)],
        16,
        0x4a5a60,
    );
}
fn scope_turrets(m: &mut Model) {
    let at = vec3(0., 0.125, -0.143);
    for axis in [Vec3::Y, -Vec3::X] {
        m.shell(
            V_WEAPON,
            at + axis * 0.05,
            at + axis * 0.078,
            vec2(0.019, 0.019),
            &[
                (0., 1.15),
                (0.25, 1.0),
                (0.75, 1.0),
                (0.88, 1.18),
                (1., 1.12),
            ],
            14,
            0x353f43,
        );
        m.shell(
            V_WEAPON,
            at + axis * 0.078,
            at + axis * 0.085,
            vec2(0.021, 0.021),
            &[(0., 1.), (0.5, 1.08), (1., 0.9)],
            14,
            0xc39a58,
        );
    }
    // Side parallax wheel and a small spirit level.
    m.shell(
        V_WEAPON,
        at + vec3(0.045, -0.022, -0.01),
        at + vec3(0.058, -0.022, -0.01),
        vec2(0.022, 0.022),
        &[(0., 1.), (0.7, 1.05), (1., 0.86)],
        16,
        0x3e484c,
    );
    m.boxc(
        V_WEAPON,
        at + vec3(0.026, -0.036, 0.0),
        vec3(0.014, 0.006, 0.06),
        0x2a3337,
    );
    m.boxc(
        V_WEAPON,
        at + vec3(0.026, -0.032, 0.0),
        vec3(0.006, 0.003, 0.044),
        0x7fe2c9,
    );
}

fn muzzle_compensator(m: &mut Model, bore: Vec3, id: usize) {
    let r = match id {
        2 => 0.024,
        SHOTGUN => 0.022,
        1 => 0.016,
        _ => 0.018,
    };
    m.shell(
        V_WEAPON,
        bore + Vec3::Z * 0.004,
        bore - Vec3::Z * 0.068,
        vec2(r, r),
        &[(0., 1.08), (0.12, 1.28), (0.86, 1.28), (1., 1.12)],
        10,
        0x293236,
    );
    for j in 0..3 {
        let z = bore.z - 0.018 - j as f32 * 0.016;
        for x in [-1., 1.] {
            m.boxc(
                V_WEAPON,
                vec3(bore.x + x * r * 1.08, bore.y + r * 0.35, z),
                vec3(0.006, r * 0.7, 0.007),
                0x0e1416,
            );
        }
        m.boxc(
            V_WEAPON,
            vec3(bore.x, bore.y + r * 1.14, z),
            vec3(r * 1.2, 0.004, 0.007),
            0x0e1416,
        );
    }
    m.boxc(
        V_WEAPON,
        vec3(bore.x, bore.y - r * 1.16, bore.z - 0.004),
        vec3(r * 2.5, 0.006, 0.012),
        0x3a474c,
    );
}

fn muzzle_suppressor(m: &mut Model, bore: Vec3, id: usize) {
    let r = match id {
        2 => 0.028,
        SHOTGUN => 0.026,
        1 => 0.019,
        _ => 0.021,
    };
    let len = match id {
        1 => 0.155,
        SHOTGUN => 0.235,
        _ => 0.215,
    };
    let rs = r * 1.95;
    m.shell(
        V_WEAPON,
        bore + Vec3::Z * 0.008,
        bore - Vec3::Z * len,
        vec2(rs, rs),
        &[(0., 1.24), (0.06, 1.0), (0.94, 1.0), (1., 1.12)],
        14,
        0x1c2428,
    );
    for t in [0.2, 0.52, 0.84] {
        let z = bore.z - len * t;
        m.shell(
            V_WEAPON,
            vec3(bore.x, bore.y, z + 0.007),
            vec3(bore.x, bore.y, z - 0.007),
            vec2(rs * 1.1, rs * 1.1),
            &[(0., 0.96), (0.3, 1.04), (0.7, 1.04), (1., 0.96)],
            14,
            0x2c363b,
        );
    }
    // Heat-resistant wrap around the middle section.
    m.shell(
        V_WEAPON,
        vec3(bore.x, bore.y, bore.z - len * 0.30),
        vec3(bore.x, bore.y, bore.z - len * 0.46),
        vec2(rs * 1.04, rs * 1.04),
        &[(0., 1.), (0.08, 1.03), (0.92, 1.03), (1., 1.)],
        14,
        0x4a4c44,
    );
    m.shell(
        V_WEAPON,
        vec3(bore.x, bore.y, bore.z - len),
        vec3(bore.x, bore.y, bore.z - len - 0.004),
        vec2(rs * 0.9, rs * 0.9),
        &[(0., 1.), (1., 1.)],
        12,
        0x0c1113,
    );
}

fn rail_kit(m: &mut Model, mount: Vec3, kind: u8) {
    m.boxc(
        V_WEAPON,
        mount + vec3(0., 0.004, 0.),
        vec3(0.026, 0.018, 0.07),
        0x1e2629,
    );
    if kind % 3 == 1 {
        m.shell(
            V_WEAPON,
            mount + vec3(0., -0.004, 0.012),
            mount + vec3(0., -0.068, -0.022),
            vec2(0.015, 0.019),
            &[(0., 0.94), (0.2, 1.04), (0.8, 1.0), (1., 0.86)],
            10,
            0x252d2f,
        );
        for j in 0..3 {
            let t = 0.28 + j as f32 * 0.2;
            m.shell(
                V_WEAPON,
                mount + vec3(0., -0.004 - 0.064 * t, 0.012 - 0.034 * t) + Vec3::Z * -0.004,
                mount + vec3(0., -0.004 - 0.064 * t, 0.012 - 0.034 * t) + Vec3::Z * 0.004,
                vec2(0.0165, 0.020),
                &[(0., 0.95), (0.4, 1.04), (1., 0.95)],
                10,
                0x3b474b,
            );
        }
    } else if kind % 3 == 2 {
        let body = mount + vec3(0., -0.02, -0.005);
        m.boxc(
            V_WEAPON,
            body + vec3(0., 0.015, 0.),
            vec3(0.014, 0.016, 0.022),
            0x1c2326,
        );
        m.shell(
            V_WEAPON,
            body + Vec3::Z * 0.055,
            body - Vec3::Z * 0.065,
            vec2(0.014, 0.014),
            &[(0., 0.92), (0.1, 1.06), (0.9, 1.06), (1., 1.12)],
            10,
            0x222b2f,
        );
        m.boxc(
            V_WEAPON,
            body - Vec3::Z * 0.068,
            vec3(0.023, 0.023, 0.004),
            0xd7e2cf,
        );
        m.boxc(
            V_WEAPON,
            body - Vec3::Z * 0.071,
            vec3(0.012, 0.012, 0.002),
            0xfff0c0,
        );
    }
}

fn extended_mag(m: &mut Model, id: usize) {
    match id {
        0 => {
            m.shell(
                V_MAG,
                vec3(0., -0.148, 0.023),
                vec3(0., -0.216, 0.034),
                vec2(0.024, 0.038),
                &[(0., 1.04), (0.12, 1.), (0.9, 1.), (1., 0.96)],
                8,
                0x2d3639,
            );
            m.boxc(
                V_MAG,
                vec3(0., -0.223, 0.035),
                vec3(0.064, 0.018, 0.098),
                0x20282b,
            );
        }
        1 => {
            m.shell(
                V_MAG,
                vec3(0., -0.086, 0.02),
                vec3(0., -0.146, 0.028),
                vec2(0.02, 0.03),
                &[(0., 1.04), (0.12, 1.), (0.9, 1.), (1., 0.96)],
                8,
                0x2d3639,
            );
            m.boxc(
                V_MAG,
                vec3(0., -0.152, 0.029),
                vec3(0.054, 0.016, 0.078),
                0x20282b,
            );
        }
        2 => {
            m.boxc(
                V_MAG,
                vec3(0., -0.122, 0.),
                vec3(0.049, 0.086, 0.094),
                0x323838,
            );
            m.boxc(
                V_MAG,
                vec3(0., -0.17, 0.),
                vec3(0.057, 0.016, 0.103),
                0x1d2426,
            );
            m.boxc(
                V_MAG,
                vec3(-0.025, -0.12, 0.),
                vec3(0.004, 0.07, 0.05),
                0x1e2526,
            );
        }
        SHOTGUN => {
            m.shell(
                V_WEAPON,
                vec3(0., 0.012, -0.79),
                vec3(0., 0.012, -0.872),
                vec2(0.021, 0.021),
                &[(0., 1.04), (0.1, 1.08), (0.9, 1.08), (1., 0.95)],
                10,
                0x3a4a50,
            );
            m.shell(
                V_WEAPON,
                vec3(0., 0.012, -0.872),
                vec3(0., 0.012, -0.884),
                vec2(0.024, 0.024),
                &[(0., 1.), (1., 0.86)],
                10,
                0x1f2a2e,
            );
        }
        _ => {}
    }
}

fn apply_attachments(m: &mut Model, id: usize, style: &WeaponCustom) {
    if !matches!(id, 0 | 1 | 2 | SHOTGUN) {
        return;
    }
    match style.optic % 3 {
        1 => {
            if id == 2 {
                scope_hood(m);
            } else {
                optic_reflex(m, optic_mount(id), if id == 1 { 0.82 } else { 1. });
            }
        }
        2 => {
            if id == 2 {
                scope_turrets(m);
            } else {
                let s = match id {
                    1 => 0.82,
                    SHOTGUN => 0.92,
                    _ => 1.,
                };
                optic_prism(m, optic_mount(id), s);
            }
        }
        _ => {}
    }
    match style.muzzle % 3 {
        1 => muzzle_compensator(m, muzzle_mount(id), id),
        2 => muzzle_suppressor(m, muzzle_mount(id), id),
        _ => {}
    }
    if !style.rail.is_multiple_of(3) {
        rail_kit(m, rail_mount(id), style.rail);
    }
    if !style.mag.is_multiple_of(2) {
        extended_mag(m, id);
    }
}

fn frag_into(m: &mut Model) {
    let body = 0x6d7955;
    let ridge = 0x39462c;
    let steel = 0x8b9288;
    let dark = 0x222825;
    // Segmented olive fragmentation body.
    m.shell(
        V_WEAPON,
        vec3(0., -0.062, 0.),
        vec3(0., 0.036, 0.),
        vec2(0.035, 0.035),
        &[
            (0., 0.52),
            (0.12, 0.84),
            (0.34, 1.),
            (0.62, 1.),
            (0.86, 0.84),
            (1., 0.55),
        ],
        14,
        body,
    );
    for j in 0..6 {
        let y = -0.046 + j as f32 * 0.016;
        let bulge = 1. - ((y + 0.01) / 0.062).powi(2) * 0.42;
        let r = 0.0385 * bulge.max(0.55);
        m.shell(
            V_WEAPON,
            vec3(0., y, 0.),
            vec3(0., y + 0.005, 0.),
            vec2(r, r),
            &[(0., 0.94), (0.5, 1.), (1., 0.94)],
            14,
            ridge,
        );
    }
    for j in 0..7 {
        let a = j as f32 * std::f32::consts::TAU / 7.;
        m.obox(
            V_WEAPON,
            vec3(a.cos() * 0.033, -0.012, a.sin() * 0.033),
            vec3(0.008, 0.064, 0.008),
            Quat::from_rotation_y(-a),
            0x43503a,
        );
    }
    // Painted hazard band under the fuse.
    m.shell(
        V_WEAPON,
        vec3(0., 0.018, 0.),
        vec3(0., 0.028, 0.),
        vec2(0.0335, 0.0335),
        &[(0., 0.96), (1., 0.96)],
        14,
        0xc9b25c,
    );
    // Neck, fuse cap and delay element.
    m.shell(
        V_WEAPON,
        vec3(0., 0.030, 0.),
        vec3(0., 0.058, 0.),
        vec2(0.020, 0.020),
        &[(0., 1.), (0.2, 0.9), (0.8, 0.9), (1., 1.)],
        12,
        dark,
    );
    m.shell(
        V_WEAPON,
        vec3(0., 0.058, 0.),
        vec3(0., 0.070, 0.),
        vec2(0.024, 0.024),
        &[(0., 1.), (0.5, 1.05), (1., 0.9)],
        12,
        steel,
    );
    m.shell(
        V_WEAPON,
        vec3(0., 0.070, 0.),
        vec3(0., 0.086, 0.),
        vec2(0.014, 0.014),
        &[(0., 1.), (0.8, 0.96), (1., 0.82)],
        10,
        0x9a8f6e,
    );
    // Slotted lever pivot and enamel collar.
    m.shell(
        V_WEAPON,
        vec3(0., 0.056, 0.),
        vec3(0., 0.061, 0.),
        Vec2::splat(0.022),
        &[(0., 1.), (1., 1.)],
        14,
        0xd1a649,
    );
    m.shell(
        V_WEAPON,
        vec3(-0.025, 0.067, -0.014),
        vec3(-0.025, 0.067, 0.014),
        Vec2::splat(0.005),
        &[(0., 1.), (1., 1.)],
        9,
        0x424b4b,
    );
    // Safety lever and hinge bracket.
    m.obox(
        V_WEAPON,
        vec3(-0.030, 0.040, 0.0),
        vec3(0.010, 0.086, 0.022),
        Quat::from_rotation_z(0.16),
        0xa9ad9c,
    );
    m.obox(
        V_WEAPON,
        vec3(-0.038, 0.002, 0.0),
        vec3(0.008, 0.036, 0.018),
        Quat::from_rotation_z(0.1),
        0x7e8577,
    );
    // A continuous brass loop catches the side light as the hand turns.
    m.boxc(
        V_WEAPON,
        vec3(-0.013, 0.077, 0.),
        vec3(0.038, 0.009, 0.022),
        steel,
    );
    let loop_at = |j: usize| {
        let a = j as f32 * std::f32::consts::TAU / 16.;
        vec3(0.043 + 0.014 * a.cos(), 0.054 + 0.014 * a.sin(), 0.006)
    };
    m.shell(
        V_WEAPON,
        Vec3::new(0.014, 0.067, 0.),
        loop_at(6),
        Vec2::splat(0.0026),
        &[(0., 1.), (1., 1.)],
        7,
        0xcdb673,
    );
    for j in 0..16 {
        m.shell(
            V_WEAPON,
            loop_at(j),
            loop_at(j + 1),
            Vec2::splat(0.0019),
            &[(0., 1.), (1., 1.)],
            6,
            0xcdb673,
        );
    }
}

fn molotov_into(m: &mut Model) {
    let glass = 0x3e655a;
    let glass_d = 0x527163;
    let fuel = 0x8c4c17;
    let label = 0xd0c7ad;
    // Amber fuel in the lower body.
    m.shell(
        V_WEAPON,
        vec3(0., -0.084, 0.),
        vec3(0., 0.016, 0.),
        vec2(0.038, 0.038),
        &[(0., 0.70), (0.08, 0.94), (0.2, 1.), (0.85, 1.), (1., 0.97)],
        14,
        fuel,
    );
    // Glass shoulder and long neck.
    m.shell(
        V_WEAPON,
        vec3(0., 0.016, 0.),
        vec3(0., 0.068, 0.),
        vec2(0.038, 0.038),
        &[(0., 1.), (0.35, 0.98), (0.7, 0.60), (1., 0.36)],
        14,
        glass,
    );
    m.shell(
        V_WEAPON,
        vec3(0., 0.068, 0.),
        vec3(0., 0.116, 0.),
        vec2(0.014, 0.014),
        &[(0., 1.), (0.85, 0.96), (1., 1.12)],
        12,
        glass,
    );
    for j in 0..4 {
        let p = vec3(0., 0.082 + 0.005 * j as f32, 0.);
        m.shell(
            V_WEAPON,
            p,
            p + Vec3::Y * 0.004,
            Vec2::splat(0.016),
            &[(0., 0.92), (0.5, 1.), (1., 0.92)],
            14,
            if j == 1 { 0x7d3528 } else { 0xac8955 },
        );
    }
    // Lip ring and cork.
    m.shell(
        V_WEAPON,
        vec3(0., 0.112, 0.),
        vec3(0., 0.122, 0.),
        vec2(0.018, 0.018),
        &[(0., 0.94), (0.35, 1.06), (1., 0.94)],
        12,
        glass_d,
    );
    m.shell(
        V_WEAPON,
        vec3(0., 0.102, 0.),
        vec3(0., 0.118, 0.),
        vec2(0.010, 0.010),
        &[(0., 0.95), (1., 1.)],
        10,
        0x9a7a4a,
    );
    // Paper label with a red band.
    m.shell(
        V_WEAPON,
        vec3(0., -0.062, 0.),
        vec3(0., -0.026, 0.),
        vec2(0.0394, 0.0394),
        &[(0., 1.), (1., 1.)],
        14,
        label,
    );
    m.shell(
        V_WEAPON,
        vec3(0., -0.030, 0.),
        vec3(0., -0.020, 0.),
        vec2(0.040, 0.040),
        &[(0., 1.), (1., 1.)],
        14,
        0xb6472e,
    );
    // Oil-soaked rag trailing from the mouth.
    m.shell(
        V_WEAPON,
        vec3(0.004, 0.114, 0.),
        vec3(0.008, 0.152, -0.010),
        vec2(0.014, 0.012),
        &[(0., 0.9), (0.35, 1.08), (0.75, 0.86), (1., 0.62)],
        10,
        0xcabf9f,
    );
    m.shell(
        V_WEAPON,
        vec3(0.008, 0.148, -0.010),
        vec3(0.010, 0.166, -0.016),
        vec2(0.011, 0.010),
        &[(0., 0.9), (0.6, 0.8), (1., 0.25)],
        10,
        0x8b7b5c,
    );
    // Use the otherwise idle bolt joint for a flickering, tapered flame.
    for (offset, tip, r, col) in [
        (0., 0.221, 0.014, 0xef6527),
        (0.007, 0.202, 0.010, 0xffb337),
        (0.013, 0.189, 0.006, 0xfff0a8),
    ] {
        m.shell(
            V_BOLT,
            vec3(0.010, 0.157, -0.017 + offset),
            vec3(-0.003, tip, -0.018 + offset),
            vec2(r, r * 0.76),
            &[(0., 0.46), (0.26, 1.), (0.55, 0.66), (1., 0.03)],
            9,
            col,
        );
    }
    // A stamped diamond on the visible face of the linen label.
    for (z, w, c) in [(0.039, 0.020, 0x842c21), (0.040, 0.013, 0xeed999)] {
        m.obox(
            V_WEAPON,
            vec3(0., -0.045, z),
            vec3(w, w, 0.0015),
            Quat::from_rotation_z(std::f32::consts::FRAC_PI_4),
            c,
        );
    }
}

fn rocket(m: &mut Model, bone: u8) {
    m.shell(
        bone,
        Vec3::Z * 0.142,
        Vec3::NEG_Z * 0.185,
        Vec2::splat(0.065),
        &[
            (0., 0.38),
            (0.24, 0.40),
            (0.43, 0.96),
            (0.55, 1.),
            (0.88, 0.38),
            (1., 0.14),
        ],
        14,
        0x647545,
    );
    for (z, r, c) in [
        (0.081, 0.028, 0x343e38),
        (-0.021, 0.066, 0xe7bd62),
        (-0.034, 0.064, 0x303928),
        (-0.174, 0.016, 0xa9aea0),
    ] {
        m.shell(
            bone,
            Vec3::Z * z,
            Vec3::Z * (z - 0.009),
            Vec2::splat(r),
            &[(0., 1.), (1., 0.98)],
            14,
            c,
        );
    }
}
fn rpg_into(m: &mut Model) {
    rocket(m, V_MAG);
    let tube = 0x59654a;
    let tube_d = 0x3c4635;
    let dark = 0x202723;
    let steel = 0x7c8780;
    let band = 0xc9ae55;
    // Main launcher tube.
    m.shell(
        V_WEAPON,
        vec3(0., 0., 0.19),
        vec3(0., 0., -0.46),
        vec2(0.052, 0.052),
        &[
            (0., 0.86),
            (0.05, 1.),
            (0.12, 0.97),
            (0.45, 0.97),
            (0.7, 0.95),
            (0.93, 0.98),
            (1., 0.92),
        ],
        16,
        tube,
    );
    // Muzzle reinforcing ring and recessed dark bore.
    m.shell(
        V_WEAPON,
        vec3(0., 0., -0.40),
        vec3(0., 0., -0.472),
        vec2(0.058, 0.058),
        &[(0., 0.92), (0.2, 1.), (0.8, 1.), (1., 0.94)],
        16,
        tube_d,
    );
    m.shell(
        V_WEAPON,
        vec3(0., 0., -0.468),
        vec3(0., 0., -0.478),
        vec2(0.050, 0.050),
        &[(0., 0.86), (1., 0.8)],
        16,
        dark,
    );
    m.shell(
        V_WEAPON,
        vec3(0., 0., -0.476),
        vec3(0., 0., -0.481),
        vec2(0.040, 0.040),
        &[(0., 0.8), (1., 0.5)],
        16,
        0x0c100e,
    );
    // Rear blast cap and rubber shoulder pad.
    m.shell(
        V_WEAPON,
        vec3(0., 0., 0.155),
        vec3(0., 0., 0.215),
        vec2(0.059, 0.059),
        &[(0., 0.94), (0.25, 1.), (0.8, 0.88), (1., 0.62)],
        16,
        tube_d,
    );
    m.shell(
        V_WEAPON,
        vec3(0., 0., 0.20),
        vec3(0., 0., 0.226),
        vec2(0.046, 0.046),
        &[(0., 0.9), (0.6, 0.78), (1., 0.42)],
        14,
        dark,
    );
    m.shell(
        V_WEAPON,
        vec3(0., -0.004, 0.208),
        vec3(0., -0.004, 0.232),
        vec2(0.056, 0.056),
        &[(0., 0.9), (0.4, 1.), (1., 0.82)],
        14,
        0x272d2b,
    );
    // Ventilated heat shield near the muzzle.
    m.shell(
        V_WEAPON,
        vec3(0., 0., -0.20),
        vec3(0., 0., -0.345),
        vec2(0.055, 0.055),
        &[(0., 0.96), (0.12, 1.), (0.88, 1.), (1., 0.96)],
        16,
        0x4c5742,
    );
    for j in 0..4 {
        let z = -0.235 - j as f32 * 0.026;
        for side in [-1., 1.] {
            m.obox(
                V_WEAPON,
                vec3(side * 0.047, 0.028, z),
                vec3(0.014, 0.008, 0.018),
                Quat::from_rotation_z(side * 0.35),
                dark,
            );
        }
    }
    // Painted hazard ring.
    m.shell(
        V_WEAPON,
        vec3(0., 0., -0.105),
        vec3(0., 0., -0.075),
        vec2(0.0535, 0.0535),
        &[(0., 1.), (1., 1.)],
        16,
        band,
    );
    // Brass range marks around the collar and a stitched carrying wrap.
    for j in 0..9 {
        let a = 0.25 + j as f32 * 0.16;
        let rot = Quat::from_rotation_z(a);
        let width = if j % 4 == 0 { 0.016 } else { 0.008 };
        m.obox(
            V_WEAPON,
            rot * vec3(0., 0.051, -0.206),
            vec3(0.003, 0.003, width),
            rot,
            band,
        );
    }
    m.shell(
        V_WEAPON,
        vec3(0., 0., 0.14),
        vec3(0., 0., 0.063),
        Vec2::splat(0.053),
        &[(0., 0.97), (0.1, 1.), (0.89, 1.), (1., 0.97)],
        18,
        0x89795e,
    );
    // Top rail and flip-up sight.
    m.boxc(
        V_WEAPON,
        vec3(0., 0.058, -0.06),
        vec3(0.022, 0.012, 0.24),
        dark,
    );
    for j in 0..8 {
        m.boxc(
            V_WEAPON,
            vec3(0., 0.066, 0.045 - j as f32 * 0.027),
            vec3(0.028, 0.007, 0.012),
            0x2c3531,
        );
    }
    m.boxc(
        V_WEAPON,
        vec3(0., 0.083, 0.058),
        vec3(0.030, 0.030, 0.008),
        dark,
    );
    for side in [-1., 1.] {
        m.boxc(
            V_WEAPON,
            vec3(side * 0.012, 0.100, 0.058),
            vec3(0.005, 0.020, 0.008),
            0x313a36,
        );
        m.boxc(
            V_WEAPON,
            vec3(side * 0.008, 0.094, 0.061),
            vec3(0.003, 0.004, 0.002),
            0xffc45a,
        );
    }
    m.boxc(
        V_WEAPON,
        vec3(0., 0.086, -0.34),
        vec3(0.010, 0.034, 0.012),
        dark,
    );
    m.boxc(
        V_WEAPON,
        vec3(0., 0.105, -0.34),
        vec3(0.004, 0.008, 0.004),
        0x9df6dc,
    );
    // Trigger housing and pistol grip.
    m.boxc(
        V_WEAPON,
        vec3(0., -0.056, 0.040),
        vec3(0.036, 0.042, 0.085),
        tube_d,
    );
    m.shell(
        V_WEAPON,
        vec3(0., -0.066, 0.058),
        vec3(0., -0.152, 0.082),
        vec2(0.021, 0.026),
        &[(0., 1.), (0.5, 1.05), (1., 0.94)],
        10,
        0x252d2a,
    );
    m.boxc(
        V_WEAPON,
        vec3(0., -0.088, 0.020),
        vec3(0.010, 0.030, 0.010),
        dark,
    );
    // Forward vertical grip where the support hand sits.
    m.shell(
        V_WEAPON,
        vec3(0., -0.056, -0.285),
        vec3(0., -0.142, -0.300),
        vec2(0.021, 0.024),
        &[(0., 1.), (0.5, 1.06), (1., 0.92)],
        10,
        0x252d2a,
    );
    // Folded bipod legs along the lower tube.
    for side in [-1., 1.] {
        m.shell(
            V_WEAPON,
            vec3(side * 0.034, -0.050, -0.24),
            vec3(side * 0.030, -0.072, -0.44),
            vec2(0.008, 0.008),
            &[(0., 1.), (0.9, 0.9), (1., 0.7)],
            8,
            steel,
        );
        m.boxc(
            V_WEAPON,
            vec3(side * 0.030, -0.072, -0.445),
            vec3(0.022, 0.016, 0.024),
            dark,
        );
    }
    // Sling loops.
    for z in [0.13, -0.30] {
        m.shell(
            V_WEAPON,
            vec3(0.038, 0.026, z),
            vec3(0.058, 0.026, z),
            vec2(0.006, 0.006),
            &[(0., 1.), (1., 1.)],
            8,
            steel,
        );
    }
}

// Forearm-local metres. The band is fitted around the glove, between
// the shirt cuff and the wrist joint, and follows the same bone throughout.
const FOREARM_LENGTH: f32 = 0.285;
const WATCH_Y: f32 = -(FOREARM_LENGTH - 0.029);
const WRIST_RADIUS: f32 = 0.029;
const BAND_RADIUS: f32 = WRIST_RADIUS + 0.002;
const DIAL_RADIUS: f32 = 0.022;

fn field_watch(m: &mut Model) {
    let band = Vec3::Y * WATCH_Y;
    m.shell(
        V_LFORE,
        band + Vec3::Y * 0.012,
        band - Vec3::Y * 0.012,
        Vec2::splat(BAND_RADIUS),
        &[(0., 0.96), (0.1, 1.), (0.9, 1.), (1., 0.96)],
        20,
        0x1e2529,
    );
    let center = band - Vec3::Z * (BAND_RADIUS + 0.002);
    // Paired strap seams and crown on the outer edge of the case.
    for sign in [-1., 1.] {
        let p = band + Vec3::Y * sign * 0.009;
        m.shell(
            V_LFORE,
            p,
            p + Vec3::Y * 0.0015,
            Vec2::splat(BAND_RADIUS + 0.0004),
            &[(0., 1.), (1., 1.)],
            20,
            0x645740,
        );
    }
    m.shell(
        V_LFORE,
        center + Vec3::X * 0.021,
        center + Vec3::X * 0.026,
        Vec2::splat(0.0035),
        &[(0., 0.72), (0.5, 1.), (1., 0.94)],
        10,
        0xc0ad8e,
    );
    for side in [-1., 1.] {
        m.boxc(
            V_LFORE,
            center + vec3(side * 0.019, 0., 0.0025),
            vec3(0.009, 0.025, 0.008),
            0x42484a,
        );
    }
    for (r, depth, c) in [
        (DIAL_RADIUS, 0., 0x161e23),
        (0.020, 0.002, 0xb39869),
        (0.018, 0.003, 0x0b1c22),
    ] {
        let face = center - Vec3::Z * depth;
        m.shell(
            V_LFORE,
            face + Vec3::Z * 0.004,
            face,
            vec2(r, r),
            &[(0., 0.96), (0.75, 1.), (1., 0.96)],
            24,
            c,
        );
    }
    for j in 0..12 {
        let a = j as f32 * std::f32::consts::TAU / 12.;
        let rot = Quat::from_rotation_z(a);
        m.obox(
            V_LFORE,
            center + rot * vec3(0., 0.015, -0.0036),
            vec3(0.0012, 0.003, 0.0007),
            rot,
            if j % 3 == 0 { 0x86efd2 } else { 0x89938c },
        );
    }
    for (a, l, c) in [(-0.8, 0.009, 0xe3e6dc), (1.2, 0.013, 0x9df6dc)] {
        let rot = Quat::from_rotation_z(a);
        m.obox(
            V_LFORE,
            center + rot * vec3(0., l * 0.5, -0.0044),
            vec3(0.0016, l, 0.0007),
            rot,
            c,
        );
    }
}

#[test]
fn watch_fits_between_left_cuff_and_wrist() {
    let mut watch = Model::new();
    field_watch(&mut watch);
    assert!(!watch.pos.is_empty());
    assert!(watch.bone.iter().all(|&b| b == V_LFORE));
    for v in &watch.pos {
        assert!(v.y > -FOREARM_LENGTH && v.y < -0.228);
        assert!(v.xz().length() >= WRIST_RADIUS - 0.0001);
    }
    for id in 0..GUN_COUNT {
        let model = vm_model(id);
        assert!(model.pos.ends_with(&watch.pos));
        assert!(model.bone.ends_with(&watch.bone));
    }
}

#[cfg(test)]
fn vm_model(id: usize) -> Model {
    vm_model_custom(id, &WeaponCustom::default())
}

// Hardware follows the same moving parts in the portrait, workbench and field.
fn fittings(m: &mut Model, id: usize) {
    let band = |m: &mut Model, b, p: Vec3, axis: Vec3, r, c| {
        m.shell(
            b,
            p,
            p + axis,
            Vec2::splat(r),
            &[(0., 0.87), (0.14, 1.), (0.84, 1.), (1., 0.87)],
            12,
            c,
        );
    };
    let steel = 0x74838a;
    let brass = 0xb68b52;
    if is_firearm(id) {
        let end = muzzle_mount(id);
        let r = match id {
            1 => 0.013,
            SHOTGUN => 0.021,
            _ => 0.018,
        };
        band(
            m,
            V_WEAPON,
            end + Vec3::Z * 0.012,
            -Vec3::Z * 0.016,
            r,
            steel,
        );
        band(
            m,
            V_WEAPON,
            end - Vec3::Z * 0.003,
            -Vec3::Z * 0.002,
            r * 0.76,
            0x101617,
        );
        let (x, bolt) = match id {
            1 => (0.021, V_BOLT),
            2 => (0.025, V_WEAPON),
            SHOTGUN => (0.038, V_WEAPON),
            _ => (0.030, V_WEAPON),
        };
        for sign in [-1., 1.] {
            let y = if id == 1 { 0.045 } else { 0.026 };
            for z in [-0.102, -0.159] {
                let p = vec3(x * sign, y, z);
                band(
                    m,
                    bolt,
                    p - Vec3::X * sign * 0.003,
                    Vec3::X * sign * 0.005,
                    0.0048,
                    steel,
                );
                m.obox(
                    bolt,
                    p + Vec3::X * sign * 0.002,
                    vec3(0.001, 0.0015, 0.006),
                    Quat::from_rotation_x(0.45),
                    0x192629,
                );
            }
            if id != 1 {
                for k in 0..3 {
                    m.obox(
                        bolt,
                        vec3(x * sign, y, -0.125 - k as f32 * 0.007),
                        vec3(0.003, 0.012, 0.003),
                        Quat::from_rotation_x(-0.45),
                        brass,
                    );
                }
            }
        }
        if id == SHOTGUN {
            // Loose shell is a separate hand-carried joint, excluded from portraits.
            band(m, V_FEED, Vec3::Z * 0.03, -Vec3::Z * 0.067, 0.012, 0xb73923);
            band(m, V_FEED, Vec3::Z * 0.032, -Vec3::Z * 0.012, 0.0126, brass);
            band(m, V_FEED, Vec3::Z * 0.033, -Vec3::Z * 0.002, 0.005, steel);
        } else {
            // Copper nose and brass casing visible between the magazine feed lips.
            let p = vec3(0., 0.019, 0.);
            let length = if id == 1 { 0.032 } else { 0.055 };
            band(
                m,
                V_MAG,
                p + Vec3::Z * length * 0.5,
                -Vec3::Z * length,
                0.007,
                brass,
            );
            m.ellipsoid(
                V_MAG,
                p - Vec3::Z * length * 0.5,
                vec3(0.006, 0.006, 0.012),
                9,
                4,
                0xa65734,
            );
        }
    } else if id == SWORD {
        for side in [-1., 1.] {
            let p = vec3(0., 0.006 + side * 0.015, -0.074);
            band(m, V_WEAPON, p, Vec3::Y * side * 0.008, 0.013, brass);
            m.ellipsoid(
                V_WEAPON,
                p + Vec3::Y * side * 0.009,
                vec3(0.009, 0.004, 0.009),
                10,
                5,
                0x31746d,
            );
        }
    } else if id == RPG {
        for z in [-0.082, -0.165, -0.361] {
            band(m, V_WEAPON, Vec3::Z * z, Vec3::Z * 0.009, 0.053, steel);
        }
    }
}

fn vm_model_custom(id: usize, style: &WeaponCustom) -> Model {
    let mut m = Model::new();
    match id {
        SWORD => sword_into(&mut m, style),
        FRAG => frag_into(&mut m),
        MOLOTOV => molotov_into(&mut m),
        RPG => rpg_into(&mut m),
        SHOTGUN => shotgun_into(&mut m),
        _ => gun_into(&mut m, id),
    }
    // Magazine (bone 1) built around its own top-centre origin.
    if id == 0 {
        m.shell(
            V_MAG,
            vec3(0., 0.02, 0.),
            vec3(0., -0.16, 0.025),
            vec2(0.024, 0.038),
            &[(0., 1.), (0.12, 1.04), (0.88, 1.0), (1., 0.94)],
            8,
            0x2d3639,
        );
        m.boxc(
            V_MAG,
            vec3(0., -0.168, 0.027),
            vec3(0.058, 0.018, 0.09),
            0x20282b,
        );
    } else if id == 2 {
        m.boxc(
            V_MAG,
            vec3(0., -0.029, 0.),
            vec3(0.049, 0.108, 0.094),
            0x323838,
        );
        m.boxc(
            V_MAG,
            vec3(0., -0.084, 0.),
            vec3(0.055, 0.012, 0.101),
            0x1d2426,
        );
        for i in -1..=1 {
            m.boxc(
                V_MAG,
                vec3(-0.025, -0.03, i as f32 * 0.025),
                vec3(0.004, 0.078, 0.013),
                0x1e2526,
            );
        }
    } else if id == 1 {
        m.shell(
            V_MAG,
            vec3(0., 0.02, 0.),
            vec3(0., -0.1, 0.02),
            vec2(0.02, 0.03),
            &[(0., 1.), (1., 1.)],
            8,
            0x2d3639,
        );
        m.boxc(
            V_MAG,
            vec3(0., -0.105, 0.02),
            vec3(0.048, 0.016, 0.072),
            0x20282b,
        );
    }
    // Bolt / charging handle (bone 9).
    if id == 0 {
        m.boxc(
            V_BOLT,
            vec3(0.036, 0.045, 0.0),
            vec3(0.032, 0.02, 0.028),
            0x59666b,
        );
        m.boxc(
            V_BOLT,
            vec3(0.05, 0.045, 0.0),
            vec3(0.014, 0.03, 0.03),
            0x242c2e,
        );
    } else if id == 2 {
        m.shell(
            V_BOLT,
            vec3(0., 0.04, 0.085),
            vec3(0., 0.04, 0.114),
            vec2(0.022, 0.022),
            &[(0., 1.), (0.8, 1.), (1., 0.8)],
            12,
            0x748185,
        );
        m.shell(
            V_BOLT,
            vec3(0.01, 0.04, 0.07),
            vec3(0.077, 0.011, 0.088),
            vec2(0.009, 0.009),
            &[(0., 1.3), (0.35, 1.), (1., 0.87)],
            8,
            0x78838a,
        );
        m.ellipsoid(
            V_BOLT,
            vec3(0.077, 0.011, 0.088),
            vec3(0.018, 0.018, 0.019),
            10,
            6,
            0x242c2e,
        );
    }
    // Injector (bone 8).
    m.shell(
        V_INJ,
        vec3(0., 0., 0.),
        vec3(0., 0.15, 0.),
        vec2(0.024, 0.024),
        &[(0., 0.8), (0.12, 1.), (0.85, 1.), (1., 0.9)],
        10,
        0x3d5f6b,
    );
    m.shell(
        V_INJ,
        vec3(0., 0.15, 0.),
        vec3(0., 0.2, 0.),
        vec2(0.02, 0.02),
        &[(0., 1.), (1., 0.9)],
        10,
        0xff9d60,
    );
    m.shell(
        V_INJ,
        vec3(0., 0.2, 0.),
        vec3(0., 0.235, 0.),
        vec2(0.006, 0.006),
        &[(0., 1.), (1., 0.4)],
        6,
        0xcfd6d2,
    );
    fittings(&mut m, id);
    apply_attachments(&mut m, id, style);
    // Sleeves: upper arms along -Y from shoulder, forearms along -Y from elbow.
    for (arm, fore) in [(V_LARM, V_LFORE), (V_RARM, V_RFORE)] {
        m.shell(
            arm,
            vec3(0., 0.02, 0.),
            vec3(0., -0.3, 0.),
            vec2(0.082, 0.082),
            &[(0., 0.92), (0.2, 1.), (0.85, 0.86), (1., 0.8)],
            10,
            SLEEVE,
        );
        m.shell(
            fore,
            vec3(0., 0.02, 0.),
            vec3(0., -0.214, 0.),
            vec2(0.062, 0.059),
            &[
                (0., 0.94),
                (0.12, 1.04),
                (0.18, 0.94),
                (0.25, 1.01),
                (0.35, 0.92),
                (0.48, 0.95),
                (0.59, 0.84),
                (0.66, 0.89),
                (0.8, 0.79),
                (0.94, 0.78),
                (1., 0.7),
            ],
            14,
            SLEEVE,
        );
        // A rolled edge and inset linen cuff hide the sleeve cap at high flexion.
        m.shell(
            fore,
            -Vec3::Y * 0.202,
            -Vec3::Y * 0.219,
            vec2(0.045, 0.043),
            &[(0., 1.), (0.40, 1.04), (0.8, 1.03), (1., 0.91)],
            18,
            0x202d40,
        );
        m.shell(
            fore,
            -Vec3::Y * 0.211,
            -Vec3::Y * 0.233,
            vec2(0.041, 0.040),
            &[
                (0., 1.),
                (0.79, 0.95),
                (0.86, 0.99),
                (0.95, 0.99),
                (1., 0.69),
            ],
            18,
            CUFF,
        );
        m.shell(
            fore,
            -Vec3::Y * 0.224,
            -Vec3::Y * (FOREARM_LENGTH + 0.014),
            Vec2::splat(WRIST_RADIUS),
            &[
                (0., 1.12),
                (0.12, 1.1),
                (0.25, 1.),
                (0.68, 1.),
                (0.80, 0.96),
                (0.94, 0.69),
                (1., 0.02),
            ],
            20,
            0x422f26,
        );
        if fore == V_RFORE {
            m.shell(
                fore,
                -Vec3::Y * 0.235,
                -Vec3::Y * 0.261,
                vec2(0.031, 0.031),
                &[(0., 0.92), (0.08, 1.), (0.88, 1.), (1., 0.91)],
                18,
                0x30221d,
            );
            for y in [0.239, 0.256] {
                m.shell(
                    fore,
                    -Vec3::Y * y,
                    -Vec3::Y * (y + 0.001),
                    Vec2::splat(0.0315),
                    &[(0., 1.), (1., 1.)],
                    18,
                    0x89684d,
                );
            }
        }
    }
    field_watch(&mut m);
    m
}

// The top two thirds hold the original steel and polymer finishes. The
// lower strip contains painted metal and woven fabric from Poly Haven.
fn weapon_uv(m: &Model, i: usize, id: usize) -> Vec2 {
    let p = m.pos[i];
    let c = m.col[i];
    if (m.bone[i] == V_WEAPON || (m.bone[i] == V_MAG && id == RPG)) && is_throwable(id) {
        let cloth = (id == MOLOTOV && [0xcabf9f, 0x8b7b5c, 0xd0c7ad].iter().any(|&v| c == ink(v)))
            || (id == RPG && c == ink(0x89795e));
        let paint = matches!(id, FRAG | RPG) && c.g > c.r && c.r > c.b && c.g > 0.24;
        if cloth || paint {
            let layer = if cloth { 0.5 } else { 0. };
            let u = if id == RPG {
                0.35 - p.z + p.x * 0.9
            } else {
                0.5 + p.x * 7. + p.z * 2.
            };
            let v = if id == RPG {
                0.5 + p.y * 5. + p.x * 2.
            } else {
                0.35 + p.y * 3.4 + p.z * 1.35
            };
            return vec2(
                layer + 0.5 * u.clamp(0.025, 0.975),
                (2. + v.clamp(0.03, 0.97)) / 3.,
            );
        }
    }
    standard_uv(m, i) * vec2(1., 2. / 3.)
}

fn standard_uv(m: &Model, i: usize) -> Vec2 {
    if matches!(m.bone[i], V_LFORE | V_RFORE | V_LARM | V_RARM) && m.col[i].g < 0.82 {
        let p = m.pos[i];
        return vec2(0.25 + 1.25 * (p.x + p.z), 0.23 - 1.95 * p.y + 0.52 * p.z)
            .clamp(vec2(0.02, 0.02), vec2(0.48, 0.98));
    }
    if !matches!(m.bone[i], V_WEAPON | V_MAG | V_BOLT) || m.col[i].g > 0.84 {
        return vec2(0.003, 0.006);
    }
    let p = m.pos[i];
    let layer = if m.col[i].g >= 0.26 { 1. } else { 0. };
    let u = (0.45 - p.z * 0.61 + p.x * 1.65).clamp(0.025, 0.985);
    let v = (0.48 + p.y * 1.9 - p.x * 1.5).clamp(0.025, 0.985);
    vec2((layer + u) * 0.5, v)
}

// In-flight objects share the viewmodel texture and are built once. The
// third mesh is the projectile itself, not the launcher carried by the player.
fn airborne_mesh(kind: u8, atlas: Texture2D) -> Mesh {
    let mut m = Model::new();
    let id = match kind {
        SHELL_FRAG => {
            frag_into(&mut m);
            FRAG
        }
        SHELL_MOLOTOV => {
            molotov_into(&mut m);
            MOLOTOV
        }
        _ => {
            rocket(&mut m, V_WEAPON);
            RPG
        }
    };
    let uv: Vec<_> = (0..m.pos.len()).map(|i| weapon_uv(&m, i, id)).collect();
    m.skinned_mesh(&uv, atlas)
}

pub fn airborne(shells: &[Shell]) {
    if shells.is_empty() {
        return;
    }
    VM.with(|cache| {
        let cache = cache.borrow();
        for shell in shells {
            let rotation = shell.rotation();
            // The camera ray owns collision. Ease from the launcher to that
            // ray over the first metres so the rocket cannot fill the lens.
            let mut center = shell.p;
            if shell.kind == SHELL_RPG {
                let flown = (ROCKET_LIFETIME - shell.fuse) * ROCKET_SPEED;
                center += shell.orientation
                    * vec3(0.133, -0.19, -(1.05 - flown).max(0.))
                    * (1. - smooth01(flown / 3.));
            }
            transformed(Mat4::from_rotation_translation(rotation, center), || {
                draw_mesh(&cache.airborne[shell.kind as usize])
            });
        }
    });
}

// Reuse the first-person model's weapon surfaces in the operator portrait.
// Cache just the selected equipment, with all arm geometry excluded.
fn is_skin_surface(model: &Model, i: usize) -> bool {
    matches!(model.bone[i], V_WEAPON | V_MAG | V_BOLT) && model.col[i].g <= 0.84
}

/// Approximate the shader finish/pattern on vertex colours for meshes that
/// are drawn on the default material (portrait and armory preview).
fn bake_cpu_skin(model: &Model, style: &WeaponCustom) -> Model {
    let mut out = model.clone();
    if style.is_default() {
        return out;
    }
    for i in 0..out.pos.len() {
        if is_skin_surface(&out, i) {
            out.col[i] = customization::cpu_skin(out.col[i], style, out.pos[i]);
        }
    }
    out
}

fn display_mesh(model: &Model, id: usize, style: &WeaponCustom) -> Mesh {
    let mut mesh = Mesh {
        vertices: vec![],
        indices: vec![],
        texture: None,
    };
    let mut ids = vec![u16::MAX; model.pos.len()];
    let mount = magazine_origin(id);
    for (i, &bone) in model.bone.iter().enumerate() {
        if !matches!(bone, V_WEAPON | V_MAG | V_BOLT) {
            continue;
        }
        let offset = if bone == V_MAG { mount } else { Vec3::ZERO };
        let key = vec3(-0.2, 0.76, 0.62);
        let gain = if bone == V_BOLT && id == MOLOTOV {
            1.
        } else {
            0.86 + model.nrm[i].dot(key).max(0.) * 0.68
        };
        let base = if is_skin_surface(model, i) {
            customization::cpu_skin(model.col[i], style, model.pos[i])
        } else {
            model.col[i]
        };
        let color = Color::new(
            (base.r * gain).min(1.),
            (base.g * gain).min(1.),
            (base.b * gain).min(1.),
            1.,
        );
        ids[i] = mesh.vertices.len() as u16;
        mesh.vertices.push(Vertex::new2(
            model.pos[i] + offset,
            weapon_uv(model, i, id),
            color,
        ));
    }
    for tri in model.idx.as_chunks::<3>().0 {
        if ids[tri[0] as usize] != u16::MAX {
            mesh.indices.extend(tri.map(|i| ids[i as usize]));
        }
    }
    mesh
}
pub fn display_weapon(id: usize, style: &WeaponCustom) {
    VM.with(|cache| {
        let mut cache = cache.borrow_mut();
        cache.sync(id, style);
        let code = style.code();
        if cache
            .display
            .as_ref()
            .is_none_or(|(gun, c, _)| *gun != id || *c != code)
        {
            let actual = if cache.shader.is_some() {
                *style
            } else {
                WeaponCustom::default()
            };
            let mut mesh = display_mesh(&cache.models[id], id, &actual);
            mesh.texture = Some(cache.atlas.clone());
            cache.display = Some((id, code, mesh));
        }
        draw_mesh(&cache.display.as_ref().unwrap().2);
    });
}

fn magazine_origin(id: usize) -> Vec3 {
    match id {
        RPG => vec3(0., 0., -0.569),
        1 => vec3(0., -0.025, 0.036),
        _ => vec3(0., -0.04, -0.16),
    }
}
fn framing(model: &Model, id: usize) -> (Vec3, f32) {
    let mount = magazine_origin(id);
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = Vec3::splat(f32::NEG_INFINITY);
    for (i, &bone) in model.bone.iter().enumerate() {
        if matches!(bone, V_WEAPON | V_MAG | V_BOLT) {
            let p = model.pos[i] + if bone == V_MAG { mount } else { Vec3::ZERO };
            min = min.min(p);
            max = max.max(p);
        }
    }
    if !min.is_finite() {
        return (Vec3::ZERO, 1.);
    }
    let center = (min + max) * 0.5;
    let extent = (max - min).max_element().max(0.2);
    (center, 1.65 / extent)
}

struct PreviewMesh {
    gun: usize,
    code: u64,
    mesh: Mesh,
}

/// A normalized, lit copy of the weapon's cosmetic surfaces for the armory
/// turntable. Both the mesh and the glass lens tints use the CPU skin, so the
/// preview shows finishes and patterns even without the custom shader.
fn preview_mesh(model: &Model, id: usize, style: &WeaponCustom, atlas: Option<Texture2D>) -> Mesh {
    let mut mesh = Mesh {
        vertices: vec![],
        indices: vec![],
        texture: atlas,
    };
    let mount = magazine_origin(id);
    let (center, scale) = framing(model, id);
    let key = vec3(-0.42, 0.78, 0.58).normalize();
    let rim = vec3(0.52, 0.78, 0.96).normalize();
    let mut ids = vec![u16::MAX; model.pos.len()];
    for (i, &bone) in model.bone.iter().enumerate() {
        if !matches!(bone, V_WEAPON | V_MAG | V_BOLT) {
            continue;
        }
        let offset = if bone == V_MAG { mount } else { Vec3::ZERO };
        let base = if is_skin_surface(model, i) {
            customization::cpu_skin(model.col[i], style, model.pos[i])
        } else {
            model.col[i]
        };
        let n = model.nrm[i];
        let gain = 0.58 + n.dot(key).max(0.) * 0.66 + n.dot(rim).max(0.).powi(3) * 0.28;
        let color = Color::new(
            (base.r * gain).min(1.),
            (base.g * gain).min(1.),
            (base.b * gain).min(1.),
            1.,
        );
        ids[i] = mesh.vertices.len() as u16;
        mesh.vertices.push(Vertex::new2(
            (model.pos[i] + offset - center) * scale,
            weapon_uv(model, i, id),
            color,
        ));
    }
    for tri in model.idx.as_chunks::<3>().0 {
        if ids[tri[0] as usize] != u16::MAX {
            mesh.indices.extend(tri.map(|i| ids[i as usize]));
        }
    }
    mesh
}

/// Draw the selected weapon centred at the origin in armory view space.
/// The armory camera orbits around the world origin.
pub fn armory_preview(
    id: usize,
    style: &WeaponCustom,
    yaw: f32,
    pitch: f32,
    zoom: f32,
    frame: &crate::rig::View,
) {
    VM.with(|cell| {
        let mut cache = cell.borrow_mut();
        cache.sync(id, style);
        let m = Mat4::from_translation(vec3(0., 0.03, 0.))
            * Mat4::from_scale(Vec3::splat(zoom))
            * Mat4::from_rotation_y(yaw)
            * Mat4::from_rotation_x(pitch);
        if let (Some(program), Some(rig)) = (&cache.shader, &cache.rigs[id]) {
            let (center, scale) = cache.bounds[id];
            let root = m * Mat4::from_scale(Vec3::splat(scale)) * Mat4::from_translation(-center);
            let mut bones = [Mat4::from_translation(Vec3::Y * 90.); VBONES];
            bones[V_WEAPON as usize] = root;
            bones[V_MAG as usize] = root * Mat4::from_translation(magazine_origin(id));
            bones[V_BOLT as usize] = root;
            crate::weapon_shader::draw(
                program,
                rig,
                bones,
                frame,
                vec3(-0.42, 0.78, 0.58).normalize().extend(0.),
                customization::SkinUniforms::from_custom(style),
                false,
            );
            return;
        }
        let code = style.code();
        if cache
            .preview
            .as_ref()
            .is_none_or(|p| p.gun != id || p.code != code)
        {
            let atlas = cache.skins[id].mesh.texture.clone();
            let mesh = preview_mesh(&cache.models[id], id, &WeaponCustom::default(), atlas);
            cache.preview = Some(PreviewMesh {
                gun: id,
                code,
                mesh,
            });
        }
        let preview = cache.preview.as_ref().unwrap();
        transformed(m, || draw_mesh(&preview.mesh));
    });
}

#[derive(Clone, Copy)]
struct Carry {
    gun: usize,
    style: WeaponCustom,
    bones: [Mat4; VBONES],
    grips: [Grip; 2],
}
const DRAW_TIME: f32 = 0.18;

impl Carry {
    fn lower(self, remaining: f32) -> Self {
        let k = smooth01((0.26 - remaining) / (0.26 - DRAW_TIME));
        let dip = Mat4::from_translation(vec3(0.07, -0.44, -0.015) * k)
            * Mat4::from_rotation_x(-0.77 * k);
        Self {
            bones: self.bones.map(|m| dip * m),
            ..self
        }
    }
}

struct VmCache {
    held: Option<Carry>,
    hands: crate::hands::Renderer,
    display: Option<(usize, u64, Mesh)>,
    airborne: [Mesh; 3],
    models: [Model; GUN_COUNT],
    skins: [Skin; GUN_COUNT],
    custom: [WeaponCustom; GUN_COUNT],
    shader: Option<crate::rig::Program>,
    rigs: [Option<crate::rig::Rig>; GUN_COUNT],
    bounds: [(Vec3, f32); GUN_COUNT],
    preview: Option<PreviewMesh>,
    atlas: Texture2D,
}
impl VmCache {
    /// Rebuild only the weapon whose cosmetic configuration changed.
    fn sync(&mut self, id: usize, style: &WeaponCustom) {
        let mut normalized = *style;
        normalized.normalize();
        if self.models[id].pos.is_empty() || self.custom[id] != normalized {
            let old = self.custom[id];
            self.custom[id] = normalized;
            // Paint and polish are uniforms on the GPU. Only fittings need geometry.
            if self.shader.is_none()
                || self.rigs[id].is_none()
                || (WeaponCustom {
                    finish: normalized.finish,
                    pattern: normalized.pattern,
                    accent: normalized.accent,
                    sheen: normalized.sheen,
                    ..old
                })
                .code()
                    != normalized.code()
            {
                self.rebuild(id);
            }
        }
    }
    fn rebuild(&mut self, id: usize) {
        let style = &self.custom[id];
        let model = vm_model_custom(id, style);
        self.bounds[id] = framing(&model, id);
        let uv: Vec<_> = (0..model.pos.len())
            .map(|i| weapon_uv(&model, i, id))
            .collect();
        // The shader skins the GPU mesh from raw colours; the fallback
        // material needs the finish/pattern baked into its vertex colours.
        let mesh = model.skinned_mesh(&uv, self.atlas.clone());
        if let Some(program) = &self.shader {
            self.rigs[id] = Some(program.upload(&mesh));
            self.models[id] = model;
        } else {
            self.skins[id] = Skin { mesh, spec: 0.34 };
            self.models[id] = bake_cpu_skin(&model, style);
        }
        if self.display.as_ref().is_some_and(|(gun, _, _)| *gun == id) {
            self.display = None;
        }
        if self.preview.as_ref().is_some_and(|p| p.gun == id) {
            self.preview = None;
        }
    }
}
thread_local! {
    static VM: std::cell::RefCell<VmCache> = {
        let atlas=Texture2D::from_file_with_format(include_bytes!("../assets/armory.png"),Some(ImageFormat::Png));
        atlas.set_filter(FilterMode::Linear);
        let mut shader = crate::weapon_shader::material(VBONES);
        // Both passes must share the same depth convention on old drivers.
        let hands=crate::hands::Renderer::new(shader.is_some());
        if !hands.on_gpu(){shader=None;}
        let custom = [WeaponCustom::default(); GUN_COUNT];
        let models = std::array::from_fn(|_| Model::new());
        let skins=std::array::from_fn(|_| Skin{mesh:Mesh{vertices:vec![],indices:vec![],texture:None},spec:0.34});
        let airborne=std::array::from_fn(|i|airborne_mesh(i as u8,atlas.clone()));
        std::cell::RefCell::new(VmCache {hands,held:None,bounds:[(Vec3::ZERO,1.);GUN_COUNT],rigs:std::array::from_fn(|_|None), display:None, models, skins, custom, airborne, shader, preview:None, atlas })
    };
}

// Settle the sight onto the bore as the aim animation finishes.
fn sight_alignment(amount: f32) -> f32 {
    let t = amount.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// Key poses in camera space. The tip crosses the reticle on the same
// simulation tick as the hit test, then returns to the current moving grip.
// Diagonal sweeps rise through the centre from either flank; the overhead
// chop lifts the blade high first and drives it down through the guard.
fn sword_swing(rest: Vec3, grip: Quat, side: f32, overhead: bool, elapsed: f32) -> (Vec3, Quat) {
    let pose = |pitch, yaw, roll| {
        Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch) * Quat::from_rotation_z(roll)
    };
    let idle = (rest, grip);
    let (ready, touch, follow) = if overhead {
        let cut = pose(-0.080, 0.093 + 0.02 * side, -0.08 * side);
        (
            (
                vec3(0.043 * side + 0.124, 0.094, -0.427),
                pose(1.16, 0.13 * side, -0.02 + 0.20 * side),
            ),
            (vec3(0.02 * side, -0.136, -1.382) - cut * SWORD_TIP, cut),
            (
                vec3(-0.052 * side + 0.097, -0.196, -0.503),
                pose(-0.48, 0.22 - 0.14 * side, -0.13 - 0.16 * side),
            ),
        )
    } else {
        let cut = pose(0.112, 0.033 * side + 0.100, -0.40 * side);
        (
            (
                vec3(0.158 * side + 0.109, -0.042 + side * 0.031, -0.437),
                pose(0.65, -0.61 * side, 0.16 * side),
            ),
            (vec3(0., 0., -1.385) - cut * SWORD_TIP, cut),
            (
                vec3(-0.196 * side + 0.081, -0.174 - 0.032 * side, -0.465),
                pose(-0.18 - 0.14 * side, 1.10 * side, -0.11 - side * 0.62),
            ),
        )
    };
    let wind = 0.072;
    let through = 0.258;
    if elapsed < wind || elapsed >= through {
        let (a, b, t) = if elapsed < wind {
            (idle, ready, elapsed / wind)
        } else {
            (
                follow,
                idle,
                (elapsed - through) / (SWING_DURATION - through),
            )
        };
        let t = smooth01(t.clamp(0., 1.));
        let arc = if elapsed < wind {
            vec3(0.018, 0.014, 0.021)
        } else {
            vec3(0.051, -0.045, 0.053)
        } * (4. * t * (1. - t));
        let lag = if elapsed >= through {
            0.12 * t * (1. - t)
        } else {
            0.
        };
        return (a.0.lerp(b.0, t) + arc, a.1.slerp(b.1, t - lag));
    }
    // A shared tangent through contact keeps the wrist moving continuously.
    let tangent = (follow.0 - ready.0) * 1.45 / (through - wind);
    let (a, b, dt, t, first) = if elapsed < CONTACT_TIME {
        (ready, touch, CONTACT_TIME - wind, elapsed - wind, true)
    } else {
        (
            touch,
            follow,
            through - CONTACT_TIME,
            elapsed - CONTACT_TIME,
            false,
        )
    };
    let u = t / dt;
    let k = if first {
        u * u * (u - 1.)
    } else {
        u * (1. - u) * (1. - u)
    };
    let pos = a.0.lerp(b.0, smooth01(u)) + tangent * dt * k;
    // Ease in and out at the extremes, matching forward angular speed
    // across contact instead of pausing at the centre of the screen.
    let angle = if first {
        smooth01(u) + 1.22 * u * u * (u - 1.)
    } else {
        smooth01(u) + 1.34 * u * (1. - u) * (1. - u)
    };
    (pos, a.1.slerp(b.1, angle))
}

#[test]
fn idle_sword_stays_clear_of_the_reticle_and_equipment_panel() {
    let mut g = Game::new(0, 0);
    g.gun = SWORD;
    let project = |p: Vec3| {
        let k = 360. / (35f32.to_radians().tan() * -p.z);
        vec2(640. + p.x * k, 360. - p.y * k)
    };
    for frame in 0..60 {
        let m = vm_pose(&g, frame as f32 * 0.15, Mat4::IDENTITY)[V_WEAPON as usize];
        let guard = project(m.transform_point3(vec3(0., 0.006, -0.074)));
        let tip = project(m.transform_point3(SWORD_TIP));
        let pommel = project(m.transform_point3(vec3(0., 0.004, 0.153)));
        assert!(guard.x > 900. && (320.0..420.).contains(&guard.y));
        assert!(tip.x > guard.x && tip.y < 0.);
        assert!(pommel.x < 944. && pommel.y < 700.);
    }
}

#[test]
fn sword_crosses_center_and_returns_to_grip() {
    for side in [-1., 1.] {
        let rest = vec3(0.18, -0.165, -0.43);
        let grip = Quat::from_rotation_x(0.4);
        let (p, r) = sword_swing(rest, grip, side, false, CONTACT_TIME);
        let tip = p + r * SWORD_TIP;
        assert!(tip.truncate().length() < 0.02 && tip.z < -0.75);
        let (p, r) = sword_swing(rest, grip, side, false, SWING_DURATION);
        assert!(p.distance(rest) < 0.0001 && r.dot(grip).abs() > 0.999);
    }
}

#[test]
fn overhead_chop_clears_high_lands_low_and_returns_to_grip() {
    for side in [-1., 1.] {
        let rest = vec3(0.18, -0.165, -0.43);
        let grip = Quat::from_rotation_x(0.4);
        // Mid wind-up the blade is already climbing above the reticle.
        let (p, r) = sword_swing(rest, grip, side, true, 0.055);
        let tip = p + r * SWORD_TIP;
        assert!(tip.y > 0.10, "wind-up lifts the tip clear of the centre");
        // Contact lands slightly low so the strike reads as a downward cut.
        let (p, r) = sword_swing(rest, grip, side, true, CONTACT_TIME);
        let tip = p + r * SWORD_TIP;
        assert!(tip.truncate().length() < 0.16 && tip.z < -0.75);
        assert!(tip.y < -0.05);
        // The recovery still settles exactly on the moving grip.
        let (p, r) = sword_swing(rest, grip, side, true, SWING_DURATION);
        assert!(p.distance(rest) < 0.0001 && r.dot(grip).abs() > 0.999);
    }
}

/// Shared camera-space pose at the exact instant the fingers open.
pub fn release_pose(id: usize) -> (Vec3, Quat) {
    if id == RPG {
        return (Vec3::ZERO, Quat::IDENTITY);
    }
    if id == MOLOTOV {
        (
            vec3(0.115, -0.027, -0.585),
            Quat::from_rotation_x(-0.44) * Quat::from_rotation_z(-0.17),
        )
    } else {
        (
            vec3(0.085, 0.039, -0.608),
            Quat::from_rotation_x(-0.69) * Quat::from_rotation_z(-0.32),
        )
    }
}
type Pose = (Vec3, Quat);
fn mix_pose(a: Pose, b: Pose, t: f32) -> Pose {
    (a.0.lerp(b.0, t), a.1.slerp(b.1, t))
}
fn throw_pose(rest: Pose, id: usize, t: f32) -> Pose {
    let bottle = id == MOLOTOV;
    let back = (
        vec3(0.273, if bottle { -0.049 } else { 0.038 }, -0.325),
        Quat::from_rotation_x(if bottle { 0.33 } else { 0.73 }) * Quat::from_rotation_z(0.14),
    );
    let release = release_pose(id);
    let reach = (
        vec3(0.015, -0.052, -0.646),
        Quat::from_rotation_x(-1.06) * Quat::from_rotation_z(-0.51),
    );
    let low = (vec3(0.204, -0.485, -0.31), Quat::from_rotation_x(-0.42));
    if t < 0.121 {
        mix_pose(rest, back, smooth01(t / 0.121))
    } else if t < RELEASE_TIME {
        mix_pose(
            back,
            release,
            ((t - 0.121) / (RELEASE_TIME - 0.121)).powi(2),
        )
    } else if t < 0.285 {
        mix_pose(
            release,
            reach,
            1. - ((0.285 - t) / (0.285 - RELEASE_TIME)).powi(2),
        )
    } else if t < 0.475 {
        mix_pose(reach, low, smooth01((t - 0.285) / 0.19))
    } else {
        mix_pose(low, rest, smooth01((t - 0.475) / (THROW_DURATION - 0.475)))
    }
}

pub fn viewmodel(
    g: &Game,
    time: f32,
    frame: &crate::rig::View,
    cam_dir: Vec3,
    cam_up: Vec3,
    lighting: &Lighting,
    style: &WeaponCustom,
) {
    let cam_pos = frame.eye;
    let right = cam_dir.cross(cam_up).normalize();
    let up = right.cross(cam_dir).normalize();
    let cam = Mat4::from_cols(
        right.extend(0.),
        up.extend(0.),
        (-cam_dir).extend(0.),
        cam_pos.extend(1.),
    );
    let (mut bones, grips) = view_pose(g, time, style.rail == 1);
    if matches!(g.gun, 0 | 1 | SHOTGUN) && style.optic != 0 {
        let scale = if g.gun == 1 {
            0.82
        } else if g.gun == SHOTGUN && style.optic == 2 {
            0.92
        } else {
            1.
        };
        let lens = optic_mount(g.gun).y + scale * if style.optic == 1 { 0.030 } else { 0.050 };
        let offset = Vec3::Y * ((VM_SIGHT_Y[g.gun] - lens) * sight_alignment(g.aim));
        for bone in &mut bones {
            bone.w_axis += offset.extend(0.);
        }
    }
    if g.gun == SWORD && g.melee_t > 0. {
        sword_trail(g, cam);
    }
    let key = (-cam_dir * 0.7 + cam_up * 0.55 - right * 0.35).normalize();
    let light = key.extend((g.flash / 0.065).clamp(0., 1.));
    // Lower the last visible rig in camera space before raising the next
    // one. The simulation still switches immediately and owns the cooldown.
    VM.with(|cell| {
        let mut cache = cell.borrow_mut();
        let incoming = Carry {
            gun: g.gun,
            style: *style,
            bones,
            grips,
        };
        let carry = match cache.held {
            Some(old) if g.switch_t > DRAW_TIME && old.gun != g.gun => old.lower(g.switch_t),
            _ => {
                cache.held = Some(incoming);
                incoming
            }
        };
        let id = carry.gun;
        let bones = carry.bones.map(|m| cam * m);
        cache.sync(id, &carry.style);
        let cache = &mut *cache;
        if let (Some(mat), Some(rig)) = (&cache.shader, &cache.rigs[id]) {
            let uniforms = crate::customization::SkinUniforms::from_custom(&carry.style);
            crate::weapon_shader::draw(mat, rig, bones, frame, light, uniforms, true);
        } else {
            let skin = &mut cache.skins[id];
            let mut vl = lighting.clone();
            vl.key_dir = key;
            vl.key_color = Color::new(0.86, 0.82, 0.76, 1.);
            vl.sky = Color::new(0.32, 0.35, 0.4, 1.);
            vl.ground = Color::new(0.16, 0.18, 0.2, 1.);
            vl.lights.clear();
            vl.fog_density = 0.;
            skin.pose(&cache.models[id], &bones, &vl, cam_pos);
            skin.draw();
        }
        cache.hands.draw(
            frame,
            [bones[V_LHAND as usize], bones[V_RHAND as usize]],
            carry.grips,
            light,
        );
    });
}

#[cfg(test)]
fn vm_pose(g: &Game, time: f32, cam: Mat4) -> [Mat4; VBONES] {
    view_pose(g, time, false).0.map(|m| cam * m)
}

fn view_pose(g: &Game, time: f32, foregrip: bool) -> ([Mat4; VBONES], [Grip; 2]) {
    let aim = sight_alignment(g.aim);
    let rec = (g.recoil / 0.11).clamp(0., 1.);
    let total = GUNS[g.gun].4;
    let reload_t = if g.loading > 0. && total > 0. {
        (1. - g.loading / total).clamp(0., 1.)
    } else {
        -1.
    };
    let heal_t = if g.healing > 0. {
        (1. - g.healing / 1.2).clamp(0., 1.)
    } else {
        -1.
    };
    let switch = smooth01(g.switch_t / DRAW_TIME);
    let sprint = g.sprint_f * (1. - aim);
    let crouch = g.crouch_f * (1. - aim);
    let slide = g.slide_f;
    let land = g.land;
    let hurt_k = (g.hurt / 0.34).clamp(0., 1.);
    let air = if g.grounded {
        0.
    } else {
        (-g.vy * 0.009).clamp(-0.035, 0.04)
    };
    let sword = g.gun == SWORD;
    let throwable = matches!(g.gun, FRAG | MOLOTOV);
    let shotgun = g.gun == SHOTGUN;
    let sight_y = VM_SIGHT_Y[g.gun];
    let hip = carry_origin(g.gun);
    let mut pos = hip;
    let mut rot;
    if sword {
        let yield_back = smooth01(g.parry / 0.24);
        let ready = Quat::from_rotation_z(-0.245)
            * Quat::from_rotation_x(1.19)
            * Quat::from_rotation_z(0.12);
        let guard = Quat::from_rotation_z(1.08 - 0.18 * yield_back)
            * Quat::from_rotation_x(1.12 - 0.14 * yield_back)
            * Quat::from_rotation_z(0.22);
        pos = hip.lerp(vec3(0.165, -0.096, -0.49 + 0.054 * yield_back), aim);
        rot = ready.slerp(guard, aim);
    } else if throwable {
        let bottle = g.gun == MOLOTOV;
        rot = Quat::from_rotation_y(if bottle { -0.30 } else { -0.19 })
            * Quat::from_rotation_z(if bottle { -0.09 } else { 0.16 });
    } else {
        pos = hip.lerp(vec3(0., -sight_y, VM_ADS_Z), aim);
        let yaw = if g.gun == 1 { 0.22 } else { 0.16 };
        rot = Quat::from_rotation_y(yaw * (1. - aim)) * Quat::from_rotation_z(-0.058 * (1. - aim));
    }
    // Breathing
    pos += vec3((time * 0.8).sin() * 0.004, (time * 1.5).sin() * 0.005, 0.) * (1. - aim);
    let weight = [0.72, 1.12, 0.58, 1.14, 1.05, 0.75, 0.46, 0.70][g.gun];
    let ease = weight * (1. - aim);
    rot *= Quat::from_rotation_x((time * 1.53 - 0.47).sin() * 0.013 * ease)
        * Quat::from_rotation_z((time * 0.83).sin() * 0.018 * ease);
    // Walk bob
    let phase = g.walk;
    let bob_amp = (1. - aim) * (0.55 + 0.45 * sprint) * smooth01(g.vel.length() / 2.8);
    pos.x += phase.sin() * 0.011 * bob_amp;
    pos.y += (phase * 2.).sin() * 0.007 * bob_amp;
    rot *= Quat::from_rotation_z(phase.sin() * 0.02 * bob_amp);
    rot *= Quat::from_rotation_x((phase * 2.).cos() * 0.012 * bob_amp);
    // Look sway, damped while braced on the sights.
    let sway_k = 1. - aim * 0.88;
    pos.x += g.sway_x.value * sway_k;
    pos.y += g.sway_y.value * sway_k;
    rot = rot
        * Quat::from_rotation_y(g.sway_x.value * 1.7 * sway_k)
        * Quat::from_rotation_x(-g.sway_y.value * 1.7 * sway_k);
    // The grip leads the tip by a fraction of a step. Running tucks
    // the blade to the right while long guns come across the chest.
    let stride = (phase - 0.52).sin() * bob_amp;
    pos.z += stride * 0.017 * weight;
    rot *= Quat::from_rotation_y(stride * 0.048 * weight);
    if sword {
        pos += vec3(
            0.018 + phase.sin() * 0.030,
            -0.063 + (phase * 2.).sin() * 0.013,
            -0.019,
        ) * sprint;
        rot = rot.slerp(
            Quat::from_rotation_z(-0.46 + stride * 0.08)
                * Quat::from_rotation_x(0.75 + stride * 0.13)
                * Quat::from_rotation_z(-0.12),
            sprint,
        );
    } else {
        let short = throwable || g.gun == 1;
        let cross = if short { 0.17 } else { 0.46 };
        pos += vec3(if short { 0.013 } else { -0.052 }, -0.059, 0.015) * sprint;
        rot = rot
            * Quat::from_rotation_y(cross * sprint)
            * Quat::from_rotation_x(-0.21 * sprint)
            * Quat::from_rotation_z(0.28 * sprint);
    }
    // Crouch / slide
    pos.y -= crouch * 0.012;
    rot *= Quat::from_rotation_z(slide * -0.26 + crouch * 0.04);
    rot *= Quat::from_rotation_x(slide * -0.12);
    // Air / landing
    pos.y += air - land * 0.05;
    rot *= Quat::from_rotation_x(land * 0.09);
    // Recoil
    let rec_k = [0.72, 1.17, 1.22, 0.0, 0.22, 0.16, 1.19, 1.35][g.gun];
    let rec = rec * rec * (2. - rec);
    pos.z += rec * rec_k * (0.05 + g.gun.min(2) as f32 * 0.02);
    pos.y += rec * rec_k * 0.01;
    rot = rot
        * Quat::from_rotation_x(rec * rec_k * 0.075)
        * Quat::from_rotation_z(rec * rec_k * 0.03 * (time * 47.).sin());
    // Flinch
    pos.y -= hurt_k * 0.03;
    rot = rot * Quat::from_rotation_z(hurt_k * 0.14) * Quat::from_rotation_x(hurt_k * 0.06);
    let settle = (switch * std::f32::consts::PI).sin();
    if sword {
        pos += vec3(0.125, -0.38, 0.03) * switch + vec3(-0.017, 0.030, 0.) * settle;
        rot = Quat::from_rotation_z(-0.71 * switch)
            * rot
            * Quat::from_rotation_x(-1.65 * switch + 0.08 * settle);
    } else {
        let lateral = if throwable { 0.055 } else { -0.039 };
        pos += vec3(lateral, -0.32, 0.023) * switch + Vec3::Y * 0.014 * settle;
        rot = rot * Quat::from_rotation_x(-0.69 * switch) * Quat::from_rotation_z(0.39 * switch);
    }
    let inspect = smooth01(g.inspect);
    if inspect > 0. {
        let long = is_firearm(g.gun) || g.gun == RPG;
        pos = pos.lerp(
            if long {
                vec3(0.122, -0.095, -0.55)
            } else {
                vec3(0.092, -0.073, -0.43)
            },
            inspect,
        );
        let turn = (time * 1.75).sin() * 0.22;
        let target = if sword {
            Quat::from_rotation_z(0.76) * Quat::from_rotation_x(1.16) * Quat::from_rotation_z(turn)
        } else {
            Quat::from_rotation_y((if long { 0.81 } else { 0.34 }) + turn)
                * Quat::from_rotation_z(-0.46)
                * Quat::from_rotation_x(0.16)
        };
        rot = rot.slerp(target, inspect);
    }
    // Healing lowers the weapon
    let heal_bend = if heal_t >= 0. {
        (heal_t * std::f32::consts::PI).sin()
    } else {
        0.
    };
    pos += vec3(0.065, -0.129, 0.02) * heal_bend;
    rot = rot * Quat::from_rotation_z(-0.35 * heal_bend) * Quat::from_rotation_x(0.18 * heal_bend);
    // Reload tilt
    let rl_bend = if reload_t >= 0. {
        (reload_t * std::f32::consts::PI).sin()
    } else {
        0.
    };
    let (offset, cant, lift, yaw) = match g.gun {
        1 => (vec3(-0.074, 0.102, -0.025), -0.54, 0.23, 0.36),
        2 => (vec3(-0.054, 0.068, -0.045), 0.74, 0.21, 0.48),
        SHOTGUN => (vec3(-0.038, 0.104, -0.036), -0.88, 0.12, 0.42),
        _ => (vec3(-0.096, 0.071, -0.048), 0.59, 0.26, 0.32),
    };
    pos += offset * rl_bend;
    rot = rot
        * Quat::from_rotation_z(cant * rl_bend)
        * Quat::from_rotation_x(lift * rl_bend)
        * Quat::from_rotation_y(yaw * rl_bend);
    // Wind-up and release for thrown explosives.
    let elapsed = THROW_DURATION - g.throw_t;
    let wind = smooth01(elapsed / 0.12) * smooth01((RELEASE_TIME - elapsed) / 0.09);
    let reach = smooth01((elapsed - 0.13) / 0.09) * smooth01((0.47 - elapsed) / 0.2);
    if throwable && g.throw_t > 0. {
        (pos, rot) = throw_pose((pos, rot), g.gun, elapsed);
    }
    if sword && g.melee_t > 0. {
        let t = SWING_DURATION - g.melee_t;
        (pos, rot) = sword_swing(
            pos,
            rot,
            g.melee_side,
            g.overhead,
            cut_time(t, g.blade_contact),
        );
    }
    let rocket_cycle = 1. - g.throw_t / GUNS[RPG].2;
    let load = if g.gun == RPG {
        smooth01((rocket_cycle - 0.1) / 0.24) * smooth01((1. - rocket_cycle) / 0.24)
    } else {
        0.
    };
    let insert = smooth01((rocket_cycle - 0.41) / 0.31);
    if g.gun == RPG {
        pos += vec3(0.004, 0.029, 0.042) * load;
        rot = rot
            * Quat::from_rotation_z(0.53 * load)
            * Quat::from_rotation_x(0.17 * load)
            * Quat::from_rotation_y(0.29 * load);
    }
    // A dry reload finishes with a slide/bolt or pump rack. Tactical reloads
    // keep the chambered round, so they skip that final beat.
    let reload_rack = if reload_t >= 0.84 {
        ((reload_t - 0.84) / 0.16).clamp(0., 1.)
    } else {
        0.
    };
    let rack_swing = (reload_rack * std::f32::consts::PI).sin();
    // Pump action: the receiver rocks slightly while the fore-end cycles.
    let pump = if shotgun {
        shotgun_pump(g.bolt).max(if reload_t >= 0. { rack_swing } else { 0. })
    } else {
        0.
    };
    if pump > 0. {
        pos += vec3(0., -0.012, 0.024) * pump;
        rot = rot * Quat::from_rotation_x(-0.075 * pump) * Quat::from_rotation_z(0.025 * pump);
    }
    let wm = Mat4::from_rotation_translation(rot, pos);

    // Move the spent and replacement boxes below the frame before exchanging
    // them. The wrist follows the rotating magazine, including the hidden arc.
    let mag_seat = magazine_origin(g.gun);
    let t = reload_t;
    let out = smooth01((t - 0.14) / 0.29);
    let incoming = smooth01((t - 0.52) / 0.30);
    let free = out * (1. - incoming);
    let angle = free * (1. - 0.2 * incoming);
    let (travel, mag_rot) = match g.gun {
        1 => (
            vec3(0., -0.27, 0.012),
            Quat::from_rotation_z(-angle * 0.095),
        ),
        2 => (
            vec3(-0.125, -0.205, 0.012),
            Quat::from_rotation_z(angle * 0.38),
        ),
        _ => (
            vec3(-0.036, -0.286, -0.08),
            Quat::from_rotation_x(-angle * 0.48),
        ),
    };
    let stow = smooth01((t - 0.27) / 0.16) * smooth01((0.66 - t) / 0.14);
    let mag_off = travel * free;
    let carrier = Mat4::from_translation(vec3(-0.10, -0.43, 0.07) * stow)
        * wm
        * Mat4::from_rotation_translation(mag_rot, mag_seat + mag_off);
    let rocket_pos = vec3(0., 0., -0.569) + vec3(-0.27, -0.31, -0.16) * (1. - insert);
    let mag_mat = if g.gun == RPG && g.mags[RPG] > 0 && rocket_cycle >= 0.39 {
        wm * Mat4::from_translation(rocket_pos) * Mat4::from_rotation_y((1. - insert) * 0.46)
    } else if g.gun < SWORD {
        carrier
    } else {
        wm * Mat4::from_scale(Vec3::splat(0.0001))
    };
    // Bolt / charging handle. Only an empty magazine reload needs to rack a
    // fresh round; a partial reload drops the bolt on an already loaded chamber.
    let mut bolt_pull = 0.;
    if reload_t >= 0.84 && g.reload_empty && !shotgun {
        let k = ((reload_t - 0.84) / 0.16).clamp(0., 1.);
        bolt_pull = (k * std::f32::consts::PI).sin();
    }
    if g.flash > 0. && g.gun == 0 {
        bolt_pull = bolt_pull.max((g.flash / 0.065) * 0.5);
    }
    if g.gun == 1 {
        let travel = if g.mags[1] == 0 {
            1. - smooth01((reload_t - 0.87) / 0.085)
        } else {
            smooth01(g.flash / 0.065)
        };
        bolt_pull = travel * 0.62;
    }
    let cycle = if g.gun != 2 {
        0.68
    } else {
        (0.68 - g.bolt).clamp(0., 0.68)
    };
    let work = smooth01(((cycle - 0.12) / 0.12).clamp(0., 1.))
        * smooth01(((0.65 - cycle) / 0.12).clamp(0., 1.));
    let lift = smooth01(((cycle - 0.21) / 0.07).clamp(0., 1.))
        * smooth01(((0.57 - cycle) / 0.07).clamp(0., 1.));
    let pull = smooth01(((cycle - 0.26) / 0.12).clamp(0., 1.))
        * smooth01(((0.51 - cycle) / 0.11).clamp(0., 1.));
    let pivot = vec3(0., 0.04, 0.);
    let bolt_mat = if shotgun {
        wm * Mat4::from_translation(Vec3::Z * (pump * SHOTGUN_PUMP_TRAVEL))
    } else {
        wm * Mat4::from_translation(pivot + Vec3::Z * (bolt_pull * 0.07 + pull * 0.086))
            * Mat4::from_rotation_z(lift * 0.91)
            * Mat4::from_translation(-pivot)
    };

    // Pose contacts are measured in the local frame of the moving object.
    // Sloping pistol grips, the hilt, bottle and grenade each seat differently.
    let (socket, pitch, width) = match g.gun {
        SWORD => (SWORD_WRIST, -std::f32::consts::FRAC_PI_2, 0.),
        FRAG => (vec3(0.058, -0.009, 0.070), 0., 0.94),
        MOLOTOV => (vec3(0.059, -0.023, 0.070), 0., 1.),
        RPG => (vec3(0.045, -0.087, 0.137), -0.26, 0.14),
        SHOTGUN => (SHOTGUN_WRIST, -0.39, 0.31),
        1 => (vec3(0.049, -0.048, 0.111), -0.32, 0.31),
        2 => (vec3(0.049, -0.042, 0.102), -0.31, 0.34),
        _ => (vec3(0.052, -0.042, 0.102), -0.31, 0.48),
    };
    let mut right_grip = Grip::wrap(width);
    let around = if sword {
        Quat::from_rotation_z(HILT_ROLL)
    } else {
        Quat::IDENTITY
    };
    let axis = if sword { Vec3::Y * 0.004 } else { Vec3::ZERO };
    let mut rh_pos = wm.transform_point3(axis + around * (socket - axis));
    let mut rh_rot = rot * around * Quat::from_rotation_x(pitch) * right_grip.cant(false);
    let breath = (time * 1.83).sin();
    if throwable {
        let opening = smooth01((elapsed - 0.174) / 0.068) * smooth01((0.486 - elapsed) / 0.116);
        let empty = if g.mags[g.gun] == 0 {
            smooth01((elapsed - 0.29) / 0.25)
        } else {
            0.
        };
        right_grip = right_grip
            .blend(Grip::release(), opening)
            .blend(Grip::loose(0.54 + breath * 0.06 + sprint * 0.27), empty);
        // After separation the palm may turn independently of the projectile.
        // Roll outward so the sleeve no longer masks the extended fingers.
        let follow = smooth01((elapsed - RELEASE_TIME) / 0.054) * smooth01((0.46 - elapsed) / 0.15);
        rh_rot = rh_rot.slerp(
            Quat::from_rotation_y(0.52)
                * Quat::from_rotation_x(-0.23)
                * Quat::from_rotation_z(0.74),
            follow,
        );
        // Return to an empty ready stance after the last item leaves the palm.
        let rest = vec3(
            0.211 + phase.sin() * 0.019 * bob_amp,
            -0.208 + breath * 0.005 - sprint * 0.021 - switch * 0.28,
            -0.395,
        );
        rh_pos = rh_pos.lerp(rest, empty);
        rh_rot = rh_rot.slerp(
            Quat::from_rotation_y(0.39) * Quat::from_rotation_x(0.26) * Quat::from_rotation_z(0.74),
            empty,
        );
    } else if !sword {
        right_grip = right_grip.trigger(rec).blend(Grip::pinch(), work);
        if work > 0. {
            let bolt_grip = bolt_mat.transform_point3(vec3(0.111, 0.008, 0.163));
            rh_pos = rh_pos.lerp(bolt_grip, work);
            rh_rot = rh_rot.slerp(rot * Quat::from_rotation_z(0.91 * lift), work);
        }
    }
    let rh = Mat4::from_rotation_translation(rh_rot, rh_pos);
    let swing_k = if sword {
        (g.melee_t / SWING_DURATION * std::f32::consts::PI)
            .sin()
            .powi(2)
    } else {
        0.
    };
    let (mut lh_pos, mut lh_rot, mut left_grip) = if sword || throwable {
        let rest = match g.gun {
            SWORD => vec3(-0.231, -0.204, -0.408),
            FRAG => vec3(-0.175, -0.172, -0.398),
            _ => vec3(-0.211, -0.192, -0.427),
        };
        let brace = if sword { aim * (1. - swing_k) } else { 0. };
        let p = rest
            + vec3(-0.071, -0.076, 0.035) * swing_k
            + vec3(0.036, 0.041, -0.109) * wind
            + vec3(-0.064, -0.065, 0.039) * reach
            + vec3(0.041, 0.023, -0.046) * brace
            + vec3(
                -phase.sin() * 0.022,
                (phase * 2.).sin() * 0.012,
                -phase.cos() * 0.018,
            ) * bob_amp
            + vec3(0., breath * 0.003 + air - land * 0.038, 0.)
            + vec3(0.015, -0.032, -0.034) * sprint
            - Vec3::Y * switch * 0.26;
        let r = Quat::from_rotation_y(-0.45 - 0.20 * wind + 0.19 * swing_k)
            * Quat::from_rotation_x(
                0.30 + 0.15 * wind - 0.13 * reach - 0.21 * swing_k + breath * 0.023,
            )
            * Quat::from_rotation_z(-0.96 + 0.26 * brace + 0.39 * wind + 0.28 * swing_k);
        let relax = if sword {
            0.26
        } else if g.gun == FRAG {
            0.16
        } else {
            0.37
        };
        (
            p,
            r,
            Grip::loose(relax + breath * 0.055 + 0.42 * sprint + 0.25 * brace + 0.33 * swing_k)
                .blend(Grip::release(), wind * 0.80),
        )
    } else {
        let angled = foregrip && g.gun == 0;
        let (support, cant, fore, spread) = match g.gun {
            0 if angled => (rail_mount(0) + vec3(-0.044, -0.058, 0.057), 0., 0.46, 0.),
            SHOTGUN => (
                SHOTGUN_SUPPORT + Vec3::Z * (pump * SHOTGUN_PUMP_TRAVEL),
                1.42,
                -1.57,
                0.92,
            ),
            RPG => (vec3(-0.046, -0.106, -0.225), 0., 0.17, 0.15),
            1 => (vec3(-0.054, -0.096, 0.077), 0.31, -0.16, 0.65),
            2 => (vec3(-0.075, -0.010, -0.356), 1.32, -1.50, 0.66),
            _ => (vec3(-0.078, -0.011, -0.337), 1.44, -1.53, 0.79),
        };
        let yaw = if g.gun == 1 {
            -0.15
        } else if angled || g.gun == RPG {
            0.
        } else {
            0.36
        };
        (
            wm.transform_point3(support),
            rot * Quat::from_rotation_y(yaw)
                * Quat::from_rotation_z(cant)
                * Quat::from_rotation_x(fore)
                * Grip::wrap(spread).cant(true),
            Grip::wrap(spread),
        )
    };
    let mut feed = wm * Mat4::from_scale(Vec3::splat(0.00001));
    if reload_t >= 0. {
        if shotgun {
            let count = g.feed_count();
            let beat = ((t - 0.08) * count as f32 / 0.72).clamp(0., count as f32);
            let k = smooth01(t / 0.08) * smooth01((0.88 - t) / 0.08);
            let phase = beat.fract();
            let lift = (std::f32::consts::PI * phase).sin().powi(2);
            let port = vec3(-0.006, -0.039, -0.115);
            let shell = port + vec3(-0.064, -0.094, 0.051) * lift;
            let turn = Quat::from_rotation_x(-lift * 0.48);
            let cradle = Quat::from_rotation_z(0.89) * Quat::from_rotation_x(-1.32);
            let wrist = shell + turn * cradle * vec3(-0.037, 0.008, 0.079);
            lh_pos = lh_pos.lerp(wm.transform_point3(wrist), k);
            lh_rot = lh_rot.slerp(rot * turn * cradle, k);
            left_grip = left_grip.blend(Grip::pinch(), k);
            if (0.08..0.8).contains(&t) {
                // The shell moves through the loading gate on the return half.
                let push = smooth01((phase - 0.62) / 0.38);
                let emerge = smooth01(phase / 0.35);
                let pos = shell + vec3(0., 0.034, -0.033) * push;
                feed = wm
                    * Mat4::from_rotation_translation(turn, pos)
                    * Mat4::from_scale(Vec3::splat(0.001 + emerge));
            }
        } else {
            let grasp = match g.gun {
                0 => vec3(-0.052, -0.115, 0.084),
                1 => vec3(-0.048, -0.101, 0.086),
                _ => vec3(-0.054, -0.061, 0.070),
            };
            let k = smooth01((t - 0.025) / 0.115) * smooth01((0.89 - t) / 0.07);
            let away = 4. * k * (1. - k);
            lh_pos = lh_pos.lerp(carrier.transform_point3(grasp), k)
                + rot * vec3(-0.065, -0.054, 0.) * away;
            lh_rot = lh_rot.slerp(
                rot * mag_rot * Grip::wrap([0.48, 0.24, 0.61][g.gun]).cant(true),
                k,
            );
            left_grip = left_grip
                .blend(Grip::loose(0.14), away)
                .blend(Grip::wrap([0.48, 0.24, 0.61][g.gun]), k);
            if g.reload_empty {
                let rack = smooth01((t - 0.835) / 0.064) * smooth01((1. - t) / 0.068);
                let hook = match g.gun {
                    1 => vec3(-0.049, 0.080, 0.042),
                    2 => vec3(0.032, 0.054, 0.155),
                    _ => vec3(0.006, 0.082, 0.071),
                };
                lh_pos = lh_pos.lerp(bolt_mat.transform_point3(hook), rack)
                    + rot * vec3(-0.068, 0.08, 0.) * (4. * rack * (1. - rack));
                lh_rot = lh_rot.slerp(rot * Quat::from_rotation_z(-0.94), rack);
                left_grip = left_grip.blend(Grip::pinch(), rack);
            }
        }
    }
    if g.gun == RPG && g.mags[RPG] > 0 && load > 0. {
        let k = smooth01((rocket_cycle - 0.16) / 0.19) * smooth01((0.9 - rocket_cycle) / 0.17);
        let turn = Quat::from_rotation_y((1. - insert) * 0.46);
        let cradle = Quat::from_rotation_z(1.57) * Quat::from_rotation_x(-1.57);
        let wrist = rocket_pos + turn * vec3(-0.071, -0.075, -0.019);
        lh_pos = lh_pos.lerp(wm.transform_point3(wrist), k);
        lh_rot = lh_rot.slerp(rot * turn * cradle, k);
        left_grip = left_grip.blend(Grip::loose(0.31), k);
    }
    let heal = smooth01(heal_t / 0.19) * smooth01((1. - heal_t) / 0.20);
    if heal > 0. {
        let press = smooth01((heal_t - 0.31) / 0.17) * smooth01((0.76 - heal_t) / 0.14);
        lh_pos = lh_pos.lerp(
            vec3(-0.137 + 0.040 * press, -0.119 - 0.033 * press, -0.399),
            heal,
        );
        lh_rot = lh_rot.slerp(
            Quat::from_rotation_z(-0.47 - 0.35 * press)
                * Quat::from_rotation_x(0.05)
                * Grip::wrap(0.12).cant(true),
            heal,
        );
        left_grip = left_grip.blend(Grip::wrap(0.12), heal);
    }
    let lh = Mat4::from_rotation_translation(lh_rot, lh_pos);
    let inj_mat = lh
        * Mat4::from_quat(Grip::wrap(0.12).cant(true).inverse())
        * Mat4::from_translation(vec3(0.046, -0.071, -0.070))
        * Mat4::from_scale(Vec3::splat((smooth01((heal - 0.64) / 0.36)).max(0.00001)));

    // Arm IK in camera space.
    let mut arm_mats = [Mat4::IDENTITY; 4];
    for (k, side, hand) in [(0usize, -1.0f32, lh), (1, 1.0, rh)] {
        let shoulder = vec3(side * 0.27, -0.32, 0.02);
        let wrist = hand.w_axis.truncate();
        let pole = vec3(side * 0.52, -0.95, 0.38);
        // Move the virtual shoulder forward as the support hand reaches along the fore-end.
        let reach = (wrist - shoulder).length();
        let shoulder = shoulder + (wrist - shoulder).normalize_or_zero() * (reach - 0.58).max(0.);
        let target = wrist;
        let elbow = two_bone_ik(shoulder, target, 0.3, FOREARM_LENGTH, pole);
        let udir = (elbow - shoulder).normalize_or_zero();
        let fdir = (target - elbow).normalize_or_zero();
        arm_mats[k * 2] = basis(shoulder, udir, -pole);
        // Anchor the cuff to the solved wrist, not a nominal arm length.
        // Project the back of the glove onto the plane of the watch band.
        let dorsal = if k == 0 {
            let back = hand.transform_vector3(-Vec3::X);
            back * 0.43 + Vec3::Y * 0.32 - wrist.normalize_or_zero() * 0.80
        } else {
            -pole
        };
        arm_mats[k * 2 + 1] = basis(wrist - fdir * FOREARM_LENGTH, fdir, dorsal);
    }

    let mut bones = [Mat4::IDENTITY; VBONES];
    bones[V_WEAPON as usize] = wm;
    bones[V_MAG as usize] = mag_mat;
    bones[V_LARM as usize] = arm_mats[0];
    bones[V_LFORE as usize] = arm_mats[1];
    bones[V_RARM as usize] = arm_mats[2];
    bones[V_RFORE as usize] = arm_mats[3];
    bones[V_LHAND as usize] = lh;
    bones[V_RHAND as usize] = rh;
    bones[V_FEED as usize] = feed;
    bones[V_INJ as usize] = inj_mat;
    bones[V_BOLT as usize] = if g.gun == MOLOTOV {
        let base = vec3(0.010, 0.157, -0.017);
        let pulse = (time * 19.).sin() * 0.13 + (time * 27.).cos() * 0.09;
        wm * Mat4::from_translation(base)
            * Mat4::from_rotation_z(pulse)
            * Mat4::from_scale(vec3(1., 1. + pulse, 1.))
            * Mat4::from_translation(-base)
    } else {
        bolt_mat
    };

    if throwable && (g.mags[g.gun] == 0 || (RELEASE_TIME..0.475).contains(&elapsed)) {
        // Keep the glove on its follow-through after the held object leaves.
        let hidden = wm * Mat4::from_scale(Vec3::splat(0.00001));
        bones[V_WEAPON as usize] = hidden;
        bones[V_BOLT as usize] = hidden;
    }

    (bones, [left_grip, right_grip])
}

fn sword_trail(g: &Game, cam: Mat4) {
    let elapsed = SWING_DURATION - g.melee_t;
    if !(0.084..0.30).contains(&elapsed) {
        return;
    }
    let mut trail = Batch::new();
    let mut last = None;
    for i in 0..=7 {
        let k = i as f32 / 7.;
        let t = elapsed - 0.062 * (1. - k);
        if !(0.079..0.257).contains(&t) {
            continue;
        }
        let (p, r) = sword_swing(
            Vec3::ZERO,
            Quat::IDENTITY,
            g.melee_side,
            g.overhead,
            cut_time(t, g.blade_contact),
        );
        let at = |f: f32| cam.transform_point3(p + r * (SWORD_TIP * f));
        let a = k * smooth01((t - 0.079) / 0.053) * smooth01((0.257 - t) / 0.08);
        let edge = with_alpha(ink(0xdff9ff), 0.43 * a);
        let inner = with_alpha(ink(0x74b0c1), 0.);
        let (tip, root) = (at(0.998), at(0.43));
        if let Some((x, y, c)) = last {
            trail.quad([x, y, root, tip], [c, inner, inner, edge]);
            let glint = with_alpha(WHITE, 0.83 * a);
            trail.quad(
                [x, x.lerp(y, 0.028), tip.lerp(root, 0.028), tip],
                [c, inner, inner, glint],
            );
        }
        last = Some((tip, root, edge));
    }
    trail.draw();
}

// Ease through a short contact pause without reversing blade velocity.
fn cut_time(t: f32, hit: bool) -> f32 {
    if !hit || t < CONTACT_TIME {
        return t;
    }
    let lag = (t - CONTACT_TIME).min(0.031);
    t - lag * smooth01((SWING_DURATION - t) / 0.2)
}

fn carry_origin(id: usize) -> Vec3 {
    match id {
        SWORD => vec3(0.234, -0.101, -0.451),
        FRAG => vec3(0.178, -0.128, -0.424),
        MOLOTOV => vec3(0.185, -0.127, -0.461),
        RPG => vec3(0.197, -0.147, -0.545),
        1 => vec3(0.152, -0.120, -0.501),
        2 => vec3(0.197, -0.151, -0.564),
        SHOTGUN => vec3(0.188, -0.137, -0.558),
        _ => vec3(0.185, -0.141, -0.532),
    }
}

/// Stable world-space ray origin independent of the rendering frame rate.
pub fn vm_muzzle(g: &Game, cam_pos: Vec3, cam_dir: Vec3, cam_up: Vec3) -> Vec3 {
    let right = cam_dir.cross(cam_up).normalize();
    let up = right.cross(cam_dir).normalize();
    let aim = sight_alignment(g.aim);
    let hip = carry_origin(g.gun);
    let pos = hip.lerp(vec3(0., -VM_SIGHT_Y[g.gun], VM_ADS_Z), aim);
    if g.gun == RPG {
        return cam_pos + right * 0.133 - up * 0.19 + cam_dir * 0.965;
    }
    let yaw = if g.gun == 1 { 0.22 } else { 0.16 };
    let tip = pos + Quat::from_rotation_y(yaw * (1. - aim)) * muzzle_mount(g.gun);
    cam_pos + right * tip.x + up * tip.y - cam_dir * tip.z
}

#[cfg(test)]
#[test]
fn character_geometry_fits_streaming_buffers() {
    let guard = guard_model();
    let data = include_bytes!("../assets/watch-face.bin");
    let vertices = u32::from_le_bytes(data[..4].try_into().unwrap()) as usize;
    let indices = u32::from_le_bytes(data[4..8].try_into().unwrap()) as usize;
    let mut sizes = vec![(guard.pos.len() + vertices, guard.idx.len() + indices)];
    sizes.extend((0..GUN_COUNT).map(|id| {
        let m = vm_model(id);
        (m.pos.len(), m.idx.len())
    }));
    for (v, i) in sizes {
        assert!(v < crate::STREAM_VERTICES && i < crate::STREAM_INDICES);
    }
}

#[test]
fn field_materials_stay_in_their_tiles() {
    for id in 0..GUN_COUNT {
        let m = vm_model(id);
        let mut tiles = [false; 2];
        for i in 0..m.pos.len() {
            let uv = weapon_uv(&m, i, id);
            assert!(uv.is_finite() && uv.min_element() >= 0. && uv.max_element() <= 1.);
            if uv.y > 2. / 3. {
                tiles[usize::from(uv.x > 0.5)] = true;
            }
        }
        assert_eq!(
            tiles,
            [matches!(id, FRAG | RPG), matches!(id, MOLOTOV | RPG)]
        );
    }
}

#[test]
fn hands_and_projectiles_share_release_transforms() {
    for gun in [FRAG, MOLOTOV] {
        let rest = (vec3(0.185, -0.15, -0.405), Quat::IDENTITY);
        let release = release_pose(gun);
        let pose = throw_pose(rest, gun, RELEASE_TIME);
        assert!(pose.0.distance(release.0) < 1e-5 && pose.1.dot(release.1).abs() > 0.99999);
        let mut last = rest;
        for i in 1..=720 {
            let current = throw_pose(rest, gun, i as f32 * 0.001);
            assert!(current.0.distance(last.0) < 0.012 && current.1.dot(last.1).abs() > 0.999);
            last = current;
        }
        assert!(last.0.distance(rest.0) < 1e-5 && last.1.dot(rest.1).abs() > 0.99999);
        assert!(vm_model(gun).bone.contains(&V_WEAPON));
    }
    let mut round = Model::new();
    rocket(&mut round, V_WEAPON);
    let launcher = vm_model(RPG);
    assert!(launcher.pos.starts_with(&round.pos));
    assert!(launcher.bone[..round.pos.len()].iter().all(|&b| b == V_MAG));
}

#[test]
fn wrist_and_sabre_keep_their_anchors_through_the_entire_action() {
    let mut g = Game::new(0, 0);
    for (gun, spec) in GUNS.iter().enumerate() {
        g.gun = gun;
        for i in 0..=120 {
            let t = i as f32 / 120.;
            g.throw_t = match gun {
                FRAG | MOLOTOV => THROW_DURATION * t,
                RPG => t,
                _ => 0.,
            };
            g.melee_t = if gun == SWORD { SWING_DURATION * t } else { 0. };
            g.loading = spec.4 * t;
            let pose = vm_pose(&g, 0., Mat4::IDENTITY);
            assert!(pose.iter().all(|m| m.is_finite()));
            let fore = pose[V_LFORE as usize];
            let wrist = pose[V_LHAND as usize].transform_point3(Vec3::ZERO);
            assert!(
                fore.transform_point3(-Vec3::Y * FOREARM_LENGTH)
                    .distance(wrist)
                    < 0.0001
            );
            let band = fore.transform_point3(Vec3::Y * WATCH_Y);
            assert!((band.distance(wrist) - 0.029).abs() < 0.0001);
            if gun == SWORD {
                let h = pose[V_RHAND as usize].transform_point3(Vec3::ZERO);
                assert!(
                    h.distance(pose[V_WEAPON as usize].transform_point3(
                        Vec3::Y * 0.004
                            + Quat::from_rotation_z(HILT_ROLL) * (SWORD_WRIST - Vec3::Y * 0.004)
                    )) < 0.0001
                );
                assert!(wrist.distance(h) > 0.14);
            }
        }
    }
}

#[test]
fn shotgun_stays_in_both_hands_while_the_pump_cycles() {
    let mut g = Game::new(0, 0);
    g.gun = SHOTGUN;
    g.bolt = 0.;
    let rest = vm_pose(&g, 0., Mat4::IDENTITY);
    let rest_weapon = rest[V_WEAPON as usize];
    let rest_support = rest_weapon
        .inverse()
        .transform_point3(rest[V_LHAND as usize].w_axis.truncate());
    assert!(rest_support.distance(SHOTGUN_SUPPORT) < 1e-4);
    let grip = rest_weapon
        .inverse()
        .transform_point3(rest[V_RHAND as usize].w_axis.truncate());
    assert!(grip.distance(SHOTGUN_WRIST) < 1e-4);
    assert!(
        rest_weapon
            .inverse()
            .transform_point3(rest[V_BOLT as usize].w_axis.truncate())
            .length()
            < 1e-4
    );
    g.bolt = 0.38;
    let pulled = vm_pose(&g, 0., Mat4::IDENTITY);
    let pulled_weapon = pulled[V_WEAPON as usize];
    let travel = pulled_weapon
        .inverse()
        .transform_point3(pulled[V_BOLT as usize].w_axis.truncate());
    assert!((travel.z - SHOTGUN_PUMP_TRAVEL).abs() < 1e-4);
    let support = pulled_weapon
        .inverse()
        .transform_point3(pulled[V_LHAND as usize].w_axis.truncate());
    let expected = SHOTGUN_SUPPORT + Vec3::Z * SHOTGUN_PUMP_TRAVEL;
    assert!(support.distance(expected) < 1e-4);
    let grip = pulled_weapon
        .inverse()
        .transform_point3(pulled[V_RHAND as usize].w_axis.truncate());
    assert!(grip.distance(SHOTGUN_WRIST) < 1e-4);
}

#[test]
fn portrait_uses_weapon_triangles_without_viewmodel_arms() {
    for gun in 0..GUN_COUNT {
        let model = vm_model(gun);
        let mesh = display_mesh(&model, gun, &WeaponCustom::default());
        assert!(mesh.indices.len() > 60 && mesh.vertices.len() < model.pos.len());
        assert!(mesh
            .indices
            .iter()
            .all(|&i| (i as usize) < mesh.vertices.len()));
        assert!(mesh.vertices.iter().all(|v| v.position.is_finite()));
        assert_eq!(
            mesh.vertices.len(),
            model
                .bone
                .iter()
                .filter(|&&b| matches!(b, V_WEAPON | V_MAG | V_BOLT))
                .count()
        );
    }
}

#[cfg(test)]
pub(crate) fn test_weapon_mesh(gun: usize) -> Mesh {
    display_mesh(&vm_model(gun), gun, &WeaponCustom::default())
}

#[test]
fn reload_carrier_keeps_wrist_attached_and_seats_flush() {
    let mut g = Game::new(0, 0);
    for (id, spec) in GUNS.iter().enumerate().take(3) {
        g.gun = id;
        for empty in [true, false] {
            g.reload_empty = empty;
            let mut grasp = None;
            for step in 0..=100 {
                g.loading = spec.4 * (1. - step as f32 / 100.);
                let pose = vm_pose(&g, 0., Mat4::IDENTITY);
                let mag = pose[V_MAG as usize];
                let local = mag
                    .inverse()
                    .transform_point3(pose[V_LHAND as usize].w_axis.truncate());
                if (15..=81).contains(&step) {
                    assert!(local.distance(*grasp.get_or_insert(local)) < 0.0001);
                }
                if step >= 82 {
                    let seat = pose[V_WEAPON as usize].inverse() * mag;
                    assert!(seat.w_axis.truncate().distance(magazine_origin(id)) < 0.0001);
                }
            }
        }
    }
}

#[test]
fn every_fitted_weapon_stays_inside_joint_and_index_ranges() {
    for id in 0..GUN_COUNT {
        for seed in 0..16 {
            let mut style = WeaponCustom::default();
            customization::randomize_weapon(&mut style, id, seed);
            let m = vm_model_custom(id, &style);
            assert!(
                m.pos.len() < crate::STREAM_VERTICES && m.idx.len() < crate::STREAM_INDICES,
                "{id}: {} / {}",
                m.pos.len(),
                m.idx.len()
            );
            assert!(m.idx.iter().all(|&i| (i as usize) < m.pos.len()));
            assert!(m.bone.iter().all(|&i| (i as usize) < VBONES));
            assert!(m.nrm.iter().all(|n| n.is_finite()));
        }
    }
}

#[test]
fn fingers_surround_the_sabre_grip_without_crossing_its_core() {
    let mut g = Game::new(0, 0);
    g.gun = SWORD;
    for t in [0., 0.05, CONTACT_TIME, 0.22, 0.39, SWING_DURATION] {
        g.melee_t = SWING_DURATION - t;
        let (bones, grips) = view_pose(&g, 0., false);
        let local = bones[V_WEAPON as usize].inverse() * bones[V_RHAND as usize];
        let hand = crate::hands::posed(local, grips[1], false);
        let mut zones = [false; 4];
        for p in hand.pos {
            let r = p.xy().distance(vec2(0., 0.004));
            assert!(r > 0.017, "finger entered hilt at {p:?}");
            if r < 0.025 {
                let band = ((p.z + 0.026) / 0.020).floor() as usize;
                if band < 4 {
                    zones[band] = true;
                }
            }
        }
        assert_eq!(zones, [true; 4]);
    }
}

#[test]
fn first_person_poses_stay_finite_and_track_both_cuffs() {
    for (gun, spec) in GUNS.iter().enumerate() {
        let mut g = Game::new(0, 0);
        g.gun = gun;
        for i in 0..=50 {
            let t = i as f32 / 50.;
            g.walk = t * std::f32::consts::TAU;
            g.vel = Vec3::Z * 4.;
            for mode in 0..6 {
                g.sprint_f = if mode == 0 { t } else { 0. };
                g.switch_t = if mode == 1 { 0.26 * t } else { 0. };
                g.inspect = if mode == 2 { t } else { 0. };
                g.aim = if mode == 3 { t } else { 0. };
                g.healing = if mode == 4 { 1.2 * t } else { 0. };
                g.loading = if mode == 5 { spec.4 * t } else { 0. };
                g.throw_t = if mode == 5 && is_throwable(gun) {
                    t * if gun == RPG { spec.2 } else { THROW_DURATION }
                } else {
                    0.
                };
                let (bones, _) = view_pose(&g, t, gun == 0 && mode == 3);
                assert!(bones.iter().all(|b| b.is_finite()));
                for (arm, hand) in [(V_LFORE, V_LHAND), (V_RFORE, V_RHAND)] {
                    let p = bones[hand as usize].w_axis.truncate();
                    assert!(
                        p.distance(bones[arm as usize].transform_point3(-Vec3::Y * FOREARM_LENGTH))
                            < 1e-5
                    );
                }
            }
        }
    }
}

#[test]
fn spent_throwables_release_the_grip_and_keep_the_equipment_hidden() {
    for gun in [FRAG, MOLOTOV] {
        let mut g = Game::new(0, 0);
        g.gun = gun;
        let held = view_pose(&g, 0., false).0;
        g.mags[gun] = 0;
        let (empty, grips) = view_pose(&g, 0., false);
        assert!(empty[V_WEAPON as usize].determinant().abs() < 1e-9);
        let wrist = empty[V_RHAND as usize];
        assert!(wrist.w_axis.distance(held[V_RHAND as usize].w_axis) > 0.05);
        let posed = crate::hands::posed(wrist, grips[1], false);
        assert!(posed.pos.iter().all(|p| p.z < -0.2 && p.is_finite()));
    }
}

#[test]
fn throw_follow_through_keeps_the_fingers_beside_the_sleeve() {
    for gun in [FRAG, MOLOTOV] {
        let mut g = Game::new(0, 0);
        g.gun = gun;
        g.throw_t = THROW_DURATION - 0.265;
        let (pose, grips) = view_pose(&g, 0., false);
        let wrist = pose[V_RHAND as usize];
        let hand = crate::hands::posed(wrist, grips[1], false);
        let screen_x = |v: Vec3| v.x / -v.z;
        let centre = screen_x(wrist.w_axis.truncate());
        assert!(
            hand.pos
                .iter()
                .filter(|&&p| screen_x(p) < centre - 0.08)
                .count()
                > 50
        );
    }
}
