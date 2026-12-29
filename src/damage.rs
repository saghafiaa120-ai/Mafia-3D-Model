//! Destruction is scoped to one playthrough, including streamed patrol cells.
use crate::{
    campaign::Block,
    geometry::{Batch, Frustum, Lighting, StaticLayer},
};
use macroquad::prelude::*;
use std::collections::HashSet;

pub const CRATE: u8 = 2;
const RADIUS: f32 = 1.48;
const MAX_CRATERS: usize = 10;

#[derive(Default)]
pub struct Damage {
    removed: HashSet<[u32; 3]>,
    pub craters: Vec<Vec3>,
    // Small impact marks are bounded independently of permanent cover damage.
    pub marks: std::collections::VecDeque<Mark>,
}
pub struct Mark {
    pub p: Vec3,
    pub normal: Vec3,
    pub radius: f32,
    pub wood: bool,
    owner: Option<[u32; 3]>,
}
fn key(b: &Block) -> [u32; 3] {
    b.p.to_array().map(f32::to_bits)
}
impl Damage {
    pub fn broken(&self, b: &Block) -> bool {
        b.kind == CRATE && self.removed.contains(&key(b))
    }
    pub fn ground_distance(&self, p: Vec3, d: Vec3) -> f32 {
        if d.y >= -0.0001 {
            return 200.;
        }
        let mut lo = -p.y / d.y;
        if lo >= 70. || self.craters.is_empty() {
            return lo;
        }
        let mut hi = (-(p.y + 0.26) / d.y).min(200.);
        for _ in 0..14 {
            let mid = (lo + hi) * 0.5;
            let at = p + d * mid;
            if at.y > self.height(at) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        hi
    }
    pub fn mark(&mut self, blocks: &[Block], p: Vec3, gun: usize) -> (Vec3, bool) {
        let mut normal = Vec3::Y;
        let mut owner = None;
        let mut wood = false;
        let mut visible = (p.y - self.height(p)).abs() < 0.01;
        if !visible {
            if let Some(b) = blocks
                .iter()
                .find(|b| ((p - b.p).abs() - b.size * 0.5).max_element().abs() < 0.005)
            {
                let rel = p - b.p;
                let edge = rel.abs() - b.size * 0.5;
                let i = if edge.y >= edge.x.max(edge.z) {
                    1
                } else if edge.x > edge.z {
                    0
                } else {
                    2
                };
                normal = Vec3::ZERO;
                normal[i] = rel[i].signum();
                wood = b.kind == CRATE;
                owner = Some(key(b));
                // Curved props and rotated small boxes do not match the
                // bounding box closely enough for a fixed impact decal.
                visible = b.kind != 4 && (!wood || b.size.x > 1.5);
            }
        }
        if visible {
            if self.marks.len() >= 36 {
                self.marks.pop_front();
            }
            self.marks.push_back(Mark {
                p: p + normal * 0.016,
                normal,
                radius: if gun == 2 { 0.067 } else { 0.042 },
                wood,
                owner,
            });
        }
        (normal, wood)
    }
    pub fn strike(&mut self, blocks: &[Block], at: Vec3) -> Vec<Vec3> {
        let mut debris = Vec::new();
        for b in blocks.iter().filter(|b| b.kind == CRATE) {
            let half = b.size * 0.5;
            let near = at.clamp(b.p - half, b.p + half);
            if near.distance_squared(at) > 2.25 * 2.25
                || blocks
                    .iter()
                    .any(|wall| wall.kind != CRATE && wall.ray(at, near - at) < 0.999)
            {
                continue;
            }
            if self.removed.insert(key(b)) {
                debris.push(b.p);
            }
        }
        // Never project a hit on a roof or high wall down onto the street.
        if at.y <= 0.34 {
            let center = vec3(at.x, 0., at.z);
            self.craters.retain(|p| p.distance_squared(center) > 0.4);
            if self.craters.len() >= MAX_CRATERS {
                self.craters.remove(0);
            }
            self.craters.push(center);
        }
        self.marks.retain(|m| match m.owner {
            Some(k) => !self.removed.contains(&k),
            None => (m.p.y - 0.016 - height(&self.craters, m.p)).abs() < 0.01,
        });
        debris
    }
    pub fn height(&self, p: Vec3) -> f32 {
        height(&self.craters, p)
    }
    pub fn floor(&self, p: Vec3, support: f32) -> f32 {
        if support > 0. {
            support
        } else {
            self.height(p)
        }
    }
}

fn height(holes: &[Vec3], p: Vec3) -> f32 {
    let d2 = holes
        .iter()
        .map(|c| (c.x - p.x).powi(2) + (c.z - p.z).powi(2))
        .fold(RADIUS * RADIUS, f32::min);
    -0.26 * (1. - d2 / (RADIUS * RADIUS)).powi(2)
}

// Keep each crate independently cullable. Breaking one never rebuilds a yard.
#[derive(Default)]
pub struct Crates(Vec<(Block, StaticLayer, StaticLayer)>);
impl Crates {
    pub fn add(
        &mut self,
        b: Block,
        light: &Lighting,
        grain: &Texture2D,
        build: impl FnOnce(&mut Batch, &mut Batch),
    ) {
        let mut base = Batch::with_lighting(light.clone());
        let mut trim = Batch::with_lighting(light.clone());
        build(&mut base, &mut trim);
        for mesh in &mut base.chunks {
            mesh.texture = Some(grain.clone());
        }
        self.0
            .push((b, StaticLayer::new(base), StaticLayer::new(trim)));
    }
    pub fn draw(&self, view: &Frustum, detail: bool, damage: &Damage) {
        for (b, base, trim) in &self.0 {
            if damage.broken(b) {
                continue;
            }
            base.draw(view);
            if detail {
                trim.draw(view);
            }
        }
    }
}

// Subdivide only near the impact. Rebuild from pristine vertices on changes,
// preserving the original paving UVs, painted lines and puddles.
pub struct Ground {
    source: Mesh,
    bounds: (Vec2, Vec2),
    holes: Vec<Vec3>,
    patches: Vec<Mesh>,
}
impl Ground {
    pub fn new(source: Mesh) -> Self {
        let bounds = source.vertices.iter().fold(
            (Vec2::splat(f32::INFINITY), Vec2::splat(f32::NEG_INFINITY)),
            |(lo, hi), v| (lo.min(v.position.xz()), hi.max(v.position.xz())),
        );
        Self {
            source,
            bounds,
            holes: Vec::new(),
            patches: Vec::new(),
        }
    }
    fn update(&mut self, holes: &[Vec3]) {
        let (lo, hi) = self.bounds;
        let local = holes
            .iter()
            .copied()
            .filter(|p| p.xz().distance_squared(p.xz().clamp(lo, hi)) < RADIUS * RADIUS);
        if self.holes.iter().copied().eq(local.clone()) {
            return;
        }
        self.holes.clear();
        self.holes.extend(local);
        self.patches.clear();
        if self.holes.is_empty() {
            return;
        }
        for tri in self.source.indices.as_chunks::<3>().0 {
            let v = |i: usize| self.source.vertices[tri[i] as usize];
            tessellate([v(0), v(1), v(2)], &self.holes, &mut self.patches);
        }
        for m in &mut self.patches {
            m.texture = self.source.texture.clone();
        }
    }
    pub fn draw(&mut self, holes: &[Vec3]) {
        self.update(holes);
        if self.patches.is_empty() {
            draw_mesh(&self.source);
        }
        for m in &self.patches {
            draw_mesh(m);
        }
    }
}
fn midpoint(a: Vertex, b: Vertex) -> Vertex {
    let mut v = a;
    v.position = (a.position + b.position) * 0.5;
    v.uv = (a.uv + b.uv) * 0.5;
    v.color = std::array::from_fn(|i| ((a.color[i] as u16 + b.color[i] as u16) / 2) as u8);
    v
}
fn tessellate([a, b, c]: [Vertex; 3], holes: &[Vec3], out: &mut Vec<Mesh>) {
    let lo = a.position.min(b.position).min(c.position).xz();
    let hi = a.position.max(b.position).max(c.position).xz();
    if (hi - lo).max_element() > 0.24
        && holes
            .iter()
            .any(|p| p.xz().distance_squared(p.xz().clamp(lo, hi)) < RADIUS * RADIUS)
    {
        let (ab, bc, ca) = (midpoint(a, b), midpoint(b, c), midpoint(c, a));
        for tri in [[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]] {
            tessellate(tri, holes, out);
        }
        return;
    }
    if out.last().is_none_or(|m| m.vertices.len() >= 4095) {
        out.push(Mesh {
            vertices: Vec::new(),
            indices: Vec::new(),
            texture: None,
        });
    }
    let m = out.last_mut().unwrap();
    for mut v in [a, b, c] {
        let dy = height(holes, v.position);
        if dy < 0. {
            let soot = (-dy * 8.).sqrt().min(1.);
            let grain = (v.position.x * 38. + v.position.z * 57.).sin();
            let rim = (height(holes, v.position + Vec3::X * 0.1) - dy) * 6.;
            for (i, tint) in [31., 25., 21.].iter().enumerate() {
                v.color[i] =
                    (v.color[i] as f32 * (1. - soot) + (tint + grain * 8.) * soot + rim * 100.)
                        .clamp(0., 255.) as u8;
            }
            v.position.y += dy;
        }
        m.indices.push(m.vertices.len() as u16);
        m.vertices.push(v);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paving_matches_the_walkable_crater_and_resets() {
        let v = |x, z| Vertex::new2(vec3(x, 0., z), Vec2::ZERO, WHITE);
        let mut ground = Ground::new(Mesh {
            vertices: vec![v(-19., -54.), v(19., -54.), v(19., 8.), v(-19., 8.)],
            indices: vec![0, 1, 2, 0, 2, 3],
            texture: None,
        });
        let mut damage = Damage::default();
        for i in 0..15 {
            damage.strike(&[], vec3(0., 0.08, -3. * i as f32));
        }
        assert_eq!(damage.craters.len(), MAX_CRATERS);
        ground.update(&damage.craters);
        let mut min_y = 0f32;
        for mesh in &ground.patches {
            assert!(mesh.vertices.len() <= 4095);
            for v in &mesh.vertices {
                assert!((damage.height(v.position) - v.position.y).abs() < 0.0001);
                min_y = min_y.min(v.position.y);
            }
        }
        assert!(min_y < -0.25);
        ground.update(&[]);
        assert!(ground.patches.is_empty());
    }
    #[test]
    fn wall_stops_damage_and_patrol_cells_remember_crates() {
        let mut site = crate::campaign::Site::endless(crate::free::blocks_around(Vec3::ZERO));
        let target = *site
            .blocks
            .iter()
            .find(|b| b.kind == CRATE && b.p.distance(vec3(-3.7, 0.33, -6.5)) < 0.1)
            .unwrap();
        let wall = Block::obstacle(vec3(target.p.x, 0., target.p.z + 1.), vec3(2., 2., 0.15));
        let at = target.p + Vec3::Z * 1.3;
        assert!(site.damage.strike(&[wall, target], at).is_empty());
        assert_eq!(site.damage.strike(&site.blocks, target.p), vec![target.p]);
        site.blocks = crate::free::blocks_around(Vec3::ZERO);
        site.remove_broken();
        assert!(!site.blocks.iter().any(|b| b.p == target.p));
        assert!(crate::free::blocks_around(Vec3::ZERO)
            .iter()
            .any(|b| b.p == target.p));
    }
}
