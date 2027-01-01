//! Repeating physical detail layered over the existing baked light maps.
use crate::{geometry::Lighting, profile::*};
use macroquad::{miniquad as mq, prelude::*};

pub fn tile(data: &[u8]) -> Texture2D {
    let tex = Texture2D::from_file_with_format(data, Some(ImageFormat::Png));
    let id = tex.raw_miniquad_id();
    let ctx = unsafe { get_internal_gl() }.quad_context;
    ctx.texture_set_wrap(id, mq::TextureWrap::Repeat, mq::TextureWrap::Repeat);
    ctx.texture_generate_mipmaps(id);
    ctx.texture_set_min_filter(id, mq::FilterMode::Linear, mq::MipmapFilterMode::Linear);
    tex
}

pub fn leather() -> Texture2D {
    thread_local! {
        static TILE: Texture2D = tile(include_bytes!("../assets/leather_white.png"));
    }
    TILE.with(Clone::clone)
}

#[repr(C)]
pub struct Scene {
    pub project: Mat4,
    pub eye: Vec4,
    pub fog: Vec4,
    pub sun: Vec4,
}
impl Scene {
    pub fn new(project: Mat4, eye: Vec3, light: &Lighting, p: &Profile, wet: bool) -> Self {
        let flag = |f| (p.fx & f != 0) as u8 as f32;
        let c = light.fog;
        Self {
            project,
            eye: eye.extend(flag(FX_AO)),
            fog: vec4(c.r, c.g, c.b, flag(FX_TEXTURES)),
            sun: light
                .key_dir
                .extend(if wet { flag(FX_REFLECTIONS) } else { 0. }),
        }
    }
    pub fn road(&self, draw: impl FnOnce()) {
        if self.fog.w == 0. && self.eye.w == 0. && self.sun.w == 0. {
            return draw();
        }
        ROAD.with(|slot| {
            if let Some(mat) = slot {
                mat.set_uniform("Eye", self.eye);
                mat.set_uniform("Fog", self.fog);
                mat.set_uniform("Sun", self.sun);
                gl_use_material(mat);
            }
            draw();
            if slot.is_some() {
                gl_use_default_material();
            }
        })
    }
}

const VERT: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
uniform mat4 Projection;
varying highp vec3 world;
varying mediump vec2 uv;
varying lowp vec4 tint;
void main(){
    world=position;
    uv=texcoord;
    tint=color0/255.0;
    gl_Position=Projection*vec4(position,1.0);
}"#;
const FRAG: &str = r#"#version 100
precision highp float;
uniform sampler2D Texture,Aggregate;
uniform vec4 Eye,Fog,Sun;
varying highp vec3 world;
varying mediump vec2 uv;
varying lowp vec4 tint;
void main(){
    vec3 ray=Eye.xyz-world;
    float distanceToEye=max(0.01,length(ray));
    vec3 viewDir=ray/distanceToEye;
    vec3 base=texture2D(Texture,uv).rgb*tint.rgb;
    vec4 grain=texture2D(Aggregate,world.xz*0.38);
    float nearFade=1.0-smoothstep(6.0,31.0,distanceToEye);
    vec2 slope=grain.rg-0.5;
    float occlusion=clamp((0.51-grain.b)*1.75,0.0,0.58);
    vec3 n=normalize(vec3(slope.x*0.83,1.0,slope.y*0.83));
    float detail=(grain.b-0.45)*1.05 + (dot(n,Sun.xyz)-Sun.y)*0.55;
    base*=1.0+nearFade*(Fog.a*detail-Eye.a*occlusion);
    float rim=1.0-clamp(dot(n,viewDir),0.0,1.0);
    float sheen=clamp(1.35-grain.a*1.2,0.0,1.0);
    float glint=max(0.0,dot(n,normalize(Sun.xyz+viewDir)));
    glint*=glint; glint*=glint; glint*=glint; glint*=glint;
    vec3 reflected=Fog.rgb*rim*rim*0.42+vec3(0.52,0.41,0.27)*glint*glint;
    base+=reflected*Sun.a*sheen*nearFade;
    gl_FragColor=vec4(mix(base,Fog.rgb,smoothstep(16.0,90.0,distanceToEye)*0.58),1.0);
}"#;
thread_local! {
    static ROAD:Option<Material>=load_material(ShaderSource::Glsl{vertex:VERT,fragment:FRAG},MaterialParams{
        pipeline_params:mq::PipelineParams{depth_test:mq::Comparison::LessOrEqual,depth_write:true,..Default::default()},
        uniforms:["Eye","Fog","Sun"].map(|n|mq::UniformDesc::new(n,mq::UniformType::Float4)).to_vec(),
        textures:vec!["Aggregate".into()],
    }).inspect(|mat|{
        mat.set_texture("Aggregate",tile(include_bytes!("../assets/asphalt_02.png")));
    }).map_err(|e|eprintln!("Road shader: {e:?}")).ok();
}

#[test]
fn packed_materials_have_complete_power_of_two_mip_sources() {
    for (bytes, size) in [
        (include_bytes!("../assets/asphalt_02.png").as_slice(), 256),
        (
            include_bytes!("../assets/concrete_wall_004.png").as_slice(),
            256,
        ),
        (
            include_bytes!("../assets/leather_white.png").as_slice(),
            128,
        ),
    ] {
        let image = ::image::load_from_memory(bytes).unwrap().into_rgba8();
        assert_eq!(image.dimensions(), (size, size));
        assert!(image.pixels().any(|p| p[3] < 200 && p[0] != 128));
    }
}
