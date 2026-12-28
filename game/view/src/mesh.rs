//! Meshes in the game's convention: Y up, Z forward, a front face is the one whose normal is
//! `cross(b - a, c - a)`. Colours are sRGB; alpha 1 is lit by the sun, alpha 0 glows
//! (sky, eyes' glints, flames, fireflies).

pub type V3 = [f32; 3];
pub type Rgba = [f32; 4];

pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn mul(a: V3, s: f32) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
pub fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub fn length(a: V3) -> f32 {
    dot(a, a).sqrt()
}
pub fn normalize(a: V3) -> V3 {
    let l = length(a);
    if l <= f32::EPSILON {
        [0.0, 1.0, 0.0]
    } else {
        mul(a, 1.0 / l)
    }
}

/// Rotates by Euler angles in degrees, in the order Z, then X, then Y (the usual one
/// of game engines).
pub fn rotate(v: V3, euler: V3) -> V3 {
    let (sx, cx) = euler[0].to_radians().sin_cos();
    let (sy, cy) = euler[1].to_radians().sin_cos();
    let (sz, cz) = euler[2].to_radians().sin_cos();
    let v = [v[0] * cz - v[1] * sz, v[0] * sz + v[1] * cz, v[2]];
    let v = [v[0], v[1] * cx - v[2] * sx, v[1] * sx + v[2] * cx];
    [v[0] * cy + v[2] * sy, v[1], -v[0] * sy + v[2] * cy]
}

/// `#rrggbb` as a colour, lit (alpha 1).
pub fn hex(code: &str) -> Rgba {
    let n = u32::from_str_radix(code.trim_start_matches('#'), 16).unwrap_or(0xff00ff);
    [
        ((n >> 16) & 255) as f32 / 255.0,
        ((n >> 8) & 255) as f32 / 255.0,
        (n & 255) as f32 / 255.0,
        1.0,
    ]
}

/// The same colour, glowing (not lit by the sun).
pub fn glow(c: Rgba) -> Rgba {
    [c[0], c[1], c[2], 0.0]
}

pub fn mix(a: Rgba, b: Rgba, t: f32) -> Rgba {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
        a[3] + (b[3] - a[3]) * t,
    ]
}

/// Placement of a piece: scale, then rotation (Euler degrees), then translation.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub at: V3,
    pub euler: V3,
    pub scale: V3,
}

impl Place {
    pub fn at(at: V3) -> Place {
        Place {
            at,
            euler: [0.0; 3],
            scale: [1.0; 3],
        }
    }
    pub fn rot(mut self, euler: V3) -> Place {
        self.euler = euler;
        self
    }
    pub fn scale(mut self, scale: V3) -> Place {
        self.scale = scale;
        self
    }
    pub fn uniform(self, s: f32) -> Place {
        self.scale([s, s, s])
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub positions: Vec<V3>,
    pub normals: Vec<V3>,
    pub colors: Vec<Rgba>,
    pub indices: Vec<u32>,
    /// Texture coordinates, for a textured part; empty otherwise.
    pub uvs: Vec<[f32; 2]>,
}

impl Mesh {
    pub fn vertex_count(&self) -> usize {
        self.positions.len()
    }

    fn push(&mut self, p: V3, n: V3, c: Rgba) -> u32 {
        self.positions.push(p);
        self.normals.push(n);
        self.colors.push(c);
        (self.positions.len() - 1) as u32
    }

    fn tri(&mut self, a: u32, b: u32, c: u32) {
        self.indices.extend([a, b, c]);
    }

    /// Adds `other`, moved by `place`.
    pub fn add(&mut self, other: &Mesh, place: Place) {
        let base = self.positions.len() as u32;
        for i in 0..other.positions.len() {
            let p = other.positions[i];
            let p = [
                p[0] * place.scale[0],
                p[1] * place.scale[1],
                p[2] * place.scale[2],
            ];
            let n = other.normals[i];
            let n = normalize([
                n[0] / place.scale[0],
                n[1] / place.scale[1],
                n[2] / place.scale[2],
            ]);
            self.positions.push(add(rotate(p, place.euler), place.at));
            self.normals.push(normalize(rotate(n, place.euler)));
            self.colors.push(other.colors[i]);
        }
        if !other.uvs.is_empty() || !self.uvs.is_empty() {
            self.uvs.resize(base as usize, [0.0; 2]);
            if other.uvs.is_empty() {
                self.uvs.resize(self.positions.len(), [0.0; 2]);
            } else {
                self.uvs.extend_from_slice(&other.uvs);
            }
        }
        self.indices.extend(other.indices.iter().map(|i| i + base));
    }

    pub fn with(mut self, other: &Mesh, place: Place) -> Mesh {
        self.add(other, place);
        self
    }

    /// Every triangle with its own vertices and face normal: the low-poly, faceted look.
    pub fn faceted(&self) -> Mesh {
        let mut out = Mesh::default();
        for t in self.indices.chunks(3) {
            let [a, b, c] = [t[0] as usize, t[1] as usize, t[2] as usize];
            let (pa, pb, pc) = (self.positions[a], self.positions[b], self.positions[c]);
            let mut n = normalize(cross(sub(pb, pa), sub(pc, pa)));
            // Keep the face looking the way its smooth normals looked.
            let smooth = add(add(self.normals[a], self.normals[b]), self.normals[c]);
            if dot(n, smooth) < 0.0 {
                n = mul(n, -1.0);
            }
            let ia = out.push(pa, n, self.colors[a]);
            let ib = out.push(pb, n, self.colors[b]);
            let ic = out.push(pc, n, self.colors[c]);
            out.tri(ia, ib, ic);
        }
        out
    }

    /// The mesh cut into `n` meshes: each triangle goes to `which(its centre)` (below
    /// `n`). Empty pieces stay empty.
    pub fn split(&self, n: usize, which: impl Fn(V3) -> usize) -> Vec<Mesh> {
        let mut out: Vec<Mesh> = (0..n).map(|_| Mesh::default()).collect();
        let mut remap: Vec<Vec<u32>> = vec![vec![u32::MAX; self.positions.len()]; n];
        for t in self.indices.chunks(3) {
            let c = t
                .iter()
                .fold([0.0; 3], |a, &i| add(a, self.positions[i as usize]));
            let k = which(mul(c, 1.0 / 3.0)).min(n - 1);
            let (m, map) = (&mut out[k], &mut remap[k]);
            for &i in t {
                let i = i as usize;
                if map[i] == u32::MAX {
                    map[i] = m.positions.len() as u32;
                    m.positions.push(self.positions[i]);
                    if let Some(v) = self.normals.get(i) {
                        m.normals.push(*v);
                    }
                    if let Some(v) = self.colors.get(i) {
                        m.colors.push(*v);
                    }
                    if let Some(v) = self.uvs.get(i) {
                        m.uvs.push(*v);
                    }
                }
                m.indices.push(map[i]);
            }
        }
        out
    }

    /// A lighter copy for far away: the points closer than `cell` metres merge into one,
    /// the triangles left flat are dropped. Trees, bushes and
    /// rocks keep their shape and colours with a fraction of the triangles.
    pub fn simplified(&self, cell: f32) -> Mesh {
        use std::collections::{HashMap, HashSet};
        type Fast = std::hash::BuildHasherDefault<Quick>;
        let key = |i: usize| {
            let p = self.positions[i];
            let q = |v: f32| ((v / cell).floor() as i64 as u64) & 0x1F_FFFF;
            (q(p[0]) << 42) | (q(p[1]) << 21) | q(p[2])
        };
        // Each cluster: the sums of its points, normals and colours, and how many.
        let mut cluster: HashMap<u64, u32, Fast> = HashMap::default();
        let mut sums: Vec<(V3, V3, [f32; 4], f32)> = Vec::new();
        let mut remap = vec![0u32; self.positions.len()];
        for (i, slot) in remap.iter_mut().enumerate() {
            let id = *cluster.entry(key(i)).or_insert_with(|| {
                sums.push(([0.0; 3], [0.0; 3], [0.0; 4], 0.0));
                sums.len() as u32 - 1
            });
            let s = &mut sums[id as usize];
            s.0 = add(s.0, self.positions[i]);
            s.1 = add(s.1, self.normals.get(i).copied().unwrap_or([0.0, 1.0, 0.0]));
            let c = self.colors.get(i).copied().unwrap_or([1.0; 4]);
            for k in 0..4 {
                s.2[k] += c[k];
            }
            s.3 += 1.0;
            *slot = id;
        }
        let mut out = Mesh::default();
        for (p, n, c, count) in &sums {
            out.positions.push(mul(*p, 1.0 / count));
            out.normals.push(normalize(*n));
            out.colors
                .push([c[0] / count, c[1] / count, c[2] / count, c[3] / count]);
        }
        let mut seen: HashSet<u128, Fast> = HashSet::default();
        for t in self.indices.chunks(3) {
            let (a, b, c) = (
                remap[t[0] as usize],
                remap[t[1] as usize],
                remap[t[2] as usize],
            );
            if a == b || b == c || a == c {
                continue;
            }
            // The same triangle once, whichever corner it starts from.
            let mut k = [a, b, c];
            let first = (0..3).min_by_key(|i| k[*i]).unwrap_or(0);
            k.rotate_left(first);
            let packed = (u128::from(k[0]) << 64) | (u128::from(k[1]) << 32) | u128::from(k[2]);
            if seen.insert(packed) {
                out.indices.extend([a, b, c]);
            }
        }
        out
    }

    /// Smooth normals again after the shape changed: each vertex takes the average of the
    /// faces around it, turned the way its old normal looked.
    pub fn smooth_normals(&mut self) {
        let mut sum = vec![[0.0f32; 3]; self.positions.len()];
        for t in self.indices.chunks(3) {
            let [a, b, c] = [t[0] as usize, t[1] as usize, t[2] as usize];
            let (pa, pb, pc) = (self.positions[a], self.positions[b], self.positions[c]);
            let n = cross(sub(pb, pa), sub(pc, pa));
            for i in [a, b, c] {
                sum[i] = add(sum[i], n);
            }
        }
        for (i, n) in sum.into_iter().enumerate() {
            if dot(n, n) > 1e-12 {
                let mut n = normalize(n);
                if dot(n, self.normals[i]) < 0.0 {
                    n = mul(n, -1.0);
                }
                self.normals[i] = n;
            }
        }
    }

    /// Changes every colour.
    pub fn paint(mut self, f: impl Fn(V3, Rgba) -> Rgba) -> Mesh {
        for i in 0..self.positions.len() {
            self.colors[i] = f(self.positions[i], self.colors[i]);
        }
        self
    }

    /// An ellipsoid centred on the origin.
    pub fn ellipsoid(radii: V3, color: Rgba, segments: u32) -> Mesh {
        let rings = (segments / 2).max(3);
        let mut m = Mesh::default();
        for r in 0..=rings {
            let v = r as f32 / rings as f32;
            let theta = v * std::f32::consts::PI;
            for s in 0..=segments {
                let u = s as f32 / segments as f32;
                let phi = u * std::f32::consts::TAU;
                let unit = [
                    theta.sin() * phi.cos(),
                    -theta.cos(),
                    theta.sin() * phi.sin(),
                ];
                let p = [unit[0] * radii[0], unit[1] * radii[1], unit[2] * radii[2]];
                let n = normalize([unit[0] / radii[0], unit[1] / radii[1], unit[2] / radii[2]]);
                m.push(p, n, color);
            }
        }
        let row = segments + 1;
        for r in 0..rings {
            for s in 0..segments {
                let a = r * row + s;
                let b = a + row;
                // Outward: cross(b - a, c - a) points away from the centre.
                m.tri(a, b, a + 1);
                m.tri(a + 1, b, b + 1);
            }
        }
        m.orient()
    }

    pub fn sphere(radius: f32, color: Rgba, segments: u32) -> Mesh {
        Mesh::ellipsoid([radius; 3], color, segments)
    }

    /// A cone on the XZ plane, pointing up `height`.
    pub fn cone(radius: f32, height: f32, color: Rgba, tip: Rgba, segments: u32) -> Mesh {
        Mesh::frustum(radius, 0.0, height, color, tip, segments)
    }

    /// A cylinder, wider at the bottom when `top < bottom`.
    pub fn frustum(
        bottom: f32,
        top: f32,
        height: f32,
        color: Rgba,
        top_color: Rgba,
        segments: u32,
    ) -> Mesh {
        let mut m = Mesh::default();
        let slope = (bottom - top) / height.max(1e-4);
        for s in 0..=segments {
            let phi = s as f32 / segments as f32 * std::f32::consts::TAU;
            let (sin, cos) = phi.sin_cos();
            let n = normalize([cos, slope, sin]);
            m.push([cos * bottom, 0.0, sin * bottom], n, color);
            m.push(
                [cos * top.max(0.0), height, sin * top.max(0.0)],
                n,
                top_color,
            );
        }
        for s in 0..segments {
            let a = s * 2;
            m.tri(a, a + 1, a + 2);
            m.tri(a + 2, a + 1, a + 3);
        }
        // The bottom.
        let centre = m.push([0.0, 0.0, 0.0], [0.0, -1.0, 0.0], color);
        for s in 0..segments {
            let phi0 = s as f32 / segments as f32 * std::f32::consts::TAU;
            let phi1 = (s + 1) as f32 / segments as f32 * std::f32::consts::TAU;
            let a = m.push(
                [phi0.cos() * bottom, 0.0, phi0.sin() * bottom],
                [0.0, -1.0, 0.0],
                color,
            );
            let b = m.push(
                [phi1.cos() * bottom, 0.0, phi1.sin() * bottom],
                [0.0, -1.0, 0.0],
                color,
            );
            m.tri(centre, a, b);
        }
        m.orient()
    }

    /// A flat disc facing up.
    pub fn disc(radius: f32, color: Rgba, segments: u32) -> Mesh {
        let mut m = Mesh::default();
        let centre = m.push([0.0; 3], [0.0, 1.0, 0.0], color);
        for s in 0..=segments {
            let phi = s as f32 / segments as f32 * std::f32::consts::TAU;
            m.push(
                [phi.cos() * radius, 0.0, phi.sin() * radius],
                [0.0, 1.0, 0.0],
                color,
            );
        }
        for s in 0..segments {
            m.tri(centre, s + 1, s + 2);
        }
        m.orient()
    }

    /// Half a ring standing up (the XY plane), from `inner` to `outer`, seen from both
    /// sides: a band of a rainbow.
    pub fn arc(inner: f32, outer: f32, color: Rgba, segments: u32) -> Mesh {
        let mut m = Mesh::default();
        for side in [-1.0f32, 1.0] {
            let first = m.positions.len() as u32;
            for s in 0..=segments {
                let a = s as f32 / segments as f32 * std::f32::consts::PI;
                let (c, sn) = (a.cos(), a.sin());
                let n = [0.0, 0.0, side];
                m.push([c * inner, sn * inner, 0.0], n, color);
                m.push([c * outer, sn * outer, 0.0], n, color);
            }
            for s in 0..segments {
                let i = first + s * 2;
                m.tri(i, i + 1, i + 2);
                m.tri(i + 1, i + 3, i + 2);
            }
        }
        m.orient()
    }

    /// A flat plate facing −Z and +Z, cut along `outline` (every point of it in sight of its
    /// middle: a star, a wheel, a heart…), `depth` thick, its rim of another colour.
    pub fn plate(outline: &[[f32; 2]], depth: f32, color: Rgba, rim: Rgba) -> Mesh {
        let mut m = Mesh::default();
        let n = outline.len();
        let k = 1.0 / n.max(1) as f32;
        let heart = outline
            .iter()
            .fold([0.0f32; 2], |s, p| [s[0] + p[0] * k, s[1] + p[1] * k]);
        for side in [-1.0f32, 1.0] {
            let z = side * depth * 0.5;
            let normal = [0.0, 0.0, side];
            let centre = m.push([heart[0], heart[1], z], normal, color);
            for p in outline {
                m.push([p[0], p[1], z], normal, color);
            }
            for i in 0..n as u32 {
                m.tri(centre, centre + 1 + i, centre + 1 + (i + 1) % n as u32);
            }
        }
        for i in 0..n {
            let (p, q) = (outline[i], outline[(i + 1) % n]);
            let normal = normalize([q[1] - p[1], p[0] - q[0], 0.0]);
            let out = normal[0] * (p[0] - heart[0]) + normal[1] * (p[1] - heart[1]);
            let normal = mul(normal, if out < 0.0 { -1.0 } else { 1.0 });
            let a = m.push([p[0], p[1], -depth * 0.5], normal, rim);
            m.push([p[0], p[1], depth * 0.5], normal, rim);
            m.push([q[0], q[1], -depth * 0.5], normal, rim);
            m.push([q[0], q[1], depth * 0.5], normal, rim);
            m.tri(a, a + 1, a + 2);
            m.tri(a + 2, a + 1, a + 3);
        }
        m.orient()
    }

    /// A thin skin seen from both sides (a bat's wing, a fin): a fan from `points[0]`
    /// through the others, in order.
    pub fn skin(points: &[V3], color: Rgba) -> Mesh {
        let mut m = Mesh::default();
        if points.len() < 3 {
            return m;
        }
        let n = normalize(cross(
            sub(points[1], points[0]),
            sub(points[points.len() - 1], points[0]),
        ));
        for side in [1.0f32, -1.0] {
            let first = m.positions.len() as u32;
            for p in points {
                m.push(*p, mul(n, side), color);
            }
            for k in 1..points.len() as u32 - 1 {
                m.tri(first, first + k, first + k + 1);
            }
        }
        m.orient()
    }

    /// A tube following `path`, `radius(t)` along it (t from 0 to 1).
    pub fn tube(
        path: &[V3],
        radius: impl Fn(f32) -> f32,
        color: impl Fn(f32) -> Rgba,
        sides: u32,
    ) -> Mesh {
        let mut m = Mesh::default();
        if path.len() < 2 {
            return m;
        }
        let mut normal = {
            let t = normalize(sub(path[1], path[0]));
            let helper = if t[1].abs() < 0.9 {
                [0.0, 1.0, 0.0]
            } else {
                [1.0, 0.0, 0.0]
            };
            normalize(cross(t, helper))
        };
        let n = path.len();
        for (i, p) in path.iter().enumerate() {
            let tangent = normalize(if i + 1 < n {
                sub(path[i + 1], *p)
            } else {
                sub(*p, path[i - 1])
            });
            // Parallel transport: the ring does not twist.
            normal = normalize(sub(normal, mul(tangent, dot(normal, tangent))));
            let binormal = cross(tangent, normal);
            let t = i as f32 / (n - 1) as f32;
            let r = radius(t);
            for s in 0..=sides {
                let phi = s as f32 / sides as f32 * std::f32::consts::TAU;
                let dir = add(mul(normal, phi.cos()), mul(binormal, phi.sin()));
                m.push(add(*p, mul(dir, r)), dir, color(t));
            }
        }
        let row = sides + 1;
        for i in 0..(n as u32 - 1) {
            for s in 0..sides {
                let a = i * row + s;
                let b = a + row;
                m.tri(a, b, a + 1);
                m.tri(a + 1, b, b + 1);
            }
        }
        m.orient()
    }

    /// Flips every triangle whose face points against its vertex normals, so that the
    /// winding rule holds whatever the builder did.
    fn orient(mut self) -> Mesh {
        for t in self.indices.chunks_mut(3) {
            let [a, b, c] = [t[0] as usize, t[1] as usize, t[2] as usize];
            let face = cross(
                sub(self.positions[b], self.positions[a]),
                sub(self.positions[c], self.positions[a]),
            );
            let smooth = add(add(self.normals[a], self.normals[b]), self.normals[c]);
            if dot(face, smooth) < 0.0 {
                t.swap(1, 2);
            }
        }
        self
    }

    /// The highest point of the mesh.
    pub fn top(&self) -> f32 {
        self.positions.iter().map(|p| p[1]).fold(f32::MIN, f32::max)
    }
}

/// A koru: a spiral that unwinds, then a stem, in the XY plane (centre at the origin).
pub fn koru_path(size: f32, turns: f32, steps: usize) -> Vec<V3> {
    let total = turns * std::f32::consts::TAU;
    let start = 0.9;
    let mut path: Vec<V3> = (0..=steps)
        .map(|i| {
            let t = start + (total - start) * i as f32 / steps as f32;
            let r = size * (t / total).powf(1.15);
            [r * t.cos(), r * t.sin(), 0.0]
        })
        .collect();
    let last = *path.last().expect("steps > 0");
    for i in 1..=steps / 3 {
        let t = i as f32 / (steps / 3) as f32;
        path.push([last[0] + size * 0.25 * t, last[1] - size * 1.6 * t, 0.0]);
    }
    path.reverse();
    path
}

/// A quick hash for the keys of [`Mesh::simplified`] (numbers made here, never chosen by
/// anyone: no need for a hash that resists attacks).
#[derive(Default)]
struct Quick(u64);

impl std::hash::Hasher for Quick {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 = (self.0.rotate_left(5) ^ u64::from(*b)).wrapping_mul(0x517c_c1b7_2722_0a95);
        }
    }
    fn write_u64(&mut self, n: u64) {
        self.0 = (self.0.rotate_left(5) ^ n).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
    fn write_u128(&mut self, n: u128) {
        self.write_u64(n as u64);
        self.write_u64((n >> 64) as u64);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn far_away_a_lighter_copy_keeps_the_shape_and_the_colour() {
        let mut m = Mesh::default();
        for k in 0..6 {
            m.add(
                &Mesh::sphere(1.0, hex("#3fa86a"), 32),
                Place::at([k as f32 * 3.0, 1.0, 0.0]),
            );
        }
        let light = m.simplified(0.45);
        assert!(
            light.indices.len() * 3 < m.indices.len(),
            "{} of {}",
            light.indices.len(),
            m.indices.len()
        );
        assert!(light.positions.len() * 3 < m.positions.len());
        // The same size and the same green.
        let span = |m: &Mesh| {
            m.positions
                .iter()
                .fold((f32::MAX, f32::MIN), |(lo, hi), p| {
                    (lo.min(p[0]), hi.max(p[0]))
                })
        };
        let (a, b) = (span(&m), span(&light));
        assert!((a.0 - b.0).abs() < 0.5 && (a.1 - b.1).abs() < 0.5);
        assert!(
            light
                .colors
                .iter()
                .all(|c| (c[1] - hex("#3fa86a")[1]).abs() < 1e-3)
        );
        assert!(
            light
                .normals
                .iter()
                .all(|n| (length(*n) - 1.0).abs() < 1e-3)
        );
        // Cut in two halves, nothing is lost.
        let halves = m.split(2, |p| usize::from(p[0] > 7.0));
        assert_eq!(
            halves.iter().map(|h| h.indices.len()).sum::<usize>(),
            m.indices.len()
        );
        assert!(halves.iter().all(|h| !h.indices.is_empty()));
        assert!(
            halves
                .iter()
                .all(|h| h.indices.iter().all(|&i| (i as usize) < h.positions.len()))
        );
    }

    fn outward(m: &Mesh, centre: V3) -> bool {
        m.indices.chunks(3).all(|t| {
            let [a, b, c] = [t[0] as usize, t[1] as usize, t[2] as usize];
            let face = cross(
                sub(m.positions[b], m.positions[a]),
                sub(m.positions[c], m.positions[a]),
            );
            let mid = mul(
                add(add(m.positions[a], m.positions[b]), m.positions[c]),
                1.0 / 3.0,
            );
            length(face) < 1e-7 || dot(face, sub(mid, centre)) >= -1e-6
        })
    }

    #[test]
    fn shapes_face_outward() {
        let white = hex("#ffffff");
        assert!(outward(
            &Mesh::ellipsoid([1.0, 0.5, 0.8], white, 12),
            [0.0; 3]
        ));
        assert!(outward(
            &Mesh::cone(1.0, 2.0, white, white, 8),
            [0.0, 0.5, 0.0]
        ));
        assert!(outward(&Mesh::sphere(1.0, white, 10).faceted(), [0.0; 3]));
    }

    #[test]
    fn rotation_turns_z_then_x_then_y() {
        let close = |a: V3, b: V3| length(sub(a, b)) < 1e-5;
        // (0, 90, 0) turns forward to the right; (90, 0, 0) turns it down.
        assert!(close(
            rotate([0.0, 0.0, 1.0], [0.0, 90.0, 0.0]),
            [1.0, 0.0, 0.0]
        ));
        assert!(close(
            rotate([0.0, 0.0, 1.0], [90.0, 0.0, 0.0]),
            [0.0, -1.0, 0.0]
        ));
        assert!(close(
            rotate([1.0, 0.0, 0.0], [0.0, 0.0, 90.0]),
            [0.0, 1.0, 0.0]
        ));
    }
}
