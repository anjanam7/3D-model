//! Shell overlap detection: finds shells of one part that interpenetrate, touch or coincide.
//!
//! A closed, manifold shell passes the topological checks (`WT=ok NM=0`) on its own, so a part made of
//! several shells (for example the copies of a `pattern_linear` that were concatenated instead of
//! unioned) can pass them even when the shells cut through each other. Such a part is not a valid solid:
//! its volume double-counts the overlap, and a boolean kernel or slicer downstream rejects it.
//!
//! A shell is a group of faces joined through shared edges, the same grouping as
//! `MeshInvariants::components`. Faces that meet a different shell only at a shared vertex (a pinch
//! point) therefore count as touching it.
//!
//! Disjoint shells and a cavity (an inner shell wholly inside an outer one) are legal and are not reported.
//! A solid that sits wholly inside another one of the same orientation, with no surfaces in contact, is
//! not detected: that needs a point-in-solid test, not a surface test.

use crate::invariants::dsu_find;
use crate::math::{Aabb, Vec3};
use crate::mesh::PolyMesh;

/// Gap, relative to the part's bounding-box diagonal, at or below which two surfaces count as touching.
const REL_EPS: f64 = 1e-9;

/// A pair of faces, on two different shells of one part, whose surfaces meet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShellOverlap {
    pub face_a: usize,
    pub face_b: usize,
}

#[derive(Clone, Copy)]
struct Tri {
    v: [Vec3; 3],
    face: usize,
    lo: Vec3,
    hi: Vec3,
}

impl Tri {
    fn new(v: [Vec3; 3], face: usize) -> Self {
        Self {
            v,
            face,
            lo: v[0].min(v[1]).min(v[2]),
            hi: v[0].max(v[1]).max(v[2]),
        }
    }

    fn overlaps_box(&self, b: &Aabb, eps: f64) -> bool {
        self.lo.x <= b.max.x + eps
            && self.hi.x >= b.min.x - eps
            && self.lo.y <= b.max.y + eps
            && self.hi.y >= b.min.y - eps
            && self.lo.z <= b.max.z + eps
            && self.hi.z >= b.min.z - eps
    }
}

struct Shell {
    tris: Vec<Tri>,
    bb: Aabb,
}

/// Split the faces into shells (groups of faces joined through shared edges) and triangulate them.
fn collect_shells(mesh: &PolyMesh, scale: f64) -> Vec<Shell> {
    let mut edges: Vec<(u64, u32)> = Vec::with_capacity(mesh.faces.len() * 4);
    for (fi, f) in mesh.faces.iter().enumerate() {
        let n = f.verts.len();
        for i in 0..n {
            let (a, b) = (f.verts[i], f.verts[(i + 1) % n]);
            if a != b {
                let (lo, hi) = if a < b { (a, b) } else { (b, a) };
                edges.push((((lo as u64) << 32) | hi as u64, fi as u32));
            }
        }
    }
    edges.sort_unstable_by_key(|e| e.0);
    let mut parent: Vec<u32> = (0..mesh.faces.len() as u32).collect();
    for pair in edges.windows(2) {
        if pair[0].0 == pair[1].0 {
            let ra = dsu_find(&mut parent, pair[0].1);
            let rb = dsu_find(&mut parent, pair[1].1);
            if ra != rb {
                parent[rb as usize] = ra;
            }
        }
    }

    let min_normal = 1e-12 * scale * scale;
    let mut shell_of_root = vec![usize::MAX; mesh.faces.len()];
    let mut shells: Vec<Shell> = Vec::new();
    for fi in 0..mesh.faces.len() {
        let root = dsu_find(&mut parent, fi as u32) as usize;
        if shell_of_root[root] == usize::MAX {
            shell_of_root[root] = shells.len();
            shells.push(Shell { tris: Vec::new(), bb: Aabb::empty() });
        }
        let shell = &mut shells[shell_of_root[root]];
        for [a, b, c] in mesh.triangulate_face(fi) {
            let v = [mesh.verts[a], mesh.verts[b], mesh.verts[c]];
            for p in v {
                shell.bb.include(p);
            }
            // A zero-area triangle has no surface of its own: its neighbours cover the same place.
            if (v[1] - v[0]).cross(v[2] - v[0]).len() > min_normal {
                shell.tris.push(Tri::new(v, fi));
            }
        }
    }
    shells.retain(|s| !s.tris.is_empty());
    shells
}

/// Report the first pair of faces from two different shells of `mesh` that intersect, touch or coincide
/// (within `1e-9` of the bounding-box diagonal). `None` when every shell stands clear of the others.
///
/// Meshes with a single shell return at once. Shells whose bounding boxes do not meet are never compared
/// face by face, so well-separated copies cost one sort.
pub fn find_shell_overlap(mesh: &PolyMesh) -> Option<ShellOverlap> {
    if mesh.faces.len() < 2 {
        return None;
    }
    let bb = mesh.aabb();
    if !bb.is_valid() {
        return None;
    }
    let scale = bb.size().len();
    if scale <= 0.0 || !scale.is_finite() {
        return None;
    }
    let eps = REL_EPS * scale;
    let shells = collect_shells(mesh, scale);
    if shells.len() < 2 {
        return None;
    }

    // Sweep the shells' bounding boxes along x; only boxes that meet on all three axes are compared.
    let mut order: Vec<usize> = (0..shells.len()).collect();
    order.sort_unstable_by(|&a, &b| shells[a].bb.min.x.total_cmp(&shells[b].bb.min.x));
    for (pos, &i) in order.iter().enumerate() {
        for &j in &order[pos + 1..] {
            if shells[j].bb.min.x > shells[i].bb.max.x + eps {
                break;
            }
            if !shells[i].bb.overlaps(&shells[j].bb, eps) {
                continue;
            }
            if let Some(hit) = shells_meet(&shells[i], &shells[j], eps) {
                return Some(hit);
            }
        }
    }
    None
}

/// Compare two shells whose bounding boxes meet: restrict to the faces in the shared region, then sweep.
fn shells_meet(a: &Shell, b: &Shell, eps: f64) -> Option<ShellOverlap> {
    let region = Aabb {
        min: a.bb.min.max(b.bb.min),
        max: a.bb.max.min(b.bb.max),
    };
    let fa: Vec<&Tri> = a.tris.iter().filter(|t| t.overlaps_box(&region, eps)).collect();
    let fb: Vec<&Tri> = b.tris.iter().filter(|t| t.overlaps_box(&region, eps)).collect();
    if fa.is_empty() || fb.is_empty() {
        return None;
    }

    // (side, triangle) events in order of their lower x edge; a triangle is compared with every
    // still-open triangle of the other shell that overlaps it on y and z.
    let mut events: Vec<(bool, &Tri)> = fa.iter().map(|t| (true, *t)).chain(fb.iter().map(|t| (false, *t))).collect();
    events.sort_unstable_by(|x, y| x.1.lo.x.total_cmp(&y.1.lo.x));
    let mut open_a: Vec<&Tri> = Vec::new();
    let mut open_b: Vec<&Tri> = Vec::new();
    for (is_a, cur) in events {
        let (others, own) = if is_a { (&mut open_b, &mut open_a) } else { (&mut open_a, &mut open_b) };
        others.retain(|t| t.hi.x >= cur.lo.x - eps);
        for t in others.iter() {
            if t.lo.y <= cur.hi.y + eps
                && t.hi.y >= cur.lo.y - eps
                && t.lo.z <= cur.hi.z + eps
                && t.hi.z >= cur.lo.z - eps
                && triangles_meet(&cur.v, &t.v, eps)
            {
                let (ta, tb) = if is_a { (cur, *t) } else { (*t, cur) };
                return Some(ShellOverlap { face_a: ta.face, face_b: tb.face });
            }
        }
        own.push(cur);
    }
    None
}

/// Separating-axis test for two triangles. `true` when they intersect, touch or lie within `eps` of
/// each other. Sound for any axis: a gap along one direction proves the triangles are apart.
fn triangles_meet(a: &[Vec3; 3], b: &[Vec3; 3], eps: f64) -> bool {
    let ea = [a[1] - a[0], a[2] - a[1], a[0] - a[2]];
    let eb = [b[1] - b[0], b[2] - b[1], b[0] - b[2]];
    let na = ea[0].cross(ea[1]);
    let nb = eb[0].cross(eb[1]);

    // Face normals: the only axes that separate parallel planes.
    if separated(na, 0.0, a, b, eps) || separated(nb, 0.0, a, b, eps) {
        return false;
    }
    // In-plane edge normals: the axes that separate coplanar triangles.
    for e in &ea {
        if separated(na.cross(*e), 0.0, a, b, eps) {
            return false;
        }
    }
    for e in &eb {
        if separated(nb.cross(*e), 0.0, a, b, eps) {
            return false;
        }
    }
    // Edge-edge axes: the remaining axes for triangles in general position. Parallel edges give a
    // useless axis, which is skipped.
    for e in &ea {
        for f in &eb {
            if separated(e.cross(*f), 1e-9 * e.len() * f.len(), a, b, eps) {
                return false;
            }
        }
    }
    true
}

/// `true` when the projections of `a` and `b` on `axis` are more than `eps` apart.
/// `axis` need not be unit length; an axis shorter than `min_len` (or zero) never separates.
fn separated(axis: Vec3, min_len: f64, a: &[Vec3; 3], b: &[Vec3; 3], eps: f64) -> bool {
    let len = axis.len();
    if len <= min_len || len <= 1e-300 {
        return false;
    }
    let project = |t: &[Vec3; 3]| {
        let p = [axis.dot(t[0]), axis.dot(t[1]), axis.dot(t[2])];
        (p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2]))
    };
    let (a_lo, a_hi) = project(a);
    let (b_lo, b_hi) = project(b);
    let gap = eps * len;
    a_hi + gap < b_lo || b_hi + gap < a_lo
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives;

    fn boxed(size: f64, at: [f64; 3], scale: f64) -> PolyMesh {
        let mut m = primitives::make_box(size * scale, size * scale, size * scale, 1);
        m.translate(Vec3::new(at[0] * scale, at[1] * scale, at[2] * scale));
        m
    }

    fn pair(at: [f64; 3], scale: f64) -> PolyMesh {
        let mut m = boxed(1.0, [0.0, 0.0, 0.0], scale);
        m.append_mesh(&boxed(1.0, at, scale));
        m
    }

    #[test]
    fn single_shell_is_clear() {
        assert_eq!(find_shell_overlap(&boxed(1.0, [0.0; 3], 1.0)), None);
    }

    #[test]
    fn separated_shells_are_clear_at_any_scale() {
        for scale in [1e-4, 1.0, 1e4] {
            assert_eq!(find_shell_overlap(&pair([1.1, 0.0, 0.0], scale)), None, "scale {scale}");
            assert_eq!(find_shell_overlap(&pair([5.0, 5.0, 5.0], scale)), None, "scale {scale}");
        }
    }

    #[test]
    fn interpenetrating_shells_are_found_at_any_scale() {
        for scale in [1e-4, 1.0, 1e4] {
            for at in [[0.5, 0.0, 0.0], [0.5, 0.5, 0.5], [0.1, 0.0, 0.0]] {
                assert!(find_shell_overlap(&pair(at, scale)).is_some(), "at {at:?} scale {scale}");
            }
        }
    }

    #[test]
    fn coincident_shells_are_found() {
        assert!(find_shell_overlap(&pair([0.0, 0.0, 0.0], 1.0)).is_some());
    }

    #[test]
    fn touching_shells_are_found() {
        // face to face, edge to edge, corner to corner
        for at in [[1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [1.0, 1.0, 1.0]] {
            assert!(find_shell_overlap(&pair(at, 1.0)).is_some(), "at {at:?}");
        }
    }

    #[test]
    fn shells_that_share_only_a_vertex_are_found() {
        // Welded, two boxes meeting at a corner share one vertex index: a pinch point. Each is still a
        // shell of its own, and they touch. (Boxes sharing an edge would share an edge index and show
        // up as a non-manifold edge instead, which `MeshInvariants` already reports.)
        let mut m = pair([1.0, 1.0, 1.0], 1.0);
        m.weld_and_clean(1e-9);
        assert_eq!(m.verts.len(), 15, "the boxes should share exactly one vertex");
        assert!(find_shell_overlap(&m).is_some());
    }

    #[test]
    fn a_gap_above_the_tolerance_is_clear() {
        assert_eq!(find_shell_overlap(&pair([1.0 + 1e-6, 0.0, 0.0], 1.0)), None);
    }

    #[test]
    fn a_gap_of_float_noise_counts_as_touching() {
        assert!(find_shell_overlap(&pair([1.0 + 1e-12, 0.0, 0.0], 1.0)).is_some());
    }

    #[test]
    fn crossing_beams_without_a_shared_corner_are_found() {
        let mut m = primitives::make_box(4.0, 0.2, 0.2, 1);
        m.append_mesh(&primitives::make_box(0.2, 4.0, 0.2, 2));
        assert!(find_shell_overlap(&m).is_some());
    }

    #[test]
    fn a_cavity_is_legal() {
        let mut m = primitives::make_box(4.0, 4.0, 4.0, 1);
        let mut inner = primitives::make_box(2.0, 2.0, 2.0, 2);
        inner.flip_winding();
        m.append_mesh(&inner);
        assert_eq!(find_shell_overlap(&m), None);
    }

    #[test]
    fn the_answer_does_not_depend_on_shell_order() {
        for at in [[0.5, 0.0, 0.0], [3.0, 0.0, 0.0]] {
            let mut ab = boxed(1.0, [0.0; 3], 1.0);
            ab.append_mesh(&boxed(1.0, at, 1.0));
            let mut ba = boxed(1.0, at, 1.0);
            ba.append_mesh(&boxed(1.0, [0.0; 3], 1.0));
            assert_eq!(find_shell_overlap(&ab).is_some(), find_shell_overlap(&ba).is_some(), "at {at:?}");
        }
    }

    #[test]
    fn many_disjoint_shells_are_clear() {
        let mut m = boxed(1.0, [0.0; 3], 1.0);
        for i in 1..64 {
            m.append_mesh(&boxed(1.0, [2.0 * i as f64, 0.0, 0.0], 1.0));
        }
        assert_eq!(find_shell_overlap(&m), None);
    }

    #[test]
    fn the_hit_names_one_face_on_each_shell() {
        let m = pair([0.5, 0.0, 0.0], 1.0);
        let hit = find_shell_overlap(&m).unwrap();
        assert!(hit.face_a < 6 && hit.face_b >= 6 || hit.face_b < 6 && hit.face_a >= 6, "{hit:?}");
    }

    #[test]
    fn faces_with_no_area_never_make_a_clear_pair_overlap() {
        // Two zero-area faces (collinear points) that lie in one plane without meeting: with no normal
        // to test against, a separating axis cannot be found, so they would be reported as touching
        // if they were compared at all.
        let mut m = PolyMesh::new();
        for p in [[0.0, 0.0, 0.0], [1.0, 1.0, 0.0], [2.0, 2.0, 0.0], [0.0, 2.0, 0.0], [0.45, 1.55, 0.0], [0.9, 1.1, 0.0]] {
            m.add_vert(Vec3::from_array(p));
        }
        m.add_face(vec![0, 1, 2], 1, None);
        m.add_face(vec![3, 4, 5], 1, None);
        assert_eq!(find_shell_overlap(&m), None);
    }

    fn tri(p: [[f64; 3]; 3]) -> [Vec3; 3] {
        [Vec3::from_array(p[0]), Vec3::from_array(p[1]), Vec3::from_array(p[2])]
    }

    #[test]
    fn triangle_cases() {
        let base = tri([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]);
        // piercing the base from above
        let piercing = tri([[0.2, 0.2, -1.0], [0.2, 0.2, 1.0], [0.4, 0.2, 1.0]]);
        // parallel plane, above
        let above = tri([[0.0, 0.0, 0.5], [1.0, 0.0, 0.5], [0.0, 1.0, 0.5]]);
        // coplanar and overlapping, coplanar and apart, coplanar sharing one vertex
        let overlapping = tri([[0.2, 0.2, 0.0], [1.2, 0.2, 0.0], [0.2, 1.2, 0.0]]);
        let apart = tri([[2.0, 0.0, 0.0], [3.0, 0.0, 0.0], [2.0, 1.0, 0.0]]);
        let vertex_only = tri([[1.0, 0.0, 0.0], [2.0, 0.0, 0.0], [1.0, -1.0, 0.0]]);
        // Each of these is separated only along one triangle's own direction, so every axis family
        // has to be tested for both triangles:
        // - coplanar, past the hypotenuse of a large triangle (its edge normal is the only separator)
        let big = tri([[0.0, 0.0, 0.0], [4.0, 0.0, 0.0], [0.0, 4.0, 0.0]]);
        let past_hypotenuse = tri([[2.3, 2.0, 0.0], [3.3, 2.6, 0.0], [2.4, 2.9, 0.0]]);
        // - tilted, entirely above the base's plane and over its interior (the base's normal separates)
        let hovering = tri([[0.2, 0.2, 1.0], [0.4, 0.2, 2.0], [0.2, 0.4, 3.0]]);
        // - skew, in general position: only an edge of one crossed with an edge of the other separates them
        let skew_a = tri([[1.0, 0.0, 0.0], [0.0, 0.0, 2.0], [0.0, 1.0, 2.0]]);
        let skew_b = tri([[3.0, 1.0, 0.0], [0.0, 0.0, 0.0], [1.0, 1.0, 0.0]]);
        let eps = 1e-9;
        assert!(!triangles_meet(&skew_a, &skew_b, eps));
        assert!(!triangles_meet(&skew_b, &skew_a, eps));
        assert!(triangles_meet(&base, &piercing, eps));
        assert!(!triangles_meet(&base, &above, eps));
        assert!(triangles_meet(&base, &overlapping, eps));
        assert!(!triangles_meet(&base, &apart, eps));
        assert!(triangles_meet(&base, &vertex_only, eps));
        assert!(!triangles_meet(&big, &past_hypotenuse, eps));
        assert!(!triangles_meet(&base, &hovering, eps));
        for t in [&piercing, &above, &overlapping, &apart, &vertex_only, &hovering] {
            assert_eq!(triangles_meet(&base, t, eps), triangles_meet(t, &base, eps));
        }
        assert_eq!(triangles_meet(&big, &past_hypotenuse, eps), triangles_meet(&past_hypotenuse, &big, eps));
    }
}
