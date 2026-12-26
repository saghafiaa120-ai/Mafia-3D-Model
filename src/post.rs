use macroquad::material::{
    gl_use_default_material, gl_use_material, load_material, MaterialParams,
};
use macroquad::miniquad::{
    BlendFactor, BlendState, Comparison, Equation, PipelineParams, UniformDesc, UniformType,
};
use macroquad::prelude::*;

pub struct PostParams {
    pub time: f32,
    pub flash: f32,
    pub rain: f32,
    pub dust: f32,
    pub vignette: f32,
    pub sat: f32,
    pub lift: f32,
    pub gain: f32,
    pub hurt: f32,
}

const VERTEX: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
uniform mat4 Model;
uniform mat4 Projection;
varying vec2 uv;
varying vec4 vcol;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    uv = texcoord;
    vcol = color0;
}
"#;

const FRAGMENT: &str = r#"#version 100
precision mediump float;
uniform sampler2D Texture;
uniform float time;
uniform float flash;
uniform float rain;
uniform float dust;
uniform float vignette;
uniform float sat;
uniform float lift;
uniform float gain;
uniform float hurt;
uniform vec2 res;
varying vec2 uv;

float hash(vec2 p) {
    return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
}

void main() {
    vec2 c = uv - 0.5;
    float r2 = dot(c, c);
    vec2 px = 1.0 / res;
    vec3 col = texture2D(Texture, uv).rgb;
    vec3 nw = texture2D(Texture, uv - px * 0.5).rgb;
    vec3 ne = texture2D(Texture, uv + vec2(px.x, -px.y) * 0.5).rgb;
    vec3 sw = texture2D(Texture, uv + vec2(-px.x, px.y) * 0.5).rgb;
    vec3 se = texture2D(Texture, uv + px * 0.5).rgb;
    vec3 weights = vec3(0.299, 0.587, 0.114);
    float a = dot(nw,weights), b = dot(ne,weights), d = dot(sw,weights), e = dot(se,weights);
    float lo = min(min(a,b), min(d,e)), hi = max(max(a,b), max(d,e));
    if (hi - lo > max(0.04, hi * 0.11)) {
        vec2 edge = vec2(-((a+b)-(d+e)), (a+d)-(b+e));
        edge = clamp(edge / (min(abs(edge.x),abs(edge.y)) + 0.045), -3.0, 3.0) * px;
        vec3 along = 0.5 * (texture2D(Texture,uv+edge*0.25).rgb + texture2D(Texture,uv-edge*0.25).rgb);
        col = mix(col, along, 0.65);
    }
    // Colour grade.
    col = col * gain + vec3(lift, lift, lift);
    float l = dot(col, vec3(0.299, 0.587, 0.114));
    col = mix(vec3(l, l, l), col, sat);

    // Lightning flash wash.
    col += vec3(0.5, 0.62, 0.85) * flash * (0.45 + 0.55 * (1.0 - r2));

    // Damage vignette.
    col = mix(col, vec3(0.58, 0.08, 0.05), hurt * smoothstep(0.06, 0.42, r2) * 0.8);

    // Screen-space rain streaks.
    if (rain > 0.001) {
        vec2 p = uv;
        p.x += p.y * 0.11;
        float colId = floor(p.x * 120.0);
        float speed = 1.15 + hash(vec2(colId, 3.0)) * 1.7;
        float y = fract(p.y * 1.5 - time * speed + hash(vec2(colId, 7.0)));
        float streak = smoothstep(0.0, 0.04, y) * smoothstep(0.32, 0.04, y);
        float x = abs(fract(p.x * 150.0) - 0.5);
        streak *= smoothstep(0.1, 0.0, x) * step(0.5, hash(vec2(colId, 11.0)));
        col += vec3(0.52, 0.63, 0.78) * streak * rain * 0.3;
        vec2 sc = uv * vec2(160.0, 110.0);
        vec2 sf = fract(sc) - 0.5;
        float spl = hash(floor(sc) + floor(time * 9.0));
        float ring = smoothstep(0.16, 0.04, length(sf)) * step(0.997, spl);
        col += vec3(0.5, 0.6, 0.74) * ring * rain * 0.22;
    }

    // Drifting dust motes in the desert light.
    if (dust > 0.001) {
        vec2 dp = uv * vec2(res.x / res.y, 1.0);
        dp.x += time * 0.012;
        vec2 cell = floor(dp * 70.0);
        float n = hash(cell + floor(time * 2.0));
        vec2 f = fract(dp * 70.0) - 0.5;
        float mote = smoothstep(0.18, 0.0, length(f)) * step(0.985, n);
        col += vec3(1.0, 0.82, 0.58) * mote * dust * 0.22;
    }

    // Vignette.
    col *= 1.0 - vignette * smoothstep(0.1, 0.62, r2);
    gl_FragColor = vec4(clamp(col, 0.0, 1.0), 1.0);
}
"#;

pub struct Post {
    pub rt: RenderTarget,
    mat: Option<Material>,
    w: u32,
    h: u32,
}

impl Post {
    pub fn new(w: u32, h: u32) -> Self {
        let rt = Self::target(w, h);
        let mat = load_material(
            ShaderSource::Glsl {
                vertex: VERTEX,
                fragment: FRAGMENT,
            },
            MaterialParams {
                pipeline_params: PipelineParams {
                    depth_test: Comparison::Always,
                    color_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::One,
                        BlendFactor::Zero,
                    )),
                    ..Default::default()
                },
                uniforms: vec![
                    UniformDesc::new("time", UniformType::Float1),
                    UniformDesc::new("flash", UniformType::Float1),
                    UniformDesc::new("rain", UniformType::Float1),
                    UniformDesc::new("dust", UniformType::Float1),
                    UniformDesc::new("vignette", UniformType::Float1),
                    UniformDesc::new("sat", UniformType::Float1),
                    UniformDesc::new("lift", UniformType::Float1),
                    UniformDesc::new("gain", UniformType::Float1),
                    UniformDesc::new("hurt", UniformType::Float1),
                    UniformDesc::new("res", UniformType::Float2),
                ],
                textures: vec![],
            },
        )
        .ok();
        Self { rt, mat, w, h }
    }
    fn target(w: u32, h: u32) -> RenderTarget {
        let rt = render_target_ex(
            w,
            h,
            RenderTargetParams {
                sample_count: 1,
                depth: true,
            },
        );
        rt.texture.set_filter(FilterMode::Linear);
        rt
    }
    pub fn resize(&mut self, w: u32, h: u32) {
        if (w, h) != (self.w, self.h) {
            self.rt = Self::target(w, h);
            self.w = w;
            self.h = h;
        }
    }
    pub fn size(&self) -> (f32, f32) {
        (self.w as f32, self.h as f32)
    }
    /// Blit the scene target to the window with the cinematic grade applied.
    pub fn present(&self, p: &PostParams, post_fx: bool) {
        let sw = screen_width();
        let sh = screen_height();
        let params = DrawTextureParams {
            dest_size: Some(vec2(sw, sh)),
            flip_y: true,
            ..Default::default()
        };
        if post_fx {
            if let Some(m) = &self.mat {
                m.set_uniform("time", p.time);
                m.set_uniform("flash", p.flash);
                m.set_uniform("rain", p.rain);
                m.set_uniform("dust", p.dust);
                m.set_uniform("vignette", p.vignette);
                m.set_uniform("sat", p.sat);
                m.set_uniform("lift", p.lift);
                m.set_uniform("gain", p.gain);
                m.set_uniform("hurt", p.hurt);
                m.set_uniform("res", [self.w as f32, self.h as f32]);
                gl_use_material(m);
                draw_texture_ex(&self.rt.texture, 0., 0., WHITE, params);
                gl_use_default_material();
                return;
            }
        }
        draw_texture_ex(&self.rt.texture, 0., 0., WHITE, params);
    }
}
