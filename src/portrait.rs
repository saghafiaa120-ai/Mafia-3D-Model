//! Pause display. All transforms belong to the studio, not the live simulation.
use crate::{
    actors,
    customization::WeaponCustom,
    drone,
    geometry::{transformed, OperatorPart},
    sim::*,
};
use macroquad::prelude::*;

struct Pose {
    upper: Mat4,
    fore: Mat4,
    hand: Mat4,
    weapon: Mat4,
}
const SHOULDER: Vec3 = Vec3::new(-0.026, 1.49, -0.091);
const ELBOW: Vec3 = Vec3::new(0.13, 1.412, 0.012);
const WRIST: Vec3 = Vec3::new(0.333, 1.446, 0.195);
const GRIP: Vec3 = Vec3::new(0.378, 1.466, 0.244);

fn grip_point(id: usize) -> Vec3 {
    match id {
        SWORD => vec3(0., 0.004, 0.014),
        MOLOTOV | FRAG => vec3(0., -0.015, 0.),
        RPG => vec3(0., -0.107, 0.072),
        SHOTGUN => vec3(0., -0.055, 0.072),
        1 => vec3(0., -0.068, 0.046),
        _ => vec3(0., -0.066, 0.04),
    }
}
fn pose(id: usize) -> Pose {
    // Keep each joint coincident with its parent after lowering the arm.
    let turn = |parent: Mat4, p: Vec3, q: Quat| {
        Mat4::from_rotation_translation(q, parent.transform_point3(p) - q * p)
    };
    let upper = turn(Mat4::IDENTITY, SHOULDER, Quat::from_rotation_z(-0.79));
    let long = matches!(id, 0 | 2 | RPG | SHOTGUN);
    let fore = turn(
        upper,
        ELBOW,
        Quat::from_rotation_y(-0.36) * Quat::from_rotation_z(if long { -0.88 } else { -0.49 }),
    );
    let tilt = match id {
        SWORD => -0.82,
        FRAG | MOLOTOV => -0.09,
        RPG => -1.18,
        0 | 2 | SHOTGUN => -1.03,
        _ => -0.48,
    };
    let hand = turn(fore, WRIST, Quat::from_rotation_z(tilt));
    let align = match id {
        SWORD => Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
        FRAG | MOLOTOV => Quat::IDENTITY,
        _ => Quat::from_rotation_y(if long { -1.62 } else { -1.99 }),
    };
    let weapon = hand
        * Mat4::from_translation(GRIP)
        * Mat4::from_quat(align)
        * Mat4::from_translation(-grip_point(id));
    Pose {
        upper,
        fore,
        hand,
        weapon,
    }
}

pub fn camera(cam: &mut Camera3D) {
    // Match the HUD's centered 1280x720 safe region, including 4:3 screens.
    let factor = ((16. / 9.) / cam.aspect.unwrap_or(16. / 9.)).max(1.);
    cam.position = vec3(-0.806, 1.19, 5.48);
    cam.target = vec3(-0.806, 0.965, 2.05);
    cam.fovy = 2. * (0.392 * factor).atan();
}
fn studio_root(t: f32) -> Mat4 {
    Mat4::from_translation(vec3(0.165, 0.077, 2.05))
        * Mat4::from_rotation_y(-0.12 + 0.018 * (0.6 * t).sin())
        * Mat4::from_scale(vec3(1., 1. + 0.003 * (1.4 * t).sin(), 1.))
}
pub fn draw(hero: &[(Mesh, OperatorPart)], g: &Game, t: f32, style: &WeaponCustom) {
    let pose = pose(g.gun);
    transformed(studio_root(t), || {
        for (mesh, part) in hero {
            let transform = match part {
                OperatorPart::Sidearm => continue,
                OperatorPart::UpperArm => pose.upper,
                OperatorPart::Forearm => pose.fore,
                OperatorPart::Hand => pose.hand,
                _ => {
                    draw_mesh(mesh);
                    continue;
                }
            };
            transformed(transform, || draw_mesh(mesh));
        }
        transformed(pose.weapon, || actors::display_weapon(g.gun, style));
    });
    drone::portrait(t, g.drone.active);
}

#[test]
fn all_weapons_follow_the_original_grip() {
    for id in 0..GUN_COUNT {
        let p = pose(id);
        for (a, b, joint) in [(p.upper, p.fore, ELBOW), (p.fore, p.hand, WRIST)] {
            assert!(
                a.transform_point3(joint)
                    .distance(b.transform_point3(joint))
                    < 0.00001
            );
        }
        let grip = p.hand.transform_point3(GRIP);
        assert!(p.weapon.transform_point3(grip_point(id)).distance(grip) < 0.00001);
        assert!(grip.z > 0.20 && grip.y > 1.0 && grip.y < 1.46);
    }
}

#[test]
fn studio_keeps_long_barrels_and_sword_inside_the_pause_panel() {
    for aspect in [4. / 3., 16. / 9., 21. / 9.] {
        let mut cam = Camera3D {
            aspect: Some(aspect),
            ..Default::default()
        };
        camera(&mut cam);
        let forward = (cam.target - cam.position).normalize();
        let right = forward.cross(Vec3::Y).normalize();
        let up = right.cross(forward);
        for id in 0..GUN_COUNT {
            let mesh = actors::test_weapon_mesh(id);
            for t in [0., 3., 7.] {
                let m = studio_root(t) * pose(id).weapon;
                for v in &mesh.vertices {
                    let d = m.transform_point3(v.position) - cam.position;
                    let k = 360. * (16. / 9. / aspect).max(1.)
                        / ((cam.fovy * 0.5).tan() * d.dot(forward));
                    let x = 640. + d.dot(right) * k;
                    let y = 360. - d.dot(up) * k;
                    assert!(
                        (600.0..1264.).contains(&x) && (62.0..623.).contains(&y),
                        "gun {id}: {x}, {y}"
                    );
                }
            }
        }
    }
}
