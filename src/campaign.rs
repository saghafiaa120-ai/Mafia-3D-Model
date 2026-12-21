use macroquad::prelude::*;

pub struct Brief {
    pub title: &'static str,
    pub site: &'static str,
    pub time: &'static str,
    pub story: &'static str,
    pub action: &'static str,
    pub radio: &'static str,
    pub sky: u32,
    pub ground: u32,
    pub structure: u32,
    pub accent: u32,
}
pub const OPS:[Brief;3]=[
    Brief{title:"Dead Letter",site:"SABLE QUAY",time:"04.18",story:"A tugboat arrives with an empty crew manifest and a radio still transmitting. Midnight must recover the dock recorder before the Grey Guard scuttles the evidence.",action:"Recover dock recorder",radio:"Kite: The missing crew signed on at Meridian. Take the recording to the launch.",sky:0x7897a4,ground:0x526266,structure:0x576a73,accent:0xe9a65a},
    Brief{title:"Second Voice",site:"MERIDIAN ARRAY",time:"16.42",story:"The recorder holds two voices on the same rescue channel. At a desert relay, Midnight must isolate the false transmission and hold the uplink long enough to trace it.",action:"Align relay uplink",radio:"Kite: Keep the array online. We need the origin of that second voice.",sky:0xd9ad86,ground:0xb89c77,structure:0x997e66,accent:0x7ddbc9},
    Brief{title:"The Last Ferry",site:"VEY FLOODGATE",time:"21.06",story:"The false beacon is steering the evacuation ferry into a closed spillway. Reach the control deck, override the gate and return to the signal lamp before the ferry passes.",action:"Release floodgate override",radio:"Kite: Gate is moving. Get to the lamp and bring them home.",sky:0x435a75,ground:0x455462,structure:0x566774,accent:0xff9d60}
];
#[derive(Clone, Copy)]
pub struct Block {
    pub p: Vec3,
    pub size: Vec3,
    pub kind: u8,
}
impl Block {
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
pub struct Site {
    pub blocks: Vec<Block>,
    pub console: Vec3,
    pub exit: Vec3,
    pub guards: Vec<Vec3>,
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
    add(-19., -23., 1., 3., 64., 3);
    add(19., -23., 1., if id == 1 { 3. } else { 1.12 }, 64., 3);
    add(0., 8., 38., 3., 1., 3);
    add(0., -54., 38., 3., 1., 3);
    type Structure = (f32, f32, f32, f32, f32, u8);
    let layouts: [&[Structure]; 3] = [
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
    ];
    for &(x, z, w, h, d, k) in layouts[id] {
        add(x, z, w, h, d, k);
    }
    for &(x, z) in &[(-13., 1.), (14., -4.), (-1., -17.), (15., -48.)] {
        add(x, z, 2.4, 1.3, 1.9, 2);
    }
    let spots = [
        (-8., -14.),
        (5., -20.),
        (-14., -32.),
        (1., -46.),
        (11., -49.),
        (-4., -25.),
        (15., -21.),
    ];
    Site {
        blocks,
        console: vec3([-5., 5., -2.][id], 0., -49.),
        exit: vec3(13., 0., 3.),
        guards: spots[..(3 + id * 2)]
            .iter()
            .map(|&(x, z)| vec3(x, 0., z))
            .collect(),
    }
}
