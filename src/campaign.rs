use macroquad::prelude::*;

/// Difficulty tiers: name, enemy damage multiplier, enemy health multiplier, extra guards.
pub const DIFFICULTY: [(&str, f32, f32, i32); 3] = [
    ("Recruit", 0.7, 0.85, -1),
    ("Operative", 1.0, 1.0, 0),
    ("Nightmare", 1.35, 1.2, 1),
];

pub struct Brief {
    pub title: &'static str,
    pub site: &'static str,
    pub time: &'static str,
    pub story: &'static str,
    pub action: &'static str,
    pub radio: &'static str,
    pub sky: u32,
}
pub const OPS: [Brief; 5] = [
    Brief {
        title: "Dead Letter",
        site: "SABLE QUAY",
        time: "04.18",
        story: "A tugboat arrives with an empty crew manifest and a radio still transmitting. Midnight must recover the dock recorder before the Grey Guard scuttles the evidence.",
        action: "Recover dock recorder",
        radio: "Kite: The missing crew signed on at Meridian. Take the recording to the launch.",
        sky: 0x7897a4,



    },
    Brief {
        title: "Second Voice",
        site: "MERIDIAN ARRAY",
        time: "16.42",
        story: "The recorder holds two voices on the same rescue channel. At a desert relay, Midnight must isolate the false transmission and hold the uplink long enough to trace it.",
        action: "Align relay uplink",
        radio: "Kite: Keep the array online. We need the origin of that second voice.",
        sky: 0xd9ad86,



    },
    Brief {
        title: "The Last Ferry",
        site: "VEY FLOODGATE",
        time: "21.06",
        story: "The false beacon is steering the evacuation ferry into a closed spillway. Reach the control deck, override the gate and return to the signal lamp before the ferry passes.",
        action: "Release floodgate override",
        radio: "Kite: Gate is moving. Get to the lamp and bring them home.",
        sky: 0x435a75,



    },
    Brief {
        title: "Cold Store",
        site: "BLACKFROST DEPOT",
        time: "06.05",
        story: "The guard's payroll ledger sits inside a frozen freight depot, along with a second transmitter. Midnight goes in before the morning thaw to pull the ledger and burn the relay.",
        action: "Secure depot ledger",
        radio: "Kite: Ledger first, then the transmitter. Keep the depot quiet.",
        sky: 0x93a6b4,



    },
    Brief {
        title: "Signal Hill",
        site: "VESPER RELAY HILL",
        time: "19.54",
        story: "The second voice is broadcasting from a hilltop relay. Climb the ridge, cut the false carrier and hold the summit until Kite triangulates the source.",
        action: "Cut false carrier",
        radio: "Kite: Carrier is live. Cut it before the next sweep.",
        sky: 0x6b5478,



    },
];
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Block {
    pub p: Vec3,
    pub size: Vec3,
    pub kind: u8,
}
impl Block {
    pub fn obstacle(base: Vec3, size: Vec3) -> Self {
        Self {
            p: base + Vec3::Y * size.y * 0.5,
            size,
            kind: 4,
        }
    }
    pub fn hit(&self, p: Vec3, r: f32) -> bool {
        (p.x - self.p.x).abs() < self.size.x * 0.5 + r
            && (p.z - self.p.z).abs() < self.size.z * 0.5 + r
    }
    pub fn ray(&self, eye: Vec3, dir: Vec3) -> f32 {
        let min = self.p - self.size * 0.5;
        let max = self.p + self.size * 0.5;
        let mut near = 0.0f32;
        let mut far = 200.0f32;
        for i in 0..3 {
            if dir[i].abs() < 0.00001 {
                if eye[i] < min[i] || eye[i] > max[i] {
                    return 200.0;
                }
                continue;
            }
            let a = (min[i] - eye[i]) / dir[i];
            let b = (max[i] - eye[i]) / dir[i];
            near = near.max(a.min(b));
            far = far.min(a.max(b));
        }
        if near <= far {
            near
        } else {
            200.0
        }
    }
}
/// Distance to the first solid surface along a finite segment.
pub fn obstruction(blocks: &[Block], from: Vec3, to: Vec3) -> Option<Vec3> {
    let delta = to - from;
    let length = delta.length();
    if length <= 0.002 {
        return None;
    }
    // Reject solids outside the segment bounds before doing slab divisions.
    // Test the unnormalised vector, so 1 is always the endpoint, even past 200 m.
    let lo = from.min(to);
    let hi = from.max(to);
    let mut t = 1.0_f32;
    for b in blocks {
        let extent = b.size * 0.5;
        if (b.p - extent).cmpgt(hi).any() || (b.p + extent).cmplt(lo).any() {
            continue;
        }
        t = t.min(b.ray(from, delta));
        if t == 0. {
            break;
        }
    }
    (t * length < length - 0.002).then(|| from + delta * t)
}

// Only skip a draw when one solid structure blocks the entire bounding
// box. Rays from a common eye through a convex block form a convex shadow.
pub fn hidden_guard(structures: &[Block], eye: Vec3, feet: Vec3) -> bool {
    let center = feet + Vec3::Y * 1.1;
    let extent = vec3(1.65, 1.1, 1.65);
    structures.iter().any(|b| {
        if b.kind == PERIMETER || b.ray(eye, center - eye) >= 0.999 {
            return false;
        }
        (0..8).all(|i| {
            let sign = |bit| if (i & bit) == 0 { -1. } else { 1. };
            let corner = center + extent * vec3(sign(1), sign(2), sign(4));
            b.ray(eye, corner - eye) < 0.999
        })
    })
}

pub const PERIMETER: u8 = 5;

pub struct Site {
    pub damage: crate::damage::Damage,
    pub props: Vec<crate::obstacles::Prop>,
    structure_count: usize,
    pub blocks: Vec<Block>,
    pub console: Vec3,
    pub exit: Vec3,
    pub guards: Vec<Vec3>,
}
impl Site {
    pub fn remove_broken(&mut self) {
        let intact = |b: &Block| !self.damage.broken(b);
        self.structure_count = self
            .blocks
            .iter()
            .take(self.structure_count)
            .filter(|b| intact(b))
            .count();
        self.blocks.retain(intact);
        self.props.retain(|p| intact(&p.collider()));
    }
    pub fn structures(&self) -> &[Block] {
        &self.blocks[..self.structure_count]
    }
    /// An open-ended sector whose collision solids are streamed in around the player.
    pub fn endless(blocks: Vec<Block>) -> Self {
        Self {
            props: Vec::new(),
            damage: Default::default(),
            structure_count: 0,
            blocks,
            console: vec3(0., 0., -9999.),
            exit: vec3(0., 0., -9999.),
            guards: Vec::new(),
        }
    }
}
pub fn site(id: usize) -> Site {
    let mut blocks = Vec::new();
    let mut add = |x: f32, z: f32, w: f32, h: f32, d: f32, k| {
        blocks.push(Block {
            p: vec3(x, h * 0.5, z),
            size: vec3(w, h, d),
            kind: k,
        })
    };
    add(-19., -23., 1., 3., 64., PERIMETER);
    add(
        19.,
        -23.,
        1.,
        if id == 1 { 3. } else { 1.12 },
        64.,
        PERIMETER,
    );
    add(0., 8., 38., 3., 1., PERIMETER);
    add(0., -54., 38., 3., 1., PERIMETER);
    type Structure = (f32, f32, f32, f32, f32, u8);
    let layouts: [&[Structure]; 5] = [
        &[
            (-12., -7., 7., 3., 8., 0),
            (9., -13., 12., 3., 4., 0),
            (-6., -23., 12., 3., 4., 0),
            (13., -31., 5., 4., 13., 1),
            (-13., -40., 9., 3., 5., 0),
            (1., -41., 5., 1.4, 3., 2),
        ],
        &[
            (0., -9., 8., 2.8, 5., 1),
            (-12., -20., 6., 4., 9., 1),
            (8., -24., 5., 2.5, 9., 2),
            (-3., -34., 9., 3., 4., 1),
            (13., -44., 6., 3., 5., 1),
            (-10., -46., 5., 1.4, 3., 2),
        ],
        &[
            (-6., -8., 3., 4., 12., 3),
            (7., -17., 12., 3., 4., 1),
            (-11., -27., 6., 4., 10., 1),
            (2., -33., 5., 3., 4., 3),
            (12., -41., 4., 4., 10., 3),
            (-7., -44., 5., 2., 4., 2),
        ],
        &[
            (-10., -8., 9., 3., 6., 0),
            (8., -12., 8., 3.2, 7., 0),
            (-12., -24., 6., 3., 10., 0),
            (10., -27., 9., 3.5, 5., 1),
            (-4., -37., 10., 3., 4., 0),
            (8., -45., 6., 3., 6., 0),
            (-13., -46., 5., 1.4, 3., 2),
        ],
        &[
            (-11., -9., 7., 3., 6., 1),
            (9., -16., 8., 3., 5., 1),
            (-9., -26., 5., 4., 9., 3),
            (8., -31., 6., 3., 8., 1),
            (-2., -42., 8., 2.8, 5., 1),
            (12., -47., 5., 3., 5., 2),
            (-14., -39., 4., 2., 6., 0),
        ],
    ];
    for &(x, z, w, h, d, k) in layouts[id] {
        add(x, z, w, h, d, k);
    }
    for &(x, z) in &[(-13., 1.), (14., -4.), (-1., -17.), (15., -48.)] {
        add(x, z, 2.4, 1.3, 1.9, 2);
    }
    // Low loading pallets can be cleared or landed on during a jump.
    add(-8., -3., 2.8, 0.38, 1.8, 2);
    add(13., -36., 2.4, 0.42, 1.6, 2);
    let spots = [
        (-8., -14.),
        (5., -20.),
        (-14., -32.),
        (1., -46.),
        (11., -49.),
        (-4., -25.),
        (15., -21.),
        (-12., -40.),
        (8., -38.),
        (-2., -33.),
        (13., -5.),
        (7., -45.),
        (-15., -16.),
        (2., -27.),
    ];
    // ---- Extra waist-high cover -------------------------------------------
    // Candidate barrier lines are filtered against the existing structures,
    // guard posts, insertion point, console and exit so nothing ever traps a
    // squad or blocks the objective. Each site gains a few pieces of firing
    // cover in the open lanes between its main structures.
    let console_x = [-5., 5., -2., 4., -3.][id];
    let extra_cover: &[(f32, f32, f32, f32)] = &[
        (-6.5, -9.0, 3.4, 0.62),
        (6.5, -8.5, 0.62, 3.2),
        (9.0, -17.0, 3.0, 0.62),
        (-7.5, -21.0, 0.62, 3.0),
        (0.5, -28.0, 3.4, 0.62),
        (8.5, -30.0, 0.62, 3.2),
        (-9.0, -35.0, 3.2, 0.62),
        (-4.0, -43.0, 3.0, 0.62),
        (5.0, -42.5, 0.62, 3.0),
        (11.5, -41.0, 3.0, 0.62),
        (-12.5, -12.5, 0.62, 3.0),
        (2.5, -11.5, 3.0, 0.62),
        (4.0, -36.0, 3.2, 0.62),
        (-15.0, -27.5, 3.0, 0.62),
        (14.5, -13.5, 0.62, 3.2),
        (-15.5, -38.5, 0.62, 3.0),
        (10.0, -24.5, 3.0, 0.62),
    ];
    let props = crate::obstacles::placements(id);
    let mut extras: Vec<_> = props.iter().map(crate::obstacles::Prop::collider).collect();
    extras.extend(crate::scenery::lamp_colliders(id));
    let mut added = 0;
    for &(x, z, w, d) in extra_cover {
        if added >= 4 {
            break;
        }
        let h = 1.16;
        let cand = Block {
            p: vec3(x, h * 0.5, z),
            size: vec3(w, h, d),
            kind: 4,
        };
        let clear = blocks.iter().chain(&extras).all(|b| {
            (b.p.x - cand.p.x).abs() >= (b.size.x + cand.size.x) * 0.5 + 0.85
                || (b.p.z - cand.p.z).abs() >= (b.size.z + cand.size.z) * 0.5 + 0.85
        });
        let near = |px: f32, pz: f32, pad: f32| {
            (cand.p.x - px).abs() < cand.size.x * 0.5 + pad
                && (cand.p.z - pz).abs() < cand.size.z * 0.5 + pad
        };
        let spots_ok = spots.iter().all(|&(sx, sz)| !near(sx, sz, 1.35));
        let key_ok = !near(0., 4., 2.3) && !near(console_x, -49., 2.4) && !near(13., 3., 2.2);
        if clear && spots_ok && key_ok {
            blocks.push(cand);
            added += 1;
        }
    }
    let structure_count = blocks.len();
    blocks.extend(extras);
    if id == 2 {
        blocks.push(Block::obstacle(
            vec3(-18.35, 0., -23.),
            vec3(0.28, 1.64, 58.),
        ));
    }
    Site {
        damage: Default::default(),
        structure_count,
        props,
        blocks,
        console: vec3(console_x, 0., -49.),
        exit: vec3(13., 0., 3.),
        guards: spots[..[5, 5, 6, 6, 7][id]]
            .iter()
            .map(|&(x, z)| vec3(x, 0., z))
            .collect(),
    }
}
