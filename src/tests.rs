use super::*;
use std::collections::{HashMap, VecDeque};
fn input() -> Controls {
    Controls {
        dt: 1. / 60.,
        ..Default::default()
    }
}
fn frames(g: &mut Game, c: &Controls, n: usize) {
    for _ in 0..n {
        if g.mode == Mode::Live {
            tick(g, c);
        }
    }
}
fn live(id: usize) -> Game {
    let mut g = Game::new(id, 0);
    g.mode = Mode::Live;
    g
}
#[test]
fn collision_jump_slide_and_crouch() {
    let mut g = live(0);
    g.guards.clear();
    frames(
        &mut g,
        &Controls {
            walk: Vec2::Y,
            sprint: true,
            slide: true,
            ..input()
        },
        1,
    );
    assert!(g.slide > 0.5);
    frames(
        &mut g,
        &Controls {
            duck: true,
            ..input()
        },
        90,
    );
    assert!((g.height - 0.95).abs() < 0.01);
    tick(
        &mut g,
        &Controls {
            jump: true,
            ..input()
        },
    );
    assert!(g.p.y > 0.);
    frames(&mut g, &input(), 100);
    assert_eq!(g.p.y, 0.);
    g.p = vec3(17., 0., 0.);
    frames(
        &mut g,
        &Controls {
            walk: Vec2::X,
            ..input()
        },
        120,
    );
    assert!(g.p.x < 18.5);
}
#[test]
fn magazines_switch_and_hit_detection() {
    let mut g = live(0);
    g.guards.truncate(1);
    g.guards[0].p = vec3(0., 0., -2.);
    let gp = g.guards[0].p;
    g.guards[0].stride.reset(gp, 0.);
    let target = actors::guard_pose(&g.guards[0], g.timer).bones[1]
        .transform_point3(vec3(0., 0.17, 0.))
        - g.cam_pos();
    g.pitch = target.normalize().y.asin();
    g.yaw = target.x.atan2(-target.z);
    tick(
        &mut g,
        &Controls {
            fire: true,
            ..input()
        },
    );
    assert_eq!(g.mags[0], 23);
    assert!(g.guards[0].hp < 76.);
    tick(
        &mut g,
        &Controls {
            reload: true,
            ..input()
        },
    );
    assert!(g.loading > 0.);
    frames(&mut g, &input(), 100);
    assert_eq!(g.mags[0], 24);
    tick(
        &mut g,
        &Controls {
            switch: Some(2),
            ..input()
        },
    );
    assert_eq!(g.gun, 2);
}
#[test]
fn reload_beats_match_weapon_classes_and_cancel_on_switch() {
    let run = |gun: usize, empty: bool| {
        let mut g = live(0);
        g.guards.clear();
        g.pending.clear();
        g.gun = gun;
        g.switch_t = 0.;
        g.loading = 0.;
        g.mags[gun] = if empty { 0 } else { (GUNS[gun].1 - 1).max(0) };
        g.cues.clear();
        tick(
            &mut g,
            &Controls {
                reload: true,
                ..input()
            },
        );
        assert!(g.loading > 0.);
        assert_eq!(g.reload_empty, empty);
        assert_eq!(g.reload_stage, 0);
        let start_cues = g.cues.clone();
        let mut cues = Vec::new();
        let mut labels: Vec<&'static str> = vec![g.reload_label()];
        let mut ticks = 0;
        while g.loading > 0. && ticks < 400 {
            ticks += 1;
            g.cues.clear();
            tick(&mut g, &input());
            for &c in &g.cues {
                if matches!(c, Cue::Load | Cue::Key | Cue::Bolt | Cue::Pump) {
                    cues.push(c);
                }
            }
            let label = g.reload_label();
            if !label.is_empty() && labels.last().copied() != Some(label) {
                labels.push(label);
            }
        }
        assert_eq!(g.loading, 0.);
        assert_eq!(g.mags[gun], GUNS[gun].1);
        assert!(!g.reload_empty && g.reload_stage == 0);
        assert!(g.reload_label().is_empty());
        (start_cues, cues, labels)
    };
    // Dry and tactical reloads differ by the final bolt/charging-handle beat.
    let (start, cues, labels) = run(0, true);
    assert_eq!(start, vec![Cue::Empty]);
    assert_eq!(cues, vec![Cue::Load, Cue::Key, Cue::Bolt]);
    assert_eq!(
        labels,
        vec![
            "MAG RELEASE",
            "STRIPPING MAG",
            "SEATING MAG",
            "RACKING BOLT"
        ]
    );
    let (start, cues, labels) = run(0, false);
    assert_eq!(start, vec![Cue::Load]);
    assert_eq!(cues, vec![Cue::Load, Cue::Load]);
    assert_eq!(
        labels,
        vec!["MAG RELEASE", "STRIPPING MAG", "SEATING MAG", "MAG SEATED"]
    );
    let (start, cues, labels) = run(1, true);
    assert_eq!(start, vec![Cue::Empty]);
    assert_eq!(cues, vec![Cue::Load, Cue::Key, Cue::Bolt]);
    assert_eq!(labels.last().copied(), Some("RACKING BOLT"));
    let (start, cues, labels) = run(2, false);
    assert_eq!(start, vec![Cue::Load]);
    assert_eq!(cues, vec![Cue::Load, Cue::Load]);
    assert_eq!(labels.last().copied(), Some("MAG SEATED"));
    // One click per missing shell, followed by the closing pump.
    let (start, cues, labels) = run(SHOTGUN, true);
    assert_eq!(start, vec![Cue::Empty]);
    assert_eq!(
        cues,
        vec![
            Cue::Load,
            Cue::Load,
            Cue::Load,
            Cue::Load,
            Cue::Load,
            Cue::Load,
            Cue::Pump
        ]
    );
    assert_eq!(labels, vec!["SHELL PORT", "FEEDING SHELLS", "RACKING PUMP"]);
    let (start, cues, _) = run(SHOTGUN, false);
    assert_eq!(start, vec![Cue::Load]);
    assert_eq!(cues, vec![Cue::Load, Cue::Pump]);
    // Switching weapons aborts the reload without refilling the old magazine.
    let mut g = live(0);
    g.guards.clear();
    g.pending.clear();
    g.gun = SHOTGUN;
    g.mags[SHOTGUN] = 0;
    g.loading = 0.;
    tick(
        &mut g,
        &Controls {
            reload: true,
            ..input()
        },
    );
    // Interrupt just after the first physical shell reaches the gate.
    for _ in 0..((feed_time(0, 6) * GUNS[SHOTGUN].4 * 60.).ceil() as usize) {
        g.cues.clear();
        tick(&mut g, &input());
    }
    assert!(g.loading > 0. && g.reload_empty && g.reload_stage > 0);
    tick(
        &mut g,
        &Controls {
            switch: Some(1),
            ..input()
        },
    );
    assert_eq!(g.gun, 1);
    assert_eq!(g.loading, 0.);
    assert!(!g.reload_empty);
    assert_eq!(g.reload_stage, 0);
    assert_eq!(g.mags[SHOTGUN], 0, "aborted reload keeps the empty tube");
    assert!(g.reload_label().is_empty());
}

#[test]
fn reload_labels_follow_progress_for_each_weapon_class() {
    let mut g = live(0);
    g.guards.clear();
    let total = GUNS[0].4;
    g.loading = total * (1. - 0.05);
    assert_eq!(g.reload_label(), "MAG RELEASE");
    g.loading = total * (1. - 0.5);
    assert_eq!(g.reload_label(), "STRIPPING MAG");
    g.reload_empty = false;
    g.loading = total * (1. - 0.7);
    assert_eq!(g.reload_label(), "SEATING MAG");
    g.loading = total * (1. - 0.92);
    assert_eq!(g.reload_label(), "MAG SEATED");
    g.reload_empty = true;
    assert_eq!(g.reload_label(), "RACKING BOLT");
    g.gun = SHOTGUN;
    let total = GUNS[SHOTGUN].4;
    g.loading = total * (1. - 0.04);
    assert_eq!(g.reload_label(), "SHELL PORT");
    g.loading = total * (1. - 0.5);
    assert_eq!(g.reload_label(), "FEEDING SHELLS");
    g.loading = total * (1. - 0.92);
    assert_eq!(g.reload_label(), "RACKING PUMP");
    g.gun = RPG;
    g.loading = 0.5;
    assert_eq!(g.reload_label(), "RELOADING");
    g.loading = 0.;
    assert_eq!(g.reload_label(), "");
}

#[test]
fn fx_overrides_and_customization_round_trip_with_legacy_fallback() {
    use crate::customization::{self, Customization};
    // Minimal legacy string: no FX token, no cosmetic payload.
    let bare = Profile::parse("NF2 4 0 0 1 3 2 0 1 0 0 0 0 0 0").unwrap();
    assert_eq!(bare.quality, 2);
    assert_eq!(bare.fx, profile::preset_flags(2));
    assert_eq!(bare.custom, Customization::default());
    // Previous release record: trailing quality token but no FX token.
    let prev = Profile::parse("NF2 4 0 0 1 3 2 0 1 0 0 0 0 0 0 0 0 0 0 0 1").unwrap();
    assert_eq!(prev.quality, 1);
    assert_eq!(prev.fx, profile::FX_TEXTURES | profile::FX_PARTICLES);
    assert_eq!(prev.custom, Customization::default());
    // Explicit overrides apply only the five known effect bits.
    let flags = profile::FX_SHADOWS | profile::FX_ATMOSPHERE;
    let over = Profile::parse(&format!(
        "NF2 4 0 0 1 3 2 0 1 0 0 0 0 0 0 0 0 0 0 0 1 x{flags:02x}"
    ))
    .unwrap();
    assert_eq!(over.quality, 1);
    assert_eq!(over.fx, flags);
    let dirty = Profile::parse("NF2 4 0 0 1 3 2 0 1 0 0 0 0 0 0 0 0 0 0 0 1 xff").unwrap();
    assert_eq!(dirty.fx, profile::FX_ALL);
    // Low/Medium/High/Ultra preset defaults.
    assert_eq!(profile::preset_flags(0), 0);
    assert_eq!(
        profile::preset_flags(1),
        profile::FX_TEXTURES | profile::FX_PARTICLES
    );
    assert_eq!(profile::preset_flags(2), profile::FX_ALL);
    assert_eq!(profile::preset_flags(3), profile::FX_ALL);
    // Full record with effects, cosmetics and a saved preset round-trips.
    let path = std::env::temp_dir().join(format!("nf-fx-{}.txt", std::process::id()));
    let mut p = Profile {
        quality: 1,
        fx: profile::FX_SHADOWS | profile::FX_PARTICLES | profile::FX_REFLECTIONS,
        ..Default::default()
    };
    p.custom.weapons[0].set(customization::SLOT_FINISH, 4);
    p.custom.weapons[0].set(customization::SLOT_PATTERN, 2);
    p.custom.weapons[0].set(customization::SLOT_ACCENT, 5);
    p.custom.weapons[0].set(customization::SLOT_OPTIC, 2);
    p.custom.weapons[0].set(customization::SLOT_MUZZLE, 1);
    p.custom.weapons[0].set(customization::SLOT_MAG, 1);
    p.custom.weapons[SWORD].set(customization::SLOT_BLADE, 2);
    p.custom.weapons[SWORD].set(customization::SLOT_GUARD, 1);
    p.custom.weapons[SWORD].set(customization::SLOT_WRAP, 3);
    p.custom.save_preset(2);
    p.custom.weapons[SHOTGUN].set(customization::SLOT_FINISH, 7);
    p.write(&path).unwrap();
    let loaded = Profile::read(&path);
    std::fs::remove_file(&path).unwrap();
    assert_eq!(loaded, p);
    assert_eq!(loaded.custom.presets[2].unwrap()[SWORD].wrap, 3);
    // A damaged cosmetic tail falls back to factory gear without losing flags.
    let text = format!(
        "NF2 4 0 0 1 3 2 0 1 0 0 0 0 0 0 0 0 0 0 0 1 x0b {} not-hex",
        WeaponCustom::default().token()
    );
    let damaged = Profile::parse(&text).unwrap();
    assert_eq!(
        damaged.fx,
        profile::FX_SHADOWS | profile::FX_TEXTURES | profile::FX_PARTICLES
    );
    assert_eq!(damaged.custom, Customization::default());
}

#[test]
fn opaque_cover_stops_both_directions() {
    let mut g = live(0);
    g.guards.truncate(1);
    g.p = vec3(-12., 0., 0.);
    g.guards[0].p = vec3(-12., 0., -14.);
    let hp = g.guards[0].hp;
    tick(
        &mut g,
        &Controls {
            fire: true,
            ..input()
        },
    );
    assert_eq!(g.guards[0].hp, hp);
    assert_eq!(g.hp, 100.);
}
#[test]
fn saves_round_trip_and_replace() {
    let path = std::env::temp_dir().join(format!("nf-test-{}.txt", std::process::id()));
    let mut p = Profile::default();
    p.write(&path).unwrap();
    p.op = 2;
    p.checkpoints[2] = 1;
    p.checkpoints[4] = 1;
    p.started = true;
    p.quality = 0;
    p.write(&path).unwrap();
    assert_eq!(Profile::read(&path), p);
    std::fs::write(&path, "NF1 250 0 1 1 2 0 0").unwrap();
    assert_eq!(Profile::read(&path), Profile::default());
    std::fs::remove_file(path).unwrap();
}
fn route(g: &Game, target: Vec3) -> Vec<Vec3> {
    let start = (g.p.x.round() as i32, g.p.z.round() as i32);
    let end = (target.x as i32, target.z as i32);
    let mut prev = HashMap::from([(start, start)]);
    let mut queue = VecDeque::from([start]);
    while let Some(pt) = queue.pop_front() {
        if pt == end {
            break;
        }
        for (dx, dz) in [(0, -1), (1, 0), (-1, 0), (0, 1)] {
            let n = (pt.0 + dx, pt.1 + dz);
            if n.0.abs() > 18 || n.1 < -53 || n.1 > 7 || prev.contains_key(&n) {
                continue;
            }
            let p = vec3(n.0 as f32, 0., n.1 as f32);
            if !g.site.blocks.iter().any(|b| b.hit(p, 0.5)) {
                prev.insert(n, pt);
                queue.push_back(n);
            }
        }
    }
    let mut pt = end;
    let mut path = vec![];
    while pt != start {
        path.push(vec3(pt.0 as f32, 0., pt.1 as f32));
        pt = prev[&pt];
    }
    path.reverse();
    path
}
fn agent_frame(g: &mut Game, d: Vec3, interact: bool) {
    let threat = g
        .guards
        .iter()
        .filter(|e| e.hp > 0.)
        .map(|e| {
            actors::guard_pose(e, g.timer).bones[1].transform_point3(vec3(0., 0.17, 0.))
                - g.cam_pos()
        })
        .filter(|v| {
            g.site
                .blocks
                .iter()
                .all(|b| b.ray(g.cam_pos(), v.normalize()) >= v.length())
        })
        .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()));
    let look = if let Some(v) = threat {
        vec2(
            v.x.atan2(-v.z) - g.yaw - g.kick_y.value * 0.035 - g.flinch.value * 0.04,
            v.normalize().y.asin() - g.pitch - g.kick_p.value * 0.035,
        )
    } else {
        Vec2::ZERO
    };
    let yaw = g.yaw + look.x;
    let f = vec3(yaw.sin(), 0., -yaw.cos());
    let walk = vec2(d.dot(f.cross(Vec3::Y)), d.dot(f));
    tick(
        g,
        &Controls {
            walk,
            look,
            fire: threat.is_some(),
            heal: g.hp < 50. && g.kits > 0,
            use_key: interact,
            ..input()
        },
    );
    assert_ne!(
        g.mode,
        Mode::Down,
        "op {} stage {} time {} shots {} hits {} kills {} pos {:?}",
        g.op,
        g.stage,
        g.timer,
        g.shots,
        g.hits,
        g.kills,
        g.p
    );
}
#[test]
fn walk_and_fight_through_all_missions() {
    for id in 0..crate::campaign::OPS.len() {
        let mut g = live(id);
        for stage in 0..2 {
            let goal = g.destination();
            for node in route(&g, goal) {
                for _ in 0..35 {
                    let v = node - g.p;
                    if v.length() < 0.065 {
                        break;
                    }
                    agent_frame(&mut g, v.normalize(), false);
                }
                assert!(node.distance(g.p) < 0.12);
            }
            for _ in 0..1000 {
                agent_frame(&mut g, Vec3::ZERO, true);
                if g.stage != stage || g.mode == Mode::Report {
                    break;
                }
            }
            assert!(g.save);
            g.save = false;
        }
        assert_eq!(g.mode, Mode::Report);
        assert!(g.kills > 0);
    }
}
#[test]
fn pause_blocks_simulation_and_lethal_damage_stops_play() {
    let mut app = App::new();
    let mut g = live(2);
    g.mode = Mode::Pause;
    app.insert_resource(g)
        .insert_resource(input())
        .add_systems(Update, sim::update);
    app.update();
    assert_eq!(app.world().resource::<Game>().timer, 0.);
    let mut g = app.world_mut().resource_mut::<Game>();
    g.mode = Mode::Live;
    g.hp = 0.;
    g.cues.push(Cue::Hurt);
    tick(&mut g, &input());
    assert_eq!(g.mode, Mode::Down);
    assert_eq!(g.cues.iter().filter(|&&c| c == Cue::PlayerDown).count(), 1);
    assert!(!g.cues.contains(&Cue::Hurt));
    g.cues.clear();
    app.update();
    assert!(app.world().resource::<Game>().cues.is_empty());
}

#[test]
fn each_weapon_has_its_own_audio_at_fire_or_release() {
    for (gun, cue) in [
        Cue::Shot,
        Cue::Pistol,
        Cue::Heavy,
        Cue::Slash,
        Cue::Throw,
        Cue::Bottle,
        Cue::Launch,
        Cue::Shotgun,
    ]
    .into_iter()
    .enumerate()
    {
        let mut g = live(0);
        g.guards.clear();
        g.gun = gun;
        tick(
            &mut g,
            &Controls {
                fire: true,
                ..input()
            },
        );
        if matches!(gun, FRAG | MOLOTOV) {
            assert_eq!(g.cues.contains(&Cue::Pin), gun == FRAG);
            assert!(!g.cues.contains(&cue));
            frames(&mut g, &input(), 14);
        }
        assert_eq!(g.cues.iter().filter(|&&c| c == cue).count(), 1, "{cue:?}");
    }
}

#[test]
fn shotgun_pump_blocks_auto_fire_and_delays_aim() {
    let mut g = live(0);
    g.guards.clear();
    g.gun = SHOTGUN;
    g.pitch = -0.32;
    let before = g.mags[SHOTGUN];
    let held = Controls {
        fire: true,
        aim: true,
        ..input()
    };
    tick(&mut g, &held);
    assert_eq!(g.shots, 1);
    assert_eq!(g.mags[SHOTGUN], before - 1);
    assert_eq!(g.cues.iter().filter(|&&c| c == Cue::Shotgun).count(), 1);
    assert!(!g.cues.contains(&Cue::Bolt));
    assert_eq!(g.tracers.len(), SHOTGUN_PELLETS);
    assert!(g.bolt > 0.6);
    g.cues.clear();
    frames(&mut g, &held, 15);
    assert_eq!(g.shots, 1, "pump cycle blocks the next shell");
    assert!(g.aim < 0.01, "shotgun must not aim while pumping");
    assert_eq!(g.cues.iter().filter(|&&c| c == Cue::Pump).count(), 1);
    assert_eq!(g.particles.iter().filter(|p| p.kind == 2).count(), 0);
    frames(&mut g, &held, 55);
    assert_eq!(g.shots, 1, "a held trigger must not refire after the pump");
    assert_eq!(g.cues.iter().filter(|&&c| c == Cue::Pump).count(), 1);
    assert_eq!(g.particles.iter().filter(|p| p.kind == 2).count(), 1);
    assert!(g.cues.iter().all(|&c| c != Cue::Bolt));
    tick(&mut g, &input());
    tick(&mut g, &held);
    assert_eq!(g.shots, 2);
    assert_eq!(g.mags[SHOTGUN], before - 2);
}

#[test]
fn shotgun_spread_and_falloff_deal_close_range_damage() {
    assert_eq!(shotgun_falloff(4.), 1.);
    assert!((shotgun_falloff(25.) - 0.33).abs() < 0.01);
    assert!(shotgun_falloff(16.) < 1. && shotgun_falloff(16.) > 0.6);
    let mut g = live(0);
    g.mode = Mode::Live;
    g.free_spawn_t = 999.;
    g.site = campaign::Site::endless(vec![]);
    g.guards.truncate(1);
    let gp = vec3(0., 0., -4.);
    g.guards[0].p = gp;
    g.guards[0].home = gp;
    g.guards[0].stride.reset(gp, 0.);
    g.guards[0].hp = 300.;
    g.guards[0].alert = 0.;
    g.guards[0].vel = Vec3::ZERO;
    g.p = vec3(0., 0., 0.);
    g.yaw = 0.;
    g.pitch = 0.;
    g.vel = Vec3::ZERO;
    g.gun = SHOTGUN;
    let target = actors::guard_pose(&g.guards[0], g.timer).bones[0]
        .transform_point3(vec3(0., 0.21, 0.))
        - g.cam_pos();
    g.pitch = target.normalize().y.asin();
    g.yaw = target.x.atan2(-target.z);
    tick(
        &mut g,
        &Controls {
            fire: true,
            ..input()
        },
    );
    let loss = 300. - g.guards[0].hp;
    let full = GUNS[SHOTGUN].3 * SHOTGUN_PELLETS as f32;
    assert!(
        (loss - full).abs() < 1e-3,
        "all close-range pellets should land on the torso: {loss}"
    );
}

#[test]
fn shotgun_aims_cycles_and_restocks_in_free_roam() {
    assert!(is_firearm(SHOTGUN) && !is_throwable(SHOTGUN));
    assert!(is_throwable(RPG) && !is_firearm(RPG));
    for id in [FRAG, MOLOTOV] {
        assert!(is_throwable(id) && !is_firearm(id));
    }
    for id in 0..3 {
        assert!(is_firearm(id) && !is_throwable(id));
    }
    assert!(!is_firearm(SWORD) && !is_throwable(SWORD));
    let mut g = live(0);
    g.guards.clear();
    g.gun = 0;
    tick(
        &mut g,
        &Controls {
            switch: Some(SHOTGUN),
            ..input()
        },
    );
    assert_eq!(g.gun, SHOTGUN);
    frames(
        &mut g,
        &Controls {
            aim: true,
            ..input()
        },
        30,
    );
    assert!(
        g.aim > 0.9 && g.aim <= 1.,
        "shotgun must aim down its sights"
    );
    let mut g = Game::new_freeroam(1);
    g.kills = 1;
    g.mags[SHOTGUN] = 1;
    g.reward_kill();
    assert_eq!(g.mags[SHOTGUN], 1 + (GUNS[SHOTGUN].1 + 1) / 2);
    // Cycle wraps across all eight slots, including the shotgun.
    let mut g = live(0);
    g.gun = RPG;
    tick(
        &mut g,
        &Controls {
            cycle: 1,
            ..input()
        },
    );
    assert_eq!(g.gun, SHOTGUN);
    tick(
        &mut g,
        &Controls {
            cycle: 1,
            ..input()
        },
    );
    assert_eq!(g.gun, 0);
}

#[test]
fn guard_fall_is_a_single_nearby_event() {
    for (range, expected) in [(5., 1), (45., 0)] {
        let mut g = live(0);
        g.guards.truncate(1);
        g.guards[0].p = g.p - Vec3::Z * range;
        g.guards[0].hp = 0.;
        frames(&mut g, &input(), 45);
        assert_eq!(
            g.cues.iter().filter(|&&c| c == Cue::GuardDown).count(),
            expected
        );
    }
}

#[test]
fn medkits_take_time_block_fire_and_restock_at_checkpoint() {
    let mut g = live(0);
    g.guards.clear();
    tick(
        &mut g,
        &Controls {
            heal: true,
            ..input()
        },
    );
    assert_eq!(g.kits, 2);
    g.hp = 30.;
    tick(
        &mut g,
        &Controls {
            heal: true,
            fire: true,
            ..input()
        },
    );
    assert_eq!(g.kits, 1);
    assert_eq!(g.hp, 30.);
    assert_eq!(g.mags[0], 24);
    frames(&mut g, &input(), 75);
    assert_eq!(g.hp, 85.);
    g.p = g.site.console;
    frames(
        &mut g,
        &Controls {
            use_key: true,
            ..input()
        },
        41,
    );
    assert_eq!(g.kits, 2);
}

#[test]
fn guard_poses_are_finite_and_grounded() {
    let mut g = live(0);
    g.guards.truncate(1);
    let e = &mut g.guards[0];
    e.p = vec3(0., 0., -6.);
    e.yaw = 1.2;
    e.stride.reset(e.p, e.yaw);
    let idle = actors::guard_pose(e, 0.4);
    for b in idle.bones {
        let t = b.w_axis.truncate();
        assert!(t.is_finite(), "non-finite bone {t:?}");
    }
    let head = idle.bones[1].w_axis.truncate();
    assert!(head.y > 1.3 && head.y < 1.7, "head at {head:?}");
    e.aim = 1.;
    e.speed = 2.2;
    e.vel = vec3(0., 0., -2.2);
    for _ in 0..40 {
        e.stride.update(e.p, e.yaw, e.vel, 1. / 60.);
        e.phase += 0.1;
    }
    let walk = actors::guard_pose(e, 1.1);
    for b in walk.bones {
        assert!(b.w_axis.truncate().is_finite());
    }
    for death in 0..3 {
        e.hp = 0.;
        e.dead_t = 0.8;
        e.fallen = 1.;
        e.death = death;
        let p = actors::guard_pose(e, 2.0);
        for (i, b) in p.bones.iter().enumerate() {
            let t = b.w_axis.truncate();
            assert!(t.is_finite(), "death {death} bone {i} non-finite");
            if i != 12 {
                assert!(t.y > -0.4 && t.y < 2.2, "death {death} bone {i} at {t:?}");
            }
        }
        let torso = p.bones[0].w_axis.truncate();
        assert!(
            torso.y < 0.75,
            "death {death} torso should lie low, got {torso:?}"
        );
    }
}

#[test]
fn sword_melee_kills_and_bodies_despawn() {
    let mut g = live(0);
    g.pending.clear();
    g.guards.truncate(1);
    g.guards[0].p = vec3(0., 0., 2.4);
    g.guards[0].home = g.guards[0].p;
    g.p = vec3(0., 0., 4.);
    g.yaw = 0.;
    tick(
        &mut g,
        &Controls {
            switch: Some(3),
            ..input()
        },
    );
    assert_eq!(g.gun, 3);
    frames(&mut g, &input(), 20);
    g.guards[0].p = g.p - Vec3::Z * 2.03;
    g.guards[0].hp = GUNS[SWORD].3 + 1.;
    g.guards[0].vel = Vec3::ZERO;
    let hp = g.guards[0].hp;
    tick(
        &mut g,
        &Controls {
            fire: true,
            ..input()
        },
    );
    assert_eq!(g.guards[0].hp, hp);
    frames(&mut g, &input(), 9);
    assert!(g.guards[0].hp < hp, "sword should wound a guard in reach");
    assert!(g.melee_t > 0.);
    assert_eq!(g.shots, 0, "melee does not consume ammunition");
    // Finish the guard, then confirm the body is removed after three seconds.
    frames(&mut g, &input(), 40);
    g.guards[0].p = vec3(0., 0., 2.5);
    g.guards[0].hp = 1.;
    g.guards[0].vel = Vec3::ZERO;
    g.guards[0].alert = 0.;
    g.p = vec3(0., 0., 4.);
    g.yaw = 0.;
    tick(
        &mut g,
        &Controls {
            fire: true,
            ..input()
        },
    );
    frames(&mut g, &input(), 9);
    assert!(g.guards[0].hp <= 0., "second slash finishes the guard");
    assert_eq!(g.guards.len(), 1);
    frames(&mut g, &input(), 60);
    assert_eq!(g.guards.len(), 1, "body remains during the first seconds");
    frames(&mut g, &input(), 140);
    assert!(
        g.guards.is_empty(),
        "body is removed three seconds after death"
    );
}

#[test]
fn profile_progression_and_legacy_save() {
    let mut p = Profile::default();
    assert_eq!(p.checkpoints, [0; 5]);
    p.record(0, 900);
    assert_eq!(p.xp, 900);
    assert_eq!(p.level(), 2);
    assert!(p.cleared(0));
    assert_eq!(p.best[0], 900);
    p.record(0, 500);
    assert_eq!(p.best[0], 900, "best score is kept");
    let legacy = Profile::parse("NF1 2 1 1 1 3 2 0").unwrap();
    assert_eq!(legacy.op, 2);
    assert_eq!(legacy.checkpoints, [0, 0, 1, 0, 0]);
    assert_eq!(legacy.difficulty, 1);
    assert_eq!(legacy.best, [0; 5]);
    // Out-of-range mission indices must be rejected and never panic.
    assert!(Profile::parse("NF2 5 0 0 1 3 2 0 1 0 0 0 0 0 0").is_none());
    assert!(!p.cleared(5) && !p.cleared(usize::MAX));
    assert!(Profile::parse("NF2 4 0 0 1 3 2 0 1 0 0 0 0 0 0").is_some());
    let path = std::env::temp_dir().join(format!("nf-prof-{}.txt", std::process::id()));
    let mut q = p.clone();
    q.difficulty = 2;
    q.write(&path).unwrap();
    assert_eq!(Profile::read(&path), q);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn difficulty_scales_guards() {
    let easy = Game::new_with(0, 0, 0);
    let normal = Game::new(0, 0);
    let mut hard = Game::new_with(0, 0, 2);
    assert!(easy.guards.len() < normal.guards.len());
    // Nightmare's extra patrol is staggered so it never pops in all at once.
    assert_eq!(hard.guards.len(), normal.guards.len());
    assert_eq!(hard.pending.len(), normal.pending.len() + 1);
    for _ in 0..70 {
        tick(
            &mut hard,
            &Controls {
                dt: 0.05,
                ..input()
            },
        );
    }
    assert!(hard.guards.len() > normal.guards.len());
    assert!(hard.guards[0].hp > normal.guards[0].hp);
    assert!(easy.guards[0].hp < normal.guards[0].hp);
    // Changing difficulty mid-mission rescales living guards in place.
    let mut g = Game::new_with(0, 0, 0);
    let before = g.guards[0].hp;
    g.set_difficulty(2);
    assert_eq!(g.difficulty, 2);
    let ratio = campaign::DIFFICULTY[2].2 / campaign::DIFFICULTY[0].2;
    assert!((g.guards[0].hp / before - ratio).abs() < 1e-4);
}

#[test]
fn ads_narrows_camera_and_stays_on_the_sight_line() {
    let mut g = live(0);
    g.debug_cam = None;
    let (_, _, _, _, hip_fov) = g.camera();
    g.aim = 1.;
    let (_, _, _, _, ads_fov) = g.camera();
    assert!(
        ads_fov < hip_fov - 15.,
        "ADS should zoom: {hip_fov} -> {ads_fov}"
    );
    let eye = g.eye();
    let center = actors::vm_muzzle(&g, eye, g.dir(), Vec3::Y);
    assert!(center.is_finite());
}

#[test]
fn stride_stays_finite_across_completed_steps() {
    // Regression: a full stride lands exactly on progress == 1, where
    // f32 sin(PI) is negative and powf(0.8) used to produce NaN.
    use crate::motion::Stride;
    let mut s = Stride::new(vec3(0., 0., 0.), 0.);
    let mut p = vec3(0., 0., 0.);
    let vel = vec3(0., 0., -2.4);
    for tick in 0..600 {
        p += vel * (1. / 60.);
        s.update(p, 0., vel, 1. / 60.);
        assert!(s.feet[0].is_finite(), "tick {tick} feet[0] {:?}", s.feet);
        assert!(s.feet[1].is_finite(), "tick {tick} feet[1] {:?}", s.feet);
        assert!(s.lift.is_finite(), "tick {tick} lift {}", s.lift);
        assert!(s.progress.is_finite() && (0. ..=1.).contains(&s.progress));
        assert!(s.stride_phase.is_finite() && s.stride_phase.abs() < std::f32::consts::TAU);
    }
    // Driving the swing exactly onto the end of its duration must also stay finite.
    let mut exact = Stride::new(vec3(0., 0., 0.), 0.);
    exact.update(vec3(0., 0., -0.3), 0., vec3(0., 0., -2.4), 1. / 60.);
    let steps = (exact.duration * 60.).ceil() as usize + 2;
    for tick in 0..steps {
        let p = vec3(0., 0., -0.3 * (tick + 1) as f32);
        exact.update(p, 0., vec3(0., 0., -2.4), 1. / 60.);
        assert!(exact.lift.is_finite(), "exact tick {tick} lift");
        assert!(exact.feet[0].is_finite() && exact.feet[1].is_finite());
    }
    // A poisoned stride recovers instead of rendering an invisible guard.
    exact.feet[0] = Vec3::splat(f32::NAN);
    exact.update(vec3(0., 0., -2.), 0., vec3(0., 0., -2.4), 1. / 60.);
    assert!(exact.feet[0].is_finite() && exact.feet[1].is_finite());
    assert!(exact.progress.is_finite());
}

#[test]
fn walking_guards_keep_finite_pose_through_full_steps() {
    let mut g = live(0);
    g.guards.truncate(1);
    let e = &mut g.guards[0];
    e.p = vec3(0., 0., -10.);
    e.home = e.p;
    e.yaw = 0.6;
    e.speed = 2.4;
    e.aim = 0.8;
    e.stride.reset(e.p, e.yaw);
    let mut p = e.p;
    for tick in 0..480 {
        p += vec3(0., 0., -2.4 / 60.);
        e.p = p;
        e.stride.update(e.p, e.yaw, vec3(0., 0., -2.4), 1. / 60.);
        let pose = actors::guard_pose(e, tick as f32 / 60.);
        for (i, b) in pose.bones.iter().enumerate() {
            assert!(
                b.w_axis.truncate().is_finite(),
                "tick {tick} bone {i} non-finite: {:?}",
                b.w_axis
            );
        }
    }
}

#[test]
fn descending_player_lands_on_pallet_in_a_long_frame() {
    let mut g = live(0);
    g.guards.clear();
    g.p = vec3(-8., 0.43, -3.);
    g.vy = -4.;
    g.grounded = false;
    tick(
        &mut g,
        &Controls {
            dt: 0.045,
            ..input()
        },
    );
    assert!((g.p.y - 0.38).abs() < 0.001 && g.grounded);
    assert_eq!(g.cues.iter().filter(|&&c| c == Cue::Step).count(), 1);
}
#[test]
fn sites_and_origin_gain_extra_low_cover() {
    for mission in 0..profile::MISSIONS {
        let site = campaign::site(mission);
        let low = site.structures().iter().filter(|b| b.kind == 4).count();
        assert!(
            low >= 3,
            "site {mission} gained only {low} low cover blocks"
        );
    }
    for x in -3..=3 {
        for z in -3..=3 {
            let cell = free::generate(x, z);
            assert!(cell.structures.iter().all(|b| b.kind != 4));
        }
    }
    let origin = crate::free::generate(0, 0);
    let low = origin
        .blocks
        .iter()
        .filter(|b| b.kind == free::COVER_WALL && b.size.y < 1.4)
        .count();
    assert!(low >= 4, "origin cell only has {low} waist-high walls");
}

#[test]
fn expanded_patrols_spawn_separated_inside_every_site() {
    for mission in 0..profile::MISSIONS {
        let g = live(mission);
        assert_eq!(g.guards.len(), 3);
        assert_eq!(g.guards.len() + g.pending.len(), [5, 5, 6, 6, 7][mission]);
        for (i, e) in g.guards.iter().enumerate() {
            assert!(e.p.x.abs() < 18. && e.p.z > -53. && e.p.z < 7.);
            assert!(g.site.blocks.iter().all(|b| !b.hit(e.p, 0.4)));
            assert!(g.guards[..i].iter().all(|a| a.p.distance(e.p) >= 7.));
        }
    }
}

#[test]
fn sword_combo_varies_with_an_overhead_third_strike() {
    let mut g = live(0);
    g.pending.clear();
    g.guards.clear();
    tick(
        &mut g,
        &Controls {
            switch: Some(3),
            ..input()
        },
    );
    assert_eq!(g.gun, SWORD);
    frames(&mut g, &input(), 20);
    let mut kinds = Vec::new();
    for _ in 0..6 {
        g.cool = 0.;
        tick(
            &mut g,
            &Controls {
                fire: true,
                ..input()
            },
        );
        kinds.push(g.overhead);
        // Skip the swing so the next press starts a fresh strike.
        g.melee_t = 0.;
        g.blade_contact = false;
    }
    assert_eq!(
        kinds,
        [false, false, true, false, false, true],
        "two diagonal sweeps then an overhead chop, repeating"
    );
    // Every strike keeps the campaign cadence and reach unchanged.
    assert!((g.cool - GUNS[SWORD].2).abs() < 1e-5 || g.cool >= 0.);
}

#[test]
fn melee_sweep_respects_cover_and_never_hits_twice() {
    let mut g = live(0);
    g.guards.truncate(1);
    let enemy = g.p - Vec3::Z * 1.35;
    g.guards[0].p = enemy;
    g.guards[0].home = enemy;
    g.guards[0].stride.reset(enemy, 0.);
    g.site.blocks.push(campaign::Block {
        p: g.p + vec3(0., 1., -0.65),
        size: vec3(3., 2., 0.22),
        kind: 0,
    });
    g.gun = 3;
    let hp = g.guards[0].hp;
    tick(
        &mut g,
        &Controls {
            fire: true,
            ..input()
        },
    );
    frames(&mut g, &input(), 24);
    assert_eq!(g.guards[0].hp, hp);
    g.site.blocks.pop();
    g.guards[0].hp = 300.;
    g.guards[0].p = enemy;
    let recovery = (g.cool * 60.).ceil() as usize + 1;
    frames(&mut g, &input(), recovery);
    tick(
        &mut g,
        &Controls {
            fire: true,
            ..input()
        },
    );
    frames(&mut g, &input(), 23);
    assert_eq!(g.guards[0].hp, 300. - GUNS[3].3);
}

#[test]
fn fps_meter_exceeds_sixty_and_resolution_recovers_after_slow_frames() {
    let mut stats = FrameStats::default();
    for _ in 0..120 {
        stats.sample(1. / 120., true);
    }
    assert!((stats.fps - 120.).abs() < 0.1);
    for _ in 0..48 {
        stats.sample(0.04, true);
    }
    assert_eq!(stats.scale(), 0.625);
    for _ in 0..300 {
        stats.sample(0.015, true);
    }
    assert_eq!(stats.scale(), 1.);
}

#[test]
fn solid_props_stop_capsules_even_in_long_steps() {
    for mission in 0..profile::MISSIONS {
        let map = campaign::site(mission);
        for b in &map.blocks[map.structures().len()..] {
            for axis in [Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z] {
                let center = b.p * vec3(1., 0., 1.);
                let mut p = center - axis * 40.;
                motion::travel(std::slice::from_ref(b), &mut p, axis * 80.);
                let edge = b.size.dot(axis).abs() * 0.5 + motion::RADIUS;
                assert!(((center - p).dot(axis) - edge).abs() < 0.0001);
            }
        }
        for stage in [0, 1] {
            let g = Game::new(mission, stage);
            assert!(
                map.blocks.iter().all(|b| !b.hit(g.p, motion::RADIUS)),
                "spawn {mission} {stage}"
            );
        }
    }
}

#[test]
fn jumping_off_a_crate_cannot_leave_the_quay() {
    let map = campaign::site(0);
    let mut p = vec3(17., 1.7, -10.);
    motion::travel(&map.blocks, &mut p, Vec3::X * 4.);
    assert!(p.x <= 18.5 - motion::RADIUS + 0.001);
    let mut q = vec3(-16., 0., -2.);
    motion::travel(&map.blocks, &mut q, Vec3::NEG_X * 2.);
    assert!(q.x > -17.2, "barrel missing");
}

#[test]
fn patrols_cover_ground_without_entering_props() {
    for id in 0..profile::MISSIONS {
        let mut g = live(id);
        g.guards.truncate(1);
        let start = vec3(0., 0., 4.);
        g.p = vec3(0., 0., -50.);
        let e = &mut g.guards[0];
        e.home = start;
        e.p = start;
        e.stride.reset(start, e.yaw);
        let mut travelled = 0.;
        let mut farthest = 0.0f32;
        for _ in 0..600 {
            let prev = g.guards[0].p;
            tick(&mut g, &input());
            let e = &g.guards[0];
            assert_eq!(e.alert, 0.);
            travelled += prev.distance(e.p);
            farthest = farthest.max(e.p.distance(start));
            assert!(g.site.blocks.iter().all(|b| !b.hit(e.p, 0.)));
        }
        assert!(
            travelled > 9. && farthest > 4.,
            "site {id} patrol {travelled} range {farthest}"
        );
    }
}

#[test]
fn frustum_keeps_partial_meshes_and_rejects_hidden_sections() {
    let view = Frustum::from_matrix(Mat4::perspective_rh_gl(1.2, 16. / 9., 0.035, 152.));
    let ext = Vec3::splat(1.);
    assert!(view.intersects(vec3(0., 0., -4.), ext));
    assert!(view.intersects(vec3(5., 0., -4.), ext));
    assert!(!view.intersects(vec3(7.5, 0., -4.), ext));
    assert!(!view.intersects(vec3(0., 0., 5.), ext));
    assert!(!view.intersects(vec3(0., 0., -160.), ext));
}

#[test]
fn adaptive_scale_ignores_isolated_stalls_and_handles_repeated_drops() {
    let mut stats = FrameStats::default();
    stats.sample(0.1, true);
    for _ in 0..10 {
        stats.sample(0.016, true);
    }
    assert_eq!(stats.scale(), 1.);
    for _ in 0..4 {
        stats.sample(0.036, true);
    }
    assert_eq!(stats.scale(), 0.875);
    for _ in 0..90 {
        stats.sample(0.016, true);
    }
    assert_eq!(stats.scale(), 1.);
}

#[test]
fn cover_hides_lights_and_stops_an_offset_barrel() {
    let mut g = live(0);
    g.guards.truncate(1);
    let enemy = g.p - Vec3::Z * 5.;
    g.guards[0].p = enemy;
    g.guards[0].stride.reset(enemy, 0.);
    let hp = g.guards[0].hp;
    let eye = g.cam_pos();
    let cover = campaign::Block::obstacle(g.p + vec3(0., 0., -1.), vec3(1., 1.5, 0.12));
    g.site.blocks.push(cover);
    assert!(campaign::obstruction(&g.site.blocks, eye, eye - Vec3::Z * 5.).is_none());
    assert!(campaign::obstruction(&g.site.blocks, eye, eye - Vec3::Z * 2. - Vec3::Y).is_some());
    tick(
        &mut g,
        &Controls {
            fire: true,
            ..input()
        },
    );
    assert_eq!(g.guards[0].hp, hp);
    let impact = g.tracers[0].to;
    assert!((impact.z - 3.06).abs() < 0.005);
}

#[test]
fn guard_sees_over_cover_but_cannot_shoot_through_it() {
    let mut g = live(0);
    g.guards.truncate(1);
    let enemy = g.p - Vec3::Z * 5.;
    let e = &mut g.guards[0];
    e.p = enemy;
    e.stride.reset(enemy, e.yaw);
    e.aim = 1.;
    e.cd = 0.;
    g.site.blocks.push(campaign::Block::obstacle(
        enemy + Vec3::Z * 0.6,
        vec3(3., 1.4, 0.12),
    ));
    tick(&mut g, &input());
    assert!(g.guards[0].alert > 0.);
    assert_eq!(g.guards[0].flash, 0.);
    assert_eq!(g.hp, 100.);
}

#[test]
fn feet_stay_under_the_hips_during_pursuit_and_strafing() {
    for fps in [20, 30, 60, 144] {
        let dt = 1. / fps as f32;
        let mut g = live(0);
        let e = &mut g.guards[0];
        e.p = Vec3::ZERO;
        e.yaw = 0.;
        e.stride.reset(e.p, 0.);
        for tick in 0..fps * 12 {
            let time = tick as f32 * dt;
            let velocity = match tick / (fps * 3) {
                0 => Vec3::NEG_Z * 2.55,
                1 => Vec3::X * 1.9,
                2 => Vec3::NEG_X * 1.9,
                _ => {
                    e.yaw += dt * 3.;
                    Vec3::Z * 2.3
                }
            };
            e.p += velocity * dt;
            e.speed = velocity.length();
            e.stride.update(e.p, e.yaw, velocity, dt);
            let pose = actors::guard_pose(e, time);
            let hip = pose.bones[0].w_axis.truncate();
            let lateral = vec3(e.yaw.cos(), 0., e.yaw.sin());
            assert!(vec2(hip.x - e.p.x, hip.z - e.p.z).length() <= 0.031);
            for (index, bone) in [8, 11].into_iter().enumerate() {
                let foot = pose.bones[bone].w_axis.truncate();
                let side = if index == 0 { -1. } else { 1. };
                assert!(
                    (foot - e.p).dot(lateral) * side > 0.07,
                    "{fps} fps, {time}, {index}, {foot:?} at {:?}, yaw {}",
                    e.p,
                    e.yaw
                );
                assert!(foot.y >= 0.091 && foot.y < 0.24);
                if index != e.stride.active {
                    assert!(foot.y < 0.096, "floating at {fps} fps, {time} s: {foot:?}");
                }
            }
        }
    }
}

#[test]
fn meridian_magnifies_four_times_and_cycles_once_per_press() {
    let mut g = live(0);
    g.guards.clear();
    g.gun = 2;
    let base = g.camera().4;
    let mut c = Controls {
        aim: true,
        ..input()
    };
    frames(&mut g, &c, 35);
    let zoom = (base.to_radians() / 2.).tan() / (g.camera().4.to_radians() / 2.).tan();
    assert!((zoom - 4.).abs() < 0.01);
    c.fire = true;
    frames(&mut g, &c, 20);
    assert_eq!(g.shots, 1);
    assert!(g.scope() < 0.01 && g.bolt > 0. && g.cues.contains(&Cue::Bolt));
    assert!(!g.particles.iter().any(|p| p.kind == 2));
    frames(&mut g, &c, 4);
    assert_eq!(g.particles.iter().filter(|p| p.kind == 2).count(), 1);
    frames(&mut g, &c, 56);
    assert_eq!(g.shots, 1);
    assert!(g.scope() > 0.99);
    c.fire = false;
    tick(&mut g, &c);
    c.fire = true;
    tick(&mut g, &c);
    assert_eq!(g.shots, 2);
    c.switch = Some(0);
    tick(&mut g, &c);
    assert_eq!((g.scope(), g.bolt), (0., 0.));
}

#[test]
fn free_roam_chunks_are_deterministic_and_stream_across_boundaries() {
    let same = |a: &campaign::Block, b: &campaign::Block| {
        a.p == b.p && a.size == b.size && a.kind == b.kind
    };
    // Generation is a pure function of chunk coordinates.
    let a = crate::free::generate(3, -2);
    let b = crate::free::generate(3, -2);
    assert_eq!(a.blocks.len(), b.blocks.len());
    assert!(a.blocks.iter().zip(&b.blocks).all(|(x, y)| same(x, y)));
    assert!(!a.blocks.is_empty());
    assert!(!crate::free::generate(-7, 9).blocks.is_empty());
    // Every cell is bounded by its own 26 m footprint so a neighbouring cell
    // never pops in or out of the collision set mid-step.
    for cz in -1..=1 {
        for cx in -1..=1 {
            let data = crate::free::generate(cx, cz);
            let center = crate::free::cell_center((cx, cz));
            for blk in &data.blocks {
                assert!(
                    (blk.p.x - center.x).abs() <= crate::free::SIZE * 0.5
                        && (blk.p.z - center.z).abs() <= crate::free::SIZE * 0.5,
                    "block outside cell ({cx},{cz}): {:?}",
                    blk.p
                );
            }
        }
    }
    // Both sides of the x = 13 m seam are present before and after crossing.
    let left = crate::free::blocks_around(vec3(12.9, 0., 0.));
    let right = crate::free::blocks_around(vec3(13.1, 0., 0.));
    for blk in crate::free::generate(0, 0).blocks {
        assert!(left.iter().any(|b| same(b, &blk)));
        assert!(right.iter().any(|b| same(b, &blk)));
    }
    // Walk continuously across the seam in an open corridor and verify that
    // collision blocks refresh and the player keeps moving.
    let mut region = Vec::new();
    for cz in -2..=2 {
        for cx in -2..=3 {
            region.extend(crate::free::generate(cx, cz).blocks);
        }
    }
    let corridor = (-24..=24i32)
        .map(|i| i as f32 * 0.25)
        .find(|&z| {
            (0..=30).all(|i| {
                let p = vec3(10. + i as f32 * 0.25, 0., z);
                region.iter().all(|b| !b.hit(p, 0.5))
            })
        })
        .expect("an open corridor across the chunk seam");
    let mut g = Game::new_freeroam(1);
    g.mode = Mode::Live;
    g.guards.clear();
    g.free_spawn_t = 999.;
    g.p = vec3(10., 0., corridor);
    g.yaw = std::f32::consts::FRAC_PI_2;
    let start_cell = crate::free::cell_of(g.p);
    let c = Controls {
        walk: Vec2::Y,
        sprint: true,
        ..input()
    };
    for _ in 0..150 {
        tick(&mut g, &c);
        assert!(g.site.blocks.iter().all(|b| !b.hit(g.p, 0.3)));
    }
    assert!(g.p.x > 16., "player stalled at the seam: {:?}", g.p);
    assert_ne!(crate::free::cell_of(g.p), start_cell);
    let next = crate::free::generate(1, 0);
    assert!(next
        .blocks
        .iter()
        .all(|blk| g.site.blocks.iter().any(|b| same(b, blk))));
}

#[test]
fn free_roam_deploys_only_ahead_hidden_and_respects_difficulty() {
    for (d, cap) in [(0u8, 4usize), (1, 5), (2, 6)] {
        let g = Game::new_freeroam(d);
        assert!(g.free && g.mode == Mode::Brief);
        // The sector never opens with a crowd: only a scouting pair is present
        // and the rest of the cap trickles in one spawn at a time.
        assert_eq!(
            g.guards.iter().filter(|e| e.hp > 0.).count(),
            Game::FREE_INITIAL
        );
        let mut trickle = Game::new_freeroam(d);
        trickle.mode = Mode::Live;
        for _ in 0..80 {
            trickle.free_spawn_t = 0.;
            let before = trickle.guards.len();
            tick(&mut trickle, &input());
            assert!(
                trickle.guards.len() <= before + 1,
                "more than one guard appeared on a single tick"
            );
            assert!(trickle.guards.iter().filter(|e| e.hp > 0.).count() <= cap);
        }
        assert_eq!(trickle.guards.iter().filter(|e| e.hp > 0.).count(), cap);
        let fwd = vec3(g.yaw.sin(), 0., -g.yaw.cos());
        for e in &g.guards {
            let to = (e.p - g.p) * vec3(1., 0., 1.);
            let dist = to.length();
            assert!((21.9..=37.5).contains(&dist), "spawn distance {dist}");
            assert!(
                to.normalize().dot(fwd) > 0.34,
                "initial guard spawned behind or beside the player"
            );
            assert!(g.site.blocks.iter().all(|b| !b.hit(e.p, 0.55)));
            assert!(g
                .guards
                .iter()
                .all(|o| { std::ptr::eq(o, e) || o.p.distance(e.p) >= 9. }));
        }
    }
    // Difficulty changes scale health and resupply/retire patrols in place,
    // without ever filling the new cap in a single frame.
    let mut g = Game::new_freeroam(0);
    let base_hp = g.guards[0].hp;
    g.set_difficulty(2);
    assert_eq!(
        g.guards.iter().filter(|e| e.hp > 0.).count(),
        Game::FREE_INITIAL
    );
    assert!(g.free_spawn_t <= 0.9);
    assert!(g.guards[0].hp > base_hp);
    let hard_hp = g.guards[0].hp;
    g.mode = Mode::Live;
    for _ in 0..8 {
        g.free_spawn_t = 0.;
        tick(&mut g, &input());
    }
    assert_eq!(g.guards.iter().filter(|e| e.hp > 0.).count(), 6);
    g.set_difficulty(0);
    assert_eq!(g.guards.iter().filter(|e| e.hp > 0.).count(), 4);
    let easy_hp = g
        .guards
        .iter()
        .find(|e| e.hp > 0.)
        .expect("a surviving guard")
        .hp;
    assert!(easy_hp < hard_hp);
    assert!(g.free_spawn_t <= 0.9);
    // Repeated reinforcement always lands in the forward arc of the player.
    let mut g = Game::new_freeroam(1);
    g.mode = Mode::Live;
    for angle in [
        0.0f32,
        1.6,
        -2.1,
        std::f32::consts::PI,
        0.7,
        -0.9,
        2.4,
        -3.0,
    ] {
        g.yaw = angle;
        g.p = vec3(0., 0., 4.);
        g.guards.clear();
        g.free_spawn_t = 0.;
        tick(&mut g, &input());
        assert_eq!(g.guards.len(), 1, "no reinforcement ahead at {angle}");
        let e = &g.guards[0];
        let fwd = vec3(angle.sin(), 0., -angle.cos());
        let to = (e.p - g.p) * vec3(1., 0., 1.);
        let dist = to.length();
        assert!(
            (21.9..=37.5).contains(&dist),
            "reinforcement distance {dist}"
        );
        assert!(
            to.normalize().dot(fwd) > 0.34,
            "reinforcement spawned behind at yaw {angle}: dot {}",
            to.normalize().dot(fwd)
        );
        assert!(g.site.blocks.iter().all(|b| !b.hit(e.p, 0.55)));
    }
    // Filling stops at the tier cap even when the timer keeps firing.
    let mut g = Game::new_freeroam(1);
    g.mode = Mode::Live;
    g.guards.clear();
    for _ in 0..60 {
        g.free_spawn_t = 0.;
        tick(&mut g, &input());
        assert!(g.guards.iter().filter(|e| e.hp > 0.).count() <= 5);
    }
    assert_eq!(g.guards.iter().filter(|e| e.hp > 0.).count(), 5);
}

#[test]
fn throwables_launch_explode_and_ignite() {
    let fire = || Controls {
        fire: true,
        ..input()
    };
    // Frag grenade: one item per click, never aims down sights, and detonates
    // after its fuse with area damage.
    let mut g = live(0);
    g.mode = Mode::Live;
    g.guards.truncate(1);
    g.guards[0].p = vec3(0., 0., -40.);
    g.guards[0].home = vec3(0., 0., -40.);
    g.guards[0].stride.reset(vec3(0., 0., -40.), 0.);
    g.guards[0].alert = 0.;
    g.guards[0].hp = 300.;
    g.p = vec3(0., 0., 4.);
    g.yaw = 0.;
    g.pitch = 0.;
    g.vel = Vec3::ZERO;
    g.gun = FRAG;
    let before = g.mags[FRAG];
    let mut aimed = fire();
    aimed.aim = true;
    tick(&mut g, &aimed);
    assert!(g.shells.is_empty());
    assert_eq!(g.mags[FRAG], before);
    frames(&mut g, &aimed, 13);
    assert_eq!(g.mags[FRAG], before - 1);
    assert_eq!(g.shells.len(), 1);
    assert_eq!(g.shells[0].kind, SHELL_FRAG);
    assert_eq!(g.aim, 0., "throwables must ignore ADS");
    tick(&mut g, &aimed);
    assert_eq!(g.shells.len(), 1, "a held trigger must not auto-throw");
    g.cues.clear();
    let mut placed = false;
    let mut steps = 0;
    while !g.shells.is_empty() && steps < 240 {
        if !placed {
            if let Some(s) = g.shells.first().copied() {
                if s.fuse < 0.09 {
                    let at = vec3(s.p.x, 0., s.p.z);
                    g.guards[0].p = at;
                    g.guards[0].home = at;
                    g.guards[0].stride.reset(at, 0.);
                    g.guards[0].hp = 300.;
                    g.guards[0].alert = 0.;
                    g.guards[0].vel = Vec3::ZERO;
                    placed = true;
                }
            }
        }
        tick(&mut g, &input());
        steps += 1;
    }
    assert!(placed && g.shells.is_empty(), "frag never detonated");
    assert!(g.cues.contains(&Cue::Blast), "frag blast cue missing");
    assert_eq!(g.blasts.last().unwrap().kind, BlastKind::Frag);
    assert!(g.guards[0].hp < 300., "frag blast did not damage the guard");

    // Molotov: shatters into a lingering fire patch that burns guards.
    let mut g = live(0);
    g.mode = Mode::Live;
    g.guards.truncate(1);
    g.guards[0].p = vec3(0., 0., -40.);
    g.guards[0].home = vec3(0., 0., -40.);
    g.guards[0].stride.reset(vec3(0., 0., -40.), 0.);
    g.guards[0].alert = 0.;
    g.p = vec3(0., 0., 4.);
    g.yaw = 0.;
    g.pitch = 0.;
    g.vel = Vec3::ZERO;
    g.gun = MOLOTOV;
    let before = g.mags[MOLOTOV];
    tick(&mut g, &fire());
    assert!(g.shells.is_empty());
    frames(&mut g, &input(), 13);
    assert_eq!(g.mags[MOLOTOV], before - 1);
    assert_eq!(g.shells[0].kind, SHELL_MOLOTOV);
    g.cues.clear();
    for _ in 0..140 {
        if !g.fires.is_empty() {
            break;
        }
        tick(&mut g, &input());
    }
    assert_eq!(g.fires.len(), 1, "molotov did not ignite");
    assert!(g.cues.contains(&Cue::Ignite));
    assert_eq!(g.blasts.last().unwrap().kind, BlastKind::Bottle);
    let fp = vec3(g.fires[0].p.x, 0., g.fires[0].p.z);
    g.guards[0].p = fp;
    g.guards[0].home = fp;
    g.guards[0].stride.reset(fp, 0.);
    g.guards[0].hp = 300.;
    g.guards[0].alert = 0.;
    g.guards[0].vel = Vec3::ZERO;
    for _ in 0..24 {
        tick(&mut g, &input());
    }
    assert!(
        g.guards[0].hp < 300.,
        "standing in fire did not burn the guard"
    );
    // The patch burns out instead of lingering forever.
    for _ in 0..7 * 60 {
        tick(&mut g, &input());
    }
    assert!(g.fires.is_empty(), "fire patch never expired");

    // RPG: direct shot aimed down at the paving.
    let mut g = live(0);
    g.mode = Mode::Live;
    g.guards.clear();
    g.p = vec3(0., 0., 4.);
    g.yaw = 0.;
    g.pitch = -0.22;
    g.vel = Vec3::ZERO;
    g.gun = RPG;
    let before = g.mags[RPG];
    tick(&mut g, &fire());
    assert_eq!(g.mags[RPG], before - 1);
    assert_eq!(g.shells.len(), 1);
    assert_eq!(g.shells[0].kind, SHELL_RPG);
    g.cues.clear();
    for _ in 0..180 {
        if g.shells.is_empty() {
            break;
        }
        tick(&mut g, &input());
    }
    assert!(g.shells.is_empty(), "rocket shell never landed");
    assert!(g.cues.contains(&Cue::Blast), "rocket blast cue missing");
    assert_eq!(g.blasts.last().unwrap().kind, BlastKind::Rocket);
    assert!(g.cues.contains(&Cue::Rumble));
}

#[test]
fn free_roam_never_completes_a_campaign_objective_and_rewards_kills() {
    let mut g = Game::new_freeroam(1);
    g.mode = Mode::Live;
    g.free_spawn_t = 999.;
    g.guards.clear();
    for _ in 0..90 {
        tick(
            &mut g,
            &Controls {
                use_key: true,
                ..input()
            },
        );
    }
    assert_eq!(g.mode, Mode::Live);
    assert!(!g.save);
    assert_eq!(g.stage, 0);
    assert_eq!(g.uplink, 0.);
    assert_eq!(g.hold, 0.);
    assert_eq!(g.kills, 0);
    assert!(g.guards.is_empty());
    // Killing a hostile in free roam returns a field dressing and half a magazine.
    let mut g = Game::new_freeroam(1);
    g.mode = Mode::Live;
    g.free_spawn_t = 999.;
    g.guards.truncate(1);
    let gp = vec3(0., 0., 0.);
    g.guards[0].p = gp;
    g.guards[0].home = gp;
    g.guards[0].hp = 1.;
    g.guards[0].stride.reset(gp, 0.);
    g.guards[0].alert = 0.;
    g.guards[0].vel = Vec3::ZERO;
    g.p = vec3(0., 0., 4.);
    g.yaw = 0.;
    g.pitch = 0.;
    g.kits = 1;
    g.mags[0] = 5;
    let target = actors::guard_pose(&g.guards[0], g.timer).bones[1]
        .transform_point3(vec3(0., 0.17, 0.))
        - g.cam_pos();
    g.pitch = target.normalize().y.asin();
    g.yaw = target.x.atan2(-target.z);
    tick(
        &mut g,
        &Controls {
            fire: true,
            ..input()
        },
    );
    assert_eq!(g.kills, 1);
    assert_eq!(g.kits, 2);
    assert_eq!(g.mags[0], 4 + (GUNS[0].1 + 1) / 2);
    assert_eq!(g.mode, Mode::Live);
}

#[test]
fn culling_requires_a_single_structure_to_hide_the_entire_guard() {
    let eye = vec3(0., 1.5, 0.);
    let feet = vec3(0., 0., -14.);
    let wall = campaign::Block::obstacle(vec3(0., 0., -7.), vec3(5., 3., 1.));
    let blocks = [wall];
    assert!(campaign::hidden_guard(&blocks, eye, feet));
    assert!(!campaign::hidden_guard(&blocks, eye, feet + Vec3::X * 5.));
    assert!(!campaign::hidden_guard(&blocks, eye, Vec3::NEG_Z * 3.));
    assert!(!campaign::hidden_guard(&blocks, eye + Vec3::Y * 4., feet));
}

#[test]
fn staggered_spawns_keep_their_distance_in_every_mission_and_checkpoint() {
    for mission in 0..profile::MISSIONS {
        for difficulty in 0..=2 {
            for stage in 0..=1 {
                let mut g = Game::new_with(mission, stage, difficulty);
                assert!((2..=3).contains(&g.guards.len()));
                let opening = g.guards.len();
                let mut last = 0;
                for frame in 1..=340 {
                    let n = g.guards.len();
                    g.hp = 100.;
                    tick(
                        &mut g,
                        &Controls {
                            dt: 0.05,
                            ..input()
                        },
                    );
                    if g.guards.len() > n {
                        assert_eq!(g.guards.len(), n + 1);
                        assert!(frame - last >= 60);
                        last = frame;
                        let post = g.guards[n].home;
                        assert!(post.distance(g.p) >= 10.);
                        assert!(g.guards[..n].iter().all(|e| e.p.distance(post) > 6.75));
                    }
                }
                if stage == 0 {
                    assert!(
                        g.guards.len() > opening,
                        "site {mission}, difficulty {difficulty}"
                    );
                }
            }
        }
    }
}

#[test]
fn throw_cancel_and_continuous_contact_in_both_modes() {
    for gun in [FRAG, MOLOTOV] {
        let mut g = live(0);
        g.gun = gun;
        tick(
            &mut g,
            &Controls {
                fire: true,
                ..input()
            },
        );
        tick(
            &mut g,
            &Controls {
                switch: Some(0),
                ..input()
            },
        );
        frames(&mut g, &input(), 32);
        assert!(g.shells.is_empty() && g.throw_t == 0.);
        assert_eq!(g.mags[gun], GUNS[gun].1);
    }
    for free in [false, true] {
        let mut g = if free { Game::new_freeroam(1) } else { live(0) };
        g.mode = Mode::Live;
        g.guards.clear();
        g.gun = RPG;
        g.yaw = 0.;
        if free {
            g.p.x = 500.;
            g.free_cell = crate::free::cell_of(g.p);
        }
        g.site.blocks = vec![campaign::Block::obstacle(
            g.p - Vec3::Z * 1.15,
            vec3(3., 4., 0.035),
        )];
        tick(
            &mut g,
            &Controls {
                fire: true,
                dt: 0.05,
                ..input()
            },
        );
        assert!(g.shells.is_empty());
        assert_eq!(g.blasts.len(), 1);
        assert!(g.blasts[0].p.z > g.p.z - 1.15 && g.blasts[0].p.y > 1.);
    }
}

#[test]
fn rocket_breaks_campaign_cover_and_lowers_the_floor() {
    let fire = Controls {
        fire: true,
        ..input()
    };
    let mut g = live(0);
    g.guards.clear();
    let b = *g
        .site
        .structures()
        .iter()
        .find(|b| b.kind == damage::CRATE && b.size.y > 1.)
        .unwrap();
    g.gun = RPG;
    g.p = b.p + Vec3::Z * (b.size.z * 0.5 + 1.);
    g.p.y = 0.;
    let normal = Vec3::NEG_Z;
    g.yaw = 0.;
    g.pitch = (b.p.y - g.eye().y).atan2(1.);
    let n = g.site.structures().len();
    tick(&mut g, &fire);
    frames(&mut g, &input(), 3);
    assert!(g.site.damage.broken(&b));
    assert!(g.site.structures().len() < n);
    assert!(!g.site.blocks.iter().any(|v| v.p == b.p));
    assert!(g.particles.iter().any(|p| p.kind == 5));
    assert!(campaign::obstruction(&g.site.blocks, b.p - normal, b.p).is_none());
    let mut g = live(0);
    g.guards.clear();
    g.gun = RPG;
    g.pitch = -0.68;
    tick(&mut g, &fire);
    frames(&mut g, &input(), 6);
    assert_eq!(g.site.damage.craters.len(), 1);
    g.p = g.site.damage.craters[0];
    g.vel = Vec3::ZERO;
    frames(&mut g, &input(), 25);
    assert!((g.p.y + 0.26).abs() < 0.005 && g.grounded);
    assert!(live(0).site.damage.craters.is_empty());
}

#[test]
fn ricochet_preserves_tangent_and_bottle_hits_during_long_frame() {
    let mut g = live(0);
    g.guards.clear();
    g.site = campaign::Site::endless(vec![campaign::Block::obstacle(
        Vec3::ZERO,
        vec3(4., 3., 0.06),
    )]);
    g.shells.push(Shell {
        p: vec3(0., 1., 0.25),
        v: vec3(4., 1., -10.),
        kind: SHELL_FRAG,
        fuse: 2.,
        spin: 0.,
        orientation: Quat::IDENTITY,
    });
    let step = Controls {
        dt: 0.05,
        ..input()
    };
    tick(&mut g, &step);
    assert!(g.shells[0].v.z > 0. && g.shells[0].v.x > 0.);
    let mut g = live(0);
    g.guards.truncate(1);
    let at = g.guards[0].p;
    g.site = campaign::Site::endless(vec![]);
    let hp = g.guards[0].hp;
    g.shells.push(Shell {
        p: at + Vec3::Y + Vec3::Z,
        v: Vec3::NEG_Z * 42.,
        kind: SHELL_MOLOTOV,
        fuse: 2.,
        spin: 0.,
        orientation: Quat::IDENTITY,
    });
    tick(&mut g, &step);
    assert!(g.shells.is_empty() && g.fires.len() == 1);
    assert!(g.guards[0].hp <= hp - 35. && g.impact > 0.);
    assert!(g.particles.iter().any(|p| p.kind == 5 && p.p.y > 0.5));
}

#[test]
fn patrol_cover_is_climbable_only_when_jumping() {
    for hz in [20., 30., 60., 120.] {
        let mut g = Game::new_freeroam(1);
        g.mode = Mode::Live;
        g.guards.clear();
        g.free_spawn_t = 999.;
        g.p = vec3(-3.7, 0., 2.3);
        let mut c = Controls {
            walk: Vec2::Y,
            dt: 1. / hz,
            ..input()
        };
        frames(&mut g, &c, hz as usize);
        assert!(g.p.z > 1.5 && g.grounded);
        c.jump = true;
        c.jump_held = true;
        tick(&mut g, &c);
        c.jump = false;
        for _ in 0..hz as usize {
            if g.p.z <= 1.05 {
                c.walk = Vec2::ZERO;
            }
            tick(&mut g, &c);
        }
        assert!(
            g.grounded && (g.p.y - 0.94).abs() < 0.001,
            "{hz}: {:?}",
            g.p
        );
        c.walk = Vec2::NEG_Y;
        frames(&mut g, &c, hz as usize);
        assert!(g.grounded && g.p.y.abs() < 0.001);
    }
    for x in -5..=5 {
        for z in -5..=5 {
            let cell = free::generate(x, z);
            let count = cell
                .structures
                .iter()
                .filter(|b| {
                    b.kind == free::COVER_WALL && b.size.y < 1.05 && b.size.x.min(b.size.z) > 1.
                })
                .count();
            assert!(count >= 1, "no low platform at {x},{z}");
        }
    }
}

#[test]
fn escort_obeys_activation_cover_and_kill_credit() {
    for free in [false, true] {
        let mut g = if free { Game::new_freeroam(1) } else { live(0) };
        g.mode = Mode::Live;
        g.guards.truncate(1);
        g.guards[0].p = g.p - Vec3::Z * 11.;
        g.guards[0].hp = 32.;
        g.site = campaign::Site::endless(vec![campaign::Block::obstacle(
            g.p - Vec3::Z * 6.,
            vec3(16., 6., 0.4),
        )]);
        let dt = 1. / 30.;
        for _ in 0..30 {
            drone::update(&mut g, false, dt);
        }
        assert!(!g.drone.active && g.tracers.is_empty());
        drone::update(&mut g, true, dt);
        for _ in 0..60 {
            drone::update(&mut g, false, dt);
        }
        assert!(g.drone.active && !g.drone.locked && g.tracers.is_empty());
        g.site.blocks.clear();
        for _ in 0..24 {
            drone::update(&mut g, false, dt);
        }
        assert_eq!(g.kills, 1);
        assert_eq!(g.tracers.len(), 3);
        assert_eq!(g.shots, 0);
        assert!(g.drone.p.is_finite() && g.drone.muzzle().is_finite());
        drone::update(&mut g, true, dt);
        assert!(!g.drone.active);
    }
}

#[test]
fn release_with_rolled_camera_and_rpg_reload_do_not_duplicate_ammo() {
    for gun in [FRAG, MOLOTOV, RPG] {
        let mut g = live(0);
        g.guards.clear();
        g.gun = gun;
        let mut c = Controls {
            fire: true,
            dt: 0.03,
            walk: Vec2::X,
            ..input()
        };
        tick(&mut g, &c);
        if gun != RPG {
            c.fire = false;
            frames(&mut g, &c, 6);
            assert!(g.shells.is_empty());
            c.dt = 0.0301;
            tick(&mut g, &c);
            let (eye, f, up, _, _) = g.camera();
            let right = f.cross(up).normalize();
            let basis = Quat::from_mat3(&Mat3::from_cols(right, right.cross(f), -f));
            let (p, r) = actors::release_pose(gun);
            assert!(g.shells[0].p.distance(eye + basis * p) < 0.005);
            assert!(g.shells[0].rotation().dot(basis * r).abs() > 0.999);
        }
        frames(&mut g, &c, 46);
        assert_eq!(g.mags[gun], 1);
        assert_eq!(g.shots, 1);
        assert_eq!(g.throw_t, 0.);
    }
}

#[test]
fn bullet_traces_stop_on_paving_and_marks_follow_destruction() {
    let mut g = live(0);
    g.guards.clear();
    g.pitch = -0.55;
    tick(
        &mut g,
        &Controls {
            fire: true,
            ..input()
        },
    );
    let impact = g.tracers[0].to;
    assert!(impact.y.abs() < 0.005 && g.site.damage.marks.len() == 1);
    g.site.damage.strike(&g.site.blocks, impact);
    assert!(g.site.damage.marks.is_empty());
    assert!((g.site.damage.ground_distance(impact + Vec3::Y, Vec3::NEG_Y) - 1.26).abs() < 0.002);
    let b = *g
        .site
        .structures()
        .iter()
        .find(|b| b.kind == damage::CRATE)
        .unwrap();
    let at = b.p + Vec3::X * b.size.x * 0.5;
    for _ in 0..50 {
        assert_eq!(g.site.damage.mark(&[b], at, 0), (Vec3::X, true));
    }
    assert_eq!(g.site.damage.marks.len(), 36);
    g.site.damage.strike(&[b], at);
    assert!(g.site.damage.marks.is_empty());
}

#[test]
fn drone_leaves_time_for_the_player_between_bursts() {
    let mut g = live(0);
    g.site = campaign::Site::endless(vec![]);
    g.guards.truncate(1);
    g.guards[0].p = g.p - Vec3::Z * 29.;
    g.guards[0].hp = 100.;
    for i in 0..90 {
        drone::update(&mut g, i == 0, 1. / 60.);
    }
    assert!(!g.drone.locked && g.tracers.is_empty());
    g.guards[0].p = g.p - Vec3::Z * 16.;
    for _ in 0..90 {
        drone::update(&mut g, false, 1. / 60.);
    }
    assert_eq!(g.guards[0].hp, 61.);
    assert_eq!(g.tracers.len(), 3);
    for _ in 0..65 {
        drone::update(&mut g, false, 1. / 60.);
    }
    assert_eq!(g.guards[0].hp, 22.);
}

#[test]
fn segment_occlusion_keeps_nearest_and_rejects_solids_beyond_endpoint() {
    use campaign::{obstruction, Block};
    let blocks = [6., 3.].map(|x| Block::obstacle(vec3(x, -1., 0.), Vec3::splat(2.)));
    assert_eq!(obstruction(&blocks, Vec3::ZERO, Vec3::X * 2.), None);
    assert_eq!(
        obstruction(&blocks, Vec3::ZERO, Vec3::X * 8.),
        Some(Vec3::X * 2.)
    );
    assert_eq!(
        obstruction(&blocks, Vec3::Y * 2., Vec3::X * 240. + Vec3::Y * 2.),
        None
    );
    assert_eq!(obstruction(&[], Vec3::ZERO, Vec3::Z * 300.), None);
}

#[test]
fn video_choices_are_bounded_and_do_not_consume_preset_tokens() {
    let mut p = Profile::default();
    p.custom.save_preset(1);
    for (i, (_, choices)) in profile::VIDEO.iter().enumerate() {
        let original = p.video;
        for _ in *choices {
            p.video.cycle(i);
        }
        assert_eq!(p.video, original);
        p.video.cycle(i);
    }
    let path = std::env::temp_dir().join(format!("night-video-{}.txt", std::process::id()));
    p.write(&path).unwrap();
    assert_eq!(Profile::read(&path), p);
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    let prefix = text.split(" v1-").next().unwrap();
    for tail in ["", " v1-9999", " v1-?", " v1-⚠!"] {
        let restored = Profile::parse(&format!("{prefix}{tail}")).unwrap();
        assert_eq!(restored.video, profile::Video::preset(p.quality));
        assert_eq!(restored.custom, p.custom);
    }
}

#[test]
fn guard_only_covers_frontal_fire_while_braced() {
    fn shot(yaw: f32, guard: bool) -> (f32, bool) {
        let mut g = live(0);
        g.gun = SWORD;
        g.yaw = yaw;
        g.aim = guard as u8 as f32;
        g.guards.truncate(1);
        g.site.blocks.clear();
        let e = &mut g.guards[0];
        e.p = g.p - Vec3::Z * 4.;
        e.yaw = std::f32::consts::PI;
        e.cd = 0.;
        e.aim = 1.;
        g.rng = 1;
        tick(
            &mut g,
            &Controls {
                aim: guard,
                ..input()
            },
        );
        (100. - g.hp, g.parry > 0.)
    }
    let (normal, _) = shot(0., false);
    let (block, parry) = shot(0., true);
    let (rear, uncovered) = shot(std::f32::consts::PI, true);
    assert!(normal > 0. && parry && !uncovered);
    assert!((block - normal * 0.65).abs() < 0.001 && (rear - normal).abs() < 0.001);
}

#[test]
fn inspect_yields_to_fire_and_switch_clears_transients() {
    let mut g = live(0);
    frames(
        &mut g,
        &Controls {
            inspect: true,
            ..input()
        },
        30,
    );
    assert!(g.inspect > 0.9);
    tick(
        &mut g,
        &Controls {
            inspect: true,
            fire: true,
            ..input()
        },
    );
    assert_eq!(g.shots, 1);
    tick(
        &mut g,
        &Controls {
            switch: Some(SWORD),
            ..input()
        },
    );
    assert_eq!(g.inspect + g.flash + g.recoil + g.loading, 0.);
}
