#![cfg_attr(not(test), windows_subsystem = "windows")]
mod actors;
mod atmosphere;
mod campaign;
mod geometry;
mod interface;
mod landmarks;
mod profile;
mod scenery;
mod sim;
mod sound;
#[cfg(test)]
mod tests;
mod yard;
use bevy_app::{App, Update};
use campaign::OPS;
use geometry::*;
use interface::{Action, Hud};
use macroquad::prelude::*;
use profile::Profile;
use sim::*;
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
            high_dpi: false,
            ..Default::default()
        },
        draw_call_vertex_capacity: 8192,
        draw_call_index_capacity: 16384,
        ..Default::default()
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
        aim: is_mouse_button_down(MouseButton::Right),
        fire: is_mouse_button_down(MouseButton::Left) && !skip_look,
        reload: is_key_pressed(KeyCode::R),
        heal: is_key_pressed(KeyCode::H),
        switch: [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3]
            .iter()
            .position(|k| is_key_pressed(*k)),
        use_key: is_key_down(KeyCode::E),
    }
}
fn render(
    g: &Game,
    scene: &scenery::Environment,
    hero: &[(Mesh, bool)],
    detail: bool,
    reduced: &RenderTarget,
) {
    let live = matches!(g.mode, Mode::Live | Mode::Pause | Mode::Down);
    let t = get_time() as f32;
    let op = &OPS[g.op];
    clear_background(ink(op.sky));
    let mut camera = Camera3D {
        up: Vec3::Y,
        z_near: 0.035,
        z_far: 152.,
        ..Default::default()
    };
    if live {
        if !detail {
            camera.render_target = Some(reduced.clone());
            camera.aspect = Some(screen_width() / screen_height());
        }
        camera.position = g.eye() + Vec3::Y * (0.015 * g.walk.sin() * (1. - g.aim));
        camera.target = camera.position + g.dir();
        camera.fovy = (70. - g.aim * 20.).to_radians();
    } else {
        camera.position = vec3(-0.88, 1.35, 5.48);
        camera.target = vec3(-0.88, 1.01, 2.0);
        camera.fovy = 39f32.to_radians();
    }
    if !live {
        // A studio backdrop isolates the dark coat and hat from the level geometry.
        let w = screen_width();
        let h = screen_height();
        for row in 0..96 {
            let y = row as f32 / 96.;
            let glow = (1. - (y - 0.42).abs() * 1.7).max(0.);
            draw_rectangle(
                0.,
                y * h,
                w,
                h / 96. + 1.,
                Color::new(
                    0.08 + glow * 0.15,
                    0.14 + glow * 0.17,
                    0.17 + glow * 0.18,
                    1.,
                ),
            );
        }
        for i in 0..30 {
            draw_line(
                i as f32 * w / 30.,
                0.,
                i as f32 * w / 30.,
                h,
                1.,
                Color::new(0.75, 0.86, 0.85, 0.045),
            );
        }
        for i in 0..18 {
            draw_line(
                0.,
                i as f32 * h / 18.,
                w,
                i as f32 * h / 18.,
                1.,
                Color::new(0.75, 0.86, 0.85, 0.045),
            );
        }
    }
    set_camera(&camera);
    if camera.render_target.is_some() {
        clear_background(ink(op.sky));
    }
    if live {
        transformed(Mat4::from_translation(camera.position), || {
            draw_mesh(&scene.sky)
        });
        scene.base.draw();
        draw_mesh(&scene.paving);
        landmarks::traffic(g);
        for sign in &scene.signs {
            draw_mesh(sign);
        }
        if detail {
            scene.trim.draw();
        }
    }
    if live {
        for e in &g.guards {
            if (e.p - g.p).dot(g.dir()) > -2. {
                actors::guard(e, g.timer);
            }
        }
        if let Some((a, b, _)) = g.trace {
            draw_line_3d(a, b, ink(0xffcf78));
        }
        let body = Mat4::from_translation(g.p - g.dir() * 0.22)
            * Mat4::from_rotation_y(std::f32::consts::PI - g.yaw)
            * Mat4::from_scale(vec3(1., (g.height / 1.55).max(0.65), 1.));
        if g.pitch < -0.55 {
            transformed(body, || {
                for (m, leg) in hero {
                    if *leg {
                        draw_mesh(m);
                    }
                }
            });
        }
        let target = g.destination() + Vec3::Y * (2.45 + (g.timer * 2.).sin() * 0.12);
        for j in 0..4 {
            let corner = |k: usize| {
                let a = k as f32 * std::f32::consts::FRAC_PI_2;
                target + vec3(a.cos() * 0.24, a.sin() * 0.24, 0.)
            };
            draw_line_3d(corner(j), corner(j + 1), ink(0xffe6a1));
        }
        transformed(
            Mat4::from_translation(g.eye())
                * Mat4::from_scale(Vec3::splat(0.45))
                * Mat4::from_translation(-g.eye()),
            || actors::viewmodel(g),
        );
    } else {
        let mut plinth = Batch::new();
        plinth.drum(
            vec3(0., 0., 2.05),
            vec2(0.73, 0.73),
            0.065,
            1.,
            36,
            0x35464b,
        );
        plinth.draw();
        transformed(
            Mat4::from_translation(vec3(0., 0.07, 2.05))
                * Mat4::from_rotation_y(-0.20 + (t * 0.22).sin() * 0.14),
            || {
                for (m, _) in hero {
                    draw_mesh(m);
                }
            },
        );
    }
    set_default_camera();
    if camera.render_target.is_some() {
        draw_texture_ex(
            &reduced.texture,
            0.,
            0.,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(screen_width(), screen_height())),
                flip_y: true,
                ..Default::default()
            },
        );
    }
}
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
#[macroquad::main(window)]
async fn main() {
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
    if bench.is_some() && std::env::args_os().any(|a| a == "--reduced") {
        p.small = true;
        p.detail = false;
    }
    if p.small {
        request_new_screen_size(960., 540.);
    }
    let mut g = Game::new(p.op.min(2), p.stage);
    g.mode = Mode::Desk;
    let mut app = App::new();
    app.insert_resource(g)
        .insert_resource(Controls::default())
        .add_systems(Update, sim::update);
    let hero = operator();
    let reduced = render_target_ex(
        768,
        432,
        RenderTargetParams {
            sample_count: 1,
            depth: true,
        },
    );
    let mut scene_id = p.op.min(2);
    let mut scene = scenery::build(scene_id, &campaign::site(scene_id));
    let audio = sound::Audio::new().await;
    audio.ambience(p.volume);
    let mut hud = Hud::new();
    let mut back = Mode::Desk;
    let mut grabbed = false;
    let mut suppress_look = true;
    let mut save_error = false;
    let mut frame = 0;
    let mut times = Vec::new();
    loop {
        let was_live = app.world().resource::<Game>().mode == Mode::Live;
        if was_live && bench.is_none() && !focused() {
            app.world_mut().resource_mut::<Game>().mode = Mode::Pause;
        }
        let input = controls(&p, !grabbed || suppress_look);
        suppress_look = false;
        *app.world_mut().resource_mut::<Controls>() = if bench.is_some() {
            Controls {
                dt: get_frame_time(),
                ..Default::default()
            }
        } else {
            input
        };
        app.update();
        let mut g = app.world_mut().resource_mut::<Game>();
        for c in g.cues.drain(..) {
            audio.play(c, p.volume);
        }
        if g.save {
            p.started = true;
            p.stage = g.stage;
            p.op = g.op;
            if g.mode == Mode::Report {
                p.op += 1;
                p.stage = 0;
            }
            save_error = p.write(&path).is_err();
            g.save = false;
        }
        if g.op != scene_id {
            scene_id = g.op;
            scene = scenery::build(g.op, &g.site);
        }
        render(&g, &scene, &hero, p.detail, &reduced);
        hud.resize();
        let mut a = hud.overlay(&g, &p, get_fps());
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
                Mode::Brief | Mode::Down | Mode::End => Action::Desk,
                Mode::Pause => Action::Play,
                Mode::Live => {
                    g.mode = Mode::Pause;
                    Action::None
                }
                _ => Action::None,
            };
        }
        if a != Action::None {
            audio.play(Cue::Key, p.volume);
        }
        match a {
            Action::Quit => break,
            Action::Settings => {
                back = g.mode;
                g.mode = Mode::Settings;
            }
            Action::Back => g.mode = back,
            Action::Desk => g.mode = Mode::Desk,
            Action::Deploy => {
                let (op, s) = if p.op >= 3 { (0, 0) } else { (p.op, p.stage) };
                *g = Game::new(op, s);
            }
            Action::Advance => {
                if p.op >= 3 {
                    g.mode = Mode::End;
                } else {
                    *g = Game::new(p.op, p.stage);
                }
            }
            Action::Play => {
                if g.mode == Mode::Down {
                    *g = Game::new(g.op, g.stage);
                }
                if g.mode == Mode::Brief {
                    p.started = true;
                    p.op = g.op;
                    p.stage = g.stage;
                    save_error = p.write(&path).is_err();
                }
                g.mode = Mode::Live;
            }
            Action::Detail | Action::Volume | Action::Sens | Action::Size => {
                match a {
                    Action::Detail => p.detail = !p.detail,
                    Action::Volume => {
                        p.volume = (p.volume + 1) % 5;
                        audio.ambience(p.volume);
                    }
                    Action::Sens => p.sens = (p.sens + 1) % 5,
                    Action::Size => {
                        p.small = !p.small;
                        let (w, h) = if p.small { (960., 540.) } else { (1280., 720.) };
                        request_new_screen_size(w, h);
                    }
                    _ => {}
                }
                save_error = p.write(&path).is_err();
            }
            Action::None => {}
        }
        if let Some(dir) = &bench {
            frame += 1;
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
                *g = Game::new(0, 0);
                g.mode = Mode::Live;
                g.p = vec3(-2., 0., -13.);
                g.yaw = -0.48;
            }
            if frame == 45 {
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
            if (61..=110).contains(&frame)
                || (121..=170).contains(&frame)
                || (181..=230).contains(&frame)
            {
                times.push(get_frame_time() * 1000.);
            }
            if frame == 230 {
                times.sort_by(f32::total_cmp);
                std::fs::write(
                    dir.join("frames.txt"),
                    format!(
                        "{}x{}, {} detail, 150 frames across three sites\nmedian {:.2} ms\np95 {:.2} ms\n",
                        screen_width(),screen_height(),if p.detail{"full"}else{"reduced"}, times[75], times[142]
                    ),
                )
                .unwrap();
                break;
            }
        }
        let live = g.mode == Mode::Live && bench.is_none();
        if live != grabbed {
            set_cursor_grab(live);
            show_mouse(!live);
            grabbed = live;
            suppress_look = true;
        }
        next_frame().await;
    }
}
