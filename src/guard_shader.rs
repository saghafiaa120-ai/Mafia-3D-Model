use crate::{
    geometry::Lighting,
    rig::{Program, Rig, View},
};
use macroquad::miniquad::{UniformDesc, UniformType};
use macroquad::prelude::*;

const VERT: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
attribute vec4 normal;
uniform mat4 Projection;
uniform mat4 Bones[13];
uniform vec4 Skin;
uniform vec4 Sky,Ground,Key,LightDir,Eye,Fog;
uniform vec4 LampPos,LampColor;
varying lowp vec4 tint;
varying mediump vec2 uv;
varying lowp vec3 haze;
varying lowp float fog;
void main(){
 mat4 bone=Bones[int(normal.w+0.5)];
 vec3 p=(bone*vec4(position,1.0)).xyz;
 vec3 n=normalize(mat3(bone)*(normal.xyz-128.0));
 vec3 viewDir=normalize(Eye.xyz-p);
 vec3 light=mix(Ground.xyz,Sky.xyz,n.y*0.5+0.5)+Key.xyz*max(0.0,dot(n,LightDir.xyz));
 vec3 l=LampPos.xyz-p;
 float a=max(0.0,1.0-length(l)/max(0.01,LampPos.w));
 light+=LampColor.rgb*a*a*(0.25+0.75*max(0.0,dot(n,normalize(l+vec3(0.0001)))));
 float rim=pow(max(0.0,1.0-abs(dot(n,viewDir))),3.0)*0.12;
 tint=vec4((color0.rgb/255.0)*(light+vec3(0.17))+rim*Sky.xyz,1.0);
 float face=1.0-step(0.5,texcoord.x);
 tint.rgb*=mix(Skin.yzw,vec3(1.05,0.98,0.93),face);
 tint.rgb+=vec3(0.64,0.82,1.0)*rim*0.68;
 haze=Fog.xyz;fog=clamp(length(Eye.xyz-p)*0.003,0.0,0.25);
 uv=texcoord+vec2(0.0,texcoord.x<0.5?Skin.x:0.0);gl_Position=Projection*vec4(p,1.0);
}"#;
const FRAG: &str = r#"#version 100
precision mediump float;
uniform sampler2D Texture;
varying lowp vec4 tint;
varying mediump vec2 uv;
varying lowp vec3 haze;
varying lowp float fog;
void main(){gl_FragColor=vec4(mix(texture2D(Texture,uv).rgb*tint.rgb,haze,fog),1.0);}"#;

#[repr(C)]
struct Pose {
    projection: Mat4,
    bones: [Mat4; 13],
    skin: Vec4,
    light: [[f32; 4]; 6],
    lamp_pos: [f32; 4],
    lamp_color: [f32; 4],
}
pub fn material() -> Option<Program> {
    let mut uniforms = vec![
        UniformDesc::new("Projection", UniformType::Mat4),
        UniformDesc::new("Bones", UniformType::Mat4).array(13),
        UniformDesc::new("Skin", UniformType::Float4),
    ];
    uniforms.extend(
        ["Sky", "Ground", "Key", "LightDir", "Eye", "Fog"]
            .map(|n| UniformDesc::new(n, UniformType::Float4)),
    );
    uniforms.extend(["LampPos", "LampColor"].map(|n| UniformDesc::new(n, UniformType::Float4)));
    Program::new(VERT, FRAG, uniforms, None)
}
pub fn draw(
    program: &Program,
    rig: &Rig,
    bones: [Mat4; 13],
    lighting: &Lighting,
    center: Vec3,
    view: &View,
    offset: f32,
) {
    let rgb = |c: Color| vec3(c.r, c.g, c.b);
    let light = [
        rgb(lighting.sky),
        rgb(lighting.ground),
        rgb(lighting.key_color),
        lighting.key_dir,
        view.eye,
        rgb(lighting.fog),
    ]
    .map(|v| v.extend(0.).to_array());
    let skin = if offset > 0. {
        vec4(offset, 0.76, 0.84, 0.93)
    } else {
        vec4(0., 0.94, 0.9, 0.83)
    };
    let center = center + Vec3::Y * 1.25;
    let lamp = lighting
        .lights
        .iter()
        .filter(|l| {
            center.distance_squared(l.p) < l.radius * l.radius
                && crate::campaign::obstruction(&lighting.solids, center, l.p).is_none()
        })
        .min_by(|a, b| {
            a.p.distance_squared(center)
                .total_cmp(&b.p.distance_squared(center))
        });
    let lamp_pos = lamp.map_or(Vec4::ZERO, |l| l.p.extend(l.radius)).to_array();
    let lamp_color = lamp
        .map_or(Vec4::ZERO, |l| (rgb(l.color) * l.power).extend(1.))
        .to_array();
    program.submit(
        view,
        rig,
        &Pose {
            projection: view.projection,
            bones,
            skin,
            light,
            lamp_pos,
            lamp_color,
        },
    );
}

const _: () = assert!(std::mem::size_of::<Pose>() == 14 * 64 + 9 * 16);
