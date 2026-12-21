use macroquad::prelude::*;
pub fn ink(hex: u32) -> Color {
    Color::from_hex(hex)
}
pub fn shade(c: Color, f: f32) -> Color {
    Color::new((c.r * f).min(1.), (c.g * f).min(1.), (c.b * f).min(1.), c.a)
}
pub struct Batch {
    pub chunks: Vec<Mesh>,
}
impl Batch {
    pub fn new() -> Self {
        Self { chunks: Vec::new() }
    }
    fn face(&mut self, pts: &[Vec3], color: Color) {
        if self
            .chunks
            .last()
            .is_none_or(|m| m.vertices.len() > 6000 || m.indices.len() > 15000)
        {
            self.chunks.push(Mesh {
                vertices: vec![],
                indices: vec![],
                texture: None,
            });
        }
        let m = self.chunks.last_mut().unwrap();
        let start = m.vertices.len() as u16;
        let n = (pts[1] - pts[0]).cross(pts[2] - pts[0]).normalize_or_zero();
        let lit = shade(color, 0.69 + 0.38 * n.dot(vec3(-0.43, 0.84, 0.32)).max(0.));
        for (i, &p) in pts.iter().enumerate() {
            let uv = [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y][i];
            m.vertices.push(Vertex::new2(p, uv, lit));
        }
        for i in 1..pts.len() - 1 {
            m.indices
                .extend_from_slice(&[start, start + i as u16, start + i as u16 + 1]);
        }
    }
    /// Smooth elliptical cross-sections around a segment, from the first end to the second.
    pub fn shell(
        &mut self,
        a: Vec3,
        b: Vec3,
        radius: Vec2,
        rings: &[(f32, f32)],
        sides: usize,
        color: u32,
    ) {
        let axis = (b - a).normalize_or_zero();
        let tangent = if axis.x.abs() < 0.8 { Vec3::X } else { Vec3::Z };
        let u = (tangent - axis * axis.dot(tangent)).normalize();
        let v = axis.cross(u);
        let mut mesh = Mesh {
            vertices: Vec::with_capacity(rings.len() * sides),
            indices: Vec::with_capacity((rings.len() - 1) * sides * 6),
            texture: None,
        };
        let lamp = vec3(-0.45, 0.77, -0.45);
        for (row, &(t, r)) in rings.iter().enumerate() {
            let (lt, lr) = rings[row.saturating_sub(1)];
            let (ht, hr) = rings[(row + 1).min(rings.len() - 1)];
            let slope = (hr - lr) * radius.max_element() / ((ht - lt) * a.distance(b)).max(0.001);
            for j in 0..sides {
                let angle = std::f32::consts::TAU * j as f32 / sides as f32;
                let (sn, cs) = angle.sin_cos();
                let n = (u * cs + v * sn - axis * slope).normalize();
                let pos = a.lerp(b, t) + (u * (radius.x * cs) + v * (radius.y * sn)) * r;
                mesh.vertices.push(Vertex::new2(
                    pos,
                    vec2(j as f32 / sides as f32, t),
                    shade(ink(color), 0.66 + 0.46 * n.dot(lamp).max(0.) + 0.06 * t),
                ));
                if row > 0 {
                    let k = (row * sides + j) as u16;
                    let next = (row * sides + (j + 1) % sides) as u16;
                    let gap = sides as u16;
                    mesh.indices
                        .extend_from_slice(&[k - gap, next - gap, next, k - gap, next, k]);
                }
            }
        }
        for j in 1..sides - 1 {
            let end = ((rings.len() - 1) * sides) as u16;
            mesh.indices.extend_from_slice(&[
                0,
                (j + 1) as u16,
                j as u16,
                end,
                end + j as u16,
                end + j as u16 + 1,
            ]);
        }
        let count = mesh.vertices.len();
        if self.chunks.last().is_none_or(|m| {
            m.vertices.len() + count > 6000 || m.indices.len() + mesh.indices.len() > 15000
        }) {
            self.chunks.push(Mesh {
                vertices: vec![],
                indices: vec![],
                texture: None,
            });
        }
        let dest = self.chunks.last_mut().unwrap();
        let offset = dest.vertices.len() as u16;
        dest.indices
            .extend(mesh.indices.into_iter().map(|n| n + offset));
        dest.vertices.extend(mesh.vertices);
    }
    pub fn soft(&mut self, a: Vec3, b: Vec3, r: Vec2, c: u32) {
        self.shell(
            a,
            b,
            r,
            &[
                (0., 0.04),
                (0.09, 0.75),
                (0.28, 1.),
                (0.66, 0.96),
                (0.91, 0.67),
                (1., 0.03),
            ],
            10,
            c,
        );
    }
    pub fn brick(&mut self, p: Vec3, s: Vec3, c: u32) {
        self.obox(p, s, Quat::IDENTITY, c);
    }
    pub fn obox(&mut self, p: Vec3, s: Vec3, q: Quat, c: u32) {
        let corners = [
            (-1., -1., -1.),
            (1., -1., -1.),
            (1., 1., -1.),
            (-1., 1., -1.),
            (-1., -1., 1.),
            (1., -1., 1.),
            (1., 1., 1.),
            (-1., 1., 1.),
        ]
        .map(|(x, y, z)| p + q * (vec3(x, y, z) * s * 0.5));
        for f in [
            [0, 3, 2, 1],
            [4, 5, 6, 7],
            [0, 4, 7, 3],
            [1, 2, 6, 5],
            [3, 7, 6, 2],
            [0, 1, 5, 4],
        ] {
            self.face(&f.map(|i| corners[i]), ink(c));
        }
    }
    pub fn beam(&mut self, a: Vec3, b: Vec3, w: f32, d: f32, c: u32) {
        let delta = b - a;
        if delta.length_squared() > 0.00001 {
            self.obox(
                (a + b) * 0.5,
                vec3(w, delta.length(), d),
                Quat::from_rotation_arc(Vec3::Y, delta.normalize()),
                c,
            );
        }
    }
    pub fn drum(&mut self, p: Vec3, r: Vec2, h: f32, top: f32, n: usize, c: u32) {
        for i in 0..n {
            let ring = |i: usize| {
                let a = i as f32 * std::f32::consts::TAU / n as f32;
                vec3(a.cos() * r.x, 0., a.sin() * r.y)
            };
            let a = ring(i);
            let b = ring(i + 1);
            let up = Vec3::Y * h;
            self.face(&[p + a, p + a * top + up, p + b * top + up, p + b], ink(c));
            self.face(&[p + up, p + b * top + up, p + a * top + up], ink(c));
        }
    }
    pub fn draw(&self) {
        for m in &self.chunks {
            draw_mesh(m);
        }
    }
}
pub fn transformed(m: Mat4, draw: impl FnOnce()) {
    // The public model stack applies one rigid transform to all meshes in the closure.
    unsafe {
        get_internal_gl().quad_gl.push_model_matrix(m);
    }
    draw();
    unsafe {
        get_internal_gl().quad_gl.pop_model_matrix();
    }
}
pub fn operator() -> Vec<(Mesh, bool)> {
    use std::io::{Cursor, Read};
    let mut b = Cursor::new(include_bytes!("../assets/midnight.mesh").as_slice());
    fn take<const N: usize>(r: &mut Cursor<&[u8]>) -> [u8; N] {
        let mut v = [0; N];
        r.read_exact(&mut v).unwrap();
        v
    }
    fn num(b: &mut Cursor<&[u8]>) -> usize {
        u32::from_le_bytes(take(b)) as usize
    }
    let mut tex = vec![None];
    for _ in 0..num(&mut b) {
        let mut bytes = vec![0; num(&mut b)];
        b.read_exact(&mut bytes).unwrap();
        tex.push(Some(Texture2D::from_file_with_format(
            &bytes,
            Some(ImageFormat::Png),
        )));
    }
    let mut grouped: Vec<Vec<(Mesh, bool)>> = (0..tex.len()).map(|_| vec![]).collect();
    for part in 0..num(&mut b) {
        let t = num(&mut b);
        let nv = num(&mut b);
        let ni = num(&mut b);
        let mut verts = Vec::with_capacity(nv);
        for _ in 0..nv {
            let [x, y, z, u, v] = std::array::from_fn(|_| f32::from_le_bytes(take(&mut b)));
            let [r, g, bl] = take(&mut b);
            verts.push(Vertex::new(x, y, z, u, v, Color::from_rgba(r, g, bl, 255)));
        }
        let ids: Vec<usize> = (0..ni)
            .map(|_| u16::from_le_bytes(take(&mut b)) as usize)
            .collect();
        for chunk in ids.chunks(9000) {
            let mut map = std::collections::HashMap::new();
            let mut mesh = Mesh {
                vertices: vec![],
                indices: vec![],
                texture: tex[t].clone(),
            };
            for &i in chunk {
                let idx = *map.entry(i).or_insert_with(|| {
                    mesh.vertices.push(verts[i]);
                    (mesh.vertices.len() - 1) as u16
                });
                mesh.indices.push(idx);
            }
            grouped[t].push((mesh, part < 26));
        }
    }
    grouped.into_iter().flatten().collect()
}
