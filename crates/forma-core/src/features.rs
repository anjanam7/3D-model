//! Recovers drawable hole / cutout features directly from mesh geometry.
//!
//! A hole or cutout that is enclosed by material shows up, when looked at along its axis, as a
//! closed loop of side faces that are parallel to that axis and whose outward normals point into
//! the void. Walking those faces into loops (per principal axis) and classifying each loop as a
//! circle (hole) or an arbitrary outline (cutout) needs no feature history, so it also works for
//! imported meshes and for features produced by any boolean sequence.
//!
//! Limits: only features aligned with the X, Y or Z axis are found, and a notch that is open to
//! the part's outer silhouette (no closed loop) is not reported.

use crate::math::Vec3;
use crate::mesh::PolyMesh;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeatureKind {
    /// Circular opening (diameter in `Feature::size`).
    Hole,
    /// Any other closed opening (bounding width/height in `Feature::size`).
    Cutout,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Feature {
    pub kind: FeatureKind,
    /// Axis the feature runs along: 0 = X, 1 = Y, 2 = Z.
    pub axis: usize,
    /// Centre of the feature in model coordinates (axial coordinate is the middle of its depth).
    pub center: [f64; 3],
    /// In-plane size along the two axes perpendicular to `axis`, in ascending axis order
    /// (see [`Feature::plane_axes`]); a hole's diameter is both entries.
    pub size: [f64; 2],
    /// Axial extent of the feature walls.
    pub depth: f64,
    /// True when nothing covers the opening's far end (otherwise it is a blind pocket).
    pub through: bool,
    /// For cutouts: true when the outline is an axis-aligned rectangle.
    pub rectangular: bool,
}

impl Feature {
    /// Indices of the two in-plane axes (ascending), in the same order as `size`.
    pub fn plane_axes(&self) -> (usize, usize) {
        match self.axis {
            0 => (1, 2),
            1 => (0, 2),
            _ => (0, 1),
        }
    }

    /// In-plane size along model axis `a` (which must not be the feature axis).
    pub fn size_along(&self, a: usize) -> f64 {
        if a == self.plane_axes().0 { self.size[0] } else { self.size[1] }
    }
}

const MAX_FEATURES: usize = 200;

#[derive(Clone, Copy)]
struct Seg {
    a: [f64; 2],
    b: [f64; 2],
    lo: f64,
    hi: f64,
}

type Key = (i64, i64);

fn key(p: [f64; 2], tol: f64) -> Key {
    ((p[0] / tol).round() as i64, (p[1] / tol).round() as i64)
}

/// Detect holes and cutouts aligned with the principal axes. Results are ordered Z, X, Y axis
/// first, then by position, so numbering is stable across runs.
pub fn detect_features(mesh: &PolyMesh) -> Vec<Feature> {
    if mesh.faces.is_empty() || mesh.verts.is_empty() {
        return Vec::new();
    }
    let bb = mesh.aabb();
    let size = bb.size().to_array();
    let diag = bb.size().len();
    if !diag.is_finite() || diag <= 0.0 {
        return Vec::new();
    }
    let tol = diag * 1e-6;
    let normals: Vec<Vec3> = (0..mesh.faces.len()).map(|fi| mesh.face_normal(fi)).collect();

    let mut out = Vec::new();
    for axis in [2usize, 0, 1] {
        out.extend(detect_axis(mesh, &normals, axis, tol, diag, &size));
        if out.len() >= MAX_FEATURES {
            out.truncate(MAX_FEATURES);
            break;
        }
    }
    out
}

fn detect_axis(
    mesh: &PolyMesh,
    normals: &[Vec3],
    axis: usize,
    tol: f64,
    diag: f64,
    part_size: &[f64; 3],
) -> Vec<Feature> {
    let (ua, va) = ((axis + 1) % 3, (axis + 2) % 3);

    let mut segs: Vec<Seg> = Vec::new();
    let mut caps: Vec<([f64; 2], f64)> = Vec::new();
    for (fi, f) in mesh.faces.iter().enumerate() {
        let n = normals[fi].to_array();
        if f.verts.len() < 3 {
            continue;
        }
        if n[axis].abs() > 0.999 {
            let p0 = mesh.verts[f.verts[0]].to_array();
            for i in 1..f.verts.len() - 1 {
                let p1 = mesh.verts[f.verts[i]].to_array();
                let p2 = mesh.verts[f.verts[i + 1]].to_array();
                caps.push((
                    [(p0[ua] + p1[ua] + p2[ua]) / 3.0, (p0[va] + p1[va] + p2[va]) / 3.0],
                    (p0[axis] + p1[axis] + p2[axis]) / 3.0,
                ));
            }
            continue;
        }
        if n[axis].abs() > 1e-3 {
            continue;
        }
        let (nu, nv) = (n[ua], n[va]);
        let nl = nu.hypot(nv);
        if nl < 1e-9 {
            continue;
        }
        let t = [-nv / nl, nu / nl];
        let mut s_min = (f64::INFINITY, [0.0, 0.0]);
        let mut s_max = (f64::NEG_INFINITY, [0.0, 0.0]);
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for &vi in &f.verts {
            let p = mesh.verts[vi].to_array();
            let s = p[ua] * t[0] + p[va] * t[1];
            if s < s_min.0 {
                s_min = (s, [p[ua], p[va]]);
            }
            if s > s_max.0 {
                s_max = (s, [p[ua], p[va]]);
            }
            lo = lo.min(p[axis]);
            hi = hi.max(p[axis]);
        }
        if s_max.0 - s_min.0 > tol {
            segs.push(Seg { a: s_min.1, b: s_max.1, lo, hi });
        }
    }
    if segs.is_empty() {
        return Vec::new();
    }

    // Faces split along the axis share the same 2D segment: merge them.
    let mut merged: HashMap<(Key, Key), Seg> = HashMap::new();
    for s in segs {
        let k = (key(s.a, tol), key(s.b, tol));
        merged
            .entry(k)
            .and_modify(|m| {
                m.lo = m.lo.min(s.lo);
                m.hi = m.hi.max(s.hi);
            })
            .or_insert(s);
    }
    let mut segs: Vec<Seg> = merged.into_values().collect();
    segs.sort_by(|p, q| {
        p.a[0]
            .total_cmp(&q.a[0])
            .then(p.a[1].total_cmp(&q.a[1]))
            .then(p.b[0].total_cmp(&q.b[0]))
            .then(p.b[1].total_cmp(&q.b[1]))
    });

    // Boolean repair can leave end points a hair apart, so chain segments by nearest start point
    // within a snap radius instead of exact equality.
    let mut lens: Vec<f64> = segs.iter().map(|s| (s.b[0] - s.a[0]).hypot(s.b[1] - s.a[1])).collect();
    lens.sort_by(|a, b| a.total_cmp(b));
    let snap = (0.25 * lens[lens.len() / 2]).clamp(tol, 1e-3 * diag);
    let mut grid: HashMap<Key, Vec<usize>> = HashMap::new();
    for (i, s) in segs.iter().enumerate() {
        grid.entry(key(s.a, snap)).or_default().push(i);
    }
    let near = |p: [f64; 2], used: &[bool]| -> Option<usize> {
        let (kx, ky) = key(p, snap);
        let mut best: Option<(f64, usize)> = None;
        for dx in -1..=1 {
            for dy in -1..=1 {
                for &j in grid.get(&(kx + dx, ky + dy)).into_iter().flatten() {
                    let d = (segs[j].a[0] - p[0]).hypot(segs[j].a[1] - p[1]);
                    if !used[j] && d <= snap && best.map_or(true, |(bd, _)| d < bd) {
                        best = Some((d, j));
                    }
                }
            }
        }
        best.map(|(_, j)| j)
    };

    let scale = Scale { tol, diag, part_size };
    let mut used = vec![false; segs.len()];
    let mut feats = Vec::new();
    for first in 0..segs.len() {
        if used[first] {
            continue;
        }
        let mut chain = vec![first];
        used[first] = true;
        let closed = loop {
            let cur = *chain.last().unwrap();
            let end = segs[cur].b;
            let to_first = (end[0] - segs[first].a[0]).hypot(end[1] - segs[first].a[1]);
            if to_first <= snap && chain.len() > 1 {
                break true;
            }
            match near(end, &used) {
                Some(j) => {
                    used[j] = true;
                    chain.push(j);
                }
                None => break false,
            }
        };
        if !closed || chain.len() < 3 {
            continue;
        }
        let pts: Vec<[f64; 2]> = chain.iter().map(|&i| segs[i].a).collect();
        let lo = chain.iter().map(|&i| segs[i].lo).fold(f64::INFINITY, f64::min);
        let hi = chain.iter().map(|&i| segs[i].hi).fold(f64::NEG_INFINITY, f64::max);
        if let Some(f) = classify_loop(&pts, lo, hi, axis, &scale, &caps) {
            feats.push(f);
        }
    }

    feats.sort_by(|p, q| {
        let (pu, pv) = (p.center[ua], p.center[va]);
        let (qu, qv) = (q.center[ua], q.center[va]);
        pv.total_cmp(&qv).then(pu.total_cmp(&qu))
    });
    feats
}

/// Part-relative tolerances shared by loop classification.
struct Scale<'a> {
    tol: f64,
    diag: f64,
    part_size: &'a [f64; 3],
}

fn classify_loop(pts: &[[f64; 2]], lo: f64, hi: f64, axis: usize, scale: &Scale, caps: &[([f64; 2], f64)]) -> Option<Feature> {
    let Scale { tol, diag, part_size } = *scale;
    let n = pts.len();
    let mut area2 = 0.0;
    for i in 0..n {
        let (p, q) = (pts[i], pts[(i + 1) % n]);
        area2 += p[0] * q[1] - q[0] * p[1];
    }
    let area = 0.5 * area2;
    // Counter-clockwise loops are outer boundaries; only clockwise loops are voids.
    if area >= -tol * tol || hi - lo <= tol {
        return None;
    }
    let (ua, va) = ((axis + 1) % 3, (axis + 2) % 3);
    let (mut min, mut max) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
    for p in pts {
        for k in 0..2 {
            min[k] = min[k].min(p[k]);
            max[k] = max[k].max(p[k]);
        }
    }
    let ext = [max[0] - min[0], max[1] - min[1]];
    // An opening as large as the whole part is its interior cavity, not a feature.
    if ext[0] >= 0.9 * part_size[ua] && ext[1] >= 0.9 * part_size[va] {
        return None;
    }

    let mean = [
        pts.iter().map(|p| p[0]).sum::<f64>() / n as f64,
        pts.iter().map(|p| p[1]).sum::<f64>() / n as f64,
    ];
    let radii: Vec<f64> = pts.iter().map(|p| (p[0] - mean[0]).hypot(p[1] - mean[1])).collect();
    let r_mean = radii.iter().sum::<f64>() / n as f64;
    let is_circle = n >= 8 && r_mean > tol && radii.iter().all(|r| (r - r_mean).abs() <= 0.01 * r_mean);

    let corners = (0..n)
        .filter(|&i| {
            let (a, b, c) = (pts[(i + n - 1) % n], pts[i], pts[(i + 1) % n]);
            let cross = (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0]);
            cross.abs() > 1e-9 * diag * diag
        })
        .count();
    let rectangular = !is_circle && corners == 4 && (-area) >= 0.99 * ext[0] * ext[1];

    let axial_tol = (diag * 1e-4).max(tol);
    let covered = caps.iter().any(|(c, z)| {
        *z >= lo - axial_tol
            && *z <= hi + axial_tol
            && c[0] > min[0]
            && c[0] < max[0]
            && c[1] > min[1]
            && c[1] < max[1]
            && point_in_loop(*c, pts)
    });

    let (center2, mut size) = if is_circle {
        (mean, [2.0 * r_mean, 2.0 * r_mean])
    } else {
        ([0.5 * (min[0] + max[0]), 0.5 * (min[1] + max[1])], ext)
    };
    if axis == 1 {
        // In-plane order is (Z, X) here; report ascending (X, Z).
        size.swap(0, 1);
    }
    let mut center = [0.0; 3];
    center[ua] = center2[0];
    center[va] = center2[1];
    center[axis] = 0.5 * (lo + hi);
    Some(Feature {
        kind: if is_circle { FeatureKind::Hole } else { FeatureKind::Cutout },
        axis,
        center,
        size,
        depth: hi - lo,
        through: !covered,
        rectangular,
    })
}

fn point_in_loop(p: [f64; 2], pts: &[[f64; 2]]) -> bool {
    let mut inside = false;
    let n = pts.len();
    let mut j = n - 1;
    for i in 0..n {
        let (a, b) = (pts[i], pts[j]);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
            inside = !inside;
        }
        j = i;
    }
    inside
}
