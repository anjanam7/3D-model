//! Spatial constraint & geometric inspection queries for LLM agents:
//! - `clearance(a, b)`: exact 3D minimum surface distance + collision/overlap detection
//! - `section_z(mesh, z)` / `section_plane(mesh, plane)`: exact 2D cross-section area, perimeter, loop count, and
//!   bounds for a horizontal, axis-aligned, or arbitrary plane; `section_loops` returns the cut outlines themselves
//! - `align_mesh` & `place_on_mesh`: relational placement eliminating manual offset arithmetic.

use crate::math::{Aabb, Vec3};
use crate::mesh::PolyMesh;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::f64::consts::PI;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClearanceReport {
    pub min_distance: f64,
    pub intersecting: bool,
    pub closest_a: [f64; 3],
    pub closest_b: [f64; 3],
    pub aabb_gap: [f64; 3],
}

impl ClearanceReport {
    pub fn summary(&self, a_name: &str, b_name: &str) -> String {
        if self.intersecting {
            format!(
                "clearance({a_name}, {b_name}): INTERSECTING (min_dist=0.0000, aabb_gap=[{:.3},{:.3},{:.3}])",
                self.aabb_gap[0], self.aabb_gap[1], self.aabb_gap[2]
            )
        } else {
            format!(
                "clearance({a_name}, {b_name}): CLEAR min_dist={:.4} closest_a=[{:.3},{:.3},{:.3}] closest_b=[{:.3},{:.3},{:.3}]",
                self.min_distance,
                self.closest_a[0], self.closest_a[1], self.closest_a[2],
                self.closest_b[0], self.closest_b[1], self.closest_b[2],
            )
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SectionReport {
    /// Plane label, e.g. `z=0.500` or `n=(1,1,0)@0.500`.
    pub plane: String,
    /// Names of the two in-plane axes the bounds are expressed in (`xy`, `xz`, `yz`, or `uv`).
    pub axes: String,
    pub area: f64,
    pub perimeter: f64,
    pub loops: usize,
    pub bbox_min: [f64; 2],
    pub bbox_max: [f64; 2],
    pub size: [f64; 2],
}

impl SectionReport {
    pub fn summary(&self, name: &str) -> String {
        format!(
            "section({name}, {}): loops={} area={:.4} perim={:.4} {}=[{:.3},{:.3}]..[{:.3},{:.3}] size=[{:.3},{:.3}]",
            self.plane,
            self.loops,
            self.area,
            self.perimeter,
            self.axes,
            self.bbox_min[0], self.bbox_min[1],
            self.bbox_max[0], self.bbox_max[1],
            self.size[0], self.size[1],
        )
    }

    /// Summarize already-computed `section_loops` output for `plane`.
    pub fn from_loops(plane: &SectionPlane, loops: &[Vec<[f64; 2]>]) -> Self {
        let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
        let (mut area2, mut perimeter) = (0.0f64, 0.0f64);
        for l in loops {
            for (k, &p) in l.iter().enumerate() {
                let q = l[(k + 1) % l.len()];
                area2 += p[0] * q[1] - q[0] * p[1];
                perimeter += (q[0] - p[0]).hypot(q[1] - p[1]);
                for a in 0..2 {
                    lo[a] = lo[a].min(p[a]);
                    hi[a] = hi[a].max(p[a]);
                }
            }
        }
        if loops.is_empty() {
            (lo, hi) = ([0.0; 2], [0.0; 2]);
        }
        Self {
            plane: plane.label.clone(),
            axes: plane.axes.to_string(),
            area: 0.5 * area2.abs(),
            perimeter,
            loops: loops.len(),
            bbox_min: lo,
            bbox_max: hi,
            size: [hi[0] - lo[0], hi[1] - lo[1]],
        }
    }
}

/// Cutting plane `n . p = d` plus a 2D drawing basis `(u, v)` for the cut outline.
/// Axis planes use the same view as the matching `forma draw` panel (z: TOP, y: FRONT, x: RIGHT);
/// arbitrary normals are viewed from the `+n` side with world `+Z` (or `+Y` when `n` is vertical) up.
#[derive(Debug, Clone)]
pub struct SectionPlane {
    pub n: Vec3,
    pub d: f64,
    pub u: Vec3,
    pub v: Vec3,
    pub label: String,
    pub axes: &'static str,
    pub view: &'static str,
}

impl SectionPlane {
    /// Plane `axis = offset` for `axis` in `x|y|z`.
    pub fn axis(axis: char, offset: f64) -> Result<Self, String> {
        let (n, u, v, axes, view) = match axis.to_ascii_lowercase() {
            'x' => (Vec3::X, Vec3::Y, Vec3::Z, "yz", "+X"),
            'y' => (Vec3::Y, Vec3::X, Vec3::Z, "xz", "-Y"),
            'z' => (Vec3::Z, Vec3::X, Vec3::Y, "xy", "+Z"),
            _ => return Err(format!("invalid section axis '{axis}' (use x, y, z)")),
        };
        let label = format!("{}={:.3}", axis.to_ascii_lowercase(), offset);
        Ok(Self { n, d: offset, u, v, label, axes, view })
    }

    /// Plane `normal . p = offset` (same convention as `bisect`; `normal` is normalized).
    pub fn from_normal(normal: [f64; 3], offset: f64) -> Result<Self, String> {
        let raw = Vec3::from_array(normal);
        if !raw.is_finite() || !offset.is_finite() || raw.len() < 1e-9 {
            return Err("section normal must be finite and non-zero, offset finite".into());
        }
        let n = raw.normalized();
        let up = if n.z.abs() < 0.999 { Vec3::Z } else { Vec3::Y };
        let v = (up - n * up.dot(n)).normalized();
        let u = v.cross(n);
        let label = format!("n=({},{},{})@{:.3}", fmt_num(raw.x), fmt_num(raw.y), fmt_num(raw.z), offset);
        Ok(Self { n, d: offset, u, v, label, axes: "uv", view: "+N" })
    }

    /// Parse `x=0.5` | `y=-1` | `z=0.2` (axis planes) or `nx,ny,nz@offset` (arbitrary plane).
    pub fn parse(spec: &str) -> Result<Self, String> {
        let bad = || format!("invalid section '{spec}' (use x|y|z=OFFSET or NX,NY,NZ@OFFSET)");
        let num = |t: &str| t.trim().parse::<f64>().map_err(|_| bad());
        let spec = spec.trim();
        if let Some((n, off)) = spec.split_once('@') {
            let c = n.trim_matches(|ch| ch == '(' || ch == ')').split(',').map(num).collect::<Result<Vec<_>, _>>()?;
            return match c[..] {
                [x, y, z] => Self::from_normal([x, y, z], num(off)?),
                _ => Err(bad()),
            };
        }
        let (axis, off) = spec.split_once('=').ok_or_else(bad)?;
        match axis.trim().chars().collect::<Vec<_>>()[..] {
            [a] => Self::axis(a, num(off)?),
            _ => Err(bad()),
        }
    }
}

fn fmt_num(v: f64) -> String {
    let s = format!("{v:.3}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

struct FastTri {
    v: [Vec3; 3],
    aabb: Aabb,
}

fn mesh_tris(m: &PolyMesh) -> Vec<FastTri> {
    let mut out = Vec::with_capacity(m.faces.len() * 2);
    for fi in 0..m.faces.len() {
        for [a, b, c] in m.triangulate_face(fi) {
            let va = m.verts[a];
            let vb = m.verts[b];
            let vc = m.verts[c];
            out.push(FastTri {
                v: [va, vb, vc],
                aabb: Aabb {
                    min: va.min(vb).min(vc),
                    max: va.max(vb).max(vc),
                },
            });
        }
    }
    out
}

#[inline]
fn aabb_dist_sq(a: &Aabb, b: &Aabb) -> f64 {
    let dx = (a.min.x - b.max.x).max(b.min.x - a.max.x).max(0.0);
    let dy = (a.min.y - b.max.y).max(b.min.y - a.max.y).max(0.0);
    let dz = (a.min.z - b.max.z).max(b.min.z - a.max.z).max(0.0);
    dx * dx + dy * dy + dz * dz
}

/// Closest point on triangle `(a, b, c)` to point `p` (Ericson, Real-Time Collision Detection).
#[inline]
fn closest_pt_on_tri(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    let ab = b - a;
    let ac = c - a;
    let ap = p - a;
    let d1 = ab.dot(ap);
    let d2 = ac.dot(ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = p - b;
    let d3 = ab.dot(bp);
    let d4 = ac.dot(bp);
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3);
        return a + ab * v;
    }
    let cp = p - c;
    let d5 = ab.dot(cp);
    let d6 = ac.dot(cp);
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = d2 / (d2 - d6);
        return a + ac * w;
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return b + (c - b) * w;
    }
    let denom = 1.0 / (va + vb + vc);
    let v = vb * denom;
    let w = vc * denom;
    a + ab * v + ac * w
}

/// Closest pair of points between segments `(p1, q1)` and `(p2, q2)`.
#[inline]
fn closest_pts_seg_seg(p1: Vec3, q1: Vec3, p2: Vec3, q2: Vec3) -> (Vec3, Vec3) {
    let d1 = q1 - p1;
    let d2 = q2 - p2;
    let r = p1 - p2;
    let a = d1.len_sq();
    let e = d2.len_sq();
    let f = d2.dot(r);
    let (s, t) = if a <= 1e-14 && e <= 1e-14 {
        (0.0, 0.0)
    } else if a <= 1e-14 {
        (0.0, (f / e).clamp(0.0, 1.0))
    } else {
        let c = d1.dot(r);
        if e <= 1e-14 {
            ((-c / a).clamp(0.0, 1.0), 0.0)
        } else {
            let b = d1.dot(d2);
            let denom = a * e - b * b;
            let mut s = if denom.abs() > 1e-14 {
                ((b * f - c * e) / denom).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let mut t = (b * s + f) / e;
            if t < 0.0 {
                t = 0.0;
                s = (-c / a).clamp(0.0, 1.0);
            } else if t > 1.0 {
                t = 1.0;
                s = ((b - c) / a).clamp(0.0, 1.0);
            }
            (s, t)
        }
    };
    (p1 + d1 * s, p2 + d2 * t)
}

/// A transverse segment can pierce the interior of a face with every vertex
/// and edge pair still a positive distance apart. Coplanar contact is already
/// covered by the vertex/face and edge/edge distance tests below.
fn piercing_point(edges: &[Vec3; 3], face: &[Vec3; 3]) -> Option<Vec3> {
    let normal = (face[1] - face[0]).cross(face[2] - face[0]);
    let heights = edges.map(|p| (p - face[0]).dot(normal));
    for i in 0..3 {
        let j = (i + 1) % 3;
        let (a, b) = (heights[i], heights[j]);
        if a == b || a.min(b) > 0.0 || a.max(b) < 0.0 {
            continue;
        }
        let p = edges[i].lerp(edges[j], a / (a - b));
        let inside = (0..3).all(|k| {
            let edge = face[(k + 1) % 3] - face[k];
            edge.cross(p - face[k]).dot(normal) >= 0.0
        });
        if inside {
            return Some(p);
        }
    }
    None
}

#[inline]
fn tri_tri_closest(t1: &[Vec3; 3], t2: &[Vec3; 3]) -> (f64, Vec3, Vec3) {
    let mut best_d2 = f64::INFINITY;
    let mut best_a = t1[0];
    let mut best_b = t2[0];

    // Vertex-to-triangle checks (6)
    for &p in t1 {
        let q = closest_pt_on_tri(p, t2[0], t2[1], t2[2]);
        let d2 = (p - q).len_sq();
        if d2 < best_d2 {
            best_d2 = d2;
            best_a = p;
            best_b = q;
        }
    }
    for &q in t2 {
        let p = closest_pt_on_tri(q, t1[0], t1[1], t1[2]);
        let d2 = (p - q).len_sq();
        if d2 < best_d2 {
            best_d2 = d2;
            best_a = p;
            best_b = q;
        }
    }
    // Edge-to-edge checks (9)
    for i in 0..3 {
        let a0 = t1[i];
        let a1 = t1[(i + 1) % 3];
        for j in 0..3 {
            let b0 = t2[j];
            let b1 = t2[(j + 1) % 3];
            let (p, q) = closest_pts_seg_seg(a0, a1, b0, b1);
            let d2 = (p - q).len_sq();
            if d2 < best_d2 {
                best_d2 = d2;
                best_a = p;
                best_b = q;
            }
        }
    }
    (best_d2, best_a, best_b)
}

fn point_inside_tris(tris: &[FastTri], p: Vec3) -> bool {
    let mut sum = 0.0;
    for t in tris {
        let a = t.v[0] - p;
        let b = t.v[1] - p;
        let c = t.v[2] - p;
        let la = a.len();
        let lb = b.len();
        let lc = c.len();
        let det = a.dot(b.cross(c));
        let denom = la * lb * lc + a.dot(b) * lc + b.dot(c) * la + c.dot(a) * lb;
        sum += 2.0 * det.atan2(denom);
    }
    (sum / (4.0 * PI)).abs() > 0.5
}

fn closest_surfaces(a: &[FastTri], b: &[FastTri], bounds_b: &Aabb) -> (f64, Vec3, Vec3) {
    let mut best = (f64::INFINITY, Vec3::ZERO, Vec3::ZERO);
    for ta in a {
        if aabb_dist_sq(&ta.aabb, bounds_b) >= best.0 {
            continue;
        }
        for tb in b {
            let lower_bound = aabb_dist_sq(&ta.aabb, &tb.aabb);
            if lower_bound >= best.0 {
                continue;
            }
            if lower_bound == 0.0 {
                if let Some(p) = piercing_point(&ta.v, &tb.v).or_else(|| piercing_point(&tb.v, &ta.v)) {
                    return (0.0, p, p);
                }
            }
            let candidate = tri_tri_closest(&ta.v, &tb.v);
            if candidate.0 < best.0 {
                best = candidate;
                if best.0 == 0.0 {
                    return best;
                }
            }
        }
    }
    best
}

/// With disjoint surfaces, containment is constant on each connected component.
/// Sample each used component once, including smaller islands after the first.
fn has_contained_component(mesh: &PolyMesh, other: &[FastTri], bounds: &Aabb) -> bool {
    use crate::invariants::{dsu_find, dsu_union};
    let mut parents: Vec<u32> = (0..mesh.verts.len() as u32).collect();
    for face in &mesh.faces {
        for pair in face.verts.windows(2) {
            dsu_union(&mut parents, pair[0] as u32, pair[1] as u32);
        }
    }
    let mut checked = vec![false; parents.len()];
    for face in &mesh.faces {
        let Some(&vertex) = face.verts.first() else { continue };
        let id = dsu_find(&mut parents, vertex as u32) as usize;
        if !std::mem::replace(&mut checked[id], true) {
            let p = mesh.verts[vertex];
            if bounds.overlaps(&Aabb { min: p, max: p }, 0.0) && point_inside_tris(other, p) {
                return true;
            }
        }
    }
    false
}

/// Minimum surface distance with contact and solid containment detection.
pub fn clearance(a: &PolyMesh, b: &PolyMesh) -> ClearanceReport {
    let bba = a.aabb();
    let bbb = b.aabb();
    let gap = [
        (bba.min.x - bbb.max.x).max(bbb.min.x - bba.max.x),
        (bba.min.y - bbb.max.y).max(bbb.min.y - bba.max.y),
        (bba.min.z - bbb.max.z).max(bbb.min.z - bba.max.z),
    ];
    let tris_a = mesh_tris(a);
    let tris_b = mesh_tris(b);
    let (d2, pa, pb) = closest_surfaces(&tris_a, &tris_b, &bbb);
    let intersecting = d2 < 1e-10 || (d2.is_finite() && bba.overlaps(&bbb, 0.0)
        && (has_contained_component(a, &tris_b, &bbb) || has_contained_component(b, &tris_a, &bba)));
    ClearanceReport {
        min_distance: if intersecting { 0.0 } else { d2.sqrt() },
        intersecting,
        closest_a: pa.to_array(),
        closest_b: pb.to_array(),
        aabb_gap: gap,
    }
}

/// Closed cut outlines of `mesh` by `plane`, in the plane's `(u, v)` coordinates.
/// Loops are oriented with the solid on the left (CCW outer boundaries, CW holes), so a
/// non-zero fill rule draws holes correctly. Chaining is topological (shared mesh edges),
/// so it is exact and independent of tolerances; collinear and duplicate points are dropped.
pub fn section_loops(mesh: &PolyMesh, plane: &SectionPlane) -> Vec<Vec<[f64; 2]>> {
    type Key = [u64; 3];
    let key = |p: Vec3| -> Key { [(p.x + 0.0).to_bits(), (p.y + 0.0).to_bits(), (p.z + 0.0).to_bits()] };
    let facing = plane.u.cross(plane.v);
    let dist: Vec<f64> = mesh.verts.iter().map(|p| p.dot(plane.n) - plane.d).collect();

    // Each triangle crossing the plane yields one segment between the two crossed edges.
    // Edges are keyed by endpoint positions (canonical order) so neighbours agree bit-for-bit.
    let mut crossing: HashMap<(Key, Key), [f64; 2]> = HashMap::new();
    let mut segs: Vec<((Key, Key), (Key, Key))> = Vec::new();
    for fi in 0..mesh.faces.len() {
        for tri in mesh.triangulate_face(fi) {
            let above = tri.map(|i| dist[i] >= 0.0);
            let cnt = above.iter().filter(|&&b| b).count();
            if cnt == 0 || cnt == 3 {
                continue;
            }
            let mut ends: Vec<(Key, Key)> = Vec::with_capacity(2);
            let mut edge_pts: Vec<Vec3> = Vec::with_capacity(2);
            for i in 0..3 {
                let j = (i + 1) % 3;
                if above[i] == above[j] {
                    continue;
                }
                let (a, b) = (tri[i], tri[j]);
                let (pa, pb) = (mesh.verts[a], mesh.verts[b]);
                let (lo, hi) = if key(pa) <= key(pb) { (a, b) } else { (b, a) };
                let t = dist[lo] / (dist[lo] - dist[hi]);
                let p = mesh.verts[lo].lerp(mesh.verts[hi], t);
                let ek = (key(mesh.verts[lo]), key(mesh.verts[hi]));
                crossing.entry(ek).or_insert([p.dot(plane.u), p.dot(plane.v)]);
                ends.push(ek);
                edge_pts.push(p);
            }
            if ends.len() != 2 {
                continue;
            }
            let normal = (mesh.verts[tri[1]] - mesh.verts[tri[0]]).cross(mesh.verts[tri[2]] - mesh.verts[tri[0]]);
            let outward = (edge_pts[1] - edge_pts[0]).cross(facing);
            segs.push(if outward.dot(normal) >= 0.0 { (ends[0], ends[1]) } else { (ends[1], ends[0]) });
        }
    }

    let mut starts: HashMap<(Key, Key), Vec<usize>> = HashMap::new();
    for (i, s) in segs.iter().enumerate() {
        starts.entry(s.0).or_default().push(i);
    }
    let mut used = vec![false; segs.len()];
    let mut loops = Vec::new();
    for first in 0..segs.len() {
        if used[first] {
            continue;
        }
        let mut pts: Vec<[f64; 2]> = Vec::new();
        let mut cur = Some(first);
        while let Some(i) = cur {
            used[i] = true;
            pts.push(crossing[&segs[i].0]);
            cur = starts.get(&segs[i].1).and_then(|c| c.iter().copied().find(|&j| !used[j]));
        }
        let pts = simplify_loop(pts);
        if pts.len() >= 3 {
            loops.push(pts);
        }
    }
    loops
}

fn simplify_loop(mut pts: Vec<[f64; 2]>) -> Vec<[f64; 2]> {
    let scale = pts.iter().fold(0.0f64, |m, p| m.max(p[0].abs()).max(p[1].abs())).max(1.0);
    let tol = 1e-9 * scale;
    pts.dedup_by(|a, b| (a[0] - b[0]).hypot(a[1] - b[1]) < tol);
    loop {
        let n = pts.len();
        if n < 3 {
            return pts;
        }
        let drop = (0..n).find(|&i| {
            let (p, c, q) = (pts[(i + n - 1) % n], pts[i], pts[(i + 1) % n]);
            let (a, b) = ((c[0] - p[0], c[1] - p[1]), (q[0] - c[0], q[1] - c[1]));
            let cross = a.0 * b.1 - a.1 * b.0;
            let dot = a.0 * b.0 + a.1 * b.1;
            dot > 0.0 && cross.abs() <= 1e-9 * a.0.hypot(a.1) * b.0.hypot(b.1)
        });
        match drop {
            Some(i) => {
                pts.remove(i);
            }
            None => return pts,
        }
    }
}

/// Exact 2D cross-section query for an arbitrary `plane`: net area, perimeter, loop count, and in-plane bounds.
pub fn section_plane(mesh: &PolyMesh, plane: &SectionPlane) -> SectionReport {
    SectionReport::from_loops(plane, &section_loops(mesh, plane))
}

/// Exact 2D horizontal cross-section query at elevation `Z = z`.
pub fn section_z(mesh: &PolyMesh, z: f64) -> SectionReport {
    let plane = SectionPlane::axis('z', z).expect("axis 'z' is valid");
    section_plane(mesh, &plane)
}

/// Align `mesh`'s `min`, `center`, or `max` coordinate along `axis` ('x'|'y'|'z') to `target`.
pub fn align_mesh(mesh: &mut PolyMesh, axis: char, mode: &str, target: f64) -> Result<(), String> {
    let bb = mesh.aabb();
    if !bb.is_valid() {
        return Ok(());
    }
    let (mn, mx) = match axis.to_ascii_lowercase() {
        'x' => (bb.min.x, bb.max.x),
        'y' => (bb.min.y, bb.max.y),
        'z' => (bb.min.z, bb.max.z),
        _ => return Err(format!("invalid align axis '{axis}' (use x, y, z)")),
    };
    let cur = match mode.to_lowercase().as_str() {
        "min" | "bottom" | "left" | "front" | "lo" => mn,
        "max" | "top" | "right" | "back" | "hi" => mx,
        "center" | "mid" | "middle" => 0.5 * (mn + mx),
        _ => return Err(format!("invalid align mode '{mode}' (use min, center, max)")),
    };
    let delta = target - cur;
    match axis.to_ascii_lowercase() {
        'x' => mesh.translate(Vec3::new(delta, 0.0, 0.0)),
        'y' => mesh.translate(Vec3::new(0.0, delta, 0.0)),
        _ => mesh.translate(Vec3::new(0.0, 0.0, delta)),
    }
    Ok(())
}

/// Place `mesh` directly on top of `base` (`mesh.min.z = base.max.z + gap`).
pub fn place_on_mesh(mesh: &mut PolyMesh, base: &PolyMesh, gap: f64) {
    let bb_base = base.aabb();
    let bb_m = mesh.aabb();
    if bb_base.is_valid() && bb_m.is_valid() {
        mesh.translate(Vec3::new(0.0, 0.0, (bb_base.max.z + gap) - bb_m.min.z));
    }
}
