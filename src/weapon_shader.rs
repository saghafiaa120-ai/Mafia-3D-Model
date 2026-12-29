//! One draw for the weapon and both arms. Only the bone palette moves per frame.
use macroquad::miniquad::{Comparison, PipelineParams, UniformDesc, UniformType};
use macroquad::prelude::*;

const VERT: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
attribute vec4 normal;
uniform mat4 Projection, Bones[BONE_COUNT];
uniform vec3 Eye, KeyDir;
varying lowp vec3 tint;
varying mediump vec2 uv;
void main(){
    mat4 bone = Bones[int(normal.w+0.5)];
    vec3 p = (bone*vec4(position,1.0)).xyz;
    vec3 n = normalize(mat3(bone)*normal.xyz);
    vec3 v = normalize(Eye-p);
    float textured = step(0.01,texcoord.x);
    float metal = textured * ((normal.w<1.5 || (normal.w>8.5 && normal.w<9.5)) ? 1.0 : 0.0);
    vec3 base = color0.rgb / 255.0;
    vec3 light = mix(vec3(0.21,0.23,0.25),vec3(0.45,0.53,0.65),n.y*0.5+0.5);
    light += vec3(0.88,0.82,0.73)*max(0.0,dot(n,KeyDir));
    float spec = max(0.0,dot(n,normalize(v+KeyDir)));
    spec *= spec;
    spec *= spec;
    spec *= spec;
    spec *= spec;
    spec *= spec;
    float edge = max(0.0,1.0-abs(dot(n,v)));
    float rim = edge*edge*edge;
    vec3 highlight = vec3(0.65,0.84,1.0)*rim*0.18 + vec3(1.0,0.91,0.77)*spec*0.36;
    tint = (base*light + highlight*(0.2+0.8*metal))*(1.0+0.32*textured);
    if (normal.w>8.5 && base.r>0.90) tint=base;
    if (base.g>0.84 && base.r<0.7) tint = base;
    uv = texcoord;
    gl_Position = Projection*vec4(p,1.0);
}"#;

const FRAG: &str = r#"#version 100
precision mediump float;
uniform sampler2D Texture;
varying lowp vec3 tint;
varying mediump vec2 uv;
void main(){ gl_FragColor = vec4(tint*texture2D(Texture,uv).rgb,1.0); }"#;

pub fn material(count: usize) -> Option<Material> {
    let source = VERT.replace("BONE_COUNT", &count.to_string());
    load_material(
        ShaderSource::Glsl {
            vertex: &source,
            fragment: FRAG,
        },
        MaterialParams {
            pipeline_params: PipelineParams {
                depth_test: Comparison::LessOrEqual,
                depth_write: true,
                ..Default::default()
            },
            uniforms: vec![
                UniformDesc::new("Bones", UniformType::Mat4).array(count),
                UniformDesc::new("Eye", UniformType::Float3),
                UniformDesc::new("KeyDir", UniformType::Float3),
            ],
            ..Default::default()
        },
    )
    .map_err(|e| eprintln!("Weapon shader unavailable, using CPU skinning: {e:?}"))
    .ok()
}

pub fn draw(mat: &Material, mesh: &Mesh, bones: &[Mat4], eye: Vec3, key: Vec3) {
    mat.set_uniform_array("Bones", bones);
    mat.set_uniform("Eye", eye);
    mat.set_uniform("KeyDir", key);
    gl_use_material(mat);
    draw_mesh(mesh);
    gl_use_default_material();
}
