//! Campaign masonry and trim are immutable until the next deployment.
//! Keep only bounds and draw ranges on the CPU. Macroquad handles dynamic
//! geometry and serves as fallback on drivers that reject this shader.
use crate::geometry::{Batch, Frustum, StaticLayer};
use macroquad::{miniquad as mq, prelude::*};

#[repr(C)]
struct Packed {
    xyz: [f32; 3],
    uv: [f32; 2],
    color: [u8; 4],
}

fn pipeline() -> Option<mq::Pipeline> {
    use mq::*;
    // Called on the graphics thread only, outside a render pass.
    let ctx = unsafe { get_internal_gl() }.quad_context;
    let shader = ctx
        .new_shader(
            mq::ShaderSource::Glsl {
                vertex: r#"#version 100
        attribute vec3 position;
        attribute vec2 texcoord;
        attribute vec4 color0;
        uniform mat4 Project;
        varying lowp vec4 tint;
        varying mediump vec2 uv;
        void main(){
            tint=color0/255.0;
            uv=texcoord;
            gl_Position=Project*vec4(position,1.0);
        }"#,
                fragment: r#"#version 100
        precision mediump float;
        varying lowp vec4 tint;
        varying mediump vec2 uv;
        uniform sampler2D Surface;
        void main(){gl_FragColor=tint*texture2D(Surface,uv);}"#,
            },
            ShaderMeta {
                images: vec!["Surface".into()],
                uniforms: UniformBlockLayout {
                    uniforms: vec![UniformDesc::new("Project", UniformType::Mat4)],
                },
            },
        )
        .ok()?;
    Some(ctx.new_pipeline(
        &[BufferLayout::default()],
        &[
            VertexAttribute::new("position", VertexFormat::Float3),
            VertexAttribute::new("texcoord", VertexFormat::Float2),
            VertexAttribute::new("color0", VertexFormat::Byte4),
        ],
        shader,
        PipelineParams {
            depth_test: Comparison::LessOrEqual,
            depth_write: true,
            color_blend: Some(BlendState::new(
                Equation::Add,
                BlendFactor::Value(BlendValue::SourceAlpha),
                BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
            )),
            ..Default::default()
        },
    ))
}
thread_local! {
    static PIPE:Option<mq::Pipeline>=pipeline();
    static WHITE_TILE:Texture2D=Texture2D::from_rgba8(1,1,&[255;4]);
}
struct Range {
    center: Vec3,
    extent: Vec3,
    first: i32,
    count: i32,
}
struct Page {
    bindings: mq::Bindings,
    ranges: Vec<Range>,
}
impl Drop for Page {
    fn drop(&mut self) {
        // Owned by the current scene and dropped on the render thread.
        let ctx = unsafe { get_internal_gl() }.quad_context;
        ctx.delete_buffer(self.bindings.vertex_buffers[0]);
        ctx.delete_buffer(self.bindings.index_buffer);
    }
}
pub struct Architecture {
    pages: Vec<Page>,
    _texture: Texture2D,
    fallback: Option<StaticLayer>,
}
impl Architecture {
    pub fn new(batch: Batch, texture: Option<Texture2D>) -> Self {
        let texture = texture.unwrap_or_else(|| WHITE_TILE.with(Clone::clone));
        let mut layer = Self {
            pages: Vec::new(),
            _texture: texture.clone(),
            fallback: None,
        };
        if PIPE.with(Option::is_none) {
            layer.fallback = Some(StaticLayer::new(batch));
            return layer;
        }
        let tex = texture.raw_miniquad_id();
        let mut chunks = batch.chunks.into_iter().peekable();
        while chunks.peek().is_some() {
            let mut verts = Vec::new();
            let mut indices = Vec::new();
            let mut ranges = Vec::new();
            while chunks
                .peek()
                .is_some_and(|m| verts.len() + m.vertices.len() <= u16::MAX as usize)
            {
                let mesh = chunks.next().unwrap();
                if mesh.indices.is_empty() {
                    continue;
                }
                let base = verts.len() as u16;
                let mut lo = Vec3::splat(f32::INFINITY);
                let mut hi = -lo;
                for v in mesh.vertices {
                    lo = lo.min(v.position);
                    hi = hi.max(v.position);
                    verts.push(Packed {
                        xyz: v.position.to_array(),
                        uv: v.uv.to_array(),
                        color: v.color,
                    });
                }
                ranges.push(Range {
                    center: (lo + hi) * 0.5,
                    extent: (hi - lo) * 0.5,
                    first: indices.len() as i32,
                    count: mesh.indices.len() as i32,
                });
                indices.extend(mesh.indices.into_iter().map(|i| i + base));
            }
            if indices.is_empty() {
                break;
            }
            let ctx = unsafe { get_internal_gl() }.quad_context;
            let bindings = mq::Bindings {
                vertex_buffers: vec![ctx.new_buffer(
                    mq::BufferType::VertexBuffer,
                    mq::BufferUsage::Immutable,
                    mq::BufferSource::slice(&verts),
                )],
                index_buffer: ctx.new_buffer(
                    mq::BufferType::IndexBuffer,
                    mq::BufferUsage::Immutable,
                    mq::BufferSource::slice(&indices),
                ),
                images: vec![tex],
            };
            layer.pages.push(Page { bindings, ranges });
        }
        layer
    }
    pub fn draw(&self, view: &Frustum, projection: &Mat4, rt: &RenderTarget) {
        if let Some(fallback) = &self.fallback {
            return fallback.draw(view);
        }
        let pass = rt.render_pass.raw_miniquad_id();
        let pipeline = PIPE.with(|p| p.unwrap());
        // Flush Macroquad before entering the shared depth target.
        let mut gl = unsafe { get_internal_gl() };
        gl.flush();
        let ctx = gl.quad_context;
        ctx.begin_pass(Some(pass), mq::PassAction::Nothing);
        ctx.apply_pipeline(&pipeline);
        ctx.apply_uniforms(mq::UniformsSource::table(projection));
        for page in &self.pages {
            ctx.apply_bindings(&page.bindings);
            let mut start = 0;
            let mut count = 0;
            for r in &page.ranges {
                if view.intersects(r.center, r.extent) {
                    if count == 0 {
                        start = r.first
                    }
                    count += r.count;
                } else if count != 0 {
                    ctx.draw(start, count, 1);
                    count = 0;
                }
            }
            if count != 0 {
                ctx.draw(start, count, 1)
            }
        }
        ctx.end_render_pass();
    }
}
