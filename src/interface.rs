use crate::{
    campaign::*,
    customization::{self, ArmoryView},
    geometry::ink,
    profile::{Profile, MISSIONS, XP_PER_LEVEL},
    sim::*,
};
use macroquad::prelude::*;

pub struct Hud {
    f: Option<Font>,
    mono: Option<Font>,
    emblem: Texture2D,
    plates: Texture2D,
    board_cursor: std::cell::Cell<usize>,
    desk_cursor: std::cell::Cell<usize>,
    s: f32,
    x: f32,
    y: f32,
}
const WHITE_INK: u32 = 0xf0f0df;
const GOLD: u32 = 0xf5bd6d;
const MUTED: u32 = 0xaac0be;
const PANEL: u32 = 0x14252c;
const DEEP: u32 = 0x0b171e;
const TEAL: u32 = 0x6fd8c0;
const RED: u32 = 0xf07a62;
#[derive(Clone, Copy, PartialEq)]
pub enum Action {
    None,
    Desk,
    Play,
    Settings,
    Back,
    Quit,
    Advance,
    Detail,
    Volume,
    Sens,
    Size,
    OpenSelect,
    FreeRoam,
    Mission(usize),
    RestartMission,
    Difficulty(u8),
    OpenArmory,
    CloseArmory,
    ArmorySet(usize, usize),
    ArmorySavePreset(usize),
    ArmoryLoadPreset(usize),
    ArmoryClearPreset(usize),
    ArmoryReset,
    ArmoryResetGun,
    ArmoryRandomize,
    ArmoryResetView,
    Fx(usize),
    FxReset,
    Video(usize),
}
pub fn grade_of(score: u32) -> char {
    if score >= 1500 {
        'S'
    } else if score >= 1150 {
        'A'
    } else if score >= 850 {
        'B'
    } else if score > 0 {
        'C'
    } else {
        '-'
    }
}
impl Hud {
    pub fn new() -> Self {
        let font = |name: &str| {
            std::env::var_os("WINDIR")
                .and_then(|d| {
                    std::fs::read(std::path::PathBuf::from(d).join("Fonts").join(name)).ok()
                })
                .and_then(|b| load_ttf_font_from_bytes(&b).ok())
        };
        Self {
            f: font("bahnschrift.ttf"),
            mono: font("consola.ttf"),
            emblem: Texture2D::from_file_with_format(
                include_bytes!("../assets/logo.png"),
                Some(ImageFormat::Png),
            ),
            plates: Texture2D::from_file_with_format(
                include_bytes!("../assets/sites.png"),
                Some(ImageFormat::Png),
            ),
            board_cursor: 0.into(),
            desk_cursor: 0.into(),
            s: 1.,
            x: 0.,
            y: 0.,
        }
    }
    pub fn resize(&mut self) {
        self.s = (screen_width() / 1280.).min(screen_height() / 720.);
        self.x = (screen_width() - 1280. * self.s) * 0.5;
        self.y = (screen_height() - 720. * self.s) * 0.5;
    }
    fn rect(&self, x: f32, y: f32, w: f32, h: f32, c: u32, a: f32) {
        let mut color = ink(c);
        color.a = a;
        draw_rectangle(
            self.x + x * self.s,
            self.y + y * self.s,
            w * self.s,
            h * self.s,
            color,
        );
    }
    #[allow(clippy::too_many_arguments)]
    fn frame(&self, x: f32, y: f32, w: f32, h: f32, c: u32, a: f32, t: f32) {
        self.rect(x, y, w, t, c, a);
        self.rect(x, y + h - t, w, t, c, a);
        self.rect(x, y, t, h, c, a);
        self.rect(x + w - t, y, t, h, c, a);
    }
    fn txt(&self, x: f32, y: f32, size: f32, t: &str, c: u32, mono: bool) {
        draw_text_ex(
            t,
            self.x + x * self.s,
            self.y + y * self.s,
            TextParams {
                font: if mono {
                    self.mono.as_ref()
                } else {
                    self.f.as_ref()
                },
                font_size: (size * self.s).max(8.).round() as u16,
                color: ink(c),
                ..Default::default()
            },
        );
    }
    fn small(&self, x: f32, y: f32, t: &str) {
        self.txt(x, y, 16., t, MUTED, true);
    }
    fn para(&self, x: f32, mut y: f32, t: &str) {
        let mut line = String::new();
        for word in t.split_whitespace() {
            if line.len() + word.len() > 49 {
                self.txt(x, y, 23., &line, WHITE_INK, false);
                line.clear();
                y += 31.;
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
        self.txt(x, y, 23., &line, WHITE_INK, false);
    }
    fn hover(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        let (mx, my) = mouse_position();
        Rect::new(
            self.x + x * self.s,
            self.y + y * self.s,
            w * self.s,
            h * self.s,
        )
        .contains(vec2(mx, my))
    }
    fn clicked(&self) -> bool {
        is_mouse_button_pressed(MouseButton::Left)
    }
    fn button(&self, x: f32, y: f32, w: f32, label: &str, shortcut: &str, primary: bool) -> bool {
        let hover = self.hover(x, y, w, 42.);
        self.rect(
            x,
            y,
            w,
            42.,
            if hover || primary { GOLD } else { 0x243a42 },
            if hover { 1. } else { 0.96 },
        );
        let c = if hover || primary { PANEL } else { WHITE_INK };
        self.txt(x + 15., y + 29., 23., label, c, false);
        self.txt(
            x + w - if shortcut.len() > 5 { 100. } else { 62. },
            y + 27.,
            15.,
            shortcut,
            c,
            true,
        );
        hover && self.clicked()
    }
    fn pill(&self, x: f32, y: f32, w: f32, label: &str, active: bool) -> bool {
        let hover = self.hover(x, y, w, 38.);
        let (bg, fg) = if active {
            (GOLD, PANEL)
        } else if hover {
            (0x2f4a52, WHITE_INK)
        } else {
            (0x1a2f37, MUTED)
        };
        self.rect(x, y, w, 38., bg, 0.96);
        self.txt(x + 16., y + 26., 19., label, fg, false);
        hover && self.clicked()
    }
    fn chart(&self, g: &Game, x: f32, y: f32, scale: f32) {
        let w = 42. * scale;
        let h = 66. * scale;
        self.rect(x - 8., y - 28., w + 16., h + 63., PANEL, 0.96);
        self.frame(x - 8., y - 28., w + 16., h + 63., 0x2c444c, 1., 1.);
        self.small(
            x,
            y - 7.,
            if g.free {
                "FREE ROAM  /  LOCAL"
            } else {
                OPS[g.op.min(OPS.len() - 1)].site
            },
        );
        self.rect(x, y, w, h, 0x1c313a, 1.);
        for i in 0..9 {
            self.rect(x + i as f32 * 5. * scale, y, 1., h, 0x2c464e, 1.);
        }
        for i in 0..14 {
            self.rect(x, y + i as f32 * 5. * scale, w, 1., 0x2c464e, 1.);
        }
        let map = |v: Vec3| {
            if g.free {
                (
                    x + 21. * scale + (v.x - g.p.x) * scale,
                    y + 33. * scale + (v.z - g.p.z) * scale,
                )
            } else {
                (x + (v.x + 21.) * scale, y + (v.z + 55.) * scale)
            }
        };
        for b in &g.site.blocks {
            let (bx, by) = map(b.p - b.size * 0.5);
            let (bw, bh) = (b.size.x * scale, b.size.z * scale);
            if g.free {
                // Clip to the local map window so distant streamed blocks do not spill out.
                let x0 = bx.max(x);
                let y0 = by.max(y);
                let x1 = (bx + bw).min(x + w);
                let y1 = (by + bh).min(y + h);
                if x1 > x0 && y1 > y0 {
                    self.rect(x0, y0, x1 - x0, y1 - y0, 0x7c9092, 1.);
                }
            } else {
                self.rect(bx, by, bw, bh, 0x7c9092, 1.);
            }
        }
        if !g.free {
            let (ox, oy) = map(g.destination());
            let pulse = 0.7 + 0.3 * (get_time() as f32 * 4.).sin();
            self.rect(ox - 4., oy - 4., 8., 8., GOLD, pulse);
        }
        let (px, py) = map(g.p);
        self.rect(px - 3., py - 3., 6., 6., 0xc3ffe8, 1.);
        self.txt(
            x,
            y + h + 23.,
            15.,
            if g.free {
                "INK  YOU  /  42 m RADIUS"
            } else {
                "GOLD  OBJECTIVE"
            },
            if g.free { TEAL } else { GOLD },
            true,
        );
    }
    fn level_bar(&self, p: &Profile, x: f32, y: f32, w: f32) {
        self.txt(x, y, 18., &format!("LV {:02}", p.level()), GOLD, true);
        self.txt(
            x + 74.,
            y,
            18.,
            p.rank().to_uppercase().as_str(),
            WHITE_INK,
            true,
        );
        self.rect(x, y + 10., w, 5., 0x2b4149, 1.);
        self.rect(x, y + 10., w * p.level_progress(), 5., GOLD, 1.);
        self.small(
            x,
            y + 33.,
            &format!("{} / {} XP", p.xp % XP_PER_LEVEL, XP_PER_LEVEL),
        );
    }

    /// True when a screen-space pointer position lies in the 3D turntable
    /// area between the armory side panels.
    pub fn preview_hit(&self, x: f32, y: f32) -> bool {
        let gx = (x - self.x) / self.s.max(0.01);
        let gy = (y - self.y) / self.s.max(0.01);
        (350. ..=930.).contains(&gx) && (78. ..=650.).contains(&gy)
    }

    pub fn overlay(&self, g: &Game, p: &Profile, fps: f32, armory: &mut ArmoryView) -> Action {
        let op = &OPS[g.op.min(OPS.len() - 1)];
        let action = match g.mode {
            Mode::Live => self.live(g, op),
            Mode::Desk => self.desk(p),
            Mode::Select => self.select(p),
            Mode::Brief => self.brief(g, p, op),
            Mode::Pause | Mode::Down => self.pause(g, op),
            Mode::Settings => self.settings(p),
            Mode::Armory => self.armory(p, armory),
            Mode::Report | Mode::End => self.report(g, p, op),
        };
        if g.mode != Mode::Live || fps <= 0. {
            return action;
        }
        let label = format!("{fps:.1} FPS");
        let size = (15. * self.s).max(8.).round() as u16;
        let width = measure_text(&label, self.mono.as_ref(), size, 1.).width;
        let right = screen_width() - 10. * self.s;
        let y = 4. * self.s;
        draw_rectangle(
            right - width - 12. * self.s,
            y,
            width + 12. * self.s,
            21. * self.s,
            Color::new(0.027, 0.07, 0.09, 0.88),
        );
        draw_text_ex(
            &label,
            right - width - 6. * self.s,
            y + 16. * self.s,
            TextParams {
                font: self.mono.as_ref(),
                font_size: size,
                color: ink(WHITE_INK),
                ..Default::default()
            },
        );
        action
    }

    // Mask a single magnified scene, keeping the reticle at display resolution.
    fn scope(&self, fade: f32) {
        let center = vec2(screen_width(), screen_height()) * 0.5;
        let radius = center.min_element() * 0.88;
        let outer = center.length() * 1.01;
        let mut dir = Vec2::X;
        let shade = Color::new(0.012, 0.02, 0.024, fade);
        for i in 1..=128 {
            let next = Vec2::from_angle(std::f32::consts::TAU * i as f32 / 128.);
            let a = center + dir * radius;
            let b = center + next * radius;
            let c = center + next * outer;
            let d = center + dir * outer;
            draw_triangle(a, b, c, shade);
            draw_triangle(a, c, d, shade);
            dir = next;
        }
        let line = Color::new(0.008, 0.012, 0.013, fade);
        let rim = Color::new(0.32, 0.44, 0.45, fade * 0.7);
        let unit = radius / 316.;
        for (off, width, c) in [
            (7., 12., Color::new(0.02, 0.06, 0.07, fade * 0.34)),
            (0., 3., line),
            (-4., 1.5, rim),
            (-12., 2., Color::new(0.09, 0.11, 0.12, fade)),
        ] {
            draw_poly_lines(
                center.x,
                center.y,
                128,
                radius - off * unit,
                0.,
                width * unit,
                c,
            );
        }
        for axis in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
            let perp = axis.perp();
            let stroke = |p: Vec2, q: Vec2, w: f32| {
                let a = center + p * unit;
                let b = center + q * unit;
                draw_line(a.x, a.y, b.x, b.y, (w * unit).max(1.), line);
            };
            stroke(axis * 6., axis * 315., 1.6);
            stroke(axis * 182., axis * 315., 5.);
            for n in 1..=8 {
                let p = axis * n as f32 * 20.;
                let w = if n % 2 == 0 { 7. } else { 3. };
                stroke(p - perp * w, p + perp * w, 1.5);
            }
        }
        draw_circle(
            center.x,
            center.y,
            2.1 * unit,
            Color::new(1., 0.32, 0.12, fade),
        );
        if fade > 0.95 {
            self.txt(959., 593., 16., "MERIDIAN   /   4×", TEAL, true);
        }
    }

    fn live(&self, g: &Game, op: &Brief) -> Action {
        if g.scope() > 0. {
            self.scope(g.scope());
        }
        self.rect(32., 26., 380., 76., PANEL, 0.88);
        self.rect(32., 26., 4., 76., GOLD, 1.);
        if g.free {
            self.small(49., 52., "FREE ROAM   /   ENDLESS PATROL   /   OPEN SECTOR");
        } else {
            self.small(
                49.,
                52.,
                &format!(
                    "FIELD ORDER  0{} / 0{}  /  {}",
                    g.op + 1,
                    OPS.len(),
                    op.site
                ),
            );
        }
        self.txt(49., 82., 25., g.objective(), WHITE_INK, false);
        if g.free {
            self.rect(32., 108., 268., 30., PANEL, 0.84);
            self.small(
                46.,
                128.,
                &format!(
                    "KILLS {:02}   /   TIME {:02}:{:02}",
                    g.kills,
                    (g.timer / 60.) as u32,
                    g.timer as u32 % 60
                ),
            );
        } else {
            let dst = g.destination() - g.p;
            let ang = dst.x.atan2(-dst.z) - g.yaw;
            let x = 784. + ang.sin() * 332.;
            self.rect(x - 28., 45., 56., 24., PANEL, 0.82);
            self.txt(
                x - 22.,
                63.,
                16.,
                &format!("{:.0}m", dst.length()),
                GOLD,
                true,
            );
        }
        // Dynamic crosshair with spread feedback; fades away down the sights.
        let ch_alpha = (1. - g.aim * 1.15).clamp(0., 1.);
        if ch_alpha > 0.01 {
            let gap = 5. + (1. - g.aim) * 3. + g.recoil * 52.;
            let ch = if g.impact > 0. { GOLD } else { WHITE_INK };
            for (x, y, w, h) in [
                (-gap - 6., 0., 6., 1.5),
                (gap, 0., 6., 1.5),
                (0., -gap - 6., 1.5, 6.),
                (0., gap, 1.5, 6.),
            ] {
                self.rect(
                    639. + x,
                    359. + y,
                    w + 2.,
                    h + 2.,
                    0x081116,
                    0.65 * ch_alpha,
                );
                self.rect(640. + x, 360. + y, w, h, ch, 0.95 * ch_alpha);
            }
        }
        // Tiny centre pip for the braced sight picture.
        if g.aim > 0.5 && g.scope() < 0.5 {
            let opacity = (g.aim - 0.5) * 2.;
            self.rect(638., 358., 4., 4., 0x191410, opacity * 0.85);
            self.rect(639., 359., 2., 2., GOLD, opacity);
        }
        if g.impact > 0. {
            self.txt(630., 370., 30., "×", GOLD, false);
        }
        let (state, color) = if !g.drone.active {
            ("G   /   DEPLOY DRONE", MUTED)
        } else if g.drone.locked {
            ("G   /   DRONE ENGAGED", GOLD)
        } else {
            ("G   /   DRONE ON PATROL", TEAL)
        };
        self.rect(32., 591., 246., 32., PANEL, 0.84);
        self.rect(32., 591., 4., 32., color, 1.);
        self.txt(48., 613., 16., state, color, true);
        self.rect(32., 629., 246., 60., PANEL, 0.86);
        self.rect(32., 629., 4., 60., if g.hp < 30. { RED } else { TEAL }, 1.);
        self.small(
            48.,
            652.,
            &format!("HP {:03}    H  MEDKIT x{}", g.hp.ceil() as i32, g.kits),
        );
        self.rect(48., 666., 205., 6., 0x3b4c52, 1.);
        self.rect(
            48.,
            666.,
            205. * g.hp.max(0.) / 100.,
            6.,
            if g.hp < 30. { RED } else { 0x98d1b4 },
            1.,
        );
        for k in 1..10 {
            self.rect(48. + 20.5 * k as f32, 666., 2., 6., PANEL, 1.);
        }
        self.rect(945., 610., 303., 100., PANEL, 0.9);
        for k in 1..10 {
            self.rect(48. + 20.5 * k as f32, 666., 2., 6., PANEL, 1.);
        }
        self.rect(945., 610., 4., 100., GOLD, 1.);
        self.small(
            960.,
            634.,
            &format!("0{}  {}", g.gun + 1, GUNS[g.gun].0.to_uppercase()),
        );
        if g.gun == SWORD {
            let label = if g.parry > 0. {
                "BLOCK"
            } else if g.guarding() {
                "GUARD"
            } else if g.melee_t > 0. && g.overhead {
                "CHOP"
            } else {
                "SABRE"
            };
            self.txt(960., 672., 30., label, WHITE_INK, false);
            self.txt(1078., 669., 13., "LMB CUT  RMB GUARD", GOLD, true);
        } else {
            let low = g.mags[g.gun] <= GUNS[g.gun].1 / 4;
            self.txt(
                960.,
                672.,
                34.,
                &format!("{:02}  /  {:02}", g.mags[g.gun], GUNS[g.gun].1),
                if low { GOLD } else { WHITE_INK },
                false,
            );
            if is_throwable(g.gun) {
                self.txt(
                    1090.,
                    670.,
                    14.,
                    if g.mags[g.gun] == 0 {
                        "EMPTY"
                    } else if g.gun == RPG && g.throw_t > 0. {
                        "LOADING ROCKET"
                    } else if g.gun == RPG {
                        "LMB  FIRE"
                    } else {
                        "LMB  THROW"
                    },
                    GOLD,
                    true,
                );
            }
        }
        if is_firearm(g.gun) {
            let capacity = GUNS[g.gun].1;
            let count = if g.loading > 0. && g.gun == SHOTGUN {
                g.mags[g.gun] + i32::from(g.reload_stage.min(g.feed_count()))
            } else {
                g.mags[g.gun]
            };
            let spacing = 272. / capacity as f32;
            for i in 0..capacity {
                self.rect(
                    960. + spacing * i as f32,
                    640.,
                    spacing - 2.,
                    4.,
                    if i < count { GOLD } else { 0x435050 },
                    0.96,
                );
            }
        }
        if g.loading > 0. {
            let stage = g.reload_label();
            if !stage.is_empty() {
                self.txt(1108., 662., 13., stage, GOLD, true);
            }
            let bar = (1. - g.loading.max(0.) / GUNS[g.gun].4.max(0.01)).clamp(0., 1.);
            self.rect(1108., 670., 137. * bar, 3., GOLD, 1.);
        }
        for i in 0..GUNS.len() {
            let active = i == g.gun;
            let x = 960. + i as f32 * 36.;
            self.rect(x, 684., 31., 3., if active { GOLD } else { 0x3a5058 }, 1.);
            self.txt(
                x + 2.,
                700.,
                13.,
                &format!("0{}", i + 1),
                if active { GOLD } else { MUTED },
                true,
            );
        }
        if is_key_down(KeyCode::M) {
            self.chart(g, 1009., 100., 5.0);
        }
        let msg = if g.healing > 0. {
            format!("Applying field dressing   {:.1}s", g.healing)
        } else if g.free {
            if g.timer < 5. {
                "Kite: Endless sector live, Midnight. No perimeter and no extraction. Watch the dark ahead."
                    .into()
            } else if g.note > 0. && g.kills > 0 && g.kills.is_multiple_of(10) {
                format!(
                    "Kite: {} hostiles down. Sector keeps generating. Keep moving.",
                    g.kills
                )
            } else {
                String::new()
            }
        } else if g.uplink > 0. {
            format!("UPLINK  •  {:.0} s", g.uplink.ceil())
        } else if g.p.distance(g.destination()) < 2.8 {
            format!("Hold E   /   {}", g.objective())
        } else if g.note > 0. {
            op.radio.to_string()
        } else if g.timer < 4. {
            "Kite: Channel open, Midnight. Follow the range marker.".into()
        } else {
            String::new()
        };
        if !msg.is_empty() {
            // Keep radio captions clear of the optic and the player's hands.
            let px = (18. * self.s).max(8.).round() as u16;
            let width = measure_text(&msg, self.f.as_ref(), px, 1.).width / self.s;
            let size = 18. * (590. / width.max(1.)).min(1.);
            let w = width.min(590.) + 34.;
            self.rect(615. - w * 0.5, 645., w, 42., PANEL, 0.88);
            self.rect(615. - w * 0.5, 645., 3., 42., GOLD, 0.9);
            self.txt(632. - w * 0.5, 672., size, &msg, WHITE_INK, false);
        }
        if g.hold > 0. {
            self.rect(520., 586., 240., 5., 0x2b4149, 1.);
            self.rect(520., 586., 240. * g.hold / 0.65, 5., GOLD, 1.);
        }
        if g.hurt > 0. {
            let a = (g.hurt * 0.9).min(1.);
            self.rect(0., 0., 1280., 8., 0xa14b40, a);
            self.rect(0., 712., 1280., 8., 0xa14b40, a);
        }
        Action::None
    }

    fn plate(&self, id: usize, x: f32, y: f32, w: f32, h: f32, brightness: f32) {
        draw_texture_ex(
            &self.plates,
            self.x + x * self.s,
            self.y + y * self.s,
            Color::new(brightness, brightness, brightness, 1.),
            DrawTextureParams {
                dest_size: Some(vec2(w * self.s, h * self.s)),
                source: Some(Rect::new(0., id as f32 * 180., 640., 180.)),
                ..Default::default()
            },
        );
    }
    fn draw_emblem(&self) {
        draw_texture_ex(
            &self.emblem,
            self.x + 44. * self.s,
            self.y + 19. * self.s,
            WHITE,
            DrawTextureParams {
                dest_size: Some(Vec2::splat(46. * self.s)),
                ..Default::default()
            },
        );
    }
    fn desk(&self, p: &Profile) -> Action {
        self.rect(-300., -300., 895., 1320., 0x0b161b, 0.99);
        self.rect(594., 0., 2., 720., 0x304346, 1.);
        self.draw_emblem();
        self.small(100., 49., "SIGNAL SECTION   /   OPERATIONS");
        self.rect(50., 76., 474., 1., 0x576164, 1.);
        self.rect(50., 76., 94., 2., GOLD, 1.);
        self.txt(44., 155., 90., "NIGHT", WHITE_INK, false);
        self.txt(356., 118., 14., "SINGLE PLAYER", MUTED, true);
        self.txt(356., 142., 15., "CASE FILE   /  05", GOLD, true);
        self.txt(45., 229., 80., "FREQUENCY", GOLD, false);
        let id = p.op.min(MISSIONS - 1);
        self.plate(id, 50., 259., 476., 105., 0.93);
        self.rect(50., 364., 476., 56., 0x1e3238, 1.);
        for i in 0..MISSIONS {
            self.rect(
                50. + i as f32 * 96.,
                360.,
                92.,
                4.,
                if p.cleared(i) {
                    TEAL
                } else if i == id {
                    GOLD
                } else {
                    0x3f545c
                },
                1.,
            );
        }
        self.txt(65., 399., 26., OPS[id].title, WHITE_INK, false);
        self.txt(309., 398., 15., OPS[id].site, MUTED, true);
        let cleared = p.best.iter().filter(|&&b| b > 0).count();
        let labels = [
            if cleared >= MISSIONS {
                "Replay campaign"
            } else if p.started {
                "Continue campaign"
            } else {
                "Open campaign"
            },
            "Free roam  /  endless patrol",
            "The Armory  /  cosmetic loadout",
            "Field settings",
            "Exit to desktop",
        ];
        let actions = [
            Action::OpenSelect,
            Action::FreeRoam,
            Action::OpenArmory,
            Action::Settings,
            Action::Quit,
        ];
        let shortcuts = ["ENTER", "F1", "F3", "F2", "ESC"];
        let count = labels.len();
        let mut cursor = self.desk_cursor.get().min(count - 1);
        if is_key_pressed(KeyCode::Down) {
            cursor = (cursor + 1) % count;
        }
        if is_key_pressed(KeyCode::Up) {
            cursor = (cursor + count - 1) % count;
        }
        self.desk_cursor.set(cursor);
        for (i, label) in labels.iter().enumerate() {
            let act = actions[i];
            if self.button(
                50.,
                424. + 45. * i as f32,
                476.,
                label,
                shortcuts[i],
                cursor == i,
            ) || (cursor == i && is_key_pressed(KeyCode::Enter))
            {
                if act == Action::OpenSelect {
                    self.board_cursor.set(id);
                }
                return act;
            }
        }
        if is_key_pressed(KeyCode::F1) {
            return Action::FreeRoam;
        }
        if is_key_pressed(KeyCode::F2) {
            return Action::Settings;
        }
        if is_key_pressed(KeyCode::F3) {
            return Action::OpenArmory;
        }
        // Operator service record card
        self.rect(610., 636., 651., 68., PANEL, 0.96);
        self.rect(610., 636., 4., 68., GOLD, 1.);
        self.small(630., 657., "FIELD OPERATIVE");
        self.txt(628., 696., 27., "Midnight", WHITE_INK, false);
        self.level_bar(p, 860., 650., 210.);
        self.txt(1118., 656., 15., "ACTIVE DUTY", GOLD, true);
        self.txt(1118., 680., 15., &format!("{:05} PTS", p.xp), MUTED, true);
        self.small(
            50.,
            690.,
            &format!(
                "CLEARED {}/{}   /   THREAT {}",
                cleared,
                MISSIONS,
                DIFFICULTY[p.difficulty.min(2) as usize].0.to_uppercase()
            ),
        );
        Action::None
    }

    fn select(&self, p: &Profile) -> Action {
        self.rect(-300., -300., 1900., 1400., DEEP, 0.9);
        self.draw_emblem();
        self.small(100., 48., "CAMPAIGN BOARD    /    05 OPERATIONS");
        self.txt(46., 108., 46., "Choose your operation", WHITE_INK, false);
        self.level_bar(p, 900., 66., 300.);
        let mut result = Action::None;
        let last = MISSIONS - 1;
        let mut cursor = self.board_cursor.get().min(last);
        if is_key_pressed(KeyCode::Down) {
            cursor = (cursor + 1) % (last + 1);
        }
        if is_key_pressed(KeyCode::Up) {
            cursor = (cursor + last) % (last + 1);
        }
        self.board_cursor.set(cursor);
        for i in 0..MISSIONS {
            let y = 160. + i as f32 * 92.;
            let cleared = p.cleared(i);
            let hover = self.hover(48., y, 1184., 82.);
            self.rect(
                48.,
                y,
                1184.,
                82.,
                if hover { 0x1b323c } else { PANEL },
                0.95,
            );
            self.rect(48., y, 5., 82., if cleared { GOLD } else { TEAL }, 1.);
            if cursor == i {
                self.frame(48., y, 1184., 82., GOLD, 0.9, 2.);
            }
            self.plate(i, 775., y + 5., 190., 72., 0.95);
            let o = &OPS[i];
            self.txt(72., y + 54., 36., &format!("0{}", i + 1), GOLD, true);
            self.txt(138., y + 42., 29., o.title, WHITE_INK, false);
            self.small(
                139.,
                y + 66.,
                &format!(
                    "{}   /   {} LOCAL   /   {}",
                    o.site,
                    o.time,
                    o.action.to_uppercase()
                ),
            );
            if p.checkpoints[i] == 1 {
                self.txt(1000., y + 48., 18., "CHECKPOINT", GOLD, true);
            } else if cleared {
                let b = p.best[i];
                self.txt(980., y + 36., 16., "CLEARED", GOLD, true);
                self.txt(
                    980.,
                    y + 62.,
                    24.,
                    &format!("{:05} PTS", b),
                    WHITE_INK,
                    true,
                );
                let gr = grade_of(b);
                self.rect(1130., y + 16., 52., 50., GOLD, 0.95);
                self.txt(1145., y + 54., 36., &gr.to_string(), PANEL, false);
            } else {
                self.txt(1000., y + 48., 18., "READY", TEAL, true);
            }
            if (hover && self.clicked()) || (cursor == i && is_key_pressed(KeyCode::Enter)) {
                result = Action::Mission(i);
            }
        }
        // Threat level selector
        let dy = 636.;
        self.small(50., dy - 10., "DIFFICULTY   /   LEFT + RIGHT");
        if let Some(d) = self.difficulty_picker(p, dy) {
            return Action::Difficulty(d);
        }
        let d = &DIFFICULTY[p.difficulty.min(2) as usize];
        self.small(
            550.,
            dy + 12.,
            &format!(
                "ENEMY DAMAGE x{:.2}   /   ENEMY HEALTH x{:.2}   /   {}",
                d.1,
                d.2,
                if d.3 > 0 {
                    "REINFORCED PATROLS"
                } else if d.3 < 0 {
                    "THIN PATROLS"
                } else {
                    "STANDARD PATROLS"
                }
            ),
        );
        self.small(550., dy + 34., "UP / DOWN   •   ENTER TO OPEN");
        if self.button(1000., 660., 232., "Return", "ESC", false) || is_key_pressed(KeyCode::Escape)
        {
            return Action::Desk;
        }
        self.small(50., 698., "NIGHT FREQUENCY    /    SIGNAL SECTION");
        result
    }

    fn brief(&self, g: &Game, p: &Profile, op: &Brief) -> Action {
        if g.free {
            self.rect(-300., -300., 895., 1320., 0x0c1921, 0.95);
            self.rect(595., -300., 3., 1320., 0x1f3a44, 1.);
            self.chart(g, 1052., 176., 4.4);
            self.draw_emblem();
            self.small(100., 50., "SIGNAL SECTION    /    FREE ROAM BRIEFING");
            self.small(50., 145., "ENDLESS SECTOR     //     NO EXTRACTION");
            self.txt(48., 210., 54., "Endless Patrol", WHITE_INK, false);
            self.txt(51., 249., 23., "FREE ROAM SECTOR", GOLD, true);
            self.para(
                50.,
                296.,
                "Beyond the five mapped operations lies an open relay yard with no perimeter and no exit. Walk any heading; cover, shelters and lamps keep generating ahead. Hostiles only deploy in front of you, using cover as they advance.",
            );
            self.small(50., 470., "DIFFICULTY   /   LEFT + RIGHT");
            if let Some(d) = self.difficulty_picker(p, 484.) {
                return Action::Difficulty(d);
            }
            let enter = is_key_pressed(KeyCode::Enter);
            if self.button(
                50.,
                551.,
                476.,
                "Deploy into the endless sector",
                "ENTER",
                true,
            ) || enter
            {
                return Action::Play;
            }
            if self.button(50., 605., 476., "Back to dossier", "ESC", false) {
                return Action::Desk;
            }
            self.small(
                50.,
                690.,
                "FREE ROAM   /   INFINITE STREAMED SECTOR   /   THREAT ADJUSTABLE",
            );
            return Action::None;
        }
        self.rect(-300., -300., 895., 1320., 0x0c1921, 0.95);
        self.rect(595., -300., 3., 1320., 0x1f3a44, 1.);
        self.chart(g, 1052., 176., 4.4);
        self.draw_emblem();
        self.small(100., 50., "SIGNAL SECTION    /    MISSION BRIEFING");
        self.small(
            50.,
            145.,
            &format!(
                "MISSION  0{} / 0{}     {} LOCAL",
                g.op + 1,
                OPS.len(),
                op.time
            ),
        );
        self.txt(48., 210., 54., op.title, WHITE_INK, false);
        self.txt(51., 249., 23., op.site, GOLD, true);
        self.para(50., 296., op.story);
        self.small(50., 418., "DIFFICULTY   /   LEFT + RIGHT");
        if let Some(d) = self.difficulty_picker(p, 432.) {
            return Action::Difficulty(d);
        }
        let enter = is_key_pressed(KeyCode::Enter);
        if self.button(
            50.,
            499.,
            476.,
            if g.stage == 1 {
                "Deploy at checkpoint"
            } else {
                "Deploy Midnight"
            },
            "ENTER",
            true,
        ) || enter
        {
            return Action::Play;
        }
        if g.stage == 1
            && (self.button(50., 552., 476., "Restart from beginning", "R", false)
                || is_key_pressed(KeyCode::R))
        {
            return Action::RestartMission;
        }
        if self.button(50., 605., 476., "Back to board", "ESC", false) {
            return Action::OpenSelect;
        }
        self.small(
            50.,
            690.,
            &format!(
                "OPERATION 0{} OF 0{}   /   {} OBJECTIVE",
                g.op + 1,
                OPS.len(),
                op.action.to_uppercase()
            ),
        );
        Action::None
    }

    fn pause(&self, g: &Game, op: &Brief) -> Action {
        let dead = g.mode == Mode::Down;
        if dead || is_key_down(KeyCode::M) {
            self.chart(g, 973., 161., 6.1);
        } else {
            self.rect(618., 35., 231., 32., PANEL, 0.86);
            self.rect(618., 35., 4., 32., GOLD, 1.);
            self.txt(633., 57., 17., "MIDNIGHT   /   KIT", WHITE_INK, true);
            self.small(1092., 57., "HOLD M   /   MAP");
            let (label, tint) = if g.drone.active {
                ("ESCORT ONLINE", TEAL)
            } else {
                ("ESCORT STANDBY", MUTED)
            };
            self.rect(619., 627., 629., 65., PANEL, 0.94);
            self.rect(619., 627., 4., 65., GOLD, 1.);
            self.small(639., 650., &format!("SLOT 0{}    /    EQUIPPED", g.gun + 1));
            self.txt(639., 679., 24., GUNS[g.gun].0, WHITE_INK, false);
            self.txt(957., 665., 17., label, tint, true);
            self.txt(
                1142.,
                665.,
                17.,
                &format!("HP {:03}", g.hp.ceil() as i32),
                WHITE_INK,
                true,
            );
        }
        if g.free {
            self.rect(-300., -300., 895., 1320., 0x0c1921, 0.94);

            self.draw_emblem();
            self.small(100., 50., "SECURE CHANNEL    /    FREE ROAM");
            self.small(
                50.,
                153.,
                &format!("ENDLESS PATROL  /  {} KILLS  /  {:.0} s", g.kills, g.timer),
            );
            self.txt(
                47.,
                240.,
                61.,
                if dead { "Signal lost" } else { "Patrol paused" },
                WHITE_INK,
                false,
            );
            self.para(
                50.,
                312.,
                if dead {
                    "Kite: Feed dropped in the endless sector. Redeploy and keep pushing forward."
                } else {
                    "Kite: Endless sector feed is on hold. Cover and hostiles re-stream around your position as you move."
                },
            );
            let enter = is_key_pressed(KeyCode::Enter);
            if self.button(
                50.,
                430.,
                476.,
                if dead { "Redeploy" } else { "Resume patrol" },
                "ENTER",
                true,
            ) || enter
            {
                return Action::Play;
            }
            if self.button(50., 480., 476., "The Armory", "F3", false)
                || is_key_pressed(KeyCode::F3)
            {
                return Action::OpenArmory;
            }
            if self.button(50., 530., 476., "Field settings", "F2", false)
                || is_key_pressed(KeyCode::F2)
            {
                return Action::Settings;
            }
            if self.button(50., 580., 476., "Return to dossier", "", false) {
                return Action::Desk;
            }
            self.small(50., 690., "FREE ROAM    /    SIGNAL SECTION");
            return Action::None;
        }
        self.rect(-300., -300., 895., 1320., 0x0c1921, 0.94);

        self.draw_emblem();
        self.small(100., 50., "SECURE CHANNEL    /    FIELD STATUS");
        self.small(50., 153., &format!("MISSION 0{}  /  {}", g.op + 1, op.site));
        self.txt(
            47.,
            240.,
            61.,
            if dead {
                "Signal lost"
            } else {
                "Channel paused"
            },
            WHITE_INK,
            false,
        );
        self.para(
            50.,
            312.,
            if dead {
                "Kite: No response. Re-establishing the link at your last checkpoint."
            } else {
                op.story
            },
        );
        let enter = is_key_pressed(KeyCode::Enter);
        if self.button(
            50.,
            430.,
            476.,
            if dead {
                "Retry checkpoint"
            } else {
                "Resume mission"
            },
            "ENTER",
            true,
        ) || enter
        {
            return Action::Play;
        }
        if self.button(50., 480., 476., "The Armory", "F3", false) || is_key_pressed(KeyCode::F3) {
            return Action::OpenArmory;
        }
        if self.button(50., 530., 476., "Field settings", "F2", false)
            || is_key_pressed(KeyCode::F2)
        {
            return Action::Settings;
        }
        if self.button(50., 580., 476., "Return to dossier", "", false) {
            return Action::Desk;
        }
        self.small(50., 690., "NIGHT FREQUENCY    /    SIGNAL SECTION");
        Action::None
    }

    fn difficulty_picker(&self, p: &Profile, y: f32) -> Option<u8> {
        for (i, d) in DIFFICULTY.iter().enumerate() {
            if self.pill(
                50. + i as f32 * 161.,
                y,
                154.,
                d.0,
                p.difficulty as usize == i,
            ) {
                return Some(i as u8);
            }
        }
        if is_key_pressed(KeyCode::Left) {
            return Some((p.difficulty + 2) % 3);
        }
        if is_key_pressed(KeyCode::Right) {
            return Some((p.difficulty + 1) % 3);
        }
        None
    }

    fn settings(&self, p: &Profile) -> Action {
        self.rect(-300., -300., 1900., 1400., DEEP, 0.94);
        self.draw_emblem();
        self.small(100., 50., "SIGNAL SECTION    /    FIELD SETTINGS");
        self.txt(48., 124., 50., "Field settings", WHITE_INK, false);
        for (i, (label, a)) in [
            (
                format!(
                    "Graphics preset    {}",
                    crate::profile::QUALITY[p.quality as usize]
                ),
                Action::Detail,
            ),
            (
                format!(
                    "Window size       {}",
                    if p.small { "960 × 540" } else { "1280 × 720" }
                ),
                Action::Size,
            ),
            (
                format!("Audio mix          {}%", p.volume * 25),
                Action::Volume,
            ),
            (format!("Look sensitivity     {}", p.sens + 1), Action::Sens),
        ]
        .iter()
        .enumerate()
        {
            if self.button(50., 148. + i as f32 * 45., 476., label, " + ", false) {
                return *a;
            }
        }
        self.small(50., 350., "DIFFICULTY   /   LEFT + RIGHT");
        if let Some(d) = self.difficulty_picker(p, 362.) {
            return Action::Difficulty(d);
        }
        self.small(50., 436., "FIELD CONTROLS");
        for (i, line) in [
            "WASD  Move      Shift  Sprint      Space  Jump",
            "Ctrl / C  Crouch     Sprint + crouch  Slide",
            "LMB  Fire / Cut     RMB  Aim / Guard    R  Reload",
            "1-8 / Wheel  Weapons   E Use   H Heal   M Map",
            "V  Inspect     G  Drone     Esc  Pause / Back",
        ]
        .iter()
        .enumerate()
        {
            self.txt(50., 462. + i as f32 * 23., 18., line, WHITE_INK, false);
        }
        if self.button(50., 594., 476., "Return", "ESC", true) || is_key_pressed(KeyCode::Enter) {
            return Action::Back;
        }
        if is_key_pressed(KeyCode::F3) {
            return Action::OpenArmory;
        }
        self.small(50., 694., "NIGHT FREQUENCY    /    SIGNAL SECTION");
        self.rect(590., 93., 642., 570., PANEL, 0.95);
        self.rect(590., 93., 3., 570., GOLD, 1.);
        self.small(616., 124., "PICTURE   /   INDIVIDUAL SETTINGS");
        for (i, &(title, hint)) in crate::profile::FX_LABELS.iter().enumerate() {
            let on = p.fx & (1 << i) != 0;
            let y = 143. + i as f32 * 46.;
            let hov = self.hover(615., y, 593., 42.);
            self.rect(
                615.,
                y,
                593.,
                42.,
                if hov { 0x294146 } else { 0x1a2d32 },
                0.95,
            );
            self.rect(615., y, 3., 42., if on { GOLD } else { MUTED }, 0.88);
            self.txt(631., y + 26., 18., title, WHITE_INK, false);
            self.txt(813., y + 26., 13., hint, MUTED, false);
            self.txt(
                1154.,
                y + 26.,
                16.,
                if on { "ON" } else { "OFF" },
                if on { GOLD } else { MUTED },
                true,
            );
            if hov && self.clicked() {
                return Action::Fx(i);
            }
        }
        for (i, (title, values)) in crate::profile::VIDEO.iter().enumerate() {
            let y = 426. + i as f32 * 44.;
            if self.button(615., y, 593., title, values[p.video.0[i] as usize], false) {
                return Action::Video(i);
            }
        }
        if self.button(615., 610., 593., "Restore preset defaults", "R", false)
            || is_key_pressed(KeyCode::R)
        {
            return Action::FxReset;
        }
        Action::None
    }

    fn mini_button(&self, x: f32, y: f32, w: f32, h: f32, label: &str, enabled: bool) -> bool {
        let hover = enabled && self.hover(x, y, w, h);
        let (bg, fg) = if !enabled {
            (0x16252b, 0x50656a)
        } else if hover {
            (GOLD, PANEL)
        } else {
            (0x233940, WHITE_INK)
        };
        self.rect(x, y, w, h, bg, 0.98);
        self.frame(x, y, w, h, if hover { GOLD } else { 0x314b54 }, 0.92, 1.);
        let size = if h < 35. { 14. } else { 15. };
        self.txt(x + 10., y + h * 0.5 + size * 0.36, size, label, fg, true);
        hover && self.clicked()
    }

    fn armory(&self, p: &Profile, view: &mut ArmoryView) -> Action {
        let gun = view.gun.min(GUN_COUNT - 1);
        view.gun = gun;
        let slots = customization::slots(gun);
        if !slots.contains(&view.slot) {
            view.slot = slots[0];
        }
        let slot = view.slot;
        let style = &p.custom.weapons[gun];
        // Header band
        self.rect(-300., -300., 1900., 378., DEEP, 0.96);
        self.rect(-300., 78., 1900., 2., 0x2b464e, 1.);
        self.draw_emblem();
        self.small(100., 50., "SIGNAL SECTION   /   THE ARMORY");
        self.txt(
            326.,
            51.,
            15.,
            "COSMETIC WORKBENCH   /   DRAG TO ROTATE   /   WHEEL TO ZOOM   /   Q E CYCLE",
            MUTED,
            true,
        );
        if self.mini_button(1090., 20., 162., 38., "RETURN  ESC", true) {
            return Action::CloseArmory;
        }
        let class = [
            "AUTOMATIC",
            "SIDEARM",
            "BOLT ACTION",
            "CLOSE COMBAT",
            "FRAGMENTATION",
            "INCENDIARY",
            "LAUNCHER",
            "PUMP ACTION",
        ][gun];
        self.small(373., 125., &format!("NO. 0{}     /     {}", gun + 1, class));
        self.txt(370., 164., 34., GUNS[gun].0, WHITE_INK, false);
        self.rect(372., 178., 70., 2., GOLD, 1.);
        for (x, y, sx, sy) in [
            (360., 202., 1., 1.),
            (919., 202., -1., 1.),
            (360., 540., 1., -1.),
            (919., 540., -1., -1.),
        ] {
            self.rect(x - 9. + 9. * sx, y, 18., 1., GOLD, 0.7);
            self.rect(x, y - 9. + 9. * sy, 1., 18., GOLD, 0.7);
        }
        let spec = GUNS[gun];
        for (i, (title, value)) in [
            (
                "CAPACITY",
                if gun == SWORD {
                    "--".into()
                } else {
                    format!("{:02}", spec.1)
                },
            ),
            ("CYCLE", format!("{:.2} s", spec.2)),
            ("ZOOM", format!("{:.0}%", view.zoom * 100.)),
        ]
        .iter()
        .enumerate()
        {
            let x = 381. + i as f32 * 184.;
            self.small(x, 594., title);
            self.txt(x, 624., 23., value, WHITE_INK, true);
        }
        // Left panel: weapon list, presets and factory reset.
        self.rect(24., 92., 318., 600., PANEL, 0.95);
        self.frame(24., 92., 318., 600., 0x2c464f, 0.9, 1.);
        self.small(40., 120., "ARSENAL   /   08 WEAPONS");
        for (i, def) in GUNS.iter().enumerate() {
            let y = 134. + i as f32 * 43.;
            let active = i == gun;
            let hover = self.hover(36., y, 294., 36.);
            let bg = if active {
                GOLD
            } else if hover {
                0x28424a
            } else {
                0x182b33
            };
            let fg = if active { PANEL } else { WHITE_INK };
            self.rect(36., y, 294., 36., bg, 0.98);
            self.txt(
                48.,
                y + 25.,
                15.,
                &format!("{:02}", i + 1),
                if active { PANEL } else { GOLD },
                true,
            );
            self.txt(82., y + 25., 20., def.0, fg, false);
            if hover && self.clicked() {
                view.select_gun(i);
            }
        }
        self.small(40., 518., "LOADOUT PRESETS   /   ENTIRE KIT");
        for (i, preset) in p.custom.presets.iter().enumerate() {
            let y = 530. + i as f32 * 38.;
            let occupied = preset.is_some();
            let hov = self.hover(36., y, 152., 32.);
            let bg = if hov && occupied {
                0x2a444d
            } else if occupied {
                0x1c323b
            } else {
                0x15252c
            };
            self.rect(36., y, 152., 32., bg, 0.98);
            self.txt(
                44.,
                y + 22.,
                15.,
                &format!("Preset 0{}", i + 1),
                if occupied { WHITE_INK } else { 0x5d7479 },
                true,
            );
            self.small(140., y + 21., if occupied { "LOAD" } else { "EMPTY" });
            if hov && self.clicked() && occupied {
                return Action::ArmoryLoadPreset(i);
            }
            if self.mini_button(192., y, 68., 32., "SAVE", true) {
                return Action::ArmorySavePreset(i);
            }
            if self.mini_button(264., y, 66., 32., "CLR", occupied) {
                return Action::ArmoryClearPreset(i);
            }
        }
        if self.mini_button(36., 648., 294., 34., "RESET ALL TO FACTORY", true) {
            return Action::ArmoryReset;
        }
        // Right panel: fitting slots then the option list for the active slot.
        self.rect(938., 92., 318., 600., PANEL, 0.95);
        self.frame(938., 92., 318., 600., 0x2c464f, 0.9, 1.);
        self.small(952., 114., "FITTINGS");
        self.txt(952., 143., 23., GUNS[gun].0, WHITE_INK, false);
        let slot_y = 154.;
        for (row, &s) in slots.iter().enumerate() {
            let y = slot_y + row as f32 * 28.;
            let active = s == slot;
            let hover = self.hover(952., y, 290., 26.);
            let bg = if active {
                GOLD
            } else if hover {
                0x28424a
            } else {
                0x182b33
            };
            let fg = if active { PANEL } else { WHITE_INK };
            self.rect(952., y, 290., 26., bg, 0.98);
            self.txt(962., y + 19., 16., customization::SLOT_NAMES[s], fg, false);
            let value = customization::option_label(gun, s, style.get(s) as usize);
            let px = (15. * self.s).max(8.).round() as u16;
            let wv = measure_text(value, self.mono.as_ref(), px, 1.).width / self.s;
            self.txt(
                1236. - wv,
                y + 18.,
                15.,
                value,
                if active { PANEL } else { MUTED },
                true,
            );
            if hover && self.clicked() {
                view.slot = s;
            }
        }
        let opt_y = slot_y + slots.len() as f32 * 28. + 24.;
        self.small(952., opt_y - 8., "OPTIONS   /   LEFT + RIGHT");
        let count = customization::option_count(slot);
        let current = style.get(slot) as usize % count.max(1);
        for v in 0..count {
            let y = opt_y + v as f32 * 28.;
            let active = v == current;
            let hover = self.hover(952., y, 290., 25.);
            let bg = if active {
                GOLD
            } else if hover {
                0x28424a
            } else {
                0x182b33
            };
            let fg = if active { PANEL } else { WHITE_INK };
            self.rect(952., y, 290., 25., bg, 0.98);
            self.txt(
                962.,
                y + 18.,
                16.,
                customization::option_label(gun, slot, v),
                fg,
                false,
            );
            if slot == customization::SLOT_FINISH || slot == customization::SLOT_ACCENT {
                let c = if slot == customization::SLOT_FINISH {
                    customization::finish_color(v as u8)
                } else {
                    customization::accent_color(v as u8)
                };
                if slot == customization::SLOT_FINISH || v > 0 {
                    draw_rectangle(
                        self.x + 1220. * self.s,
                        self.y + (y + 5.) * self.s,
                        13. * self.s,
                        15. * self.s,
                        c,
                    );
                }
            }
            if hover && self.clicked() {
                return Action::ArmorySet(slot, v);
            }
        }
        // Keyboard: adjust values, cycle slots and weapons.
        if is_key_pressed(KeyCode::Right) {
            return Action::ArmorySet(slot, (current + 1) % count);
        }
        if is_key_pressed(KeyCode::Left) {
            return Action::ArmorySet(slot, (current + count - 1) % count);
        }
        if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::Tab) {
            view.cycle_slot(1);
        }
        if is_key_pressed(KeyCode::Up) {
            view.cycle_slot(-1);
        }
        if is_key_pressed(KeyCode::E) {
            view.select_gun((gun + 1) % GUN_COUNT);
        }
        if is_key_pressed(KeyCode::Q) {
            view.select_gun((gun + GUN_COUNT - 1) % GUN_COUNT);
        }
        if self.mini_button(952., 648., 138., 34., "RANDOMIZE", true) {
            return Action::ArmoryRandomize;
        }
        if self.mini_button(1100., 648., 142., 34., "FACTORY SPEC", true) {
            return Action::ArmoryResetGun;
        }
        // Caption strip and preview reset in the open centre column.
        self.rect(350., 654., 576., 42., PANEL, 0.93);
        self.frame(350., 654., 576., 42., 0x2c464f, 0.9, 1.);
        let caption = format!(
            "{}   /   {} : {}",
            GUNS[gun].0.to_uppercase(),
            customization::SLOT_NAMES[slot].to_uppercase(),
            customization::option_label(gun, slot, current).to_uppercase()
        );
        self.txt(364., 681., 14., &caption, GOLD, true);
        if self.mini_button(806., 659., 108., 32., "RESET VIEW", true) {
            return Action::ArmoryResetView;
        }
        Action::None
    }

    fn report(&self, g: &Game, p: &Profile, op: &Brief) -> Action {
        let end = g.mode == Mode::End;
        self.rect(-300., -300., 1900., 1400., DEEP, 0.9);
        self.draw_emblem();
        self.small(100., 50., "SIGNAL SECTION    /    AFTER ACTION REPORT");
        self.small(
            50.,
            140.,
            if end {
                "TRANSMISSION AUTHENTICATED"
            } else {
                "MISSION COMPLETE"
            },
        );
        if end {
            self.txt(48., 212., 58., "Safe passage", WHITE_INK, false);
            self.para(
                50.,
                292.,
                "At 21.19 the ferry clears Vey Gate. One by one, the crew read out their names. Midnight closes the channel only after the last voice comes through.",
            );
            self.rect(50., 396., 1150., 92., PANEL, 0.95);
            self.rect(50., 396., 4., 92., GOLD, 1.);
            self.small(70., 422., "CAMPAIGN RECORD");
            self.txt(
                70.,
                458.,
                26.,
                &format!(
                    "{} / {} CLEARED    {:05} PTS    LEVEL {:02} {}",
                    p.best.iter().filter(|&&b| b > 0).count(),
                    MISSIONS,
                    p.xp,
                    p.level(),
                    p.rank().to_uppercase()
                ),
                WHITE_INK,
                false,
            );
            self.level_bar(p, 900., 420., 260.);
        } else {
            self.txt(48., 212., 58., "Order complete", WHITE_INK, false);
            self.para(50., 282., op.radio);
            // Score card
            let acc = if g.shots > 0 {
                (g.hits as f32 / g.shots as f32 * 100.).min(100.)
            } else {
                100.
            };
            self.rect(50., 366., 620., 132., PANEL, 0.95);
            self.rect(50., 366., 4., 132., GOLD, 1.);
            self.small(
                70.,
                392.,
                &format!("OPERATION 0{}  /  {}", g.op + 1, op.site),
            );
            for (i, (k, v)) in [
                ("ENGAGEMENTS", format!("{:02}", g.kills)),
                ("FIELD TIME", format!("{:.0}s", g.timer)),
                ("ACCURACY", format!("{:.0}%", acc)),
                (
                    "THREAT",
                    DIFFICULTY[p.difficulty.min(2) as usize].0.to_uppercase(),
                ),
            ]
            .iter()
            .enumerate()
            {
                let x = 70. + i as f32 * 148.;
                self.small(x, 420., k);
                self.txt(x, 450., 24., v, WHITE_INK, false);
            }
            self.txt(
                70.,
                486.,
                18.,
                &format!(
                    "SCORE {:05}    BEST {:05}    GRADE {}",
                    g.score,
                    p.best[g.op],
                    grade_of(p.best[g.op].max(g.score))
                ),
                GOLD,
                true,
            );
            // Grade badge
            let gr = grade_of(g.score.max(p.best[g.op]));
            self.rect(720., 366., 190., 132., GOLD, 0.96);
            self.small(738., 392., "GRADE");
            self.txt(758., 478., 92., &gr.to_string(), PANEL, false);
            self.rect(934., 366., 266., 132., PANEL, 0.95);
            self.small(952., 392., "OPERATOR PROGRESS");
            self.level_bar(p, 952., 418., 228.);
            if g.score >= p.best[g.op] && g.score > 0 {
                self.txt(952., 484., 16., "NEW PERSONAL BEST", TEAL, true);
            }
        }
        let enter = is_key_pressed(KeyCode::Enter);
        let label = if end {
            "Return to dossier"
        } else if g.op + 1 >= MISSIONS {
            "Read dispatch"
        } else {
            "Next operation"
        };
        if self.button(50., 556., 476., label, "ENTER", true) || enter {
            return if end { Action::Desk } else { Action::Advance };
        }
        self.small(50., 698., "NIGHT FREQUENCY    /    SIGNAL SECTION");
        Action::None
    }
}
