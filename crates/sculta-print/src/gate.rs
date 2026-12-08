//! Declarative `spec.json` production gate & active BVH bore metrology.
//!
//! Exit codes:
//! - `0`: Contract valid and all checked requirements passed.
//! - `1`: Contract valid, but one or more checked requirements failed.
//! - `2`: Invalid contract or unsupported unit / parameter.

use crate::bvh::TriBvh;
use crate::dfm::{audit_mesh, audit_scene, DfmCheckStatus, DfmOptions, DfmReport};
use crate::fasteners::{
    lookup_heat_insert, parse_fastener_standard, validate_fastener_bore, FastenerAuditOutcome,
    FastenerStandardKind,
};
use crate::heatmap::merge_scene_for_heatmap;
use crate::profiles::{MaterialProfile, PrinterProfile};
use crate::{LoadedGeometry, LoadedInput};
use sculta_core::math::{Aabb, Vec3};
use sculta_core::{MeshInvariants, PolyMesh};
use serde::{Deserialize, Serialize};

const DEFAULT_BBOX_TOL_MM: f64 = 0.5;
const DEFAULT_DIA_TOL_MM: f64 = 0.25;
const DEFAULT_DEPTH_TOL_MM: f64 = 0.3;
const DEFAULT_MIN_WALL_AROUND_MM: f64 = 0.8;

const KNOWN_DFM_CHECKS: &[&str] = &[
    "watertight",
    "build_volume",
    "overhangs",
    "floating_islands",
    "bridges",
    "wall_thickness",
    "bed_adhesion",
    "clearance",
    "material_and_swaps",
];

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DeclaredFastener {
    pub standard: String,
    pub size: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DeclaredBore {
    pub name: String,
    pub center_mm: [f64; 3],
    pub axis: [f64; 3],
    #[serde(default)]
    pub nominal_diameter_mm: Option<f64>,
    #[serde(default)]
    pub diameter_tol_mm: Option<f64>,
    #[serde(default)]
    pub depth_mm: Option<f64>,
    #[serde(default)]
    pub depth_tol_mm: Option<f64>,
    #[serde(default)]
    pub through: Option<bool>,
    #[serde(default)]
    pub d_flat_mm: Option<f64>,
    #[serde(default)]
    pub d_flat_dir: Option<[f64; 3]>,
    #[serde(default)]
    pub min_wall_around_mm: Option<f64>,
    #[serde(default)]
    pub fastener: Option<DeclaredFastener>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GateSpec {
    pub units: String,
    #[serde(default)]
    pub printer: Option<String>,
    #[serde(default)]
    pub material: Option<String>,
    #[serde(default)]
    pub bbox_size_mm: Option<[f64; 3]>,
    #[serde(default)]
    pub bbox_tol_mm: Option<f64>,
    #[serde(default)]
    pub expected_shells: Option<usize>,
    #[serde(default)]
    pub min_wall_mm: Option<f64>,
    #[serde(default)]
    pub max_overhang_area_pct: Option<f64>,
    #[serde(default)]
    pub brim_margin_mm: Option<f64>,
    #[serde(default)]
    pub required_checks: Vec<String>,
    #[serde(default)]
    pub bores: Vec<DeclaredBore>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GateVerdict {
    Pass,
    Fail,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GateCheckEntry {
    pub name: String,
    pub passed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub measured: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub threshold: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provenance: Option<String>,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GateUncheckedEntry {
    pub name: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoreMetrology {
    pub name: String,
    pub through: bool,
    pub axial_clear: bool,
    pub measured_diameter_mm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub measured_depth_mm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub measured_d_flat_mm: Option<f64>,
    pub quadrant_walls_mm: [Option<f64>; 4],
    pub passed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GateReport {
    pub verdict: GateVerdict,
    pub exit_code: u8,
    pub printer_id: String,
    pub material_id: String,
    pub checked: Vec<GateCheckEntry>,
    pub unchecked: Vec<GateUncheckedEntry>,
    pub exclusions: Vec<String>,
    pub bores: Vec<BoreMetrology>,
    pub dfm: DfmReport,
}

impl GateSpec {
    pub fn from_json_str(raw: &str) -> Result<Self, String> {
        let spec: Self =
            serde_json::from_str(raw).map_err(|e| format!("invalid spec.json: {e}"))?;
        spec.validate()?;
        Ok(spec)
    }

    pub fn validate(&self) -> Result<(), String> {
        if !self.units.trim().eq_ignore_ascii_case("mm") {
            return Err(format!(
                "invalid spec.json: units must be \"mm\", got {:?}",
                self.units
            ));
        }
        if let Some(sz) = self.bbox_size_mm {
            if sz.iter().any(|&v| !v.is_finite() || v <= 0.0) {
                return Err("invalid spec.json: bbox_size_mm must be finite and > 0".into());
            }
        }
        if let Some(tol) = self.bbox_tol_mm {
            if !tol.is_finite() || tol <= 0.0 {
                return Err("invalid spec.json: bbox_tol_mm must be finite and > 0".into());
            }
        }
        if let Some(w) = self.min_wall_mm {
            if !w.is_finite() || w <= 0.0 {
                return Err("invalid spec.json: min_wall_mm must be finite and > 0".into());
            }
        }
        if let Some(pct) = self.max_overhang_area_pct {
            if !pct.is_finite() || !(0.0..=100.0).contains(&pct) {
                return Err(
                    "invalid spec.json: max_overhang_area_pct must be finite in [0, 100]".into(),
                );
            }
        }
        if let Some(brim) = self.brim_margin_mm {
            if !brim.is_finite() || brim < 0.0 {
                return Err("invalid spec.json: brim_margin_mm must be finite and >= 0".into());
            }
        }
        for chk in &self.required_checks {
            if !KNOWN_DFM_CHECKS.contains(&chk.as_str()) {
                return Err(format!(
                    "invalid spec.json: unknown required_checks entry '{chk}'"
                ));
            }
        }
        for (i, b) in self.bores.iter().enumerate() {
            if b.name.trim().is_empty() {
                return Err(format!("invalid spec.json: bores[{i}].name must not be empty"));
            }
            let c = Vec3::from_array(b.center_mm);
            let ax = Vec3::from_array(b.axis);
            if !c.is_finite() || !ax.is_finite() || ax.len_sq() < 1e-18 {
                return Err(format!(
                    "invalid spec.json: bore '{}' requires finite center_mm and non-zero axis",
                    b.name
                ));
            }
            if let Some(d) = b.nominal_diameter_mm {
                if !d.is_finite() || d <= 0.0 {
                    return Err(format!(
                        "invalid spec.json: bore '{}' nominal_diameter_mm must be > 0",
                        b.name
                    ));
                }
            }
            if let Some(t) = b.diameter_tol_mm {
                if !t.is_finite() || t <= 0.0 {
                    return Err(format!(
                        "invalid spec.json: bore '{}' diameter_tol_mm must be > 0",
                        b.name
                    ));
                }
            }
            if let Some(d) = b.depth_mm {
                if !d.is_finite() || d <= 0.0 {
                    return Err(format!(
                        "invalid spec.json: bore '{}' depth_mm must be > 0",
                        b.name
                    ));
                }
            }
            if let Some(t) = b.depth_tol_mm {
                if !t.is_finite() || t <= 0.0 {
                    return Err(format!(
                        "invalid spec.json: bore '{}' depth_tol_mm must be > 0",
                        b.name
                    ));
                }
            }
            if let Some(df) = b.d_flat_mm {
                if !df.is_finite() || df <= 0.0 {
                    return Err(format!(
                        "invalid spec.json: bore '{}' d_flat_mm must be > 0",
                        b.name
                    ));
                }
            }
            if let Some(f) = &b.fastener {
                parse_fastener_standard(&f.standard)
                    .map_err(|e| format!("invalid spec.json bore '{}': {e}", b.name))?;
            }
        }
        Ok(())
    }
}

fn physical_exclusions() -> Vec<String> {
    vec![
        "Physical fastener thread engagement, press-fit interference, and assembly torque qualification".into(),
        "Mechanical load, flexural fatigue, impact, and creep testing".into(),
        "Thermal deflection (HDT) and enclosed-chamber warp behavior".into(),
        "Filament/resin lot shrinkage and slicer flow-rate calibration".into(),
    ]
}

fn median(vals: &mut [f64]) -> Option<f64> {
    if vals.is_empty() {
        return None;
    }
    vals.sort_by(f64::total_cmp);
    let mid = vals.len() / 2;
    if vals.len() % 2 == 1 {
        Some(vals[mid])
    } else {
        Some(0.5 * (vals[mid - 1] + vals[mid]))
    }
}

fn orthonormal_basis(axis: Vec3) -> (Vec3, Vec3, Vec3) {
    let w = axis.normalized();
    let up = if w.z.abs() < 0.9 { Vec3::Z } else { Vec3::X };
    let u = up.cross(w).normalized();
    let v = w.cross(u).normalized();
    (u, v, w)
}

fn projected_axis_bounds(mesh: &PolyMesh, axis: Vec3) -> (f64, f64) {
    let mut min_s = f64::INFINITY;
    let mut max_s = f64::NEG_INFINITY;
    for &p in &mesh.verts {
        if p.is_finite() {
            let s = p.dot(axis);
            min_s = min_s.min(s);
            max_s = max_s.max(s);
        }
    }
    if min_s.is_finite() && max_s.is_finite() {
        (min_s, max_s)
    } else {
        (0.0, 0.0)
    }
}

fn radial_jitter_hit(bvh: &TriBvh, origin: Vec3, u: Vec3, v: Vec3, theta: f64, max_reach: f64) -> Option<(Vec3, f64)> {
    const JITTER_RAD: [f64; 3] = [-0.008, 0.0, 0.008];
    let mut hits = Vec::with_capacity(3);
    for &da in &JITTER_RAD {
        let a = theta + da;
        let dir = u * a.cos() + v * a.sin();
        if let Some(h) = bvh.raycast_min_t(origin, dir, 1e-6, None) {
            if h.t <= max_reach {
                hits.push(h.t);
            }
        }
    }
    median(&mut hits).map(|r| (u * theta.cos() + v * theta.sin(), r))
}

fn probe_declared_bore(
    mesh: &PolyMesh,
    bvh: &TriBvh,
    bore: &DeclaredBore,
    default_min_wall_mm: f64,
    checked: &mut Vec<GateCheckEntry>,
    unchecked: &mut Vec<GateUncheckedEntry>,
) -> BoreMetrology {
    let (u, v, ax) = orthonormal_basis(Vec3::from_array(bore.axis));
    let center = Vec3::from_array(bore.center_mm);
    let (min_s, max_s) = projected_axis_bounds(mesh, ax);
    let axial_span = (max_s - min_s).max(1.0);
    let mesh_diag = mesh.aabb().size().len().max(axial_span);
    let s_center = center.dot(ax);
    let is_through = bore.through.unwrap_or(bore.depth_mm.is_none());

    // Place interior radial sampling point inside the bore channel without grazing entrance caps.
    let s_sample = if is_through {
        let margin = (0.1 * axial_span).min(0.5);
        if s_center >= min_s + margin && s_center <= max_s - margin {
            s_center
        } else {
            0.5 * (min_s + max_s)
        }
    } else if s_center < min_s + 0.05 || s_center > max_s - 0.05 {
        let step_in = bore
            .depth_mm
            .map_or(0.25 * axial_span, |d| (0.5 * d).min(0.45 * axial_span));
        s_center + step_in
    } else {
        s_center
    };
    let p_sample = center + ax * (s_sample - s_center);

    // Axial rays with reach derived strictly from projected mesh extent along the bore axis.
    let reach_pos = (max_s - s_sample).max(0.0) + 1.0;
    let reach_neg = (s_sample - min_s).max(0.0) + 1.0;
    let hit_pos = bvh
        .raycast_min_t(p_sample, ax, 1e-4, None)
        .filter(|h| h.t <= reach_pos);
    let hit_neg = bvh
        .raycast_min_t(p_sample, -ax, 1e-4, None)
        .filter(|h| h.t <= reach_neg);

    let (axial_clear, measured_depth_mm) = if is_through {
        let clear = hit_pos.is_none() && hit_neg.is_none();
        (clear, None)
    } else {
        let floor_hit = hit_pos;
        let depth_measured = floor_hit.map(|h| {
            let floor_s = s_sample + h.t;
            let exit_s = if let Some(h_back) = hit_neg {
                s_sample - h_back.t
            } else {
                s_center
            };
            (floor_s - exit_s).abs()
        });
        (floor_hit.is_some(), depth_measured)
    };

    // 16-sector median-of-3 jittered radial ring sampling.
    const SECTORS: usize = 16;
    let mut sector_samples: Vec<(Vec3, f64)> = Vec::with_capacity(SECTORS);
    for k in 0..SECTORS {
        let theta = 2.0 * std::f64::consts::PI * (k as f64) / (SECTORS as f64);
        if let Some(hit) = radial_jitter_hit(bvh, p_sample, u, v, theta, mesh_diag) {
            sector_samples.push(hit);
        }
    }

    let (measured_diameter_mm, measured_d_flat_mm) = if sector_samples.len() < 8 {
        (None, None)
    } else if bore.d_flat_mm.is_some() {
        let flat_dir = if let Some(raw_dir) = bore.d_flat_dir {
            let d = Vec3::from_array(raw_dir);
            let proj = d - ax * d.dot(ax);
            if proj.len_sq() > 1e-12 {
                proj.normalized()
            } else {
                sector_samples
                    .iter()
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .map_or(u, |s| s.0)
            }
        } else {
            sector_samples
                .iter()
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map_or(u, |s| s.0)
        };
        let mut flat_proj: Vec<f64> = Vec::new();
        let mut arc_dias: Vec<f64> = Vec::new();
        for &(dir, r) in &sector_samples {
            let cos_phi = dir.dot(flat_dir);
            if cos_phi > 0.72 {
                flat_proj.push(r * cos_phi);
            } else if cos_phi < 0.35 {
                arc_dias.push(2.0 * r);
            }
        }
        (median(&mut arc_dias), median(&mut flat_proj))
    } else {
        let mut dias: Vec<f64> = sector_samples.iter().map(|&(_, r)| 2.0 * r).collect();
        (median(&mut dias), None)
    };

    // 4-quadrant material-around breakout probe (cast directly along q_dir so polygonal chords match).
    let max_bore_r = bore
        .nominal_diameter_mm
        .or(measured_diameter_mm)
        .map_or(mesh_diag, |d| d.max(1.0) * 1.5);
    let mut quadrant_walls_mm: [Option<f64>; 4] = [None; 4];
    for (qi, slot) in quadrant_walls_mm.iter_mut().enumerate() {
        let theta = (qi as f64) * std::f64::consts::FRAC_PI_2;
        let q_dir = u * theta.cos() + v * theta.sin();
        if let Some(h_in) = bvh.raycast_min_t(p_sample, q_dir, 1e-5, None) {
            if h_in.t <= max_bore_r.min(mesh_diag) {
                let p_wall_in = p_sample + q_dir * (h_in.t + 1e-3);
                if let Some(h_out) = bvh.raycast_min_t(p_wall_in, q_dir, 1e-5, Some(h_in.face_idx)) {
                    if h_out.t <= mesh_diag {
                        *slot = Some(h_out.t + 1e-3);
                    }
                }
            }
        }
    }

    // Also measure plate thickness along the bore axis around intact wall quadrants for through-hole heat inserts.
    let mut plate_thickness_samples: Vec<f64> = Vec::new();
    if is_through {
        if let Some(r_nom) = measured_diameter_mm.map(|d| 0.5 * d) {
            for (qi, wall_opt) in quadrant_walls_mm.iter().enumerate() {
                let Some(wall_q) = wall_opt else { continue };
                let theta = (qi as f64) * std::f64::consts::FRAC_PI_2;
                let q_dir = u * theta.cos() + v * theta.sin();
                let probe_r = r_nom + 0.5 * wall_q.min(2.0);
                let top_origin = p_sample + q_dir * probe_r + ax * (max_s - s_sample + 1.0);
                let bot_origin = p_sample + q_dir * probe_r - ax * (s_sample - min_s + 1.0);
                if let (Some(ht), Some(hb)) = (
                    bvh.raycast_min_t(top_origin, -ax, 1e-5, None),
                    bvh.raycast_min_t(bot_origin, ax, 1e-5, None),
                ) {
                    let s_top = top_origin.dot(ax) - ht.t;
                    let s_bot = bot_origin.dot(ax) + hb.t;
                    if s_top > s_bot {
                        plate_thickness_samples.push(s_top - s_bot);
                    }
                }
            }
        }
    }
    let plate_thickness_mm = median(&mut plate_thickness_samples);

    let mut bore_passed = true;
    // 1. Axial clear / depth check
    if is_through {
        if !axial_clear {
            bore_passed = false;
        }
        checked.push(GateCheckEntry {
            name: format!("bore:{}:axial", bore.name),
            passed: axial_clear,
            measured: Some(if axial_clear { "clear" } else { "blocked" }.into()),
            threshold: Some("through-clear".into()),
            provenance: Some("BVH axial extent probe".into()),
            detail: if axial_clear {
                format!("through-bore '{}' clear across {:.2}mm axial span", bore.name, axial_span)
            } else {
                format!("through-bore '{}' obstructed along axis", bore.name)
            },
        });
    } else if let Some(req_depth) = bore.depth_mm {
        let dtol = bore.depth_tol_mm.unwrap_or(DEFAULT_DEPTH_TOL_MM);
        let ok = measured_depth_mm.is_some_and(|d| (d - req_depth).abs() <= dtol);
        if !ok {
            bore_passed = false;
        }
        checked.push(GateCheckEntry {
            name: format!("bore:{}:depth", bore.name),
            passed: ok,
            measured: measured_depth_mm.map(|d| format!("{d:.3}mm")),
            threshold: Some(format!("{req_depth:.2}+-{dtol:.2}mm")),
            provenance: Some("BVH blind-depth axial probe".into()),
            detail: match measured_depth_mm {
                Some(d) => format!("blind bore '{}' depth {:.3}mm vs {:.2}+-{dtol:.2}mm", bore.name, d, req_depth),
                None => format!("blind bore '{}' floor not detected", bore.name),
            },
        });
    }

    // 2. Nominal diameter check
    if let Some(req_dia) = bore.nominal_diameter_mm {
        let tol = bore.diameter_tol_mm.unwrap_or(DEFAULT_DIA_TOL_MM);
        let ok = measured_diameter_mm.is_some_and(|d| (d - req_dia).abs() <= tol);
        if !ok {
            bore_passed = false;
        }
        checked.push(GateCheckEntry {
            name: format!("bore:{}:diameter", bore.name),
            passed: ok,
            measured: measured_diameter_mm.map(|d| format!("{d:.3}mm")),
            threshold: Some(format!("{req_dia:.2}+-{tol:.2}mm")),
            provenance: Some("BVH 16-sector median-of-3 jittered ring".into()),
            detail: match measured_diameter_mm {
                Some(d) => format!("bore '{}' diameter {:.3}mm vs {:.2}+-{tol:.2}mm", bore.name, d, req_dia),
                None => format!("bore '{}' diameter could not be sampled", bore.name),
            },
        });
    }

    // 3. D-hole flat check
    if let Some(req_flat) = bore.d_flat_mm {
        let tol = bore.diameter_tol_mm.unwrap_or(DEFAULT_DIA_TOL_MM);
        let ok = measured_d_flat_mm.is_some_and(|f| (f - req_flat).abs() <= tol);
        if !ok {
            bore_passed = false;
        }
        checked.push(GateCheckEntry {
            name: format!("bore:{}:d_flat", bore.name),
            passed: ok,
            measured: measured_d_flat_mm.map(|f| format!("{f:.3}mm")),
            threshold: Some(format!("{req_flat:.2}+-{tol:.2}mm")),
            provenance: Some("BVH D-hole r*cos(phi) split".into()),
            detail: match measured_d_flat_mm {
                Some(f) => format!("D-hole '{}' center-to-flat {:.3}mm vs {:.2}+-{tol:.2}mm", bore.name, f, req_flat),
                None => format!("D-hole '{}' flat could not be sampled", bore.name),
            },
        });
    }

    // 4. 4-quadrant breakout / surrounding wall check
    let mut min_wall_around = bore.min_wall_around_mm.unwrap_or(default_min_wall_mm);
    if let Some(f) = &bore.fastener {
        if matches!(parse_fastener_standard(&f.standard), Ok(FastenerStandardKind::HeatInsert)) {
            if let Ok(entry) = lookup_heat_insert(&f.size) {
                let insert_wall = 0.5 * (entry.spec.min_boss_od_mm - entry.spec.pilot_hole_mm);
                min_wall_around = min_wall_around.max(insert_wall);
            }
        }
    }
    let min_quad = quadrant_walls_mm
        .iter()
        .try_fold(f64::INFINITY, |acc, w| w.map(|v| acc.min(v)));
    let quad_ok = min_quad.is_some_and(|w| w >= min_wall_around - 1e-4);
    if !quad_ok {
        bore_passed = false;
    }
    checked.push(GateCheckEntry {
        name: format!("bore:{}:breakout", bore.name),
        passed: quad_ok,
        measured: min_quad.map(|w| format!("{w:.3}mm")),
        threshold: Some(format!(">={min_wall_around:.2}mm (4 quadrants)")),
        provenance: Some("BVH 4-quadrant wall-around probe".into()),
        detail: match min_quad {
            Some(w) => format!("bore '{}' min surrounding wall {:.3}mm vs >= {min_wall_around:.2}mm", bore.name, w),
            None => format!("bore '{}' broke out through part boundary in >=1 quadrant", bore.name),
        },
    });

    // 5. Fastener standard validation (with no-guess rule & through-hole plate-thickness check)
    if let Some(f) = &bore.fastener {
        let dia_tol = bore.diameter_tol_mm.unwrap_or(DEFAULT_DIA_TOL_MM);
        let avail_depth = if is_through { plate_thickness_mm } else { measured_depth_mm };
        match measured_diameter_mm {
            Some(meas_dia) => {
                match validate_fastener_bore(
                    &f.standard,
                    &f.size,
                    meas_dia,
                    dia_tol,
                    avail_depth,
                    is_through,
                ) {
                    Ok(FastenerAuditOutcome::Checked {
                        standard,
                        size,
                        passed,
                        measured_mm,
                        required_mm,
                        provenance,
                        detail,
                    }) => {
                        if !passed {
                            bore_passed = false;
                        }
                        checked.push(GateCheckEntry {
                            name: format!("bore:{}:fastener", bore.name),
                            passed,
                            measured: Some(format!("{measured_mm:.3}mm")),
                            threshold: Some(format!("{required_mm:.2}mm ({standard} {size})")),
                            provenance: Some(provenance),
                            detail,
                        });
                    }
                    Ok(FastenerAuditOutcome::Unchecked {
                        standard,
                        size,
                        reason,
                    }) => {
                        unchecked.push(GateUncheckedEntry {
                            name: format!("bore:{}:fastener", bore.name),
                            reason: format!("{standard} {size}: {reason}"),
                        });
                    }
                    Err(e) => {
                        unchecked.push(GateUncheckedEntry {
                            name: format!("bore:{}:fastener", bore.name),
                            reason: e,
                        });
                    }
                }
            }
            None => {
                unchecked.push(GateUncheckedEntry {
                    name: format!("bore:{}:fastener", bore.name),
                    reason: "bore diameter could not be sampled for fastener lookup".into(),
                });
            }
        }
    }

    BoreMetrology {
        name: bore.name.clone(),
        through: is_through,
        axial_clear,
        measured_diameter_mm,
        measured_depth_mm,
        measured_d_flat_mm,
        quadrant_walls_mm,
        passed: bore_passed,
    }
}

fn check_brim_fit(aabb: &Aabb, printer: &PrinterProfile, brim_margin_mm: f64) -> (bool, [f64; 2], [f64; 2]) {
    let sz = aabb.size();
    let usable_xy = [
        (printer.build_volume_mm[0] - 2.0 * brim_margin_mm).max(0.0),
        (printer.build_volume_mm[1] - 2.0 * brim_margin_mm).max(0.0),
    ];
    let mut part_xy = [sz.x, sz.y];
    part_xy.sort_by(f64::total_cmp);
    let mut bed_xy = usable_xy;
    bed_xy.sort_by(f64::total_cmp);
    let fits = part_xy[0] <= bed_xy[0] + 1e-4
        && part_xy[1] <= bed_xy[1] + 1e-4
        && sz.z <= printer.build_volume_mm[2] + 1e-4;
    (fits, [sz.x, sz.y], usable_xy)
}

pub fn evaluate_gate(
    mm_input: &LoadedInput,
    spec: &GateSpec,
    printer: &PrinterProfile,
    material: &MaterialProfile,
    dfm_opts: &DfmOptions,
) -> Result<GateReport, String> {
    spec.validate()?;

    let mut effective_opts = dfm_opts.clone();
    if let Some(mw) = spec.min_wall_mm {
        effective_opts.min_wall_mm = Some(mw);
    }

    let dfm = match &mm_input.geometry {
        LoadedGeometry::Mesh(m) => audit_mesh(m, printer, material, &effective_opts),
        LoadedGeometry::Scene(s) => audit_scene(s, printer, material, &effective_opts),
    };

    let merged = match &mm_input.geometry {
        LoadedGeometry::Mesh(m) => m.clone(),
        LoadedGeometry::Scene(s) => merge_scene_for_heatmap(s),
    };
    let inv = MeshInvariants::compute(&merged);
    let aabb = merged.aabb();
    let sz = aabb.size();

    let mut checked: Vec<GateCheckEntry> = Vec::new();
    let mut unchecked: Vec<GateUncheckedEntry> = Vec::new();

    // Required or default DFM checks
    let req_checks: Vec<&str> = if spec.required_checks.is_empty() {
        vec!["watertight", "build_volume", "overhangs", "wall_thickness"]
    } else {
        spec.required_checks.iter().map(String::as_str).collect()
    };

    for &chk in &req_checks {
        match dfm.checks.get(chk).copied() {
            Some(DfmCheckStatus::Pass) | Some(DfmCheckStatus::Warn) => {
                checked.push(GateCheckEntry {
                    name: format!("dfm:{chk}"),
                    passed: true,
                    measured: None,
                    threshold: None,
                    provenance: Some("sculta-print DFM audit".into()),
                    detail: format!("DFM check '{chk}' passed"),
                });
            }
            Some(DfmCheckStatus::Fail) => {
                let msg = dfm
                    .issues
                    .iter()
                    .find(|i| i.check == chk)
                    .map_or_else(|| format!("DFM check '{chk}' failed"), |i| i.message.clone());
                checked.push(GateCheckEntry {
                    name: format!("dfm:{chk}"),
                    passed: false,
                    measured: None,
                    threshold: None,
                    provenance: Some("sculta-print DFM audit".into()),
                    detail: msg,
                });
            }
            Some(DfmCheckStatus::Skipped) | None => {
                unchecked.push(GateUncheckedEntry {
                    name: format!("dfm:{chk}"),
                    reason: format!("DFM check '{chk}' was skipped"),
                });
            }
        }
    }

    for (k, &st) in &dfm.checks {
        if matches!(st, DfmCheckStatus::Skipped) && !req_checks.contains(&k.as_str()) {
            unchecked.push(GateUncheckedEntry {
                name: format!("dfm:{k}"),
                reason: "skipped by options or printer profile".into(),
            });
        }
    }

    // Target bounding box size +- tol
    if let Some(target_sz) = spec.bbox_size_mm {
        let tol = spec.bbox_tol_mm.unwrap_or(DEFAULT_BBOX_TOL_MM);
        let dx = (sz.x - target_sz[0]).abs();
        let dy = (sz.y - target_sz[1]).abs();
        let dz = (sz.z - target_sz[2]).abs();
        let ok = dx <= tol && dy <= tol && dz <= tol;
        checked.push(GateCheckEntry {
            name: "spec:bbox_size_mm".into(),
            passed: ok,
            measured: Some(format!("{:.3}x{:.3}x{:.3}mm", sz.x, sz.y, sz.z)),
            threshold: Some(format!(
                "{:.2}x{:.2}x{:.2}+-{tol:.2}mm",
                target_sz[0], target_sz[1], target_sz[2]
            )),
            provenance: Some("mm AABB".into()),
            detail: format!(
                "measured {:.3}x{:.3}x{:.3}mm vs target {:.2}x{:.2}x{:.2}+-{tol:.2}mm",
                sz.x, sz.y, sz.z, target_sz[0], target_sz[1], target_sz[2]
            ),
        });
    }

    // Expected connected shell count
    if let Some(exp_shells) = spec.expected_shells {
        let ok = inv.components == exp_shells;
        checked.push(GateCheckEntry {
            name: "spec:expected_shells".into(),
            passed: ok,
            measured: Some(inv.components.to_string()),
            threshold: Some(exp_shells.to_string()),
            provenance: Some("MeshInvariants::components".into()),
            detail: format!("shells {} vs expected {exp_shells}", inv.components),
        });
    }

    // Min wall thickness contract threshold
    if let Some(req_wall) = spec.min_wall_mm {
        match dfm.stats.min_wall_measured_mm {
            Some(meas) => {
                let ok = meas >= req_wall - 1e-4;
                checked.push(GateCheckEntry {
                    name: "spec:min_wall_mm".into(),
                    passed: ok,
                    measured: Some(format!("{meas:.3}mm")),
                    threshold: Some(format!(">={req_wall:.2}mm")),
                    provenance: Some("BVH inward raycast".into()),
                    detail: format!("measured min wall {meas:.3}mm vs >= {req_wall:.2}mm"),
                });
            }
            None => {
                unchecked.push(GateUncheckedEntry {
                    name: "spec:min_wall_mm".into(),
                    reason: "wall thickness measurement was skipped or produced no interior hits".into(),
                });
            }
        }
    }

    // Max overhang area %
    if let Some(max_pct) = spec.max_overhang_area_pct {
        let area = dfm.stats.surface_area_mm2.max(1e-9);
        let pct = 100.0 * dfm.stats.overhang_area_mm2 / area;
        let ok = pct <= max_pct + 1e-6;
        checked.push(GateCheckEntry {
            name: "spec:max_overhang_area_pct".into(),
            passed: ok,
            measured: Some(format!("{pct:.2}%")),
            threshold: Some(format!("<={max_pct:.2}%")),
            provenance: Some("DFM overhang surface share".into()),
            detail: format!("overhang area {pct:.2}% vs <= {max_pct:.2}%"),
        });
    }

    // Brim-aware build volume check
    if let Some(brim) = spec.brim_margin_mm {
        let (fits, part_xy, bed_xy) = check_brim_fit(&aabb, printer, brim);
        checked.push(GateCheckEntry {
            name: "spec:brim_margin_mm".into(),
            passed: fits,
            measured: Some(format!("{:.2}x{:.2}x{:.2}mm", part_xy[0], part_xy[1], sz.z)),
            threshold: Some(format!(
                "{:.2}x{:.2}x{:.2}mm (brim {brim:.2}mm)",
                bed_xy[0], bed_xy[1], printer.build_volume_mm[2]
            )),
            provenance: Some(format!("printer profile '{}'", printer.id)),
            detail: if fits {
                format!("fits build plate with {brim:.2}mm brim margin")
            } else {
                format!("exceeds usable bed {:.1}x{:.1}mm after {brim:.2}mm brim margin", bed_xy[0], bed_xy[1])
            },
        });
    }

    // Active bore metrology probes
    let mut bores_out = Vec::with_capacity(spec.bores.len());
    if !spec.bores.is_empty() {
        let bvh = TriBvh::build(&merged);
        let wall_default = spec.min_wall_mm.unwrap_or(DEFAULT_MIN_WALL_AROUND_MM);
        for b in &spec.bores {
            bores_out.push(probe_declared_bore(
                &merged,
                &bvh,
                b,
                wall_default,
                &mut checked,
                &mut unchecked,
            ));
        }
    }

    let all_passed = checked.iter().all(|c| c.passed);
    let verdict = if all_passed {
        GateVerdict::Pass
    } else {
        GateVerdict::Fail
    };
    let exit_code = if all_passed { 0 } else { 1 };

    Ok(GateReport {
        verdict,
        exit_code,
        printer_id: printer.id.to_string(),
        material_id: material.id.to_string(),
        checked,
        unchecked,
        exclusions: physical_exclusions(),
        bores: bores_out,
        dfm,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profiles::{default_material_for_printer, get_printer};
    use sculta_core::boolean::{boolean_op, BoolOp};
    use sculta_core::primitives::{make_box, make_cylinder};
    use sculta_core::Unit;

    fn wrap_mm(mesh: PolyMesh) -> LoadedInput {
        LoadedInput {
            source_label: "test.sculta".into(),
            is_sculta_source: true,
            mesh_unit: Some(Unit::Millimeter),
            geometry: LoadedGeometry::Mesh(mesh),
        }
    }

    fn make_d_hole_cutter(r: f64, flat_dist: f64, h: f64, segs: usize, op_id: u32) -> PolyMesh {
        let pts: Vec<(f64, f64)> = (0..segs)
            .map(|i| {
                let a = 2.0 * std::f64::consts::PI * (i as f64) / (segs as f64);
                let x = (r * a.cos()).min(flat_dist);
                let y = r * a.sin();
                (x, y)
            })
            .collect();
        sculta_core::primitives::make_extrude_2d(&pts, -0.5 * h, 0.5 * h, op_id).unwrap()
    }

    #[test]
    fn gate_passes_through_blind_and_dhole_with_iso273_and_fasteners() {
        let mut plate = make_box(60.0, 40.0, 10.0, 1);
        plate.translate(Vec3::new(0.0, 0.0, 5.0));

        // 1. M3 medium clearance through-bore (3.4mm) at (-15, 0)
        let mut b_m3 = make_cylinder(1.7, 14.0, 32, 2);
        b_m3.translate(Vec3::new(-15.0, 0.0, 5.0));
        plate = boolean_op(&plate, &b_m3, BoolOp::Difference, None, 2).unwrap();

        // 2. M3_voron blind heat-set insert bore (4.0mm dia, 6.0mm deep from top z=10 down to z=4) at (0, 0)
        let mut b_ins = make_cylinder(2.0, 8.0, 32, 3);
        b_ins.translate(Vec3::new(0.0, 0.0, 8.0));
        plate = boolean_op(&plate, &b_ins, BoolOp::Difference, None, 3).unwrap();

        // 3. D-hole through-bore (dia 8mm -> r=4mm, flat at +3.0mm along +X) at (15, 0)
        let mut b_dhole = make_d_hole_cutter(4.0, 3.0, 14.0, 48, 4);
        b_dhole.translate(Vec3::new(15.0, 0.0, 5.0));
        plate = boolean_op(&plate, &b_dhole, BoolOp::Difference, None, 4).unwrap();

        let spec_json = r#"{
            "units": "mm",
            "bbox_size_mm": [60.0, 40.0, 10.0],
            "bbox_tol_mm": 0.2,
            "expected_shells": 1,
            "min_wall_mm": 1.2,
            "max_overhang_area_pct": 10.0,
            "brim_margin_mm": 5.0,
            "required_checks": ["watertight", "build_volume", "overhangs", "wall_thickness"],
            "bores": [
                {
                    "name": "mount_m3",
                    "center_mm": [-15.0, 0.0, 5.0],
                    "axis": [0.0, 0.0, 1.0],
                    "nominal_diameter_mm": 3.4,
                    "diameter_tol_mm": 0.2,
                    "fastener": { "standard": "iso273:medium", "size": "M3" }
                },
                {
                    "name": "insert_m3",
                    "center_mm": [0.0, 0.0, 10.0],
                    "axis": [0.0, 0.0, -1.0],
                    "nominal_diameter_mm": 4.0,
                    "depth_mm": 6.0,
                    "through": false,
                    "fastener": { "standard": "heat_insert", "size": "M3_voron" }
                },
                {
                    "name": "shaft_d",
                    "center_mm": [15.0, 0.0, 5.0],
                    "axis": [0.0, 0.0, 1.0],
                    "nominal_diameter_mm": 8.0,
                    "diameter_tol_mm": 0.35,
                    "d_flat_mm": 3.0,
                    "d_flat_dir": [1.0, 0.0, 0.0]
                },
                {
                    "name": "unknown_fastener_hole",
                    "center_mm": [-15.0, 0.0, 5.0],
                    "axis": [0.0, 0.0, 1.0],
                    "fastener": { "standard": "iso273:medium", "size": "M7" }
                }
            ]
        }"#;
        let spec = GateSpec::from_json_str(spec_json).unwrap();
        let printer = get_printer("bambu_p1s").unwrap();
        let material = default_material_for_printer(printer);
        let rep = evaluate_gate(&wrap_mm(plate), &spec, printer, material, &DfmOptions::default()).unwrap();

        assert_eq!(rep.verdict, GateVerdict::Pass, "checked={:?}", rep.checked);
        assert_eq!(rep.exit_code, 0);
        assert!(
            rep.unchecked.iter().any(|u| u.name.contains("unknown_fastener_hole") && u.reason.contains("no-guess")),
            "expected M7 to be reported unchecked: {:?}",
            rep.unchecked
        );
        assert!(!rep.exclusions.is_empty());
        let dhole = rep.bores.iter().find(|b| b.name == "shaft_d").unwrap();
        assert!((dhole.measured_diameter_mm.unwrap() - 8.0).abs() < 0.2);
        assert!((dhole.measured_d_flat_mm.unwrap() - 3.0).abs() < 0.2);
    }

    #[test]
    fn gate_catches_breakout_blocked_bore_and_invalid_contracts() {
        // Invalid units contract -> Err (exit 2)
        assert!(GateSpec::from_json_str(r#"{"units":"in"}"#).is_err());
        assert!(GateSpec::from_json_str(r#"{"units":"mm","required_checks":["bogus"]}"#).is_err());

        // Bore placed too close to edge -> breaks out of side of block
        let mut blk = make_box(20.0, 20.0, 10.0, 1);
        blk.translate(Vec3::new(0.0, 0.0, 5.0));
        let mut edge_bore = make_cylinder(2.0, 14.0, 24, 2);
        edge_bore.translate(Vec3::new(9.5, 0.0, 5.0));
        let clipped = boolean_op(&blk, &edge_bore, BoolOp::Difference, None, 2).unwrap();

        let spec = GateSpec::from_json_str(
            r#"{
                "units": "mm",
                "bores": [{
                    "name": "edge_cut",
                    "center_mm": [9.5, 0.0, 5.0],
                    "axis": [0.0, 0.0, 1.0]
                }]
            }"#,
        )
        .unwrap();
        let printer = get_printer("bambu_p1s").unwrap();
        let material = default_material_for_printer(printer);
        let rep = evaluate_gate(&wrap_mm(clipped), &spec, printer, material, &DfmOptions::default()).unwrap();
        assert_eq!(rep.verdict, GateVerdict::Fail);
        assert_eq!(rep.exit_code, 1);
        assert!(!rep.bores[0].passed);
    }
}
