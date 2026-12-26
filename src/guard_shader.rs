use crate::geometry::{Lighting, Model};
use macroquad::miniquad::{Comparison, PipelineParams, UniformDesc, UniformType};
use macroquad::prelude::*;

const VERT: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
attribute vec4 normal;
uniform mat4 Projection;
uniform mat4 Bones[13];
uniform float FaceOffset;
uniform vec3 Sky,Ground,Key,LightDir,Eye,Fog;
uniform vec4 LampPos,LampColor;
varying lowp vec4 tint;
varying mediump vec2 uv;
varying lowp vec3 haze;
varying lowp float fog;
void main(){
 mat4 bone=Bones[int(normal.w+0.5)];
 vec3 p=(bone*vec4(position,1.0)).xyz;
 vec3 n=normalize(mat3(bone)*normal.xyz);
 vec3 viewDir=normalize(Eye-p);
 vec3 light=mix(Ground,Sky,n.y*0.5+0.5)+Key*max(0.0,dot(n,LightDir));
 vec3 l=LampPos.xyz-p;
 float a=max(0.0,1.0-length(l)/max(0.01,LampPos.w));
 light+=LampColor.rgb*a*a*(0.25+0.75*max(0.0,dot(n,normalize(l+vec3(0.0001)))));
 float rim=pow(1.0-abs(dot(n,viewDir)),3.0)*0.12;
 tint=vec4((color0.rgb/255.0)*(light+vec3(0.17))+rim*Sky,1.0);
 haze=Fog;fog=clamp(length(Eye-p)*0.003,0.0,0.25);
 uv=texcoord+vec2(0.0,texcoord.x<0.5?FaceOffset:0.0);gl_Position=Projection*vec4(p,1.0);
}"#;
const FRAG: &str = r#"#version 100
precision mediump float;
uniform sampler2D Texture;
varying lowp vec4 tint;
varying mediump vec2 uv;
varying lowp vec3 haze;
varying lowp float fog;
void main(){gl_FragColor=vec4(mix(texture2D(Texture,uv).rgb*tint.rgb,haze,fog),1.0);}"#;

pub fn material() -> Option<Material> {
    let mut uniforms = vec![
        UniformDesc::new("FaceOffset", UniformType::Float1),
        UniformDesc::new("Bones", UniformType::Mat4).array(13),
    ];
    for name in ["Sky", "Ground", "Key", "LightDir", "Eye", "Fog"] {
        uniforms.push(UniformDesc::new(name, UniformType::Float3));
    }
    for name in ["LampPos", "LampColor"] {
        uniforms.push(UniformDesc::new(name, UniformType::Float4));
    }
    load_material(
        ShaderSource::Glsl {
            vertex: VERT,
            fragment: FRAG,
        },
        MaterialParams {
            pipeline_params: PipelineParams {
                depth_test: Comparison::LessOrEqual,
                depth_write: true,
                ..Default::default()
            },
            uniforms,
            ..Default::default()
        },
    )
    .ok()
}
pub fn mesh(model: &Model, uv: &[Vec2], texture: Texture2D) -> Mesh {
    let vertices = (0..model.pos.len())
        .map(|i| {
            let mut v = Vertex::new2(model.pos[i], uv[i], model.col[i]);
            v.normal = model.nrm[i].extend(model.bone[i] as f32);
            v
        })
        .collect();
    Mesh {
        vertices,
        indices: model.idx.clone(),
        texture: Some(texture),
    }
}
pub fn draw(
    mat: &Material,
    mesh: &Mesh,
    bones: &[Mat4],
    lighting: &Lighting,
    center: Vec3,
    eye: Vec3,
    offset: f32,
) {
    let rgb = |c: Color| vec3(c.r, c.g, c.b);
    mat.set_uniform_array("Bones", bones);
    mat.set_uniform("FaceOffset", offset);
    for (name, value) in [
        ("Eye", eye),
        ("LightDir", lighting.key_dir),
        ("Sky", rgb(lighting.sky)),
        ("Ground", rgb(lighting.ground)),
        ("Key", rgb(lighting.key_color)),
        ("Fog", rgb(lighting.fog)),
    ] {
        mat.set_uniform(name, value);
    }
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
    mat.set_uniform("LampPos", lamp.map_or(Vec4::ZERO, |l| l.p.extend(l.radius)));
    mat.set_uniform(
        "LampColor",
        lamp.map_or(Vec4::ZERO, |l| (rgb(l.color) * l.power).extend(1.)),
    );
    gl_use_material(mat);
    draw_mesh(mesh);
    gl_use_default_material();
}
