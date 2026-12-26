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
    p.detail = false;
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
    tick(&mut g, &input());
    assert_eq!(g.mode, Mode::Down);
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
fn knife_melee_kills_and_bodies_despawn() {
    let mut g = live(0);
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
    g.guards[0].p = g.p - Vec3::Z * 1.25;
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
    assert!(g.guards[0].hp < hp, "knife should wound a guard in reach");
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
    let hard = Game::new_with(0, 0, 2);
    assert!(easy.guards.len() < normal.guards.len());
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
fn expanded_patrols_spawn_separated_inside_every_site() {
    for mission in 0..profile::MISSIONS {
        let g = live(mission);
        assert_eq!(g.guards.len(), [6, 7, 8, 8, 9][mission]);
        for (i, e) in g.guards.iter().enumerate() {
            assert!(e.p.x.abs() < 18. && e.p.z > -53. && e.p.z < 7.);
            assert!(g.site.blocks.iter().all(|b| !b.hit(e.p, 0.4)));
            assert!(g.guards[..i].iter().all(|a| a.p.distance(e.p) > 0.99));
        }
    }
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
    frames(&mut g, &input(), 4);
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
    let (_, impact, _) = g.trace.unwrap();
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
