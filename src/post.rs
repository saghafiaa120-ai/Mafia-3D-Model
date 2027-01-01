use macroquad::material::{
    gl_use_default_material, gl_use_material, load_material, MaterialParams,
};
use macroquad::miniquad::{
    BlendFactor, BlendState, Comparison, Equation, PipelineParams, UniformDesc, UniformType,
};
use macroquad::prelude::*;

pub struct PostParams {
    pub time: f32,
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
uniform float dust;
uniform float antialias;
uniform float vignette;
uniform float sat;
uniform float lift;
uniform float gain;
uniform float hurt;
uniform float ca;
uniform float grain;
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
    // Bilinear reconstruction already filters a downscaled frame. Avoid
    // four to six additional full-window reads when the GPU is behind.
    if (antialias > 1.5) {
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
    }
    else if (antialias > 0.5) {
        // Two bilinear taps soften high-contrast stair steps only.
        vec3 a = texture2D(Texture, uv - px * 0.46).rgb;
        vec3 b = texture2D(Texture, uv + px * 0.46).rgb;
        vec3 mid = (a+b)*0.5;
        float contrast = dot(abs(a-b)+abs(col-mid), vec3(0.25,0.6,0.15));
        col = mix(col,mid,smoothstep(0.055,0.31,contrast)*0.65);
    }
    // Ultra: faint chromatic fringing grows toward the frame edge. Two taps.
    if (ca > 0.5) {
        vec2 off = c * r2 * 8.0 * px;
        col = vec3(texture2D(Texture, uv - off).r, col.g, texture2D(Texture, uv + off).b);
    }
    // Colour grade.
    col = col * gain + vec3(lift, lift, lift);
    float l = dot(col, vec3(0.299, 0.587, 0.114));
    col = mix(vec3(l, l, l), col, sat);
    // Keep detail in the toe and shoulder, with warmer lit surfaces.
    col += col * (1.0 - col) * (l * vec3(0.67, 0.45, 0.18) - vec3(0.29, 0.19, 0.06));
    // Ultra: animated film grain keeps gradients from banding in the dark.
    if (grain > 0.001) {
        float n = hash(uv * res * 0.71 + vec2(time * 47.7, time * -31.3));
        col += (n - 0.5) * grain;
    }

    // Damage vignette.
    vec2 border = 4.0 * uv * (1.0-uv);
    float wound = hurt * (1.0-smoothstep(0.0,0.63,border.x*border.y));
    col = mix(col,vec3(0.61,0.035,0.014),wound*0.58);

    // Drifting dust motes in the desert light.
    if (dust > 0.001) {
        vec2 dp = uv * vec2(res.x / res.y, 1.0);
        dp += time * vec2(0.012, -0.007);
        vec2 cell = floor(dp * 70.0);
        float n = hash(cell);
        vec2 f = fract(dp * 70.0) - 0.5;
        float mote = (1.0 - smoothstep(0.0, 0.18, length(f))) * step(0.985, n);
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
                    UniformDesc::new("dust", UniformType::Float1),
                    UniformDesc::new("antialias", UniformType::Float1),
                    UniformDesc::new("vignette", UniformType::Float1),
                    UniformDesc::new("sat", UniformType::Float1),
                    UniformDesc::new("lift", UniformType::Float1),
                    UniformDesc::new("gain", UniformType::Float1),
                    UniformDesc::new("hurt", UniformType::Float1),
                    UniformDesc::new("ca", UniformType::Float1),
                    UniformDesc::new("grain", UniformType::Float1),
                    UniformDesc::new("res", UniformType::Float2),
                ],
                textures: vec![],
            },
        )
        .map_err(|e| eprintln!("Post shader: {e:?}"))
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
    pub fn present(&self, p: &PostParams, quality: u8, aa: u8) {
        let sw = screen_width();
        let sh = screen_height();
        let params = DrawTextureParams {
            dest_size: Some(vec2(sw, sh)),
            flip_y: true,
            ..Default::default()
        };
        if quality > 0 || aa != 0 || p.hurt > 0. {
            if let Some(m) = &self.mat {
                m.set_uniform("time", p.time);
                let native = self.w as f32 >= macroquad::miniquad::window::screen_size().0 - 1.;
                m.set_uniform("antialias", if native { aa as f32 } else { 0. });
                m.set_uniform("dust", if native && quality >= 2 { p.dust } else { 0. });
                m.set_uniform("ca", if native && quality >= 3 { 1.0f32 } else { 0.0 });
                m.set_uniform("grain", if quality >= 3 { 0.028f32 } else { 0.0 });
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
