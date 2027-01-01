//! One weighted mesh shared by both hands. Poses are in the wrist's local
//! frame. Mirroring the complete skin keeps thumb and finger axes consistent.
use crate::rig::{Program, Rig, View};
use macroquad::{
    miniquad::{UniformDesc, UniformType},
    prelude::*,
};

const COUNT: usize = 16;
type Palette = [Mat4; COUNT];

#[derive(Clone, Copy)]
pub struct Grip {
    // Absolute flexion angles at the proximal, middle and distal segments.
    flex: [Vec3; 4],
    width: f32,
    thumb: f32,
    spread: f32,
}

impl Grip {
    pub fn wrap(width: f32) -> Self {
        // Fits for the 21 mm hilt and 38 mm glass body. The short
        // fifth finger closes less than the middle and ring fingers.
        let tight = [
            vec3(65.4, 99.9, 160.4),
            vec3(73.7, 103.6, 169.6),
            vec3(66.1, 105.5, 166.3),
            vec3(49.3, 91.7, 153.),
        ];
        let broad = [
            vec3(43.8, 66.3, 128.7),
            vec3(54.3, 76.7, 129.1),
            vec3(49.2, 71.7, 130.8),
            vec3(34.4, 57.3, 120.),
        ];
        Self {
            flex: std::array::from_fn(|i| tight[i].lerp(broad[i], width)),
            thumb: 1.,
            width,
            spread: 0.,
        }
    }

    pub fn cant(self, left: bool) -> Quat {
        let side = if left { -1. } else { 1. };
        Quat::from_rotation_x(0.141 + 0.112 * self.width)
            * Quat::from_rotation_z(side * (-0.143 + 0.058 * self.width))
    }

    pub fn loose(curl: f32) -> Self {
        let mut pose = Self::wrap(0.);
        for (i, a) in pose.flex.iter_mut().enumerate() {
            *a = vec3(9., 21., 28.) + vec3(22., 52., 69.) * (curl + i as f32 * 0.12);
        }
        pose.thumb = 0.32 + curl * 0.32;
        pose.spread = 0.52 - curl * 0.22;
        pose
    }
    pub fn release() -> Self {
        Self {
            flex: [
                vec3(-4., 4., 8.),
                vec3(-1., 8., 14.),
                vec3(5., 17., 25.),
                vec3(10., 22., 32.),
            ],
            width: 0.,
            thumb: 0.12,
            spread: 1.,
        }
    }
    pub fn trigger(mut self, squeeze: f32) -> Self {
        self.flex[0] = vec3(10., 52., 97.) + vec3(7., 14., 18.) * squeeze;
        self.thumb *= 0.97;
        self
    }
    pub fn pinch() -> Self {
        Self {
            flex: [
                vec3(34., 96., 162.),
                vec3(39., 103., 168.),
                vec3(55., 135., 188.),
                vec3(64., 152., 212.),
            ],
            width: 0.,
            thumb: 0.73,
            spread: 0.15,
        }
    }
    pub fn blend(self, b: Self, t: f32) -> Self {
        Self {
            flex: std::array::from_fn(|i| self.flex[i].lerp(b.flex[i], t)),
            width: self.width + (b.width - self.width) * t,
            thumb: self.thumb + (b.thumb - self.thumb) * t,
            spread: self.spread + (b.spread - self.spread) * t,
        }
    }
}

fn palette(wrist: Mat4, grip: Grip, bind: &[Vec3; COUNT], left: bool) -> Palette {
    let palm = if left {
        wrist * Mat4::from_scale(vec3(-1., 1., 1.))
    } else {
        wrist
    };
    let mut bones = [palm; COUNT];
    // Work along one chain at a time. Each pivot inherits the previous
    // segment's endpoint, even when the thumb crosses the palm.
    let mut previous = Mat4::IDENTITY;
    let mut rotation = Quat::IDENTITY;
    let thumb = [
        vec3(-29.4, 7.1, 9.8).lerp(vec3(-21.3, 10., 18.5), grip.width),
        vec3(-23.6, -6.8, -20.7).lerp(vec3(-27.6, -5.5, -14.5), grip.width),
        vec3(-7.1, -9.5, -12.4).lerp(vec3(-9.3, -8.5, -3.2), grip.width),
    ];
    for i in 1..4 {
        let joint = bind[i];
        let end = if i == 3 {
            vec3(-0.0408, 0.0777, -0.0917)
        } else {
            bind[i + 1]
        };
        let start = (end - joint).normalize();
        let target = start.lerp(thumb[i - 1].normalize(), grip.thumb).normalize();
        rotation = Quat::from_rotation_arc(rotation * start, target) * rotation;
        previous = Mat4::from_rotation_translation(
            rotation,
            previous.transform_point3(joint) - rotation * joint,
        );
        bones[i] = palm * previous;
    }
    for finger in 0..4 {
        previous = Mat4::IDENTITY;
        let spread = [0.18, 0.03, -0.08, -0.19][finger] * grip.spread;
        for segment in 0..3 {
            let index = 4 + finger * 3 + segment;
            let pivot = bind[index];
            // Remove the source mesh's splay as the fingers close around a grip.
            let end = if segment == 2 {
                [
                    vec3(-0.004, 0.0193, -0.1694),
                    vec3(-0.0006, -0.0075, -0.1774),
                    vec3(-0.0068, -0.0357, -0.1636),
                    vec3(-0.0136, -0.0521, -0.1379),
                ][finger]
            } else {
                bind[index + 1]
            };
            let straighten = Quat::from_rotation_arc((end - pivot).normalize(), -Vec3::Z);
            rotation = Quat::from_rotation_y(grip.flex[finger][segment].to_radians())
                * Quat::from_rotation_x(spread)
                * straighten;
            previous = Mat4::from_rotation_translation(
                rotation,
                previous.transform_point3(pivot) - rotation * pivot,
            );
            bones[index] = palm * previous;
        }
    }
    bones
}

struct Hand {
    bind: [Vec3; COUNT],
    mesh: Mesh,
}

impl Hand {
    fn decode() -> Self {
        let bytes = include_bytes!("../assets/hand.bin");
        let word = |p: &[u8]| u16::from_le_bytes([p[0], p[1]]);
        let xyz = |p: &[u8]| {
            vec3(
                word(p) as i16 as f32,
                word(&p[2..]) as i16 as f32,
                word(&p[4..]) as i16 as f32,
            ) * 0.0001
        };
        let bind = std::array::from_fn(|i| xyz(&bytes[4 + i * 6..]));
        let (data, faces) = bytes[4 + 6 * COUNT..].split_at(word(bytes) as usize * 17);
        let indices: Vec<_> = faces.as_chunks::<2>().0.iter().map(|b| word(b)).collect();
        assert_eq!(indices.len(), word(&bytes[2..]) as usize);
        let vertices = data
            .as_chunks::<17>()
            .0
            .iter()
            .map(|v| {
                // Reuse the existing 28-byte rig layout. UV contains two exact
                // unsigned 16-bit words, each carrying a pair of UNORM8 weights.
                Vertex {
                    position: {
                        // Recess the open end inside the rounded sleeve cap
                        // even when the wrist bends away from the forearm.
                        let mut p = xyz(v);
                        let taper = 1. - 0.74 * (p.z / 0.022).clamp(0., 1.).powi(2);
                        p.x *= taper;
                        p.y *= taper;
                        p.z = p.z.min(0.012);
                        p
                    },
                    color: v[9..13].try_into().unwrap(),
                    uv: vec2(word(&v[13..]) as f32, word(&v[15..]) as f32),
                    normal: vec4(v[6] as i8 as f32, v[7] as i8 as f32, v[8] as i8 as f32, 0.)
                        / 127.,
                }
            })
            .collect();
        Self {
            bind,
            mesh: Mesh {
                vertices,
                indices,
                texture: None,
            },
        }
    }
}

fn weighted(v: &Vertex, bones: &Palette) -> Mat4 {
    let [a, b, c, d] = v.color.map(|i| bones[i as usize]);
    let x = v.uv.x as u16;
    let y = v.uv.y as u16;
    (a * (x & 255) as f32 + b * (x >> 8) as f32 + c * (y & 255) as f32 + d * (y >> 8) as f32)
        * (1. / 255.)
}

#[repr(C)]
struct Uniforms {
    projection: Mat4,
    bones: Palette,
    eye: Vec4,
    key: Vec4,
}

pub struct Renderer {
    bind: [Vec3; COUNT],
    gpu: Option<(Program, Rig)>,
    fallback: Option<(Mesh, Mesh)>,
}
impl Renderer {
    pub fn new(use_gpu: bool) -> Self {
        let Hand { bind, mut mesh } = Hand::decode();
        let program = if use_gpu {
            Program::new(
                VERT,
                FRAG,
                vec![
                    UniformDesc::new("Projection", UniformType::Mat4),
                    UniformDesc::new("Bones", UniformType::Mat4).array(COUNT),
                    UniformDesc::new("Eye", UniformType::Float4),
                    UniformDesc::new("KeyDir", UniformType::Float4),
                ],
                None,
            )
        } else {
            None
        };
        if let Some(program) = program {
            mesh.texture = Some(crate::surfaces::leather());
            let rig = program.upload(&mesh);
            Self {
                bind,
                gpu: Some((program, rig)),
                fallback: None,
            }
        } else {
            let output = Mesh {
                vertices: mesh.vertices.clone(),
                indices: mesh.indices.clone(),
                texture: None,
            };
            Self {
                bind,
                gpu: None,
                fallback: Some((mesh, output)),
            }
        }
    }
}

impl Renderer {
    pub fn on_gpu(&self) -> bool {
        self.gpu.is_some()
    }
    pub fn draw(&mut self, view: &View, wrists: [Mat4; 2], grips: [Grip; 2], key: Vec4) {
        let r = self;
        let uniforms = [0, 1].map(|i| Uniforms {
            projection: view.projection,
            bones: palette(wrists[i], grips[i], &r.bind, i == 0),
            eye: view.eye.extend(1.),
            key,
        });
        if let Some((program, rig)) = &r.gpu {
            program.submit_many(view, rig, &uniforms);
        } else if let Some((source, output)) = &mut r.fallback {
            for pose in uniforms {
                for (v, out) in source.vertices.iter().zip(&mut output.vertices) {
                    let m = weighted(v, &pose.bones);
                    let n = m.transform_vector3(v.normal.truncate()).normalize_or_zero();
                    let light = 0.52 + 0.7 * n.dot(key.truncate()).max(0.);
                    *out = Vertex::new2(
                        m.transform_point3(v.position),
                        Vec2::ZERO,
                        Color::new(0.23 * light, 0.19 * light, 0.16 * light, 1.),
                    );
                }
                draw_mesh(output);
            }
        }
    }
}

const VERT: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 normal,color0;
uniform mat4 Projection, Bones[16];
uniform vec4 Eye,KeyDir;
varying mediump vec3 rest;
varying mediump vec4 light;
varying lowp float flash;
void main(){
    vec2 high=floor(texcoord/256.0);
    vec2 low=texcoord-256.0*high;
    vec4 w=vec4(low.x,high.x,low.y,high.y)/255.0;
    mat4 skin=Bones[int(color0.x)]*w.x+Bones[int(color0.y)]*w.y+
              Bones[int(color0.z)]*w.z+Bones[int(color0.w)]*w.w;
    vec3 p=(skin*vec4(position,1.0)).xyz;
    vec3 n=normalize(mat3(skin)*(normal.xyz-128.0));
    vec3 v=normalize(Eye.xyz-p);
    float rim=1.0-abs(dot(n,v));
    float h=max(0.0,dot(n,normalize(v+KeyDir.xyz)));
    h*=h;h*=h;h*=h;h*=h;
    light=vec4(max(0.0,dot(n,KeyDir.xyz)),rim*rim,h,clamp((normal.x-100.0)/120.0,0.0,1.0));
    flash=KeyDir.w;
    rest=position;
    gl_Position=Projection*vec4(p,1.0);
    gl_Position.z=gl_Position.z*0.10-gl_Position.w*0.88;
}"#;

const FRAG: &str = r#"#version 100
precision mediump float;
uniform sampler2D Texture;
varying mediump vec3 rest;
varying mediump vec4 light;
varying lowp float flash;
void main(){
    // Binding-space grain stays attached during flexion. Welt, stitched
    // saddle panel and knuckle folds are in physical glove coordinates.
    vec3 p=rest*100.0;
    vec4 grain=texture2D(Texture,vec2(p.y+p.x*0.61,p.z-p.x*0.36)*0.115);
    float s=-p.z;
    float welt=abs(abs(p.y+0.38)-2.62+0.105*abs(s-5.8));
    float panel=smoothstep(1.9,2.3,s)*(1.0-smoothstep(7.1,7.55,s));
    float piping=(1.0-smoothstep(0.045,0.11,welt))*panel*light.w;
    float stitch=(1.0-smoothstep(0.035,0.075,abs(welt-0.17)))*step(0.45,fract(s*2.7))*panel*light.w;
    float fold=abs(s-8.6+0.068*p.y*p.y);
    float seam=(1.0-smoothstep(0.04,0.16,fold))*light.w;
    vec3 hide=mix(vec3(0.16,0.115,0.091),vec3(0.26,0.195,0.146),light.w);
    hide*=0.69+grain.b*0.66+dot(grain.rg-0.5,vec2(-0.42,0.44));
    hide*=1.0-0.44*piping-0.24*seam;
    hide+=vec3(0.23,0.16,0.085)*stitch;
    vec3 diffuse=hide*(vec3(0.54,0.60,0.74)+light.x*vec3(0.90,0.81,0.74));
    vec3 shine=vec3(0.17,0.21,0.26)*light.y+vec3(0.29,0.26,0.23)*light.z*(1.0-grain.a);
    gl_FragColor=vec4(diffuse+shine+flash*vec3(0.20,0.082,0.028),1.0);
}"#;

#[cfg(test)]
pub fn posed(wrist: Mat4, grip: Grip, left: bool) -> crate::geometry::Model {
    let h = Hand::decode();
    let bones = palette(wrist, grip, &h.bind, left);
    let mut m = crate::geometry::Model::new();
    for v in &h.mesh.vertices {
        let skin = weighted(v, &bones);
        m.pos.push(skin.transform_point3(v.position));
        m.nrm
            .push(skin.transform_vector3(v.normal.truncate()).normalize());
        m.col.push(crate::geometry::ink(0x956147));
    }
    m.idx = h.mesh.indices;
    m
}

#[test]
fn weighted_fingers_remain_connected_and_mirror_at_every_curl() {
    let h = Hand::decode();
    assert_eq!(h.mesh.indices.len(), 6942);
    for v in &h.mesh.vertices {
        assert!(v.color.iter().all(|&x| x < COUNT as u8));
        assert!(
            (weighted(v, &[Mat4::IDENTITY; COUNT]) - Mat4::IDENTITY).abs_diff_eq(Mat4::ZERO, 1e-5)
        );
    }
    for i in 0..=10 {
        let grip = Grip::release().blend(Grip::wrap(0.), i as f32 * 0.1);
        let right = posed(Mat4::IDENTITY, grip, false);
        let left = posed(Mat4::IDENTITY, grip, true);
        for (a, b) in right.pos.iter().zip(&left.pos) {
            assert!(
                a.is_finite() && a.length() < 0.215 && (*a * vec3(-1., 1., 1.)).distance(*b) < 1e-5
            );
        }
        let bones = palette(Mat4::IDENTITY, grip, &h.bind, false);
        for j in 1..COUNT {
            let parent = if j % 3 == 1 { 0 } else { j - 1 };
            let p = h.bind[j];
            assert!(
                bones[parent]
                    .transform_point3(p)
                    .distance(bones[j].transform_point3(p))
                    < 1e-5
            );
        }
    }
}
