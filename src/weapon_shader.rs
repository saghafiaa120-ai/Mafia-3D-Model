//! One draw for the weapon and both arms. Only the bone palette and the
//! cosmetic skin uniforms move per frame; finish and pattern stay on-GPU.
use crate::{
    customization::SkinUniforms,
    rig::{Program, Rig, View},
};
use macroquad::miniquad::{UniformDesc, UniformType};
use macroquad::prelude::*;

const VERT: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
attribute vec4 normal;
uniform mat4 Projection, Bones[BONE_COUNT];
uniform vec4 Eye, KeyDir;
// Matching mediump qualifiers keep the driver's cross-stage link check happy;
// the fragment stage declares these with its global mediump default.
uniform mediump vec4 SkinTint, SkinAccent;
uniform mediump vec4 SkinPattern;
varying lowp vec3 tint;
varying mediump vec2 uv;
varying highp vec3 local;
varying lowp float weapon_mask;
varying mediump vec4 surface;
void main(){
    mat4 bone = Bones[int(normal.w+0.5)];
    vec3 p = (bone*vec4(position,1.0)).xyz;
    vec3 n = normalize(mat3(bone)*(normal.xyz-128.0));
    vec3 v = normalize(Eye.xyz-p);
    float bone_id = normal.w;
    float textured = step(0.01,texcoord.x);
    float metal = textured * ((bone_id<1.5 || (bone_id>8.5 && bone_id<9.5)) ? 1.0 : 0.0);
    weapon_mask = step(0.5,metal);
    local = position;
    vec3 base = color0.rgb / 255.0;
    vec3 light = mix(vec3(0.21,0.23,0.25),vec3(0.45,0.53,0.65),n.y*0.5+0.5);
    light += vec3(0.88,0.82,0.73)*max(0.0,dot(n,KeyDir.xyz));
    float spec = max(0.0,dot(n,normalize(v+KeyDir.xyz)));
    spec *= spec;
    spec *= spec;
    spec *= spec;
    spec *= spec;
    spec *= mix(1.0,spec,clamp(SkinPattern.y-0.65,0.0,1.0));
    float edge = max(0.0,1.0-abs(dot(n,v)));
    float rim = edge*edge*edge;
    vec3 highlight = vec3(0.65,0.84,1.0)*rim*0.18 + vec3(1.0,0.91,0.77)*spec*0.36;
    // Reflected strip lights follow the camera and follow the armory turntable.
    vec3 refl=reflect(-v,n);
    float strip=1.0-smoothstep(0.025,0.21,abs(refl.y-0.42));
    highlight+=vec3(0.32,0.46,0.59)*strip*0.55 + vec3(0.19,0.12,0.06)*max(0.0,-refl.y);
    highlight*=mix(0.56,SkinPattern.y,metal);
    surface=vec4(rim,spec,step(1.5,bone_id)*step(bone_id,7.5)*textured,metal);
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
    tint = shaded+vec3(1.0,0.55,0.19)*KeyDir.w*max(0.0,n.z*0.5+0.5)*0.25;
    if (bone_id>8.5 && base.r>0.90 && SkinTint.a < 0.001) tint = base;
    if (base.g>0.84 && base.r<0.7 && SkinTint.a < 0.001) tint = base;
    uv = texcoord;
    gl_Position = Projection*vec4(p,1.0);
    // Reserve a near depth slice for the hands without stretching their FOV.
    if(Eye.w>0.5) gl_Position.z=gl_Position.z*0.10-gl_Position.w*0.88;
}"#;

const FRAG: &str = r#"#version 100
precision mediump float;
uniform sampler2D Texture,Leather;
uniform vec4 SkinTint, SkinAccent;
uniform vec4 SkinPattern;
varying lowp vec3 tint;
varying mediump vec2 uv;
varying highp vec3 local;
varying lowp float weapon_mask;
varying mediump vec4 surface;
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
    if(surface.z>0.5){
        vec4 hide=texture2D(Leather,vec2(local.x+local.z*0.71,local.y-local.z*0.46)*8.0);
        col*=0.75+hide.b*0.61+dot(hide.rg-0.5,vec2(-0.45,0.7));
        col+=vec3(0.11,0.14,0.16)*(1.0-hide.a)*(surface.x+surface.y);
    }
    gl_FragColor = vec4(col, 1.0);
}"#;

#[repr(C)]
struct Pose<const N: usize> {
    projection: Mat4,
    bones: [Mat4; N],
    eye: Vec4,
    key: Vec4,
    tint: [f32; 4],
    accent: [f32; 4],
    pattern: [f32; 4],
}
pub fn material(count: usize) -> Option<Program> {
    let mut uniforms = vec![
        UniformDesc::new("Projection", UniformType::Mat4),
        UniformDesc::new("Bones", UniformType::Mat4).array(count),
    ];
    uniforms.extend(
        ["Eye", "KeyDir", "SkinTint", "SkinAccent", "SkinPattern"]
            .map(|name| UniformDesc::new(name, UniformType::Float4)),
    );
    Program::new(
        &VERT.replace("BONE_COUNT", &count.to_string()),
        FRAG,
        uniforms,
        Some((
            "Leather",
            crate::surfaces::tile(include_bytes!("../assets/leather_white.png")),
        )),
    )
}
pub fn draw<const N: usize>(
    program: &Program,
    rig: &Rig,
    bones: [Mat4; N],
    view: &View,
    key: Vec4,
    skin: SkinUniforms,
    held: bool,
) {
    program.submit(
        view,
        rig,
        &Pose {
            projection: view.projection,
            bones,
            eye: view.eye.extend(held as u8 as f32),
            key,
            tint: skin.tint,
            accent: skin.accent,
            pattern: [skin.pattern[0], skin.pattern[1], 0., 0.],
        },
    );
}

const _: () = assert!(std::mem::size_of::<Pose<12>>() == 13 * 64 + 5 * 16);
