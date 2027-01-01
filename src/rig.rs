//! Immutable skinned geometry. Each submission changes only a small pose block.
use macroquad::{miniquad as mq, prelude::*};

pub struct View<'a> {
    pub projection: Mat4,
    pub target: &'a RenderTarget,
    pub eye: Vec3,
}

pub struct Program {
    pipeline: mq::Pipeline,
    extra: Option<Texture2D>,
    bytes: usize,
}

impl Program {
    pub fn new(
        vertex: &str,
        fragment: &str,
        uniforms: Vec<mq::UniformDesc>,
        extra: Option<(&str, Texture2D)>,
    ) -> Option<Self> {
        use mq::*;
        let mut images = vec!["Texture".to_owned()];
        if let Some((name, _)) = &extra {
            images.push(name.to_string());
        }
        let bytes = uniforms
            .iter()
            .map(|u| u.uniform_type.size() * u.array_count)
            .sum();
        let ctx = unsafe { get_internal_gl() }.quad_context;
        let shader = ctx
            .new_shader(
                mq::ShaderSource::Glsl { vertex, fragment },
                ShaderMeta {
                    images,
                    uniforms: UniformBlockLayout { uniforms },
                },
            )
            .map_err(|e| eprintln!("Rig shader unavailable, CPU fallback: {e:?}"))
            .ok()?;
        let pipeline = ctx.new_pipeline(
            &[BufferLayout::default()],
            &[
                VertexAttribute::new("position", VertexFormat::Float3),
                VertexAttribute::new("texcoord", VertexFormat::Float2),
                VertexAttribute::new("color0", VertexFormat::Byte4),
                VertexAttribute::new("normal", VertexFormat::Byte4),
            ],
            shader,
            PipelineParams {
                depth_test: Comparison::LessOrEqual,
                depth_write: true,
                ..Default::default()
            },
        );
        Some(Self {
            pipeline,
            extra: extra.map(|(_, t)| t),
            bytes,
        })
    }
    pub fn upload(&self, mesh: &Mesh) -> Rig {
        #[repr(C)]
        struct Packed {
            p: [f32; 3],
            uv: [f32; 2],
            color: [u8; 4],
            normal: [u8; 4],
        }
        let vertices: Vec<_> = mesh
            .vertices
            .iter()
            .map(|v| {
                let n = (v.normal.truncate() * 127. + Vec3::splat(128.)).round();
                Packed {
                    p: v.position.to_array(),
                    uv: v.uv.to_array(),
                    color: v.color,
                    normal: [n.x as u8, n.y as u8, n.z as u8, v.normal.w as u8],
                }
            })
            .collect();
        let atlas = mesh.texture.clone().unwrap();
        let mut images = vec![atlas.raw_miniquad_id()];
        if let Some(extra) = &self.extra {
            images.push(extra.raw_miniquad_id());
        }
        let ctx = unsafe { get_internal_gl() }.quad_context;
        let bindings = mq::Bindings {
            vertex_buffers: vec![ctx.new_buffer(
                mq::BufferType::VertexBuffer,
                mq::BufferUsage::Immutable,
                mq::BufferSource::slice(&vertices),
            )],
            index_buffer: ctx.new_buffer(
                mq::BufferType::IndexBuffer,
                mq::BufferUsage::Immutable,
                mq::BufferSource::slice(&mesh.indices),
            ),
            images,
        };
        Rig {
            bindings,
            count: mesh.indices.len() as i32,
            _atlas: atlas,
        }
    }
    pub fn submit<T>(&self, view: &View, rig: &Rig, uniforms: &T) {
        self.submit_many(view, rig, std::slice::from_ref(uniforms));
    }
    pub fn submit_many<T>(&self, view: &View, rig: &Rig, poses: &[T]) {
        assert_eq!(self.bytes, std::mem::size_of::<T>());
        let pass = view.target.render_pass.raw_miniquad_id();
        let mut gl = unsafe { get_internal_gl() };
        gl.flush();
        let ctx = gl.quad_context;
        ctx.begin_pass(Some(pass), mq::PassAction::Nothing);
        ctx.apply_pipeline(&self.pipeline);
        ctx.apply_bindings(&rig.bindings);
        for uniforms in poses {
            ctx.apply_uniforms(mq::UniformsSource::table(uniforms));
            ctx.draw(0, rig.count, 1);
        }
        ctx.end_render_pass();
    }
}

pub struct Rig {
    bindings: mq::Bindings,
    count: i32,
    _atlas: Texture2D,
}
impl Drop for Rig {
    fn drop(&mut self) {
        let ctx = unsafe { get_internal_gl() }.quad_context;
        ctx.delete_buffer(self.bindings.vertex_buffers[0]);
        ctx.delete_buffer(self.bindings.index_buffer);
    }
}
