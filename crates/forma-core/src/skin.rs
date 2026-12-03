//! Skeletal rigs: glTF node hierarchy, skins and animation clips, with CPU pose evaluation by
//! linear-blend skinning.
//!
//! A skinned [`PolyMesh`] carries a [`Skin`]: per-vertex joint indices and weights plus a shared
//! [`Rig`]. The joint matrix for joint `j` at a pose is
//! `skin.root * global(node_j) * inverse_bind_j * skin.bind_fix`, where `global` is the node's
//! transform in the source file's space. `root` maps that space into forma's world and `bind_fix`
//! maps forma's stored vertices back into the bind space, so rigid edits of the mesh (move, scale,
//! rotate, the Y-up to Z-up conversion) only update these two matrices.

use crate::math::Vec3;
use crate::mesh::PolyMesh;
use serde_json::Value;
use std::sync::Arc;

/// Row-major affine matrix acting on column vectors.
pub type Mat4 = [[f64; 4]; 4];

pub const IDENTITY: Mat4 = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];

pub fn mat_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut r = [[0.0; 4]; 4];
    for (i, row) in r.iter_mut().enumerate() {
        for (j, cell) in row.iter_mut().enumerate() {
            *cell = (0..4).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    r
}

pub fn mat_point(m: &Mat4, p: Vec3) -> Vec3 {
    Vec3::new(
        m[0][0] * p.x + m[0][1] * p.y + m[0][2] * p.z + m[0][3],
        m[1][0] * p.x + m[1][1] * p.y + m[1][2] * p.z + m[1][3],
        m[2][0] * p.x + m[2][1] * p.y + m[2][2] * p.z + m[2][3],
    )
}

/// Inverse of an affine matrix (`None` when singular).
pub fn mat_inverse(m: &Mat4) -> Option<Mat4> {
    let a = |r: usize, c: usize| m[r][c];
    let c00 = a(1, 1) * a(2, 2) - a(1, 2) * a(2, 1);
    let c01 = a(1, 2) * a(2, 0) - a(1, 0) * a(2, 2);
    let c02 = a(1, 0) * a(2, 1) - a(1, 1) * a(2, 0);
    let det = a(0, 0) * c00 + a(0, 1) * c01 + a(0, 2) * c02;
    if det.abs() < 1e-300 || !det.is_finite() {
        return None;
    }
    let inv = 1.0 / det;
    let r = [
        [c00 * inv, (a(0, 2) * a(2, 1) - a(0, 1) * a(2, 2)) * inv, (a(0, 1) * a(1, 2) - a(0, 2) * a(1, 1)) * inv],
        [c01 * inv, (a(0, 0) * a(2, 2) - a(0, 2) * a(2, 0)) * inv, (a(0, 2) * a(1, 0) - a(0, 0) * a(1, 2)) * inv],
        [c02 * inv, (a(0, 1) * a(2, 0) - a(0, 0) * a(2, 1)) * inv, (a(0, 0) * a(1, 1) - a(0, 1) * a(1, 0)) * inv],
    ];
    let t = [a(0, 3), a(1, 3), a(2, 3)];
    let mut out = IDENTITY;
    for i in 0..3 {
        out[i][..3].copy_from_slice(&r[i]);
        out[i][3] = -(r[i][0] * t[0] + r[i][1] * t[1] + r[i][2] * t[2]);
    }
    Some(out)
}

/// The affine matrix of a point map (sampled on the origin and the unit axes).
pub fn affine_of(f: impl Fn(Vec3) -> Vec3) -> Mat4 {
    let o = f(Vec3::ZERO);
    let cols = [f(Vec3::new(1.0, 0.0, 0.0)) - o, f(Vec3::new(0.0, 1.0, 0.0)) - o, f(Vec3::new(0.0, 0.0, 1.0)) - o];
    let mut m = IDENTITY;
    for (c, v) in cols.iter().enumerate() {
        m[0][c] = v.x;
        m[1][c] = v.y;
        m[2][c] = v.z;
    }
    m[0][3] = o.x;
    m[1][3] = o.y;
    m[2][3] = o.z;
    m
}

/// glTF is Y-up; forma is Z-up: (x, y, z) -> (x, -z, y).
pub const YUP_TO_ZUP: Mat4 = [[1.0, 0.0, 0.0, 0.0], [0.0, 0.0, -1.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
/// forma Z-up to glTF Y-up: (x, y, z) -> (x, z, -y).
pub const ZUP_TO_YUP: Mat4 = [[1.0, 0.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, -1.0, 0.0, 0.0], [0.0, 0.0, 0.0, 1.0]];

/// Column-major glTF matrix to [`Mat4`].
pub fn mat_from_gltf(c: &[f64]) -> Mat4 {
    let mut m = IDENTITY;
    for col in 0..4 {
        for row in 0..4 {
            m[row][col] = c[col * 4 + row];
        }
    }
    m
}

/// [`Mat4`] to column-major glTF order.
pub fn mat_to_gltf(m: &Mat4) -> [f64; 16] {
    let mut c = [0.0; 16];
    for col in 0..4 {
        for row in 0..4 {
            c[col * 4 + row] = m[row][col];
        }
    }
    c
}

fn quat_normalize(q: [f64; 4]) -> [f64; 4] {
    let l = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if l > 1e-12 && l.is_finite() { [q[0] / l, q[1] / l, q[2] / l, q[3] / l] } else { [0.0, 0.0, 0.0, 1.0] }
}

/// Translation * rotation (x, y, z, w) * scale.
pub fn trs(t: [f64; 3], q: [f64; 4], s: [f64; 3]) -> Mat4 {
    let [x, y, z, w] = quat_normalize(q);
    let r = [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - z * w), 2.0 * (x * z + y * w)],
        [2.0 * (x * y + z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - x * w)],
        [2.0 * (x * z - y * w), 2.0 * (y * z + x * w), 1.0 - 2.0 * (x * x + y * y)],
    ];
    let mut m = IDENTITY;
    for i in 0..3 {
        for j in 0..3 {
            m[i][j] = r[i][j] * s[j];
        }
        m[i][3] = t[i];
    }
    m
}

/// Split an affine matrix (no shear) into translation, rotation and scale.
fn decompose(m: &Mat4) -> ([f64; 3], [f64; 4], [f64; 3]) {
    let t = [m[0][3], m[1][3], m[2][3]];
    let col = |c: usize| Vec3::new(m[0][c], m[1][c], m[2][c]);
    let mut s = [col(0).len(), col(1).len(), col(2).len()];
    let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1]) - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
    if det < 0.0 {
        s[0] = -s[0];
    }
    let r = |i: usize, j: usize| if s[j].abs() > 1e-12 { m[i][j] / s[j] } else if i == j { 1.0 } else { 0.0 };
    let tr = r(0, 0) + r(1, 1) + r(2, 2);
    let q = if tr > 0.0 {
        let k = 0.5 / (tr + 1.0).sqrt();
        [(r(2, 1) - r(1, 2)) * k, (r(0, 2) - r(2, 0)) * k, (r(1, 0) - r(0, 1)) * k, 0.25 / k]
    } else if r(0, 0) > r(1, 1) && r(0, 0) > r(2, 2) {
        let k = 2.0 * (1.0 + r(0, 0) - r(1, 1) - r(2, 2)).sqrt();
        [0.25 * k, (r(0, 1) + r(1, 0)) / k, (r(0, 2) + r(2, 0)) / k, (r(2, 1) - r(1, 2)) / k]
    } else if r(1, 1) > r(2, 2) {
        let k = 2.0 * (1.0 + r(1, 1) - r(0, 0) - r(2, 2)).sqrt();
        [(r(0, 1) + r(1, 0)) / k, 0.25 * k, (r(1, 2) + r(2, 1)) / k, (r(0, 2) - r(2, 0)) / k]
    } else {
        let k = 2.0 * (1.0 + r(2, 2) - r(0, 0) - r(1, 1)).sqrt();
        [(r(0, 2) + r(2, 0)) / k, (r(1, 2) + r(2, 1)) / k, 0.25 * k, (r(1, 0) - r(0, 1)) / k]
    };
    (t, quat_normalize(q), s)
}

#[derive(Debug, Clone)]
pub struct RigNode {
    pub name: String,
    pub parent: Option<usize>,
    pub t: [f64; 3],
    pub r: [f64; 4],
    pub s: [f64; 3],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Path {
    Translation,
    Rotation,
    Scale,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Interp {
    Linear,
    Step,
    CubicSpline,
}

/// One animated property of one node. `values` holds `comps` floats per key, or three such
/// groups per key (in-tangent, value, out-tangent) for cubic splines.
#[derive(Debug, Clone)]
pub struct Channel {
    pub node: usize,
    pub path: Path,
    pub interp: Interp,
    pub times: Vec<f32>,
    pub values: Vec<f32>,
}

#[derive(Debug, Clone)]
pub struct Clip {
    pub name: String,
    /// First key time; clip time 0 maps here.
    pub start: f64,
    pub duration: f64,
    pub channels: Vec<Channel>,
}

#[derive(Debug, Clone, Default)]
pub struct Rig {
    pub nodes: Vec<RigNode>,
    /// Joint table: node index and inverse bind matrix (in the source file's space).
    pub joints: Vec<(usize, Mat4)>,
    pub clips: Vec<Clip>,
    /// Node indices with parents before children.
    order: Vec<usize>,
}

impl Channel {
    fn comps(&self) -> usize {
        if self.path == Path::Rotation { 4 } else { 3 }
    }

    /// Value at absolute time `t` (clamped to the first/last key).
    fn sample(&self, t: f64) -> [f64; 4] {
        let n = self.times.len();
        let c = self.comps();
        let stride = if self.interp == Interp::CubicSpline { 3 * c } else { c };
        let base = if self.interp == Interp::CubicSpline { c } else { 0 };
        let val = |k: usize, off: usize| -> [f64; 4] {
            let mut v = [0.0, 0.0, 0.0, 0.0];
            for (i, slot) in v.iter_mut().enumerate().take(c) {
                *slot = self.values[k * stride + off + i] as f64;
            }
            v
        };
        let t = t as f32;
        let k1 = self.times.partition_point(|&x| x <= t);
        if k1 == 0 {
            return val(0, base);
        }
        if k1 >= n {
            return val(n - 1, base);
        }
        let k0 = k1 - 1;
        let (t0, t1) = (self.times[k0] as f64, self.times[k1] as f64);
        let dt = (t1 - t0).max(1e-9);
        let u = ((t as f64 - t0) / dt).clamp(0.0, 1.0);
        let (a, b) = (val(k0, base), val(k1, base));
        let out = match self.interp {
            Interp::Step => a,
            Interp::Linear if self.path == Path::Rotation => slerp(a, b, u),
            Interp::Linear => [0, 1, 2, 3].map(|i| a[i] + (b[i] - a[i]) * u),
            Interp::CubicSpline => {
                let (bo, ai) = (val(k0, 2 * c), val(k1, 0)); // out-tangent of k0, in-tangent of k1
                let (u2, u3) = (u * u, u * u * u);
                [0, 1, 2, 3].map(|i| {
                    (2.0 * u3 - 3.0 * u2 + 1.0) * a[i] + (u3 - 2.0 * u2 + u) * dt * bo[i] + (-2.0 * u3 + 3.0 * u2) * b[i] + (u3 - u2) * dt * ai[i]
                })
            }
        };
        if self.path == Path::Rotation { quat_normalize(out) } else { out }
    }
}

fn slerp(a: [f64; 4], b: [f64; 4], u: f64) -> [f64; 4] {
    let mut d = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    let b = if d < 0.0 {
        d = -d;
        b.map(|x| -x)
    } else {
        b
    };
    if d > 0.9995 {
        return quat_normalize([0, 1, 2, 3].map(|i| a[i] + (b[i] - a[i]) * u));
    }
    let th = d.clamp(-1.0, 1.0).acos();
    let s = th.sin();
    let (wa, wb) = (((1.0 - u) * th).sin() / s, (u * th).sin() / s);
    quat_normalize([0, 1, 2, 3].map(|i| a[i] * wa + b[i] * wb))
}

impl Rig {
    /// Index of the clip named `name` (exact, then case-insensitive substring).
    pub fn clip_index(&self, name: &str) -> Option<usize> {
        self.clips.iter().position(|c| c.name == name).or_else(|| {
            let n = name.to_lowercase();
            self.clips.iter().position(|c| c.name.to_lowercase().contains(&n))
        })
    }

    pub(crate) fn finish(&mut self) {
        let n = self.nodes.len();
        let mut depth = vec![usize::MAX; n];
        fn depth_of(i: usize, nodes: &[RigNode], depth: &mut [usize], guard: usize) -> usize {
            if depth[i] != usize::MAX {
                return depth[i];
            }
            let d = match nodes[i].parent {
                Some(p) if guard < nodes.len() => depth_of(p, nodes, depth, guard + 1) + 1,
                _ => 0,
            };
            depth[i] = d;
            d
        }
        for i in 0..n {
            depth_of(i, &self.nodes, &mut depth, 0);
        }
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by_key(|&i| depth[i]);
        self.order = order;
    }

    /// Each node's global transform (source space) for a clip at clip time `t` (rest pose if `None`).
    pub fn globals(&self, clip: Option<&Clip>, t: f64) -> Vec<Mat4> {
        let mut local: Vec<([f64; 3], [f64; 4], [f64; 3])> = self.nodes.iter().map(|n| (n.t, n.r, n.s)).collect();
        if let Some(c) = clip {
            for ch in &c.channels {
                let Some(l) = local.get_mut(ch.node) else { continue };
                let v = ch.sample(c.start + t);
                match ch.path {
                    Path::Translation => l.0 = [v[0], v[1], v[2]],
                    Path::Rotation => l.1 = v,
                    Path::Scale => l.2 = [v[0], v[1], v[2]],
                }
            }
        }
        let mut g = vec![IDENTITY; self.nodes.len()];
        for &i in &self.order {
            let m = trs(local[i].0, local[i].1, local[i].2);
            g[i] = match self.nodes[i].parent {
                Some(p) => mat_mul(&g[p], &m),
                None => m,
            };
        }
        g
    }

    /// The node whose ground motion `in_place` cancels: one named "...hips", else the top joint.
    pub fn hips(&self) -> Option<usize> {
        self.nodes.iter().position(|n| n.name.to_lowercase().ends_with("hips")).or_else(|| {
            let is_joint = |i: usize| self.joints.iter().any(|j| j.0 == i);
            self.joints.iter().map(|j| j.0).find(|&n| self.nodes[n].parent.is_none_or(|p| !is_joint(p)))
        })
    }
}

/// Per-vertex skinning data attached to a [`PolyMesh`].
#[derive(Debug, Clone)]
pub struct Skin {
    pub rig: Arc<Rig>,
    pub root: Mat4,
    pub bind_fix: Mat4,
    /// Up to four joint-table indices per vertex; unused slots are joint 0 with weight 0.
    pub joints: Vec<[u16; 4]>,
    pub weights: Vec<[f32; 4]>,
}

impl Skin {
    /// Keep skinning consistent after the mesh vertices were mapped by `m` (v' = m v).
    pub fn transform(&mut self, m: &Mat4) {
        if let Some(inv) = mat_inverse(m) {
            self.root = mat_mul(m, &self.root);
            self.bind_fix = mat_mul(&self.bind_fix, &inv);
        }
    }

    /// Joint matrices (forma world) for a clip at clip time `t`.
    pub fn joint_matrices(&self, clip: Option<&Clip>, t: f64) -> Vec<Mat4> {
        let g = self.rig.globals(clip, t);
        self.rig
            .joints
            .iter()
            .map(|(node, ibm)| {
                let gn = g.get(*node).copied().unwrap_or(IDENTITY);
                mat_mul(&mat_mul(&self.root, &gn), &mat_mul(ibm, &self.bind_fix))
            })
            .collect()
    }

    /// World position of a node (forma world) for a clip at clip time `t`.
    pub fn node_world(&self, node: usize, clip: Option<&Clip>, t: f64) -> Option<Vec3> {
        let g = self.rig.globals(clip, t);
        g.get(node).map(|m| mat_point(&mat_mul(&self.root, m), Vec3::ZERO))
    }
}

/// Merge two influence sets with weights `1 - t` and `t`, keep the strongest four, renormalise.
pub fn blend_influences(a: ([u16; 4], [f32; 4]), b: ([u16; 4], [f32; 4]), t: f32) -> ([u16; 4], [f32; 4]) {
    let mut acc: Vec<(u16, f32)> = Vec::with_capacity(8);
    for (set, k) in [(a, 1.0 - t), (b, t)] {
        for i in 0..4 {
            let w = set.1[i] * k;
            if w <= 0.0 {
                continue;
            }
            match acc.iter_mut().find(|e| e.0 == set.0[i]) {
                Some(e) => e.1 += w,
                None => acc.push((set.0[i], w)),
            }
        }
    }
    normalize_influences(acc)
}

/// Keep the strongest four influences and make the weights sum to one.
pub fn normalize_influences(mut acc: Vec<(u16, f32)>) -> ([u16; 4], [f32; 4]) {
    acc.retain(|e| e.1 > 0.0 && e.1.is_finite());
    acc.sort_by(|x, y| y.1.total_cmp(&x.1));
    acc.truncate(4);
    let sum: f32 = acc.iter().map(|e| e.1).sum();
    let (mut j, mut w) = ([0u16; 4], [0f32; 4]);
    if sum <= 0.0 {
        w[0] = 1.0;
        return (j, w);
    }
    for (i, e) in acc.iter().enumerate() {
        j[i] = e.0;
        w[i] = e.1 / sum;
    }
    (j, w)
}

/// A posed, static copy of `mesh` (no skin) for `clip` at clip time `t`. With `in_place`, the
/// hips' horizontal drift from clip time 0 is cancelled. Meshes without a valid skin are returned
/// unchanged (minus any stale skin).
pub fn posed(mesh: &PolyMesh, clip: Option<usize>, t: f64, in_place: bool) -> Result<PolyMesh, String> {
    let mut out = mesh.clone();
    out.skin = None;
    let Some(skin) = mesh.skin.as_ref().filter(|s| s.joints.len() == mesh.verts.len() && s.weights.len() == mesh.verts.len()) else {
        return Ok(out);
    };
    let clip = match clip {
        Some(i) => Some(skin.rig.clips.get(i).ok_or_else(|| format!("clip index {i} out of range"))?),
        None => None,
    };
    let jm = skin.joint_matrices(clip, t);
    for (vi, v) in out.verts.iter_mut().enumerate() {
        let (js, ws) = (skin.joints[vi], skin.weights[vi]);
        let mut p = Vec3::ZERO;
        let mut wsum = 0.0;
        for k in 0..4 {
            let w = ws[k] as f64;
            if w <= 0.0 {
                continue;
            }
            if let Some(m) = jm.get(js[k] as usize) {
                p = p + mat_point(m, *v) * w;
                wsum += w;
            }
        }
        if wsum > 0.0 {
            *v = p * (1.0 / wsum);
        }
    }
    if in_place && clip.is_some() {
        if let Some(h) = skin.rig.hips() {
            if let (Some(a), Some(b)) = (skin.node_world(h, clip, 0.0), skin.node_world(h, clip, t)) {
                out.translate(Vec3::new(a.x - b.x, a.y - b.y, 0.0));
            }
        }
    }
    Ok(out)
}

// ---- glTF reading ---------------------------------------------------------------------------

fn arr3(v: Option<&Value>, d: [f64; 3]) -> [f64; 3] {
    match v.and_then(|v| v.as_array()).filter(|a| a.len() == 3) {
        Some(a) => [0, 1, 2].map(|i| a[i].as_f64().filter(|x| x.is_finite()).unwrap_or(d[i])),
        None => d,
    }
}

/// Rest transform of a glTF node as (t, r, s).
pub(crate) fn node_trs(node: &Value) -> ([f64; 3], [f64; 4], [f64; 3]) {
    if let Some(a) = node.get("matrix").and_then(|v| v.as_array()).filter(|a| a.len() == 16) {
        let c: Vec<f64> = a.iter().map(|x| x.as_f64().unwrap_or(0.0)).collect();
        return decompose(&mat_from_gltf(&c));
    }
    let r = match node.get("rotation").and_then(|v| v.as_array()).filter(|a| a.len() == 4) {
        Some(a) => quat_normalize([0, 1, 2, 3].map(|i| a[i].as_f64().unwrap_or(if i == 3 { 1.0 } else { 0.0 }))),
        None => [0.0, 0.0, 0.0, 1.0],
    };
    (arr3(node.get("translation"), [0.0; 3]), r, arr3(node.get("scale"), [1.0; 3]))
}

/// Read a float accessor of `comps` components (float or normalized integers).
pub(crate) fn read_floats(acc: &Value, buffer_views: &[Value], bin: &[u8], comps: usize) -> Result<Vec<f32>, String> {
    let ctype = acc.get("componentType").and_then(|v| v.as_u64()).unwrap_or(5126);
    let size = match ctype {
        5126 => 4usize,
        5122 | 5123 => 2,
        5120 | 5121 => 1,
        other => return Err(format!("GLB unsupported float componentType {other}")),
    };
    let (data, stride, count) = crate::import::accessor_slice(acc, buffer_views, bin, size * comps)?;
    let mut out = Vec::with_capacity(count.saturating_mul(comps).min(bin.len()));
    for i in 0..count {
        for k in 0..comps {
            let b = &data[i * stride + k * size..];
            let v = match ctype {
                5126 => f32::from_le_bytes([b[0], b[1], b[2], b[3]]),
                5123 => u16::from_le_bytes([b[0], b[1]]) as f32 / 65535.0,
                5122 => (i16::from_le_bytes([b[0], b[1]]) as f32 / 32767.0).max(-1.0),
                5121 => b[0] as f32 / 255.0,
                _ => (b[0] as i8 as f32 / 127.0).max(-1.0),
            };
            if !v.is_finite() {
                return Err("GLB contains a non-finite animation or skin value".into());
            }
            out.push(v);
        }
    }
    Ok(out)
}

/// Read an unsigned integer `VEC4` accessor (`JOINTS_0`).
pub(crate) fn read_joints(acc: &Value, buffer_views: &[Value], bin: &[u8]) -> Result<Vec<[u16; 4]>, String> {
    let ctype = acc.get("componentType").and_then(|v| v.as_u64()).unwrap_or(5121);
    let size = match ctype {
        5121 => 1usize,
        5123 => 2,
        other => return Err(format!("GLB unsupported JOINTS componentType {other}")),
    };
    let (data, stride, count) = crate::import::accessor_slice(acc, buffer_views, bin, size * 4)?;
    Ok((0..count)
        .map(|i| {
            [0, 1, 2, 3].map(|k| {
                let b = &data[i * stride + k * size..];
                if size == 1 { b[0] as u16 } else { u16::from_le_bytes([b[0], b[1]]) }
            })
        })
        .collect())
}

/// Node hierarchy and animation clips of a glTF document (joints are added by the importer).
pub(crate) fn read_rig(gltf: &Value, accessors: &[Value], buffer_views: &[Value], bin: &[u8]) -> Result<Rig, String> {
    let empty = Vec::new();
    let nodes = gltf.get("nodes").and_then(|v| v.as_array()).unwrap_or(&empty);
    let mut rig = Rig::default();
    for (i, n) in nodes.iter().enumerate() {
        let (t, r, s) = node_trs(n);
        let name = n.get("name").and_then(|v| v.as_str()).map(str::to_string).unwrap_or_else(|| format!("node{i}"));
        rig.nodes.push(RigNode { name, parent: None, t, r, s });
    }
    for (i, n) in nodes.iter().enumerate() {
        for c in n.get("children").and_then(|v| v.as_array()).into_iter().flatten() {
            if let Some(ci) = c.as_u64().map(|x| x as usize).filter(|&ci| ci < rig.nodes.len() && ci != i) {
                if rig.nodes[ci].parent.is_none() {
                    rig.nodes[ci].parent = Some(i);
                }
            }
        }
    }
    // Break any parent cycle so pose evaluation terminates.
    for i in 0..rig.nodes.len() {
        let mut seen = 0;
        let mut cur = rig.nodes[i].parent;
        while let Some(p) = cur {
            seen += 1;
            if p == i || seen > rig.nodes.len() {
                rig.nodes[i].parent = None;
                break;
            }
            cur = rig.nodes[p].parent;
        }
    }
    for (ai, a) in gltf.get("animations").and_then(|v| v.as_array()).into_iter().flatten().enumerate() {
        let samplers = a.get("samplers").and_then(|v| v.as_array()).unwrap_or(&empty);
        let mut clip = Clip { name: a.get("name").and_then(|v| v.as_str()).map(str::to_string).unwrap_or_else(|| format!("clip{ai}")), start: 0.0, duration: 0.0, channels: Vec::new() };
        for ch in a.get("channels").and_then(|v| v.as_array()).into_iter().flatten() {
            let target = ch.get("target");
            let Some(node) = target.and_then(|t| t.get("node")).and_then(|v| v.as_u64()).map(|x| x as usize).filter(|&n| n < rig.nodes.len()) else { continue };
            let path = match target.and_then(|t| t.get("path")).and_then(|v| v.as_str()) {
                Some("translation") => Path::Translation,
                Some("rotation") => Path::Rotation,
                Some("scale") => Path::Scale,
                _ => continue, // morph weights are not supported
            };
            let Some(s) = ch.get("sampler").and_then(|v| v.as_u64()).and_then(|i| samplers.get(i as usize)) else { continue };
            let interp = match s.get("interpolation").and_then(|v| v.as_str()).unwrap_or("LINEAR") {
                "STEP" => Interp::Step,
                "CUBICSPLINE" => Interp::CubicSpline,
                _ => Interp::Linear,
            };
            let acc = |k: &str| s.get(k).and_then(|v| v.as_u64()).and_then(|i| accessors.get(i as usize));
            let (Some(ia), Some(oa)) = (acc("input"), acc("output")) else { continue };
            let times = read_floats(ia, buffer_views, bin, 1)?;
            let comps = if path == Path::Rotation { 4 } else { 3 };
            let values = read_floats(oa, buffer_views, bin, comps)?;
            let per_key = if interp == Interp::CubicSpline { 3 * comps } else { comps };
            if times.is_empty() || values.len() < times.len() * per_key || times.windows(2).any(|w| w[1] < w[0]) {
                continue;
            }
            clip.channels.push(Channel { node, path, interp, times, values });
        }
        if clip.channels.is_empty() {
            continue;
        }
        let lo = clip.channels.iter().map(|c| c.times[0] as f64).fold(f64::INFINITY, f64::min);
        let hi = clip.channels.iter().map(|c| *c.times.last().unwrap() as f64).fold(f64::NEG_INFINITY, f64::max);
        clip.start = lo;
        clip.duration = (hi - lo).max(0.0);
        rig.clips.push(clip);
    }
    rig.finish();
    Ok(rig)
}
