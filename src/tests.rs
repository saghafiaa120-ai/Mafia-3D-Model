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
    g.pitch = -0.065;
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
    p.stage = 1;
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
        .map(|e| e.p + Vec3::Y * 1.68 - g.eye())
        .filter(|v| {
            g.site
                .blocks
                .iter()
                .all(|b| b.ray(g.eye(), v.normalize()) >= v.length())
        })
        .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()));
    let look = if let Some(v) = threat {
        vec2(v.x.atan2(-v.z) - g.yaw, v.normalize().y.asin() - g.pitch)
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
            use_key: interact,
            ..input()
        },
    );
    assert_ne!(g.mode, Mode::Down);
}
#[test]
fn walk_and_fight_through_all_three_missions() {
    for id in 0..3 {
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
