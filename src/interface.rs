use crate::{campaign::*, geometry::ink, profile::Profile, sim::*};
use macroquad::prelude::*;
pub struct Hud {
    f: Option<Font>,
    mono: Option<Font>,
    s: f32,
    x: f32,
    y: f32,
}
const WHITE_INK: u32 = 0xf0f0df;
const GOLD: u32 = 0xf5bd6d;
const MUTED: u32 = 0xaac0be;
const PANEL: u32 = 0x14252c;
#[derive(Clone, Copy, PartialEq)]
pub enum Action {
    None,
    Deploy,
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
        self.txt(x, y, 17., t, MUTED, true);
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
    fn button(&self, x: f32, y: f32, w: f32, label: &str, shortcut: &str, primary: bool) -> bool {
        let (mx, my) = mouse_position();
        let hover = Rect::new(
            self.x + x * self.s,
            self.y + y * self.s,
            w * self.s,
            42. * self.s,
        )
        .contains(vec2(mx, my));
        self.rect(
            x,
            y,
            w,
            42.,
            if hover || primary { GOLD } else { 0x2b4147 },
            if hover { 1. } else { 0.95 },
        );
        let c = if hover || primary { PANEL } else { WHITE_INK };
        self.txt(x + 15., y + 29., 23., label, c, false);
        self.txt(x + w - 58., y + 27., 15., shortcut, c, true);
        hover && is_mouse_button_pressed(MouseButton::Left)
    }
    fn chart(&self, g: &Game, x: f32, y: f32, scale: f32) {
        let w = 42. * scale;
        let h = 66. * scale;
        self.rect(x - 8., y - 28., w + 16., h + 63., PANEL, 0.96);
        self.small(x, y - 7., OPS[g.op].site);
        self.rect(x, y, w, h, 0x263e46, 1.);
        for i in 0..9 {
            self.rect(x + i as f32 * 5. * scale, y, 1., h, 0x395158, 1.);
        }
        for i in 0..14 {
            self.rect(x, y + i as f32 * 5. * scale, w, 1., 0x395158, 1.);
        }
        let map = |v: Vec3| (x + (v.x + 21.) * scale, y + (v.z + 55.) * scale);
        for b in &g.site.blocks {
            let (bx, by) = map(b.p - b.size * 0.5);
            self.rect(bx, by, b.size.x * scale, b.size.z * scale, 0x829392, 1.);
        }
        let (ox, oy) = map(g.destination());
        self.rect(ox - 4., oy - 4., 8., 8., GOLD, 1.);
        let (px, py) = map(g.p);
        self.rect(px - 3., py - 3., 6., 6., 0xc3ffe8, 1.);
        self.txt(x, y + h + 23., 15., "GOLD  OBJECTIVE", GOLD, true);
    }
    pub fn overlay(&self, g: &Game, p: &Profile, fps: i32) -> Action {
        let op = &OPS[g.op];
        if g.mode == Mode::Live {
            self.rect(32., 26., 360., 76., PANEL, 0.87);
            self.rect(32., 26., 4., 76., GOLD, 1.);
            self.small(
                49.,
                52.,
                &format!("FIELD ORDER  0{} / {}", g.op + 1, op.site),
            );
            self.txt(49., 82., 25., g.objective(), WHITE_INK, false);
            let dst = g.destination() - g.p;
            let ang = dst.x.atan2(-dst.z) - g.yaw;
            let x = 640. + ang.sin() * 440.;
            self.rect(x - 28., 45., 56., 24., PANEL, 0.8);
            self.txt(
                x - 22.,
                63.,
                16.,
                &format!("{:.0}m", dst.length()),
                GOLD,
                true,
            );
            let gap = 5. + (1. - g.aim) * 3. + g.recoil * 52.;
            for (x, y, w, h) in [
                (-gap - 6., 0., 6., 1.5),
                (gap, 0., 6., 1.5),
                (0., -gap - 6., 1.5, 6.),
                (0., gap, 1.5, 6.),
            ] {
                self.rect(640. + x, 360. + y, w, h, WHITE_INK, 0.9);
            }
            if g.impact > 0. {
                self.txt(631., 369., 29., "×", GOLD, false);
            }
            self.rect(32., 629., 246., 60., PANEL, 0.85);
            self.small(
                48.,
                652.,
                &format!("HP {:03}    H  MEDKIT x{}", g.hp.ceil() as i32, g.kits),
            );
            self.rect(48., 666., 205., 6., 0x4b5c60, 1.);
            self.rect(
                48.,
                666.,
                205. * g.hp.max(0.) / 100.,
                6.,
                if g.hp < 30. { 0xf78369 } else { 0x98d1b4 },
                1.,
            );
            self.rect(945., 616., 303., 73., PANEL, 0.9);
            self.small(
                960.,
                640.,
                &format!("0{}  {}", g.gun + 1, GUNS[g.gun].0.to_uppercase()),
            );
            self.txt(
                960.,
                677.,
                34.,
                &format!("{:02}  /  {:02}", g.mags[g.gun], GUNS[g.gun].1),
                WHITE_INK,
                false,
            );
            if g.loading > 0. {
                self.txt(1118., 668., 17., "RELOADING", GOLD, true);
                self.rect(
                    1118.,
                    678.,
                    103. * (1. - g.loading / GUNS[g.gun].4),
                    3.,
                    GOLD,
                    1.,
                );
            }
            self.txt(1173., 31., 16., &format!("{} FPS", fps), WHITE_INK, true);
            if is_key_down(KeyCode::M) {
                self.chart(g, 1009., 100., 5.0);
            }
            let msg = if g.healing > 0. {
                format!("Applying field dressing   {:.1}s", g.healing)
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
                let w = (msg.len() as f32 * 10.8 + 30.).min(940.);
                self.rect(640. - w * 0.5, 536., w, 44., PANEL, 0.87);
                self.txt(652. - w * 0.5, 564., 19., &msg, WHITE_INK, false);
            }
            if g.hold > 0. {
                self.rect(520., 586., 240. * g.hold / 0.65, 4., GOLD, 1.);
            }
            if g.hurt > 0. {
                let a = g.hurt * 0.9;
                self.rect(0., 0., 1280., 8., 0xa14b40, a);
                self.rect(0., 712., 1280., 8., 0xa14b40, a);
            }
            return Action::None;
        }
        self.rect(-300., -300., 895., 1320., 0x0d1b23, 0.96);
        self.rect(48., 40., 38., 5., GOLD, 1.);
        self.small(100., 50., "SIGNAL SECTION    /    OPERATIONS");
        let btn =
            |y, label: &str, short: &str, primary| self.button(50., y, 476., label, short, primary);
        let enter = is_key_pressed(KeyCode::Enter);
        match g.mode {
            Mode::Desk => {
                self.small(50., 135., "CAMPAIGN DOSSIER    /    NF-07");
                self.txt(46., 221., 86., "NIGHT", WHITE_INK, false);
                self.txt(46., 301., 78., "FREQUENCY", WHITE_INK, false);
                self.para(50.,363.,"Someone is answering distress calls in a dead man's voice. Find the source before the last ferry sails.");
                if btn(
                    471.,
                    if p.op == 3 {
                        "Replay campaign"
                    } else if p.started {
                        "Continue campaign"
                    } else {
                        "Open campaign"
                    },
                    "ENTER",
                    true,
                ) || enter
                {
                    return Action::Deploy;
                }
                if btn(525., "Field settings", "F2", false) || is_key_pressed(KeyCode::F2) {
                    return Action::Settings;
                }
                if btn(579., "Exit to desktop", "ESC", false) {
                    return Action::Quit;
                }
                self.rect(610., 638., 651., 65., PANEL, 0.96);
                self.rect(610., 638., 4., 65., GOLD, 1.);
                self.small(629., 662., "SIGNAL SECTION   /   FIELD OPERATIVE");
                self.txt(627., 691., 29., "Midnight", WHITE_INK, false);
                self.txt(1111., 680., 17., "ACTIVE DUTY", GOLD, true);
            }
            Mode::Brief => {
                self.chart(g, 1063., 196., 4.4);
                self.small(
                    50.,
                    145.,
                    &format!("MISSION  0{} / 03     {} LOCAL", g.op + 1, op.time),
                );
                self.txt(48., 226., 64., op.title, WHITE_INK, false);
                self.txt(51., 269., 24., op.site, GOLD, true);
                self.para(50., 337., op.story);
                if btn(
                    499.,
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
                if btn(555., "Back to dossier", "ESC", false) {
                    return Action::Desk;
                }
            }
            Mode::Pause | Mode::Down => {
                let dead = g.mode == Mode::Down;
                self.chart(g, 973., 161., 6.1);
                self.small(50., 153., "SECURE CHANNEL   /   FIELD STATUS");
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
                if btn(
                    460.,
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
                if btn(514., "Field settings", "F2", false) || is_key_pressed(KeyCode::F2) {
                    return Action::Settings;
                }
                if btn(568., "Return to dossier", "", false) {
                    return Action::Desk;
                }
            }
            Mode::Report | Mode::End => {
                let end = g.mode == Mode::End;
                self.small(50., 151., "TRANSMISSION AUTHENTICATED");
                self.txt(
                    48.,
                    230.,
                    58.,
                    if end {
                        "Safe passage"
                    } else {
                        "Order complete"
                    },
                    WHITE_INK,
                    false,
                );
                self.para(50.,312.,if end{"At 21.19 the ferry clears Vey Gate. One by one, the crew read out their names. Midnight closes the channel only after the last voice comes through."}else{op.radio});
                if !end {
                    self.small(
                        50.,
                        454.,
                        &format!(
                            "ENGAGEMENTS WON   {:02}     FIELD TIME   {:.0}s",
                            g.kills, g.timer
                        ),
                    );
                }
                if btn(
                    530.,
                    if end {
                        "Return to dossier"
                    } else {
                        "Read dispatch"
                    },
                    "ENTER",
                    true,
                ) || enter
                {
                    return if end { Action::Desk } else { Action::Advance };
                }
            }
            Mode::Settings => {
                self.txt(48., 147., 57., "Field settings", WHITE_INK, false);
                for (i, (label, a)) in [
                    (
                        format!(
                            "Scenery detail     {}",
                            if p.detail { "Full" } else { "Reduced" }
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
                    if btn(180. + i as f32 * 50., label, " + ", false) {
                        return *a;
                    }
                }
                self.small(50., 425., "FIELD CONTROLS");
                for (i, line) in [
                    "WASD  Move      Shift  Sprint      Space  Jump",
                    "Ctrl / C  Crouch     Sprint + crouch  Slide",
                    "LMB  Fire        RMB  Aim          R  Reload",
                    "1-3 Weapon   E Use   H Heal   M Map   Esc Pause",
                ]
                .iter()
                .enumerate()
                {
                    self.txt(50., 460. + i as f32 * 27., 19., line, WHITE_INK, false);
                }
                if btn(603., "Return", "ESC", true) || enter {
                    return Action::Back;
                }
            }
            _ => {}
        }
        self.small(50., 685., "NIGHT FREQUENCY    /    SIGNAL SECTION");
        Action::None
    }
}
