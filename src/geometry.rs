use macroquad::prelude::*;

pub fn ink(hex: u32) -> Color {
    Color::from_hex(hex)
}
pub fn mixc(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0., 1.);
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}
pub fn with_alpha(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, a)
}

/// A baked local light (lamp, beacon, window spill).
#[derive(Clone, Copy, Debug)]
pub struct PointLight {
    pub p: Vec3,
    pub color: Color,
    pub radius: f32,
    pub power: f32,
}

/// Scene-wide lighting model: hemisphere ambient, one key light, optional
/// point lights and distance fog. Static geometry bakes it into vertex colours;
/// skinned characters evaluate it every frame.
#[derive(Clone, Debug)]
pub struct Lighting {
    pub key_dir: Vec3,
    pub key_color: Color,
    pub sky: Color,
    pub ground: Color,
    pub rim: Color,
    pub lights: Vec<PointLight>,
    pub solids: std::sync::Arc<[crate::campaign::Block]>,
    pub fog: Color,
    pub fog_density: f32,
}

impl Default for Lighting {
    fn default() -> Self {
        Self {
            key_dir: vec3(-0.43, 0.84, 0.32).normalize(),
            key_color: Color::new(0.92, 0.88, 0.8, 1.),
            sky: Color::new(0.4, 0.46, 0.52, 1.),
            ground: Color::new(0.22, 0.23, 0.25, 1.),
            rim: Color::new(0.35, 0.42, 0.5, 1.),
            lights: Vec::new(),
            solids: Default::default(),
            fog: Color::new(0.6, 0.66, 0.72, 1.),
            fog_density: 0.0,
        }
    }
}

impl Lighting {
    fn light_at(&self, base: Color, pos: Vec3, n: Vec3) -> Color {
        let hemi = 0.5 + 0.5 * n.y;
        let mut r = self.ground.r + (self.sky.r - self.ground.r) * hemi;
        let mut g = self.ground.g + (self.sky.g - self.ground.g) * hemi;
        let mut b = self.ground.b + (self.sky.b - self.ground.b) * hemi;
        let ndl = n.dot(self.key_dir).max(0.);
        r += self.key_color.r * ndl;
        g += self.key_color.g * ndl;
        b += self.key_color.b * ndl;
        for l in &self.lights {
            let d = l.p - pos;
            let dist2 = d.length_squared();
            let rad = l.radius;
            if dist2 >= rad * rad
                || crate::campaign::obstruction(&self.solids, pos + n * 0.015, l.p).is_some()
            {
                continue;
            }
            let dist = dist2.sqrt();
            let att = 1. - dist / rad;
            let att = att * att * l.power;
            let ndl = (0.25 + 0.75 * (d.dot(n) / dist.max(0.001)).max(0.)).max(0.);
            let k = att * ndl;
            r += l.color.r * k;
            g += l.color.g * k;
            b += l.color.b * k;
        }
        Color::new(
            (base.r * r).min(1.),
            (base.g * g).min(1.),
            (base.b * b).min(1.),
            base.a,
        )
    }

    pub fn shade(&self, base: Color, pos: Vec3, n: Vec3) -> Color {
        let n = if n.length_squared() > 0.0001 {
            n.normalize()
        } else {
            Vec3::Y
        };
        let mut c = self.light_at(base, pos, n);
        // Soft rim term lifts silhouettes off the background.
        let view = (vec3(0., 1.55, 0.) - pos).normalize_or_zero();
        let fres = (1. - n.dot(view).abs()).powf(3.);
        let rim = fres * 0.16;
        c.r = (c.r + self.rim.r * rim).min(1.);
        c.g = (c.g + self.rim.g * rim).min(1.);
        c.b = (c.b + self.rim.b * rim).min(1.);
        c
    }

    pub fn shade_view(&self, base: Color, pos: Vec3, n: Vec3, view: Vec3, spec: f32) -> Color {
        let n = if n.length_squared() > 0.0001 {
            n.normalize()
        } else {
            Vec3::Y
        };
        let mut c = self.light_at(base, pos, n);
        let v = (view - pos).normalize_or_zero();
        let fres = (1. - n.dot(v).abs()).powf(3.);
        let rim = fres * 0.28;
        c.r = (c.r + self.rim.r * rim).min(1.);
        c.g = (c.g + self.rim.g * rim).min(1.);
        c.b = (c.b + self.rim.b * rim).min(1.);
        if spec > 0. {
            let h = (self.key_dir + v).normalize_or_zero();
            let s = n.dot(h).max(0.).powf(28.) * spec;
            c.r = (c.r + self.key_color.r * s).min(1.);
            c.g = (c.g + self.key_color.g * s).min(1.);
            c.b = (c.b + self.key_color.b * s).min(1.);
        }
        if self.fog_density > 0. {
            let dist = pos.distance(view);
            let f = 1. - (-dist * self.fog_density).exp();
            c = mixc(c, self.fog, f.clamp(0., 0.82));
        }
        c
    }
}

// Group nearby primitives for culling. Macroquad batches visible groups
// together again when they use the same material.
const CHUNK_VERTS: usize = 512;
const CHUNK_INDICES: usize = 36000;

pub struct Batch {
    pub chunks: Vec<Mesh>,
    pub lighting: Lighting,
    pub unlit: bool,
}

impl Batch {
    pub fn new() -> Self {
        Self {
            chunks: Vec::new(),
            lighting: Lighting::default(),
            unlit: false,
        }
    }
    pub fn with_lighting(lighting: Lighting) -> Self {
        Self {
            chunks: Vec::new(),
            lighting,
            unlit: false,
        }
    }
    fn ensure(&mut self, verts: usize, indices: usize) {
        if self.chunks.last().is_none_or(|m| {
            m.vertices.len() + verts > CHUNK_VERTS || m.indices.len() + indices > CHUNK_INDICES
        }) {
            self.chunks.push(Mesh {
                vertices: Vec::with_capacity(verts.max(64)),
                indices: Vec::with_capacity(indices.max(64)),
                texture: None,
            });
        }
    }
    fn push(&mut self, pts: &[Vec3], normals: &[Vec3], colors: &[Color]) {
        self.ensure(pts.len(), (pts.len() - 2) * 3);
        let m = self.chunks.last_mut().unwrap();
        let start = m.vertices.len() as u16;
        for i in 0..pts.len() {
            m.vertices.push(Vertex::new2(
                pts[i],
                [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y][i],
                colors[i],
            ));
        }
        for i in 1..pts.len() - 1 {
            m.indices
                .extend_from_slice(&[start, start + i as u16, start + i as u16 + 1]);
        }
        let _ = normals;
    }
    fn face(&mut self, pts: &[Vec3], color: Color) {
        let n = (pts[1] - pts[0]).cross(pts[2] - pts[0]).normalize_or_zero();
        let center = pts.iter().fold(Vec3::ZERO, |a, &b| a + b) / pts.len() as f32;
        let c = if self.unlit {
            color
        } else {
            self.lighting.shade(color, center, n)
        };
        let mut colors = [c; 4];
        if !self.unlit && n.y.abs() < 0.45 && center.y > 0.35 {
            for (shade, p) in colors.iter_mut().zip(pts) {
                let k = 0.69 + 0.37 * (p.y * 0.68).clamp(0., 1.);
                *shade = Color::new(c.r * k, c.g * k, c.b * k, c.a);
                let depth = ((p.y - 5.) * 0.018).clamp(0., 0.24);
                *shade = mixc(*shade, self.lighting.fog, depth);
            }
        }
        self.push(pts, &[n; 4], &colors);
    }
    /// A flat quad with per-corner colours (already lit or emissive).
    pub fn quad(&mut self, pts: [Vec3; 4], colors: [Color; 4]) {
        self.push(&pts, &[Vec3::Y; 4], &colors);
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
        self.shell_c(a, b, radius, rings, sides, ink(color));
    }
    pub fn shell_c(
        &mut self,
        a: Vec3,
        b: Vec3,
        radius: Vec2,
        rings: &[(f32, f32)],
        sides: usize,
        color: Color,
    ) {
        let axis = (b - a).normalize_or_zero();
        let tangent = if axis.x.abs() < 0.8 { Vec3::X } else { Vec3::Z };
        let u = (tangent - axis * axis.dot(tangent)).normalize();
        let v = axis.cross(u);
        let len = a.distance(b).max(0.001);
        let mut mesh = Mesh {
            vertices: Vec::with_capacity(rings.len() * sides),
            indices: Vec::with_capacity((rings.len() - 1) * sides * 6),
            texture: None,
        };
        for (row, &(t, r)) in rings.iter().enumerate() {
            let (lt, lr) = rings[row.saturating_sub(1)];
            let (ht, hr) = rings[(row + 1).min(rings.len() - 1)];
            let slope = (hr - lr) * radius.max_element() / ((ht - lt) * len).max(0.001);
            for j in 0..sides {
                let angle = std::f32::consts::TAU * j as f32 / sides as f32;
                let (sn, cs) = angle.sin_cos();
                let n = (u * cs + v * sn - axis * slope).normalize();
                let pos = a.lerp(b, t) + (u * (radius.x * cs) + v * (radius.y * sn)) * r;
                let lit = if self.unlit {
                    color
                } else {
                    self.lighting.shade(color, pos, n)
                };
                mesh.vertices
                    .push(Vertex::new2(pos, vec2(j as f32 / sides as f32, t), lit));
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
        let icount = mesh.indices.len();
        self.ensure(count, icount);
        let dest = self.chunks.last_mut().unwrap();
        let offset = dest.vertices.len() as u16;
        dest.indices
            .extend(mesh.indices.into_iter().map(|n| n + offset));
        dest.vertices.extend(mesh.vertices);
    }
    pub fn soft(&mut self, a: Vec3, b: Vec3, r: Vec2, c: u32) {
        self.soft_c(a, b, r, ink(c));
    }
    pub fn soft_c(&mut self, a: Vec3, b: Vec3, r: Vec2, c: Color) {
        self.shell_c(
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
        self.obox_c(p, s, q, ink(c));
    }
    pub fn obox_c(&mut self, p: Vec3, s: Vec3, q: Quat, c: Color) {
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
            self.face(&f.map(|i| corners[i]), c);
        }
    }
    pub fn beam(&mut self, a: Vec3, b: Vec3, w: f32, d: f32, c: u32) {
        self.beam_c(a, b, w, d, ink(c));
    }
    pub fn beam_c(&mut self, a: Vec3, b: Vec3, w: f32, d: f32, c: Color) {
        let delta = b - a;
        if delta.length_squared() > 0.00001 {
            self.obox_c(
                (a + b) * 0.5,
                vec3(w, delta.length(), d),
                Quat::from_rotation_arc(Vec3::Y, delta.normalize()),
                c,
            );
        }
    }
    pub fn drum(&mut self, p: Vec3, r: Vec2, h: f32, top: f32, n: usize, c: u32) {
        self.drum_c(p, r, h, top, n, ink(c));
    }
    pub fn drum_c(&mut self, p: Vec3, r: Vec2, h: f32, top: f32, n: usize, c: Color) {
        for i in 0..n {
            let ring = |i: usize| {
                let a = i as f32 * std::f32::consts::TAU / n as f32;
                vec3(a.cos() * r.x, 0., a.sin() * r.y)
            };
            let a = ring(i);
            let b = ring(i + 1);
            let up = Vec3::Y * h;
            self.face(&[p + a, p + a * top + up, p + b * top + up, p + b], c);
            self.face(&[p + up, p + b * top + up, p + a * top + up], c);
        }
    }
    /// Cone from a base circle to a tip point.
    pub fn cone(&mut self, base: Vec3, tip: Vec3, radius: f32, sides: usize, c: u32) {
        self.cone_c(base, tip, radius, sides, ink(c));
    }
    pub fn cone_c(&mut self, base: Vec3, tip: Vec3, radius: f32, sides: usize, c: Color) {
        let axis = (tip - base).normalize_or_zero();
        let tangent = if axis.x.abs() < 0.8 { Vec3::X } else { Vec3::Z };
        let u = (tangent - axis * axis.dot(tangent)).normalize();
        let v = axis.cross(u);
        let ring: Vec<Vec3> = (0..sides)
            .map(|j| {
                let a = std::f32::consts::TAU * j as f32 / sides as f32;
                base + (u * a.cos() + v * a.sin()) * radius
            })
            .collect();

        for j in 0..sides {
            let p0 = ring[j];
            let p1 = ring[(j + 1) % sides];
            if self.unlit {
                self.push(&[p0, tip, p1], &[Vec3::Y; 3], &[c; 3]);
            } else {
                let n = ((p0 - base).normalize_or_zero() * 0.4 + Vec3::Y * 0.6).normalize();
                let col = self.lighting.shade(c, (p0 + tip) * 0.5, n);
                self.push(&[p0, tip, p1], &[n; 3], &[col; 3]);
            }
        }
    }
    /// Smooth ellipsoid (rings around the Y axis).
    pub fn ellipsoid(&mut self, center: Vec3, radii: Vec3, sides: usize, stacks: usize, c: u32) {
        self.ellipsoid_c(center, radii, sides, stacks, ink(c));
    }
    pub fn ellipsoid_c(
        &mut self,
        center: Vec3,
        radii: Vec3,
        sides: usize,
        stacks: usize,
        c: Color,
    ) {
        let col = c;
        for i in 0..stacks {
            let t0 = i as f32 / stacks as f32;
            let t1 = (i + 1) as f32 / stacks as f32;
            let a0 = (t0 - 0.5) * std::f32::consts::PI;
            let a1 = (t1 - 0.5) * std::f32::consts::PI;
            for j in 0..sides {
                let b0 = std::f32::consts::TAU * j as f32 / sides as f32;
                let b1 = std::f32::consts::TAU * (j + 1) as f32 / sides as f32;
                let p = |a: f32, b: f32| {
                    let n = vec3(a.cos() * b.cos(), a.sin(), a.cos() * b.sin());
                    (center + n * radii, (n / radii).normalize())
                };
                let (p00, n00) = p(a0, b0);
                let (p01, n01) = p(a0, b1);
                let (p11, n11) = p(a1, b1);
                let (p10, n10) = p(a1, b0);
                let pts = [p00, p01, p11, p10];
                let ns = [n00, n01, n11, n10];
                let cols = if self.unlit {
                    [col; 4]
                } else {
                    std::array::from_fn(|k| self.lighting.shade(col, pts[k], ns[k]))
                };
                self.push(&pts, &ns, &cols);
            }
        }
    }
    /// A sagging cable between two points.
    pub fn cable(&mut self, a: Vec3, b: Vec3, sag: f32, radius: f32, c: u32, segs: usize) {
        let mut prev = a;
        for i in 1..=segs {
            let t = i as f32 / segs as f32;
            let p = a.lerp(b, t) - Vec3::Y * (sag * 4. * t * (1. - t));
            self.soft(prev, p, vec2(radius, radius), c);
            prev = p;
        }
    }
    pub fn draw(&self) {
        for m in &self.chunks {
            draw_mesh(m);
        }
    }
}

pub struct Frustum([Vec4; 6]);

impl Frustum {
    pub fn from_matrix(matrix: Mat4) -> Self {
        let [x, y, z, w] = matrix.transpose().to_cols_array_2d().map(Vec4::from_array);
        Self([w + x, w - x, w + y, w - y, w + z, w - z])
    }

    pub fn intersects(&self, center: Vec3, extent: Vec3) -> bool {
        self.0.iter().all(|plane| {
            let n = plane.truncate();
            n.dot(center) + plane.w + n.abs().dot(extent) >= -0.001
        })
    }
}

struct Section {
    mesh: Mesh,
    center: Vec3,
    extent: Vec3,
}

pub struct StaticLayer(Vec<Section>);

impl StaticLayer {
    pub fn new(batch: Batch) -> Self {
        let sections = batch
            .chunks
            .into_iter()
            .map(|mesh| {
                let mut min = Vec3::splat(f32::INFINITY);
                let mut max = -min;
                for vertex in &mesh.vertices {
                    min = min.min(vertex.position);
                    max = max.max(vertex.position);
                }
                Section {
                    mesh,
                    center: (min + max) * 0.5,
                    extent: (max - min) * 0.5,
                }
            })
            .collect();
        Self(sections)
    }
    pub fn draw(&self, view: &Frustum) {
        for section in &self.0 {
            if view.intersects(section.center, section.extent) {
                draw_mesh(&section.mesh);
            }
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

/// A CPU-skinned model: geometry is authored once in bone-local space and
/// re-posed every frame through a small skeleton.
#[derive(Clone, Default)]
pub struct Model {
    pub pos: Vec<Vec3>,
    pub nrm: Vec<Vec3>,
    pub col: Vec<Color>,
    pub bone: Vec<u8>,
    pub idx: Vec<u16>,
}

impl Model {
    pub fn skinned_mesh(&self, uv: &[Vec2], texture: Texture2D) -> Mesh {
        let vertices = (0..self.pos.len())
            .map(|i| {
                let mut v = Vertex::new2(self.pos[i], uv[i], self.col[i]);
                v.normal = self.nrm[i].extend(self.bone[i] as f32);
                v
            })
            .collect();
        Mesh {
            vertices,
            indices: self.idx.clone(),
            texture: Some(texture),
        }
    }

    pub fn new() -> Self {
        Self::default()
    }
    pub(crate) fn push(&mut self, bone: u8, pts: &[Vec3], normals: &[Vec3], colors: &[Color]) {
        let base = self.pos.len() as u16;
        for i in 0..pts.len() {
            self.pos.push(pts[i]);
            self.nrm.push(normals[i]);
            self.col.push(colors[i]);
            self.bone.push(bone);
        }
        for i in 1..pts.len() - 1 {
            self.idx
                .extend_from_slice(&[base, base + i as u16, base + i as u16 + 1]);
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn shell(
        &mut self,
        bone: u8,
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
        let len = a.distance(b).max(0.001);
        let base = self.pos.len() as u16;
        let c = ink(color);
        for (row, &(t, r)) in rings.iter().enumerate() {
            let (lt, lr) = rings[row.saturating_sub(1)];
            let (ht, hr) = rings[(row + 1).min(rings.len() - 1)];
            let slope = (hr - lr) * radius.max_element() / ((ht - lt) * len).max(0.001);
            for j in 0..sides {
                let angle = std::f32::consts::TAU * j as f32 / sides as f32;
                let (sn, cs) = angle.sin_cos();
                let n = (u * cs + v * sn - axis * slope).normalize();
                let pos = a.lerp(b, t) + (u * (radius.x * cs) + v * (radius.y * sn)) * r;
                self.pos.push(pos);
                self.nrm.push(n);
                self.col.push(c);
                self.bone.push(bone);
                if row > 0 {
                    let k = base + (row * sides + j) as u16;
                    let next = base + (row * sides + (j + 1) % sides) as u16;
                    let gap = sides as u16;
                    self.idx
                        .extend_from_slice(&[k - gap, next - gap, next, k - gap, next, k]);
                }
            }
        }
        for j in 1..sides - 1 {
            let end = base + ((rings.len() - 1) * sides) as u16;
            self.idx.extend_from_slice(&[
                base,
                base + (j + 1) as u16,
                base + j as u16,
                end,
                end + j as u16,
                end + j as u16 + 1,
            ]);
        }
    }
    pub fn obox(&mut self, bone: u8, p: Vec3, s: Vec3, q: Quat, c: u32) {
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
            let pts = f.map(|i| corners[i]);
            let n = (pts[1] - pts[0]).cross(pts[2] - pts[0]).normalize_or_zero();
            self.push(bone, &pts, &[n; 4], &[ink(c); 4]);
        }
    }
    pub fn boxc(&mut self, bone: u8, p: Vec3, s: Vec3, c: u32) {
        self.obox(bone, p, s, Quat::IDENTITY, c);
    }
    pub fn ellipsoid(
        &mut self,
        bone: u8,
        center: Vec3,
        radii: Vec3,
        sides: usize,
        stacks: usize,
        c: u32,
    ) {
        // A shared latitude ring avoids transforming four copies of each
        // smooth vertex. The last sector wraps back to the first.
        let base = self.pos.len();
        let col = ink(c);
        for row in 0..=stacks {
            let latitude = (row as f32 / stacks as f32 - 0.5) * std::f32::consts::PI;
            let (y, r) = latitude.sin_cos();
            for sector in 0..sides {
                let longitude = std::f32::consts::TAU * sector as f32 / sides as f32;
                let (z, x) = longitude.sin_cos();
                let normal = vec3(r * x, y, r * z);
                self.pos.push(center + normal * radii);
                self.nrm.push((normal / radii).normalize());
                self.bone.push(bone);
                self.col.push(col);
                if row > 0 {
                    let a = (base + (row - 1) * sides + sector) as u16;
                    let b = (base + (row - 1) * sides + (sector + 1) % sides) as u16;
                    let c = b + sides as u16;
                    let d = a + sides as u16;
                    if row > 1 {
                        self.idx.extend_from_slice(&[a, b, c]);
                    }
                    if row < stacks {
                        self.idx.extend_from_slice(&[a, c, d]);
                    }
                }
            }
        }
    }
}

/// Reusable dynamic vertex buffer for one skinned figure.
pub struct Skin {
    pub mesh: Mesh,
    pub spec: f32,
}

impl Skin {
    pub fn new(model: &Model) -> Self {
        let verts = model
            .pos
            .iter()
            .map(|_| Vertex::new2(Vec3::ZERO, Vec2::ZERO, WHITE))
            .collect();
        Self {
            mesh: Mesh {
                vertices: verts,
                indices: model.idx.clone(),
                texture: None,
            },
            spec: 0.12,
        }
    }
    pub fn pose(&mut self, model: &Model, bones: &[Mat4], lighting: &Lighting, view: Vec3) {
        for i in 0..model.pos.len() {
            let m = bones
                .get(model.bone[i] as usize)
                .copied()
                .unwrap_or(Mat4::IDENTITY);
            let p = m.transform_point3(model.pos[i]);
            let n = m.transform_vector3(model.nrm[i]).normalize_or_zero();
            let c = lighting.shade_view(model.col[i], p, n, view, self.spec);
            let vertex = &mut self.mesh.vertices[i];
            vertex.position = p;
            vertex.color = c.into();
        }
    }
    pub fn draw(&self) {
        draw_mesh(&self.mesh);
    }
}

// Source part ranges from the original Midnight GLB, preserved in bake_operator.py.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OperatorPart {
    Legs,
    Body,
    UpperArm,
    Forearm,
    Hand,
    Sidearm,
}
impl OperatorPart {
    fn from_source(index: usize) -> Self {
        match index {
            0..=25 => Self::Legs,
            106 => Self::UpperArm,
            107..=112 => Self::Forearm,
            113..=118 => Self::Hand,
            119..=131 => Self::Sidearm,
            _ => Self::Body,
        }
    }
}

pub fn operator() -> Vec<(Mesh, OperatorPart)> {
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
    let mut grouped: Vec<Vec<(Mesh, OperatorPart)>> = (0..tex.len()).map(|_| vec![]).collect();
    for part in 0..num(&mut b) {
        let t = num(&mut b);
        let nv = num(&mut b);
        let ni = num(&mut b);
        let [u0, v0, du, dv] = std::array::from_fn(|_| f32::from_le_bytes(take(&mut b)));
        let mut verts = Vec::with_capacity(nv);
        for _ in 0..nv {
            let [x, y, z] =
                std::array::from_fn(|_| i16::from_le_bytes(take(&mut b)) as f32 / 16384.);
            let [a, c] = std::array::from_fn(|_| u16::from_le_bytes(take(&mut b)) as f32);
            let (u, v) = (u0 + a * du, v0 + c * dv);
            let [r, g, bl] = take(&mut b);
            verts.push(Vertex::new(x, y, z, u, v, Color::from_rgba(r, g, bl, 255)));
        }
        // A dense remap avoids hashing each triangle index during startup.
        let mut map = vec![u16::MAX; nv];
        for start in (0..ni).step_by(12000) {
            map.fill(u16::MAX);
            let count = (ni - start).min(12000);
            let mut mesh = Mesh {
                vertices: Vec::with_capacity(nv.min(count)),
                indices: Vec::with_capacity(count),
                texture: tex[t].clone(),
            };
            for _ in 0..count {
                let i = u16::from_le_bytes(take(&mut b)) as usize;
                if map[i] == u16::MAX {
                    map[i] = mesh.vertices.len() as u16;
                    mesh.vertices.push(verts[i]);
                }
                mesh.indices.push(map[i]);
            }
            grouped[t].push((mesh, OperatorPart::from_source(part)));
        }
    }
    grouped.into_iter().flatten().collect()
}

#[test]
fn packed_midnight_ranges_decode_without_the_renderer() {
    let mut data = include_bytes!("../assets/midnight.mesh").as_slice();
    fn word(bytes: &mut &[u8]) -> usize {
        let (word, tail) = bytes.split_first_chunk::<4>().unwrap();
        *bytes = tail;
        u32::from_le_bytes(*word) as usize
    }
    let textures = word(&mut data);
    for _ in 0..textures {
        let n = word(&mut data);
        assert!(data.starts_with(b"\x89PNG"));
        data = &data[n..];
    }
    assert_eq!(word(&mut data), 132);
    for _ in 0..132 {
        assert!(word(&mut data) <= textures);
        let vertices = word(&mut data);
        let indices = word(&mut data);
        assert_eq!(indices % 3, 0);
        data = &data[16 + vertices * 13..];
        let (triangles, tail) = data.split_at(indices * 2);
        assert!(triangles
            .as_chunks::<2>()
            .0
            .iter()
            .all(|&v| (u16::from_le_bytes(v) as usize) < vertices));
        data = tail;
    }
    assert!(data.is_empty());
}
