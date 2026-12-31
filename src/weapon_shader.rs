//! One draw for the weapon and both arms. Only the bone palette and the
//! cosmetic skin uniforms move per frame; finish and pattern stay on-GPU.
use crate::customization::SkinUniforms;
use macroquad::miniquad::{Comparison, PipelineParams, UniformDesc, UniformType};
use macroquad::prelude::*;

const VERT: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
attribute vec4 normal;
uniform mat4 Projection, Bones[BONE_COUNT];
uniform vec3 Eye, KeyDir;
// Matching mediump qualifiers keep the driver's cross-stage link check happy;
// the fragment stage declares these with its global mediump default.
uniform mediump vec4 SkinTint, SkinAccent;
uniform mediump vec2 SkinPattern;
varying lowp vec3 tint;
varying mediump vec2 uv;
varying highp vec3 local;
varying lowp float weapon_mask;
void main(){
    mat4 bone = Bones[int(normal.w+0.5)];
    vec3 p = (bone*vec4(position,1.0)).xyz;
    vec3 n = normalize(mat3(bone)*normal.xyz);
    vec3 v = normalize(Eye-p);
    float bone_id = normal.w;
    float textured = step(0.01,texcoord.x);
    float metal = textured * ((bone_id<1.5 || (bone_id>8.5 && bone_id<9.5)) ? 1.0 : 0.0);
    weapon_mask = step(0.5,metal);
    local = position;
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
    vec3 shaded;
    if (weapon_mask > 0.5 && SkinTint.a > 0.001) {
        float lum = dot(base, vec3(0.299,0.587,0.114));
        vec3 shifted = SkinTint.rgb * (0.24 + lum * 1.72);
        // Keep fibre-optic inserts and the brass bead luminous.
        float fibre = step(0.68, base.g) * step(base.r * 1.12, base.g);
        float bead = step(0.88, base.r) * step(0.62, base.g) * step(base.b, 0.5);
        float keep = max(fibre, bead);
        base = mix(base, shifted, SkinTint.a * (1.0 - keep));
    }
    shaded = (base*light + highlight*(0.2+0.8*metal))*(1.0+0.32*textured);
    tint = shaded;
    if (bone_id>8.5 && base.r>0.90 && SkinTint.a < 0.001) tint = base;
    if (base.g>0.84 && base.r<0.7 && SkinTint.a < 0.001) tint = base;
    uv = texcoord;
    gl_Position = Projection*vec4(p,1.0);
}"#;

const FRAG: &str = r#"#version 100
precision mediump float;
uniform sampler2D Texture;
uniform vec4 SkinTint, SkinAccent;
uniform vec2 SkinPattern;
varying lowp vec3 tint;
varying mediump vec2 uv;
varying highp vec3 local;
varying lowp float weapon_mask;
float pattern_mask(float mode, vec3 p) {
    if (mode < 0.5) return 0.0;
    if (mode < 1.5) {
        float x = (p.x + p.z * 0.37) * 190.0;
        float y = (p.y + p.z * 0.61) * 190.0;
        float v = sin(x) * sin(y) * 0.5 + 0.5;
        return v * v * v;
    }
    if (mode < 2.5) {
        float v = sin(p.z * 46.0 + 2.1 * sin(p.x * 72.0) + 1.6 * sin(p.y * 88.0));
        return smoothstep(0.15, 0.55, v);
    }
    if (mode < 3.5) {
        vec2 s = vec2(1.0, 1.7320508);
        vec2 q = vec2((p.x + p.z * 0.42) * 95.0, (p.y + p.z * 0.18) * 95.0 * 1.7320508);
        vec2 a = mod(q, s) - s * 0.5;
        vec2 b = mod(q - s * 0.5, s) - s * 0.5;
        vec2 g = dot(a, a) < dot(b, b) ? a : b;
        float edge = max(abs(g.x), abs(g.y) * 0.866 + abs(g.x) * 0.5);
        return smoothstep(0.31, 0.40, edge);
    }
    if (mode < 4.5) {
        float w = sin(p.z * 58.0 + p.y * 42.0 + sin(p.x * 61.0 + 0.4) * 1.4);
        float v = sin(w * 2.2 + p.z * 31.0 + p.y * 22.0);
        return clamp(abs(v) * 1.4, 0.0, 1.0) * 0.8;
    }
    float v = sin(p.z * 175.0 + sin(p.x * 140.0 + p.y * 55.0) * 2.4);
    return smoothstep(0.72, 0.96, v) * 0.85;
}
void main(){
    vec3 tex = texture2D(Texture, uv).rgb;
    vec3 col = tint * tex;
    if (weapon_mask > 0.5 && SkinPattern.x > 0.5 && SkinAccent.a > 0.001) {
        float m = pattern_mask(SkinPattern.x, local) * SkinAccent.a;
        float l = dot(tint, vec3(0.3333));
        vec3 accent = SkinAccent.rgb * (0.34 + l * 1.18) * tex;
        col = mix(col, accent, clamp(m, 0.0, 0.94));
    }
    gl_FragColor = vec4(col, 1.0);
}"#;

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
                UniformDesc::new("SkinTint", UniformType::Float4),
                UniformDesc::new("SkinAccent", UniformType::Float4),
                UniformDesc::new("SkinPattern", UniformType::Float2),
            ],
            ..Default::default()
        },
    )
    .map_err(|e| eprintln!("Weapon shader unavailable, using CPU skinning: {e:?}"))
    .ok()
}

pub fn draw(
    mat: &Material,
    mesh: &Mesh,
    bones: &[Mat4],
    eye: Vec3,
    key: Vec3,
    skin: &SkinUniforms,
) {
    mat.set_uniform_array("Bones", bones);
    mat.set_uniform("Eye", eye);
    mat.set_uniform("KeyDir", key);
    mat.set_uniform("SkinTint", skin.tint);
    mat.set_uniform("SkinAccent", skin.accent);
    mat.set_uniform("SkinPattern", skin.pattern);
    gl_use_material(mat);
    draw_mesh(mesh);
    gl_use_default_material();
}
