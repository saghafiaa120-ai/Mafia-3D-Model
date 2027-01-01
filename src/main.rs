#![cfg_attr(not(test), windows_subsystem = "windows")]
mod actors;
mod architecture;
mod atmosphere;
mod burst;
mod campaign;
mod customization;
mod damage;
mod drone;
mod free;
mod fx;
mod geometry;
mod guard_shader;
mod hands;
mod interface;
mod landmarks;
mod motion;
mod obstacles;
mod portrait;
mod post;
mod profile;
mod props;
mod rig;
mod scenery;
mod sim;
mod sound;
mod surfaces;
#[cfg(test)]
mod tests;
mod weapon_shader;
mod yard;
use bevy_app::{App, Update};
use campaign::OPS;
use customization::{ArmoryView, WeaponCustom};
use geometry::*;
use interface::{Action, Hud};
use macroquad::prelude::*;
use post::{Post, PostParams};
use profile::{Profile, MISSIONS};
use sim::*;
const STREAM_VERTICES: usize = 16384;
const STREAM_INDICES: usize = 49152;
fn window() -> macroquad::conf::Conf {
    macroquad::conf::Conf {
        miniquad_conf: Conf {
            window_title: "Night Frequency | Signal Section".into(),
            icon: Some(macroquad::miniquad::conf::Icon {
                small: *include_bytes!("../assets/icon-16.rgba"),
                medium: *include_bytes!("../assets/icon-32.rgba"),
                big: *include_bytes!("../assets/icon-64.rgba"),
            }),
            window_width: 1280,
            window_height: 720,
            sample_count: 1,
            high_dpi: true,
            platform: macroquad::miniquad::conf::Platform {
                swap_interval: Some(0),
                ..Default::default()
            },
            ..Default::default()
        },
        draw_call_vertex_capacity: STREAM_VERTICES,
        draw_call_index_capacity: STREAM_INDICES,
        ..Default::default()
    }
}
#[derive(Default)]
struct FrameStats {
    seconds: f32,
    frames: u32,
    slow: u8,
    fast: u8,
    reduction: u8,
    fps: f32,
}
impl FrameStats {
    fn sample(&mut self, dt: f32, adaptive: bool) {
        if !dt.is_finite() || dt <= 0. {
            return;
        }
        self.seconds += dt;
        self.frames += 1;
        if self.seconds >= 0.4 {
            self.fps = self.frames as f32 / self.seconds;
            self.frames = 0;
            self.seconds = 0.;
        }
        if !adaptive {
            self.slow = 0;
            self.fast = 0;
            return;
        }
        // Leave a margin for camera turns and busy encounters. One long frame
        // (e.g. loading a site) cannot force a resolution change.
        if dt > 0.023 {
            self.slow += if dt > 0.033 { 3 } else { 2 };
            self.fast = 0;
        } else if dt < 0.018 {
            self.fast += 1;
            self.slow = self.slow.saturating_sub(1);
        } else {
            self.fast = 0;
            self.slow = self.slow.saturating_sub(1);
        }
        if self.slow >= 8 {
            self.reduction = (self.reduction + 1).min(3);
            self.slow = 0;
        }
        if self.fast >= 90 {
            self.reduction = self.reduction.saturating_sub(1);
            self.fast = 0;
        }
    }
    fn scale(&self) -> f32 {
        [1., 0.875, 0.75, 0.625][self.reduction as usize]
    }
}
fn controls(p: &Profile, skip_look: bool) -> Controls {
    let on = |k| is_key_down(k) as u8 as f32;
    let md = if skip_look {
        Vec2::ZERO
    } else {
        mouse_delta_position()
    };
    Controls {
        dt: get_frame_time(),
        walk: vec2(
            on(KeyCode::D) - on(KeyCode::A),
            on(KeyCode::W) - on(KeyCode::S),
        ),
        look: md * vec2(-screen_width(), screen_height()) * (0.00055 + p.sens as f32 * 0.00026),
        sprint: is_key_down(KeyCode::LeftShift),
        duck: is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::C),
        slide: is_key_pressed(KeyCode::LeftControl) || is_key_pressed(KeyCode::C),
        jump: is_key_pressed(KeyCode::Space),
        jump_held: is_key_down(KeyCode::Space),
        aim: is_mouse_button_down(MouseButton::Right),
        fire: is_mouse_button_down(MouseButton::Left) && !skip_look,
        reload: is_key_pressed(KeyCode::R),
        inspect: is_key_down(KeyCode::V),
        heal: is_key_pressed(KeyCode::H),
        drone: is_key_pressed(KeyCode::G),
        switch: [
            KeyCode::Key1,
            KeyCode::Key2,
            KeyCode::Key3,
            KeyCode::Key4,
            KeyCode::Key5,
            KeyCode::Key6,
            KeyCode::Key7,
            KeyCode::Key8,
        ]
        .iter()
        .position(|k| is_key_pressed(*k)),
        cycle: {
            let wheel = mouse_wheel().1;
            if wheel > 0. {
                -1
            } else if wheel < 0. {
                1
            } else {
                0
            }
        },
        use_key: is_key_down(KeyCode::E),
    }
}

fn workshop() -> Batch {
    let mut scene = Batch::new();
    // Radial pool on the wall behind the turntable, with a dark lower edge.
    for i in 0..11 {
        let r = i as f32 * 0.34;
        let shade = |d: f32| mixc(ink(0x48616a), ink(0x0b151d), smoothstep_workshop(d / 3.));
        for k in 0..40 {
            let at = |radius: f32, j: i32| {
                let a = j as f32 * std::f32::consts::TAU / 40.;
                vec3(a.cos() * radius, 0.30 + a.sin() * radius * 0.76, -1.7)
            };
            let a = shade(r);
            let b = shade(r + 0.34);
            scene.quad(
                [at(r, k), at(r, k + 1), at(r + 0.34, k + 1), at(r + 0.34, k)],
                [a, a, b, b],
            );
        }
    }
    scene
}
fn smoothstep_workshop(t: f32) -> f32 {
    let k = t.clamp(0., 1.);
    k * k * (3. - 2. * k)
}
fn studio_mesh() -> Batch {
    let mut b = Batch::new();
    b.unlit = true;
    // Back wall with a soft studio gradient and a faint technical grid.
    let cols = 16usize;
    let rows = 16usize;
    for j in 0..rows {
        let y0 = -0.4 + 4.2 * j as f32 / rows as f32;
        let y1 = -0.4 + 4.2 * (j + 1) as f32 / rows as f32;
        let t0 = j as f32 / rows as f32;
        let t1 = (j + 1) as f32 / rows as f32;
        for i in 0..cols {
            let x0 = -3.6 + 7.2 * i as f32 / cols as f32;
            let x1 = -3.6 + 7.2 * (i + 1) as f32 / cols as f32;
            let col = |t: f32, x: f32| {
                let glow = (1. - (x + 0.55).abs() * 0.55).max(0.);
                let mid = (1. - (t - 0.45).abs() * 2.1).max(0.);
                let k = (0.1 + mid * 0.18 + glow * mid * 0.2).clamp(0., 1.);
                Color::new(k * 0.5, k * 0.86, k * 0.95, 1.)
            };
            let z = 0.55;
            b.quad(
                [
                    vec3(x0, y0, z),
                    vec3(x1, y0, z),
                    vec3(x1, y1, z),
                    vec3(x0, y1, z),
                ],
                [col(t0, x0), col(t0, x1), col(t1, x1), col(t1, x0)],
            );
        }
    }
    let grid = Color::new(0.65, 0.85, 0.86, 0.07);
    for i in 0..31 {
        let x = -3.6 + i as f32 * 0.24;
        b.quad(
            [
                vec3(x, -0.4, 0.5),
                vec3(x + 0.012, -0.4, 0.5),
                vec3(x + 0.012, 3.8, 0.5),
                vec3(x, 3.8, 0.5),
            ],
            [grid; 4],
        );
    }
    for j in 0..18 {
        let y = -0.4 + j as f32 * 0.24;
        b.quad(
            [
                vec3(-3.6, y, 0.5),
                vec3(3.6, y, 0.5),
                vec3(3.6, y + 0.012, 0.5),
                vec3(-3.6, y + 0.012, 0.5),
            ],
            [grid; 4],
        );
    }
    // Floor
    let floor_far = Color::new(0.05, 0.1, 0.13, 1.);
    let floor_near = Color::new(0.03, 0.06, 0.08, 1.);
    b.quad(
        [
            vec3(-4., 0., 0.4),
            vec3(4., 0., 0.4),
            vec3(4., 0., 5.4),
            vec3(-4., 0., 5.4),
        ],
        [floor_near, floor_near, floor_far, floor_far],
    );
    // Light pool under the hero
    for k in 0..5 {
        let r = 1.6 - k as f32 * 0.26;
        let a = 0.035 + k as f32 * 0.02;
        b.quad(
            [
                vec3(-r, 0.012, 2.05 - r * 0.8),
                vec3(r, 0.012, 2.05 - r * 0.8),
                vec3(r, 0.012, 2.05 + r * 0.8),
                vec3(-r, 0.012, 2.05 + r * 0.8),
            ],
            [Color::new(0.5, 0.75, 0.78, a); 4],
        );
    }
    b
}

fn studio_fx() -> Batch {
    let mut b = Batch::new();
    b.unlit = true;
    // Rim light bars behind the figure
    for (x, c) in [(-1.45f32, 0.85f32), (1.55, 0.6)] {
        let col = Color::new(0.95 * c, 0.7 * c, 0.45 * c, 0.55);
        b.quad(
            [
                vec3(x - 0.03, 0.3, 0.75),
                vec3(x + 0.03, 0.3, 0.75),
                vec3(x + 0.03, 2.7, 0.75),
                vec3(x - 0.03, 2.7, 0.75),
            ],
            [Color::new(col.r, col.g, col.b, 0.08); 4],
        );
    }
    // Soft key spotlight cone
    let cone = Color::new(0.7, 0.86, 0.9, 0.05);
    let top = vec3(0.4, 4.1, 1.4);
    let n = 12usize;
    for i in 0..n {
        let a0 = i as f32 / n as f32 * std::f32::consts::TAU;
        let a1 = (i + 1) as f32 / n as f32 * std::f32::consts::TAU;
        let r = 1.35;
        b.quad(
            [
                top,
                vec3(a0.cos() * r, 0.15, 2.05 + a0.sin() * r),
                vec3(a1.cos() * r, 0.15, 2.05 + a1.sin() * r),
                top,
            ],
            [cone, cone, cone, cone],
        );
    }
    b
}

fn plinth_mesh() -> Batch {
    let mut b = Batch::new();
    b.lighting = Lighting {
        key_dir: vec3(-0.4, 0.8, 0.5).normalize(),
        key_color: Color::new(0.8, 0.85, 0.85, 1.),
        sky: Color::new(0.3, 0.42, 0.45, 1.),
        ground: Color::new(0.12, 0.17, 0.19, 1.),
        rim: Color::new(0.4, 0.6, 0.62, 1.),
        lights: vec![],
        solids: Default::default(),
        fog: Color::new(0.1, 0.15, 0.18, 1.),
        fog_density: 0.,
    };
    b.drum(
        vec3(0., 0., 2.05),
        vec2(0.73, 0.73),
        0.065,
        1.,
        36,
        0x3a4c52,
    );
    b.drum(
        vec3(0., 0.065, 2.05),
        vec2(0.68, 0.68),
        0.012,
        1.,
        36,
        0x2b3a40,
    );
    b
}

fn studio(hero: &[(Mesh, OperatorPart)], t: f32, g: &Game, style: &WeaponCustom) {
    thread_local! {
        static STUDIO: Batch = studio_mesh();
        static STUDIO_FX: Batch = studio_fx();
        static PLINTH: Batch = plinth_mesh();
    }
    STUDIO.with(Batch::draw);
    PLINTH.with(Batch::draw);
    if g.mode == Mode::Pause {
        portrait::draw(hero, g, t, style);
        STUDIO_FX.with(Batch::draw);
        return;
    }
    let breath = (t * 1.4).sin();
    let sway = (t * 0.55).sin();
    let m = Mat4::from_translation(vec3(0., 0.077 + breath * 0.004, 2.05))
        * Mat4::from_rotation_y(-0.18 + (t * 0.22).sin() * 0.16)
        * Mat4::from_rotation_z(sway * 0.007)
        * Mat4::from_scale(vec3(1., 1. + breath * 0.003, 1.));
    transformed(m, || {
        for (mesh, _) in hero {
            draw_mesh(mesh);
        }
    });
    STUDIO_FX.with(Batch::draw);
}

fn render(
    g: &Game,
    scene: &mut scenery::Environment,
    free: &mut free::World,
    hero: &[(Mesh, OperatorPart)],
    post: &Post,
    p: &Profile,
    armory: &ArmoryView,
) {
    let quality = p.quality.min(3);
    let quality = quality as usize;
    let fx = p.fx;
    let shadows = fx & profile::FX_SHADOWS != 0;
    let detail = fx & profile::FX_TEXTURES != 0;
    let reflections = fx & profile::FX_REFLECTIONS != 0;
    let particles = fx & profile::FX_PARTICLES != 0;
    let atmosphere = fx & profile::FX_ATMOSPHERE != 0;
    let live = matches!(g.mode, Mode::Live | Mode::Down);
    let t = get_time() as f32;
    let op = &OPS[g.op.min(OPS.len() - 1)];
    let (rw, rh) = post.size();
    let mut camera = Camera3D {
        up: Vec3::Y,
        z_near: 0.035,
        z_far: 152.,
        aspect: Some(rw / rh),
        render_target: Some(post.rt.clone()),
        ..Default::default()
    };
    if live {
        if !g.free && reflections {
            scene.update(t);
        }
        let (cam_pos, cam_dir, cam_up, _, fov_deg) = g.camera();
        let fov = fov_deg.to_radians();
        camera.position = cam_pos;
        camera.target = cam_pos + cam_dir;
        camera.up = cam_up;
        camera.fovy = fov;
        let sky = if g.free { free.theme.sky_top } else { op.sky };
        set_camera(&camera);
        clear_background(ink(sky));
        let projection = macroquad::camera::Camera::matrix(&camera);
        // Shorten the culling volume without clipping the enclosing sky.
        let view = if p.video.distance() < camera.z_far {
            let far = camera.z_far;
            camera.z_far = p.video.distance();
            let v = Frustum::from_matrix(macroquad::camera::Camera::matrix(&camera));
            camera.z_far = far;
            v
        } else {
            Frustum::from_matrix(projection)
        };
        if g.free {
            free.sync(&view, g.p, &g.site.blocks);
            free.draw(&view, cam_pos, &g.site.damage, p, projection, &post.rt);
        } else {
            let surface = surfaces::Scene::new(projection, cam_pos, &scene.lighting, p, g.op != 1);
            architecture::Architecture::draw(
                std::iter::once(&scene.base).chain(detail.then_some(&scene.trim)),
                &view,
                &surface,
                &post.rt,
            );
            if reflections {
                if let Some(w) = &scene.water {
                    w.draw();
                }
            }
            surface.road(|| scene.paving.draw(&g.site.damage.craters));
            scene.crates.draw(&view, detail, &g.site.damage);
            if scene.lighting.solids.as_ref() != g.site.blocks.as_slice() {
                scene.lighting.solids = g.site.blocks.as_slice().into();
            }
            for sign in &scene.signs {
                draw_mesh(sign);
            }
            if atmosphere {
                scene.glow.draw(&view);
            }
            transformed(Mat4::from_translation(cam_pos), || draw_mesh(&scene.sky));
            landmarks::animate(g.op, t, detail, atmosphere, &scene.theme);
            if atmosphere {
                scene.halo.draw(&view);
            }
        }
        let lighting = if g.free {
            &free.lighting
        } else {
            &scene.lighting
        };
        let frame = rig::View {
            projection,
            target: &post.rt,
            eye: cam_pos,
        };
        let lod = if detail {
            [1.32, 1.15, 1., 0.82][quality]
        } else {
            1.32
        };
        let projection_scale = lod * (fov * 0.5).tan() * 720. / (0.7 * rh);
        for e in &g.guards {
            if view.intersects(e.p + Vec3::Y * 0.9, vec3(1.65, 1.3, 1.65)) {
                let hidden = if g.free {
                    campaign::hidden_guard(&g.site.blocks, cam_pos, e.p)
                } else {
                    campaign::hidden_guard(g.site.structures(), cam_pos, e.p)
                };
                if !hidden {
                    actors::guard(e, g.timer, &frame, lighting, projection_scale, shadows);
                }
            }
        }
        drone::draw(&g.drone, g.timer, cam_pos);
        if particles {
            fx::trails(&g.tracers, cam_pos, &g.site.damage, &view);
        }
        let body = Mat4::from_translation(g.p - g.dir() * 0.22)
            * Mat4::from_rotation_y(std::f32::consts::PI - g.yaw)
            * Mat4::from_scale(vec3(1., (g.height / 1.55).max(0.65), 1.));
        if g.pitch < -0.55 {
            transformed(body, || {
                for (m, leg) in hero {
                    if *leg == OperatorPart::Legs {
                        draw_mesh(m);
                    }
                }
            });
        }
        // Objective marker: pulsing golden diamond (campaign only).
        if !g.free {
            let target = g.destination() + Vec3::Y * (2.45 + (g.timer * 2.).sin() * 0.12);
            let spin = g.timer * 0.8;
            for j in 0..4 {
                let corner = |k: usize| {
                    let a = k as f32 * std::f32::consts::FRAC_PI_2 + spin;
                    target + vec3(a.cos() * 0.24, a.sin() * 0.24, 0.)
                };
                draw_line_3d(corner(j), corner(j + 1), ink(0xffe6a1));
            }
        }
        actors::airborne(&g.shells);
        let style = &p.custom.weapons[g.gun.min(GUN_COUNT - 1)];
        if g.debug_cam.is_none() && g.scope() < 0.5 {
            actors::viewmodel(g, t, &frame, cam_dir, cam_up, lighting, style);
        }
        if particles && atmosphere && (g.free || matches!(g.op, 0 | 2 | 3)) {
            fx::precipitation(cam_pos, cam_dir, g.timer, !g.free && g.op == 3, quality);
        }
        if particles {
            burst::draw(&g.blasts, &g.particles, &camera, detail);
        }
        set_default_camera();
        let hurt = (g.hurt / 0.34).clamp(0., 1.) * 0.85
            + if g.hp < 30. {
                (1. - g.hp / 30.).clamp(0., 1.) * 0.35
            } else {
                0.
            };
        let theme = if g.free { &free.theme } else { &scene.theme };
        let params = PostParams {
            time: t,
            dust: if particles { theme.dust } else { 0. },
            vignette: theme.grade[3],
            sat: theme.grade[2],
            lift: theme.grade[0],
            gain: theme.grade[1],
            hurt,
        };
        post.present(&params, quality as u8, p.video.0[1]);
        if particles {
            // Screen-space light bloom and particles.
            let steady = if g.free { &free.glows } else { &scene.glows };
            fx::draw_glows(steady, &camera, &g.site.blocks);
            let glows = &mut scene.transient;
            glows.clear();
            for e in &g.guards {
                if e.flash > 0. && e.hp > 0. {
                    let mp = e.muzzle();
                    let k = (e.flash / 0.12).clamp(0., 1.);
                    glows.push((mp, 0.55 + k * 0.3, Color::new(1., 0.82, 0.5, k)));
                }
            }
            // Burning Molotov pools: several soft orange bloom points per patch.
            for f in &g.fires {
                let fade = (f.life / f.max).clamp(0., 1.);
                let a = (0.22 + 0.62 * fade).min(1.);
                let flicker = 0.9 + 0.1 * (t * 11. + f.p.x * 3. + f.p.z * 5.).sin();
                glows.push((
                    f.p + Vec3::Y * 0.55,
                    f.radius * 0.72 * flicker,
                    Color::new(1., 0.52, 0.18, a),
                ));
                for k in 0..4 {
                    let ang =
                        k as f32 * std::f32::consts::FRAC_PI_2 + (t * 1.7 + f.p.x).sin() * 0.4;
                    let r =
                        f.radius * (0.36 + 0.2 * ((t * 5.3 + k as f32 * 1.9).sin() * 0.5 + 0.5));
                    let sample = f.p
                        + vec3(
                            ang.cos() * r,
                            0.35 + 0.2 * ((t * 7. + k as f32).sin() * 0.5 + 0.5),
                            ang.sin() * r,
                        );
                    if campaign::obstruction(&g.site.blocks, f.p, sample).is_some() {
                        continue;
                    }
                    glows.push((
                        sample,
                        f.radius * 0.34 * flicker,
                        Color::new(1., 0.68, 0.28, a * 0.8),
                    ));
                }
            }
            for b in &g.blasts {
                let k = (b.life / b.max).clamp(0., 1.);
                let radius = match b.kind {
                    BlastKind::Frag => 1.35,
                    BlastKind::Rocket => 2.45,
                    BlastKind::Bottle => 1.02,
                };
                glows.push((
                    b.p + Vec3::Y * 0.19,
                    radius * (1.45 - k * 0.5),
                    Color::new(1., 0.61, 0.24, k * k * 0.76),
                ));
            }
            // In-flight ordnance carries its own small marker light.
            for s in &g.shells {
                let col = if s.kind == sim::SHELL_MOLOTOV {
                    Color::new(1., 0.56, 0.2, 0.85)
                } else {
                    Color::new(1., 0.82, 0.54, 0.5)
                };
                glows.push((s.p, 0.34, col));
            }
            if g.flash > 0. {
                let mp = actors::vm_muzzle(g, cam_pos, cam_dir, cam_up);
                let k = (g.flash / 0.065).clamp(0., 1.);
                glows.push((mp, 0.4, Color::new(1., 0.85, 0.55, k * 0.95)));
            }
            fx::draw_glows(glows, &camera, &g.site.blocks);
            fx::draw_overlay(&g.particles, &camera, &g.site.blocks);
            if g.gun == SWORD && g.melee_t > 0. && g.debug_cam.is_none() {
                fx::sword_flash(SWING_DURATION - g.melee_t, g.blade_contact);
            }
        }
    } else if g.mode == Mode::Armory {
        // Interactive turntable: dark stage behind the armoury panels.
        camera.position = vec3(0., 0.55, 5.0);
        camera.target = vec3(0., 0.03, 0.);
        camera.fovy = 26f32.to_radians();
        camera.z_near = 0.05;
        camera.z_far = 40.;
        set_camera(&camera);
        clear_background(ink(0x0b151d));
        thread_local! {static BACK:Batch=workshop();}
        BACK.with(Batch::draw);
        let floor = ink(0x2a4650);
        let bright = ink(0x8f6b3d);
        for i in 0..32 {
            let a0 = i as f32 * std::f32::consts::TAU / 32.;
            let a1 = (i as f32 + 1.) * std::f32::consts::TAU / 32.;
            draw_line_3d(
                vec3(a0.cos() * 1.42, -0.64, a0.sin() * 1.42),
                vec3(a1.cos() * 1.42, -0.64, a1.sin() * 1.42),
                floor,
            );
        }
        for k in 0..4 {
            let a = k as f32 * std::f32::consts::FRAC_PI_2 + armory.yaw * 0.25;
            draw_line_3d(
                vec3(a.cos() * 0.32, -0.64, a.sin() * 0.32),
                vec3(a.cos() * 1.1, -0.64, a.sin() * 1.1),
                bright2(bright, 0.35),
            );
        }
        let gun = armory.gun.min(GUN_COUNT - 1);
        let style = &p.custom.weapons[gun];
        actors::armory_preview(
            gun,
            style,
            armory.yaw,
            armory.pitch,
            armory.zoom,
            &rig::View {
                projection: macroquad::camera::Camera::matrix(&camera),
                target: &post.rt,
                eye: camera.position,
            },
        );
        set_default_camera();
        let params = PostParams {
            time: t,
            dust: 0.,
            vignette: 0.34,
            sat: 1.06,
            lift: 0.012,
            gain: 1.04,
            hurt: 0.,
        };
        post.present(&params, quality as u8, p.video.0[1]);
    } else {
        camera.position = vec3(-0.88, 1.35, 5.48);
        camera.target = vec3(-0.88, 1.01, 2.0);
        camera.fovy = 39f32.to_radians();
        if g.mode == Mode::Pause {
            portrait::camera(&mut camera);
        }
        set_camera(&camera);
        clear_background(ink(0x2a4a66));
        let style = &p.custom.weapons[g.gun.min(GUN_COUNT - 1)];
        studio(hero, t, g, style);
        set_default_camera();
        let params = PostParams {
            time: t,
            dust: 0.,
            vignette: 0.44,
            sat: 1.05,
            lift: 0.012,
            gain: 1.03,
            hurt: 0.,
        };
        post.present(&params, p.quality, p.video.0[1]);
    }
}
fn bright2(c: Color, k: f32) -> Color {
    Color::new(c.r * k, c.g * k, c.b * k, 1.)
}
#[cfg(windows)]
fn keep_awake() {
    #[link(name = "kernel32")]
    extern "system" {
        fn SetThreadExecutionState(flags: u32) -> u32;
    }
    unsafe {
        SetThreadExecutionState(0x8000_0001);
    }
}
#[cfg(not(windows))]
fn keep_awake() {}
#[cfg(windows)]
fn focused() -> bool {
    #[link(name = "user32")]
    extern "system" {
        fn GetForegroundWindow() -> usize;
        fn GetWindowThreadProcessId(hwnd: usize, id: *mut u32) -> u32;
    }
    let mut id = 0;
    unsafe {
        GetWindowThreadProcessId(GetForegroundWindow(), &mut id);
    }
    id == std::process::id()
}
#[cfg(not(windows))]
fn focused() -> bool {
    true
}
fn write_timings(path: std::path::PathBuf, quality: u8, times: &mut [f32]) {
    times.sort_by(f32::total_cmp);
    let count = times.len();
    let mean = times.iter().sum::<f32>() / count as f32;
    let tail = &times[count - count.div_ceil(100)..];
    let low = 1000. * tail.len() as f32 / tail.iter().sum::<f32>();
    let percentile = |pct: usize| times[(count - 1) * pct / 100];
    let slow = times.iter().filter(|&&ms| ms > 1000. / 30.).count();
    let (w, h) = macroquad::miniquad::window::screen_size();
    let preset = profile::QUALITY[quality as usize];
    let report=format!(
        "{w}x{h}, {preset} detail, {count} frames across five sites\nmean {:.1} FPS\n1% low {low:.1} FPS\nmedian {:.2} ms\np95 {:.2} ms\np99 {:.2} ms\nframes below 30 FPS {slow}\n",
        1000./mean,percentile(50),percentile(95),percentile(99)
    );
    std::fs::write(path, report).unwrap();
}

#[macroquad::main(window)]
async fn main() {
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--bake-surfaces")
    {
        let path = std::env::args_os()
            .nth(2)
            .expect("Baked texture output directory");
        scenery::bake_surfaces(std::path::Path::new(&path)).expect("Bake scenery textures");
        return;
    }
    let bench = std::env::args_os()
        .nth(1)
        .filter(|s| s == "--render-check")
        .and_then(|_| std::env::args_os().nth(2))
        .map(std::path::PathBuf::from);
    let path = bench
        .as_ref()
        .map(|dir| dir.join("check-profile.txt"))
        .unwrap_or_else(Profile::path);
    let mut p = if bench.is_some() {
        Profile::default()
    } else {
        Profile::read(&path)
    };
    if let Some(dir) = &bench {
        std::fs::create_dir_all(dir).expect("capture directory");
        keep_awake();
    }
    if bench.is_some() && std::env::args_os().any(|a| a == "--reduced") {
        p.small = true;
        p.quality = 0;
    }
    if bench.is_some() {
        for (i, name) in profile::QUALITY.iter().enumerate() {
            if std::env::args_os().any(|a| a == format!("--{}", name.to_lowercase()).as_str()) {
                p.quality = i as u8;
            }
        }
        p.fx = profile::preset_flags(p.quality);
        p.video = profile::Video::preset(p.quality);
    }
    if p.small {
        request_new_screen_size(960. / screen_dpi_scale(), 540. / screen_dpi_scale());
    }
    let mut g = Game::new_with(p.op, p.checkpoints[p.op], p.difficulty);
    g.mode = Mode::Desk;
    let mut app = App::new();
    app.insert_resource(g)
        .insert_resource(Controls::default())
        .add_systems(Update, sim::update);
    let hero = operator();
    burst::preload();
    let (w, h) = macroquad::miniquad::window::screen_size();
    let mut post = Post::new(w.max(1.) as u32, h.max(1.) as u32);
    let mut pacing = FrameStats::default();
    let mut scene_id = p.op.min(MISSIONS - 1);
    let mut scene = scenery::build(scene_id, &campaign::site(scene_id));
    let mut free_world = free::World::new();
    let mut audio = sound::Audio::new().await;
    let mut hud = Hud::new();
    let mut back = Mode::Desk;
    let mut armory_back = Mode::Desk;
    let mut armory = ArmoryView::default();
    let mut turntable = armory;
    let mut last_mouse = mouse_position();
    let mut grabbed = false;
    let mut suppress_look = true;
    let mut save_error = false;
    let mut frame = 0;
    let mut times = Vec::new();
    let gallery = bench.is_some() && std::env::args_os().any(|a| a == "--gallery");
    let fixed = bench.is_some() && std::env::args_os().any(|a| a == "--fixed");
    let mut bench_ctrl = Controls::default();
    if let Some(dir) = bench
        .as_ref()
        .filter(|_| std::env::args_os().any(|a| a == "--gear"))
    {
        // Fixed steps keep contact and detonation captures independent of GPU speed.
        let input = Controls {
            dt: 1. / 120.,
            ..Default::default()
        };
        for id in 0..GUN_COUNT {
            let mut g = Game::new(0, 0);
            g.p = vec3(-2., 0., -13.);
            g.yaw = -0.48;
            g.gun = id;
            g.guards.clear();
            g.mode = Mode::Pause;
            g.drone.active = true;
            let mut armory_view = ArmoryView::default();
            let mut capture = |g: &Game, name: &str| {
                render(
                    g,
                    &mut scene,
                    &mut free_world,
                    &hero,
                    &post,
                    &p,
                    &armory_view,
                );
                hud.resize();
                hud.overlay(g, &p, 0., &mut armory_view);
                get_screen_data()
                    .export_png(dir.join(format!("{name}-{}.png", id + 1)).to_str().unwrap());
            };
            capture(&g, "pause");
            next_frame().await;
            g.mode = Mode::Live;
            g.drone.active = false;
            capture(&g, "grip");
            next_frame().await;
            // Staged poses use the normal player camera, materials and HUD.
            // Keep all readbacks outside the settled and combat timing windows.
            if gallery {
                g.switch_t = 0.083;
                capture(&g, "draw");
                next_frame().await;
                g.switch_t = 0.;
                g.inspect = 1.;
                capture(&g, "inspect");
                next_frame().await;
                g.inspect = 0.;
                if id == SWORD {
                    g.walk = 1.23;
                    g.vel = Vec3::NEG_Z * 3.5;
                    capture(&g, "walk");
                    next_frame().await;
                    g.sprint_f = 1.;
                    capture(&g, "run");
                    next_frame().await;
                    g.sprint_f = 0.;
                    g.vel = Vec3::ZERO;
                    g.aim = 1.;
                    capture(&g, "guard");
                    next_frame().await;
                    g.parry = 0.19;
                    capture(&g, "parry");
                    next_frame().await;
                    g.parry = 0.;
                    g.aim = 0.;
                    g.melee_t = 0.143;
                    capture(&g, "recover");
                    next_frame().await;
                    g.melee_t = 0.;
                } else if matches!(id, FRAG | MOLOTOV) {
                    g.throw_t = THROW_DURATION - 0.108;
                    capture(&g, "wind");
                    next_frame().await;
                    g.throw_t = THROW_DURATION - 0.265;
                    g.mags[id] = 0;
                    capture(&g, "release");
                    next_frame().await;
                    g.throw_t = 0.;
                    capture(&g, "empty");
                    next_frame().await;
                    g.mags[id] = GUNS[id].1;
                } else if id == RPG {
                    g.throw_t = 0.46;
                    g.mags[id] = 1;
                    capture(&g, "rocket");
                    next_frame().await;
                    g.throw_t = 0.;
                    g.mags[id] = GUNS[id].1;
                } else {
                    g.mags[id] = GUNS[id].1 / 2;
                    g.loading = GUNS[id].4 * if id == SHOTGUN { 0.55 } else { 0.285 };
                    capture(&g, "feed");
                    next_frame().await;
                    g.loading = 0.;
                    g.mags[id] = GUNS[id].1;
                    if id == SHOTGUN {
                        g.bolt = 0.38;
                        capture(&g, "pump");
                        next_frame().await;
                        g.bolt = 0.;
                    }
                }
            }
            if id < SWORD || id == SHOTGUN {
                continue;
            }
            if id == SWORD {
                g.melee_t = SWING_DURATION - CONTACT_TIME;
                g.blade_contact = true;
                capture(&g, "strike");
                next_frame().await;
            } else {
                let kind = [SHELL_FRAG, SHELL_MOLOTOV, SHELL_RPG][id - FRAG];
                g.shells.push(Shell {
                    kind,
                    p: g.p + g.dir() * 6. + Vec3::Y * 0.1,
                    v: -Vec3::Y * 6.,
                    fuse: if id == FRAG { 0.005 } else { 1. },
                    spin: 0.,
                    orientation: Quat::IDENTITY,
                });
                for step in 1..=64 {
                    sim::tick(&mut g, &input);
                    if step == 14 || step == 64 {
                        capture(&g, if step == 14 { "burst" } else { "after" });
                        next_frame().await;
                    }
                }
            }
        }
        // `--gear` captures the arsenal first, then continues into the full
        // render check so one launch produces both sets of evidence.
    }
    let mut last_present = std::time::Instant::now();
    loop {
        let was_live = app.world().resource::<Game>().mode == Mode::Live;
        if was_live && bench.is_none() && !focused() {
            app.world_mut().resource_mut::<Game>().mode = Mode::Pause;
        }
        let input = controls(&p, !grabbed || suppress_look);
        suppress_look = false;
        *app.world_mut().resource_mut::<Controls>() = if bench.is_some() {
            bench_ctrl.dt = if fixed { 1. / 60. } else { get_frame_time() };
            bench_ctrl.clone()
        } else {
            input
        };
        app.update();
        let mut g = app.world_mut().resource_mut::<Game>();
        audio.update(&g, p.volume, get_frame_time());
        g.cues.clear();
        if g.save {
            p.started = true;
            p.op = g.op;
            if g.mode == Mode::Report {
                p.record(g.op, g.score);
                p.checkpoints[g.op] = 0;
            } else {
                p.checkpoints[g.op] = g.stage;
            }
            save_error = p.write(&path).is_err();
            g.save = false;
        }
        if !g.free && g.op != scene_id {
            scene_id = g.op;
            scene = scenery::build(g.op, &g.site);
        }
        let limit = if bench.is_some() {
            0
        } else if !focused() {
            15
        } else if g.mode != Mode::Live {
            match p.video.limit() {
                0 => 60,
                n => n.min(60),
            }
        } else {
            p.video.limit()
        };
        let adaptive =
            !fixed && g.mode == Mode::Live && p.video.0[0] == 0 && (limit == 0 || limit >= 60);
        pacing.sample(get_frame_time(), adaptive);
        let (w, h) = macroquad::miniquad::window::screen_size();
        let scale = if matches!(g.mode, Mode::Live | Mode::Down) {
            p.video.scale(if adaptive { pacing.scale() } else { 1. })
        } else {
            1.
        };
        post.resize(
            (w * scale).round().max(1.) as u32,
            (h * scale).round().max(1.) as u32,
        );
        hud.resize();
        // Turntable gestures: drag inside the centre preview to orbit and use
        // the wheel to zoom. Nothing here touches the persisted profile.
        let mouse = mouse_position();
        if g.mode == Mode::Armory {
            if hud.preview_hit(mouse.0, mouse.1) {
                let wheel = mouse_wheel().1;
                if wheel != 0. {
                    armory.zoom_by(wheel);
                }
                if is_mouse_button_down(MouseButton::Left) {
                    if armory.dragging {
                        armory.drag(vec2(mouse.0 - last_mouse.0, mouse.1 - last_mouse.1));
                    }
                    armory.dragging = true;
                } else {
                    armory.dragging = false;
                }
            } else {
                armory.dragging = false;
            }
        }
        last_mouse = mouse;
        if g.mode == Mode::Armory {
            let old = turntable;
            turntable = armory;
            if bench.is_none() {
                let alpha = 1. - (-get_frame_time().min(0.1) * 19.).exp();
                turntable.yaw = old.yaw + (armory.yaw - old.yaw) * alpha;
                turntable.pitch = old.pitch + (armory.pitch - old.pitch) * alpha;
                turntable.zoom = old.zoom + (armory.zoom - old.zoom) * alpha;
            }
        }
        render(
            &g,
            &mut scene,
            &mut free_world,
            &hero,
            &post,
            &p,
            &turntable,
        );
        hud.resize();
        let mut a = hud.overlay(
            &g,
            &p,
            if bench.is_some() { 0. } else { pacing.fps },
            &mut armory,
        );
        if g.mode == Mode::Live && is_key_pressed(KeyCode::F2) {
            a = Action::Settings;
        }
        if save_error {
            draw_text(
                "Checkpoint write failed. Check free space and profile access.",
                16.,
                screen_height() - 10.,
                20.,
                YELLOW,
            );
        }
        if is_key_pressed(KeyCode::Escape) {
            a = match g.mode {
                Mode::Desk => Action::Quit,
                Mode::Settings => Action::Back,
                Mode::Brief => {
                    if g.free {
                        Action::Desk
                    } else {
                        Action::OpenSelect
                    }
                }
                Mode::Select | Mode::Down | Mode::End => Action::Desk,
                Mode::Armory => Action::CloseArmory,
                Mode::Pause => Action::Play,
                Mode::Live => {
                    g.mode = Mode::Pause;
                    Action::None
                }
                _ => Action::None,
            };
        }
        if a != Action::None {
            audio.trigger(Cue::Key, 1.);
        }
        match a {
            Action::Quit => break,
            Action::Settings => {
                back = g.mode;
                g.mode = Mode::Settings;
            }
            Action::Back => g.mode = back,
            Action::Desk => g.mode = Mode::Desk,
            Action::OpenSelect => g.mode = Mode::Select,
            Action::FreeRoam => {
                *g = Game::new_freeroam(p.difficulty);
            }
            Action::Mission(i) => {
                let i = i.min(MISSIONS - 1);
                *g = Game::new_with(i, p.checkpoints[i], p.difficulty);
            }
            Action::RestartMission => {
                if g.free {
                    *g = Game::new_freeroam(p.difficulty);
                    g.mode = Mode::Live;
                } else {
                    *g = Game::new_with(g.op, 0, p.difficulty);
                    p.op = g.op;
                    p.checkpoints[g.op] = 0;
                    g.mode = Mode::Live;
                    save_error = p.write(&path).is_err();
                }
            }
            Action::Difficulty(d) => {
                p.difficulty = d.min(2);
                if g.mode == Mode::Brief {
                    if g.free {
                        *g = Game::new_freeroam(p.difficulty);
                    } else {
                        let (op, stage) = (g.op, g.stage);
                        *g = Game::new_with(op, stage, p.difficulty);
                    }
                } else if g.difficulty != p.difficulty {
                    g.set_difficulty(p.difficulty);
                }
                save_error = p.write(&path).is_err();
            }
            Action::Advance => {
                if g.op + 1 >= MISSIONS {
                    g.mode = Mode::End;
                } else {
                    let next = g.op + 1;
                    *g = Game::new_with(next, p.checkpoints[next], p.difficulty);
                }
            }
            Action::Play => {
                if g.mode == Mode::Down {
                    if g.free {
                        *g = Game::new_freeroam(p.difficulty);
                    } else {
                        *g = Game::new_with(g.op, g.stage, p.difficulty);
                    }
                }
                if g.mode == Mode::Brief && !g.free {
                    p.started = true;
                    p.op = g.op;
                    p.checkpoints[g.op] = g.stage;
                    save_error = p.write(&path).is_err();
                }
                g.mode = Mode::Live;
            }
            Action::Detail | Action::Volume | Action::Sens | Action::Size => {
                match a {
                    Action::Detail => {
                        p.quality = (p.quality + 1) % 4;
                        // A new base preset resets any granular overrides.
                        p.fx = profile::preset_flags(p.quality);
                        p.video = profile::Video::preset(p.quality);
                    }
                    Action::Volume => {
                        p.volume = (p.volume + 1) % 5;
                        audio.set_volume(p.volume);
                    }
                    Action::Sens => p.sens = (p.sens + 1) % 5,
                    Action::Size => {
                        p.small = !p.small;
                        let (w, h) = if p.small { (960., 540.) } else { (1280., 720.) };
                        request_new_screen_size(w / screen_dpi_scale(), h / screen_dpi_scale());
                    }
                    _ => {}
                }
                save_error = p.write(&path).is_err();
            }
            Action::OpenArmory => {
                armory_back = if matches!(g.mode, Mode::Armory) {
                    Mode::Desk
                } else {
                    g.mode
                };
                if armory_back == Mode::Pause {
                    armory.select_gun(g.gun);
                }
                armory.dragging = false;
                turntable = armory;
                turntable.yaw -= 0.42;
                turntable.zoom *= 0.83;
                armory.gun = armory.gun.min(GUN_COUNT - 1);
                armory.slot = customization::slots(armory.gun)[0];
                g.mode = Mode::Armory;
            }
            Action::CloseArmory => {
                g.mode = if matches!(armory_back, Mode::Armory) {
                    Mode::Desk
                } else {
                    armory_back
                };
            }
            Action::ArmorySet(slot, value) => {
                let gun = armory.gun.min(GUN_COUNT - 1);
                p.custom.weapons[gun].set(slot, value);
                save_error = p.write(&path).is_err();
            }
            Action::ArmorySavePreset(i) => {
                p.custom.save_preset(i);
                save_error = p.write(&path).is_err();
            }
            Action::ArmoryLoadPreset(i) => {
                if p.custom.load_preset(i) {
                    save_error = p.write(&path).is_err();
                }
            }
            Action::ArmoryClearPreset(i) => {
                p.custom.clear_preset(i);
                save_error = p.write(&path).is_err();
            }
            Action::ArmoryReset => {
                p.custom.reset();
                save_error = p.write(&path).is_err();
            }
            Action::ArmoryResetGun => {
                let gun = armory.gun.min(GUN_COUNT - 1);
                p.custom.weapons[gun] = WeaponCustom::default();
                save_error = p.write(&path).is_err();
            }
            Action::ArmoryRandomize => {
                let gun = armory.gun.min(GUN_COUNT - 1);
                let seed = (frame as u32)
                    .wrapping_mul(2654435761)
                    .wrapping_add((get_time() * 1000.) as u32);
                customization::randomize_weapon(&mut p.custom.weapons[gun], gun, seed);
                save_error = p.write(&path).is_err();
            }
            Action::ArmoryResetView => armory.reset_view(),
            Action::Video(i) => {
                p.video.cycle(i);
                save_error = p.write(&path).is_err();
            }
            Action::Fx(i) => {
                if i < profile::FX_LABELS.len() {
                    p.fx ^= 1 << i;
                    save_error = p.write(&path).is_err();
                }
            }
            Action::FxReset => {
                p.fx = profile::preset_flags(p.quality);
                p.video = profile::Video::preset(p.quality);
                save_error = p.write(&path).is_err();
            }
            Action::None => {}
        }
        if let Some(dir) = &bench {
            frame += 1;
            if frame == 6 {
                g.mode = Mode::Select;
            }
            if frame == 8 {
                get_screen_data().export_png(dir.join("board.png").to_str().unwrap());
                g.mode = Mode::Brief;
            }
            if frame == 10 {
                get_screen_data().export_png(dir.join("brief.png").to_str().unwrap());
                g.mode = Mode::Desk;
            }
            if frame == 12 {
                get_screen_data().export_png(dir.join("desk.png").to_str().unwrap());
            }
            if frame == 13 {
                g.mode = Mode::Settings;
            }
            if frame == 14 {
                get_screen_data().export_png(dir.join("settings.png").to_str().unwrap());
            }
            if frame == 15 {
                g.mode = Mode::Armory;
                armory.gun = 0;
                armory.slot = customization::SLOT_FINISH;
                armory.yaw = -1.23;
                armory.pitch = 0.18;
                armory.zoom = 1.;
            }
            if frame == 17 {
                get_screen_data().export_png(dir.join("armory.png").to_str().unwrap());
                let sword = &mut p.custom.weapons[SWORD];
                sword.set(customization::SLOT_FINISH, 1);
                sword.set(customization::SLOT_PATTERN, 4);
                sword.set(customization::SLOT_ACCENT, 2);
                sword.set(customization::SLOT_BLADE, 2);
                sword.set(customization::SLOT_GUARD, 1);
                sword.set(customization::SLOT_WRAP, 1);
                armory.gun = SWORD;
                armory.slot = customization::SLOT_BLADE;
                armory.yaw = -1.17;
                armory.pitch = 0.2;
                armory.zoom = 0.95;
            }
            if frame == 20 {
                get_screen_data().export_png(dir.join("armory-sword.png").to_str().unwrap());
                let rifle = &mut p.custom.weapons[0];
                rifle.set(customization::SLOT_FINISH, 2);
                rifle.set(customization::SLOT_PATTERN, 2);
                rifle.set(customization::SLOT_ACCENT, 2);
                rifle.set(customization::SLOT_OPTIC, 2);
                rifle.set(customization::SLOT_MUZZLE, 1);
                rifle.set(customization::SLOT_RAIL, 1);
                rifle.set(customization::SLOT_MAG, 1);
                armory.gun = 0;
                armory.slot = customization::SLOT_OPTIC;
                armory.yaw = -1.22;
                armory.pitch = 0.22;
                armory.zoom = 1.05;
            }
            if frame == 23 {
                get_screen_data().export_png(dir.join("armory-rifle.png").to_str().unwrap());
                *g = Game::new(0, 0);
                g.mode = Mode::Live;
                g.p = vec3(-2., 0., -13.);
                g.yaw = -0.48;
            }
            if frame == 47 {
                get_screen_data().export_png(dir.join("field.png").to_str().unwrap());
            }
            if frame == 116 || frame == 176 {
                let op = if frame == 116 { 1 } else { 2 };
                *g = Game::new(op, 0);
                g.mode = Mode::Live;
                g.p = if op == 2 {
                    vec3(14., 0., -23.)
                } else {
                    vec3(2., 0., -13.)
                };
                g.yaw = if op == 2 { 1.38 } else { 0.2 };
            }
            if frame == 140 || frame == 200 {
                get_screen_data()
                    .export_png(dir.join(format!("site-{}.png", g.op + 1)).to_str().unwrap());
            }
            // Sample settled gameplay only. Readbacks and site loads belong to separate frames.
            if (60..110).contains(&frame)
                || (146..173).contains(&frame)
                || (207..230).contains(&frame)
                || (325..375).contains(&frame)
                || (400..450).contains(&frame)
            {
                times.push(get_frame_time() * 1000.);
            }
            if frame == 230 {
                // Animation review captures (outside the timed window).
                bench_ctrl = Controls::default();
                *g = Game::new(0, 0);
                g.mode = Mode::Live;
                g.p = vec3(0., 0., 4.);
                g.guards[1].p = vec3(0., 0., -30.);
                g.guards[1].home = vec3(0., 0., -30.);
                g.guards[1].yaw = 0.;
                g.guards[1].alert = 0.;
                g.guards[1].vel = Vec3::ZERO;
                let hp = g.guards[1].p;
                g.guards[1].stride.reset(hp, 0.);
                g.debug_cam = Some((vec3(4.0, 1.15, -29.6), vec3(0., 1.0, -30.), 46.));
            }
            if frame == 236 {
                get_screen_data().export_png(dir.join("guard-walk-a.png").to_str().unwrap());
            }
            if frame == 240 {
                get_screen_data().export_png(dir.join("guard-walk-b.png").to_str().unwrap());
            }
            if frame == 244 {
                get_screen_data().export_png(dir.join("guard-walk-c.png").to_str().unwrap());
            }
            if frame == 248 {
                get_screen_data().export_png(dir.join("guard-walk-d.png").to_str().unwrap());
                g.p = vec3(-5.5, 0., -30.5);
                g.yaw = 1.66;
                g.guards[1].alert = 5.;
                g.guards[1].look = vec2(0., 0.);
                g.debug_cam = Some((
                    g.guards[1].p + vec3(-2.2, 1.55, -0.75),
                    g.guards[1].p + Vec3::Y * 1.35,
                    38.,
                ));
            }
            if frame == 255 {
                let head = actors::guard_pose(&g.guards[1], g.timer).bones[1];
                let target = head.transform_point3(vec3(0., 0.105, 0.));
                let front = head.transform_vector3(vec3(0.35, 0.04, -1.)).normalize();
                g.debug_cam = Some((target + front * 1.35, target, 38.));
            }
            if frame == 256 {
                get_screen_data().export_png(dir.join("guard-aim.png").to_str().unwrap());
                g.guards[1].hp = 0.;
                g.guards[1].dead_t = 0.4;
                g.guards[1].fallen = 0.85;
                g.guards[1].death = 0;
            }
            if frame == 262 {
                get_screen_data().export_png(dir.join("guard-dead.png").to_str().unwrap());
                g.debug_cam = None;
                *g = Game::new(0, 0);
                g.mode = Mode::Live;
                g.p = vec3(-2., 0., -13.);
                g.yaw = -0.48;
                bench_ctrl.aim = true;
            }
            if frame == 272 {
                get_screen_data().export_png(dir.join("ads.png").to_str().unwrap());
                bench_ctrl.aim = false;
                bench_ctrl.fire = true;
            }
            if frame == 273 {
                bench_ctrl.fire = false;
            }
            if frame == 274 {
                get_screen_data().export_png(dir.join("fire.png").to_str().unwrap());
                bench_ctrl.switch = Some(SWORD);
            }
            if frame == 275 {
                bench_ctrl.switch = None;
            }
            if frame == 285 {
                g.switch_t = 0.;
                g.cool = 0.;
            }
            if frame == 286 {
                get_screen_data().export_png(dir.join("sword.png").to_str().unwrap());
                bench_ctrl.fire = true;
            }
            if frame == 287 {
                bench_ctrl.fire = false;
                g.melee_t = SWING_DURATION - CONTACT_TIME + 0.012;
            }
            if frame == 288 {
                get_screen_data().export_png(dir.join("sword-slash.png").to_str().unwrap());
                bench_ctrl = Controls::default();
                *g = Game::new(0, 0);
                g.mode = Mode::Live;
                g.p = vec3(-2., 0., -13.);
                g.yaw = -0.48;
                g.loading = 0.85;
                g.reload_empty = false;
            }
            if frame == 289 {
                // Third strike of the combo: the overhead chop at contact.
                g.loading = 0.;
                g.gun = SWORD;
                g.combo = 3;
                g.overhead = true;
                g.switch_t = 0.;
                g.cool = 0.;
                g.melee_t = SWING_DURATION - CONTACT_TIME + 0.012;
            }
            if frame == 290 {
                get_screen_data().export_png(dir.join("sword-overhead.png").to_str().unwrap());
                g.gun = 0;
                g.loading = GUNS[0].4 * 0.60;
                g.melee_t = 0.;
                g.overhead = false;
                g.combo = 0;
            }
            if frame == 294 {
                get_screen_data().export_png(dir.join("reload.png").to_str().unwrap());
            }
            if frame == 295 {
                // Dry reload at the closing bolt rack. State is set on the
                // frame before each capture so the staged beat cannot finish
                // while an unrelated slow frame is still settling.
                g.loading = GUNS[0].4 * 0.10;
                g.reload_empty = true;
                g.reload_stage = 3;
            }
            if frame == 296 {
                get_screen_data().export_png(dir.join("reload-empty.png").to_str().unwrap());
                g.loading = 0.;
                g.reload_empty = false;
                g.reload_stage = 0;
            }
            if frame == 297 {
                g.gun = SHOTGUN;
                g.loading = GUNS[SHOTGUN].4 * 0.45;
                g.reload_empty = true;
                g.reload_stage = 2;
                g.mags[SHOTGUN] = 0;
            }
            if frame == 298 {
                get_screen_data().export_png(dir.join("reload-shotgun.png").to_str().unwrap());
                g.loading = 0.;
                g.reload_empty = false;
                g.reload_stage = 0;
                g.gun = 0;
                g.hp = 40.;
                g.healing = 0.6;
            }
            if frame == 300 {
                get_screen_data().export_png(dir.join("heal.png").to_str().unwrap());
                g.healing = 0.;
                g.sprint_f = 1.;
                g.walk = 1.2;
                g.vel = vec3(0., 0., -6.);
            }
            if frame == 305 {
                get_screen_data().export_png(dir.join("sprint.png").to_str().unwrap());
                g.sprint_f = 0.;
                g.vel = Vec3::ZERO;
                g.gun = 1;
            }
            if frame == 309 {
                get_screen_data().export_png(dir.join("finch.png").to_str().unwrap());
                g.gun = 2;
            }
            if frame == 313 {
                get_screen_data().export_png(dir.join("meridian.png").to_str().unwrap());
                g.aim = 1.;
                bench_ctrl.aim = true;
            }
            if frame == 315 {
                get_screen_data().export_png(dir.join("scope.png").to_str().unwrap());
                bench_ctrl = Controls::default();
                g.aim = 0.;
                g.bolt = 0.38;
            }
            if frame == 317 {
                get_screen_data().export_png(dir.join("bolt.png").to_str().unwrap());
                *g = Game::new_with(3, 0, 1);
                g.mode = Mode::Live;
                g.p = vec3(2., 0., -13.);
                g.yaw = 0.2;
            }
            if frame == 318 {
                // Mid-seat magazine captures: each firearm carries its own
                // insert kinematics (carbine forward rock, sniper lateral
                // pull, pistol straight strip).
                g.gun = 0;
                g.loading = GUNS[0].4 * 0.30;
                g.reload_stage = 0;
                g.reload_empty = false;
            }
            if frame == 319 {
                get_screen_data().export_png(dir.join("reload-insert.png").to_str().unwrap());
                g.gun = 2;
                g.loading = GUNS[2].4 * 0.30;
                g.reload_stage = 0;
                g.reload_empty = false;
            }
            if frame == 320 {
                get_screen_data().export_png(dir.join("reload-sniper.png").to_str().unwrap());
                g.gun = 1;
                g.loading = GUNS[1].4 * 0.26;
                g.reload_stage = 0;
                g.reload_empty = false;
            }
            if frame == 321 {
                get_screen_data().export_png(dir.join("reload-pistol.png").to_str().unwrap());
                g.gun = 0;
                g.loading = 0.;
                g.reload_stage = 0;
                g.reload_empty = false;
            }
            if frame == 378 {
                get_screen_data().export_png(dir.join("site-4.png").to_str().unwrap());
                *g = Game::new_with(4, 0, 1);
                g.mode = Mode::Live;
                g.p = vec3(14., 0., -23.);
                g.yaw = 1.38;
            }
            if frame == 453 {
                get_screen_data().export_png(dir.join("site-5.png").to_str().unwrap());
                write_timings(dir.join("frames.txt"), p.quality, &mut times);
                times.clear();
            }
            // Exercise the same movement, shooting and camera systems used by
            // the player. Keep screenshot readbacks out of this second run.
            if frame >= 453 {
                let elapsed = frame - 453;
                let local = elapsed % 200;
                let site = elapsed / 200;
                if site == MISSIONS {
                    write_timings(dir.join("combat.txt"), p.quality, &mut times);
                    break;
                }
                if local == 0 {
                    *g = Game::new(site, 0);
                    g.mode = Mode::Live;
                    bench_ctrl = Controls::default();
                }
                if local >= 20 {
                    assert_eq!(g.mode, Mode::Live);
                    times.push(get_frame_time() * 1000.);
                }
                bench_ctrl.walk = vec2(0.45 * (local as f32 * 0.055).sin(), 1.);
                bench_ctrl.look.x = 0.024 * (local as f32 * 0.038).cos();
                bench_ctrl.sprint = local < 45;
                bench_ctrl.aim = (74..116).contains(&local);
                bench_ctrl.fire = local >= 45;
            }
        }
        let live = g.mode == Mode::Live && bench.is_none();
        if live != grabbed {
            set_cursor_grab(live);
            show_mouse(!live);
            grabbed = live;
            suppress_look = true;
        }
        if limit > 0 {
            let interval = std::time::Duration::from_secs_f64(1. / limit as f64);
            if let Some(wait) = interval.checked_sub(last_present.elapsed()) {
                std::thread::sleep(wait);
            }
        }
        last_present = std::time::Instant::now();
        next_frame().await;
    }

    // Additional real simulation frames. These cannot contaminate either timing sample.
    if let Some(dir) = bench.as_ref().filter(|_| gallery) {
        next_frame().await;
        let mut duel = Game::new(0, 0);
        duel.mode = Mode::Live;
        duel.guards.truncate(1);
        duel.gun = SWORD;
        let position = duel.p - Vec3::Z * 2.2;
        let guard = &mut duel.guards[0];
        guard.p = position;
        guard.yaw = std::f32::consts::PI;
        guard.stride.reset(position, guard.yaw);
        guard.cd = 1.4;
        scene = scenery::build(0, &duel.site);
        for frame in 0..36 {
            for step in 0..6 {
                let input = Controls {
                    dt: 1. / 120.,
                    aim: frame < 7,
                    fire: (9..=27).contains(&frame),
                    walk: if (4..12).contains(&frame) {
                        Vec2::Y
                    } else {
                        Vec2::ZERO
                    },
                    look: if (5..11).contains(&frame) {
                        vec2(-0.003, 0.)
                    } else {
                        Vec2::ZERO
                    },
                    ..Default::default()
                };
                sim::tick(&mut duel, &input);
                if step == 5 {
                    audio.update(&duel, p.volume, 0.05);
                    duel.cues.clear();
                }
            }
            render(
                &duel,
                &mut scene,
                &mut free_world,
                &hero,
                &post,
                &p,
                &armory,
            );
            hud.overlay(&duel, &p, 0., &mut armory);
            get_screen_data()
                .export_png(dir.join(format!("duel-{frame:02}.png")).to_str().unwrap());
            next_frame().await;
        }
        std::fs::write(
            dir.join("duel.txt"),
            format!("{} hits, {} eliminations", duel.hits, duel.kills),
        )
        .unwrap();
        let mut roam = Game::new_freeroam(1);
        roam.mode = Mode::Live;
        for i in 0..20 {
            if i >= 16 {
                p.quality = i - 16;
                p.fx = profile::preset_flags(p.quality);
                p.video = profile::Video::preset(p.quality);
            }
            sim::tick(
                &mut roam,
                &Controls {
                    dt: 1. / 60.,
                    inspect: i >= 14,
                    ..Default::default()
                },
            );
            render(
                &roam,
                &mut scene,
                &mut free_world,
                &hero,
                &post,
                &p,
                &armory,
            );
            hud.overlay(&roam, &p, 0., &mut armory);
            if i >= 16 {
                get_screen_data().export_png(
                    dir.join(format!("roam-{}.png", p.quality))
                        .to_str()
                        .unwrap(),
                );
            }
            next_frame().await;
        }
    }
}
