//! Published metric fastener clearance, socket-head, counterbore, and heat-set insert
//! standards (`ISO 273:1979`, `ISO 4762:2004`, `DIN 974-1:1991`, CNC Kitchen / Voron Design).
//!
//! Enforces the no-guess rule: every lookup carries its explicit standard citation, and any
//! requested size absent from the published table is reported as `unchecked` rather than
//! interpolated.

use crate::profiles::{get_heat_insert, HeatInsertSpec};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ClearanceSeries {
    Close,
    Medium,
    Coarse,
}

impl ClearanceSeries {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Close => "close",
            Self::Medium => "medium",
            Self::Coarse => "coarse",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Iso273Spec {
    pub size: &'static str,
    pub nominal_dia_mm: f64,
    pub close_mm: f64,
    pub medium_mm: f64,
    pub coarse_mm: f64,
    pub provenance: &'static str,
}

impl Iso273Spec {
    pub fn clearance_mm(&self, series: ClearanceSeries) -> f64 {
        match series {
            ClearanceSeries::Close => self.close_mm,
            ClearanceSeries::Medium => self.medium_mm,
            ClearanceSeries::Coarse => self.coarse_mm,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Iso4762Spec {
    pub size: &'static str,
    pub nominal_dia_mm: f64,
    pub dk_max_mm: f64,
    pub k_max_mm: f64,
    pub provenance: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Din974Spec {
    pub size: &'static str,
    pub nominal_dia_mm: f64,
    pub counterbore_dia_mm: f64,
    pub counterbore_min_depth_mm: f64,
    pub pilot_clearance_medium_mm: f64,
    pub provenance: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct HeatInsertLookup {
    pub spec: &'static HeatInsertSpec,
    pub provenance: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FastenerMiss {
    pub standard: String,
    pub requested_size: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum FastenerAuditOutcome {
    Checked {
        standard: String,
        size: String,
        passed: bool,
        measured_mm: f64,
        required_mm: f64,
        provenance: String,
        detail: String,
    },
    Unchecked {
        standard: String,
        size: String,
        reason: String,
    },
}

const ISO_273_PROV: &str = "ISO 273:1979 (Fasteners — Clearance holes for bolts and screws)";
const ISO_4762_PROV: &str = "ISO 4762:2004 (Hexagon socket head cap screws)";
const DIN_974_PROV: &str = "DIN 974-1:1991 (Diameters of counterbores for hexagon socket head cap screws)";
const HEAT_INSERT_PROV: &str = "CNC Kitchen / Voron Design heat-set threaded insert reference";

pub const ISO_273_TABLE: &[Iso273Spec] = &[
    Iso273Spec { size: "M2", nominal_dia_mm: 2.0, close_mm: 2.2, medium_mm: 2.4, coarse_mm: 2.6, provenance: ISO_273_PROV },
    Iso273Spec { size: "M2.5", nominal_dia_mm: 2.5, close_mm: 2.7, medium_mm: 2.9, coarse_mm: 3.1, provenance: ISO_273_PROV },
    Iso273Spec { size: "M3", nominal_dia_mm: 3.0, close_mm: 3.2, medium_mm: 3.4, coarse_mm: 3.6, provenance: ISO_273_PROV },
    Iso273Spec { size: "M4", nominal_dia_mm: 4.0, close_mm: 4.3, medium_mm: 4.5, coarse_mm: 4.8, provenance: ISO_273_PROV },
    Iso273Spec { size: "M5", nominal_dia_mm: 5.0, close_mm: 5.3, medium_mm: 5.5, coarse_mm: 5.8, provenance: ISO_273_PROV },
    Iso273Spec { size: "M6", nominal_dia_mm: 6.0, close_mm: 6.4, medium_mm: 6.6, coarse_mm: 7.0, provenance: ISO_273_PROV },
    Iso273Spec { size: "M8", nominal_dia_mm: 8.0, close_mm: 8.4, medium_mm: 9.0, coarse_mm: 10.0, provenance: ISO_273_PROV },
    Iso273Spec { size: "M10", nominal_dia_mm: 10.0, close_mm: 10.5, medium_mm: 11.0, coarse_mm: 12.0, provenance: ISO_273_PROV },
    Iso273Spec { size: "M12", nominal_dia_mm: 12.0, close_mm: 13.0, medium_mm: 13.5, coarse_mm: 14.5, provenance: ISO_273_PROV },
];

pub const ISO_4762_TABLE: &[Iso4762Spec] = &[
    Iso4762Spec { size: "M2", nominal_dia_mm: 2.0, dk_max_mm: 3.8, k_max_mm: 2.0, provenance: ISO_4762_PROV },
    Iso4762Spec { size: "M2.5", nominal_dia_mm: 2.5, dk_max_mm: 4.5, k_max_mm: 2.5, provenance: ISO_4762_PROV },
    Iso4762Spec { size: "M3", nominal_dia_mm: 3.0, dk_max_mm: 5.5, k_max_mm: 3.0, provenance: ISO_4762_PROV },
    Iso4762Spec { size: "M4", nominal_dia_mm: 4.0, dk_max_mm: 7.0, k_max_mm: 4.0, provenance: ISO_4762_PROV },
    Iso4762Spec { size: "M5", nominal_dia_mm: 5.0, dk_max_mm: 8.5, k_max_mm: 5.0, provenance: ISO_4762_PROV },
    Iso4762Spec { size: "M6", nominal_dia_mm: 6.0, dk_max_mm: 10.0, k_max_mm: 6.0, provenance: ISO_4762_PROV },
    Iso4762Spec { size: "M8", nominal_dia_mm: 8.0, dk_max_mm: 13.0, k_max_mm: 8.0, provenance: ISO_4762_PROV },
    Iso4762Spec { size: "M10", nominal_dia_mm: 10.0, dk_max_mm: 16.0, k_max_mm: 10.0, provenance: ISO_4762_PROV },
    Iso4762Spec { size: "M12", nominal_dia_mm: 12.0, dk_max_mm: 18.0, k_max_mm: 12.0, provenance: ISO_4762_PROV },
];

pub const DIN_974_1_TABLE: &[Din974Spec] = &[
    Din974Spec { size: "M3", nominal_dia_mm: 3.0, counterbore_dia_mm: 6.0, counterbore_min_depth_mm: 3.4, pilot_clearance_medium_mm: 3.4, provenance: DIN_974_PROV },
    Din974Spec { size: "M4", nominal_dia_mm: 4.0, counterbore_dia_mm: 8.0, counterbore_min_depth_mm: 4.4, pilot_clearance_medium_mm: 4.5, provenance: DIN_974_PROV },
    Din974Spec { size: "M5", nominal_dia_mm: 5.0, counterbore_dia_mm: 10.0, counterbore_min_depth_mm: 5.4, pilot_clearance_medium_mm: 5.5, provenance: DIN_974_PROV },
    Din974Spec { size: "M6", nominal_dia_mm: 6.0, counterbore_dia_mm: 11.0, counterbore_min_depth_mm: 6.4, pilot_clearance_medium_mm: 6.6, provenance: DIN_974_PROV },
    Din974Spec { size: "M8", nominal_dia_mm: 8.0, counterbore_dia_mm: 15.0, counterbore_min_depth_mm: 8.4, pilot_clearance_medium_mm: 9.0, provenance: DIN_974_PROV },
    Din974Spec { size: "M10", nominal_dia_mm: 10.0, counterbore_dia_mm: 18.0, counterbore_min_depth_mm: 10.4, pilot_clearance_medium_mm: 11.0, provenance: DIN_974_PROV },
    Din974Spec { size: "M12", nominal_dia_mm: 12.0, counterbore_dia_mm: 20.0, counterbore_min_depth_mm: 12.4, pilot_clearance_medium_mm: 13.5, provenance: DIN_974_PROV },
];

fn canonical_metric_size(raw: &str) -> String {
    let trimmed = raw.trim().to_ascii_uppercase().replace('_', ".");
    if trimmed == "M2.5" {
        "M2.5".to_string()
    } else {
        trimmed
    }
}

fn no_guess_err(standard: &str, size: &str) -> FastenerMiss {
    FastenerMiss {
        standard: standard.to_string(),
        requested_size: size.to_string(),
        reason: format!(
            "size '{size}' is absent from published {standard} table (reported unchecked per no-guess rule)"
        ),
    }
}

pub fn lookup_iso273(size: &str, series: ClearanceSeries) -> Result<(f64, &'static str), FastenerMiss> {
    let key = canonical_metric_size(size);
    ISO_273_TABLE
        .iter()
        .find(|s| s.size == key)
        .map(|s| (s.clearance_mm(series), s.provenance))
        .ok_or_else(|| no_guess_err("ISO 273:1979", size))
}

pub fn lookup_iso4762(size: &str) -> Result<&'static Iso4762Spec, FastenerMiss> {
    let key = canonical_metric_size(size);
    ISO_4762_TABLE
        .iter()
        .find(|s| s.size == key)
        .ok_or_else(|| no_guess_err("ISO 4762:2004", size))
}

pub fn lookup_din974(size: &str) -> Result<&'static Din974Spec, FastenerMiss> {
    let key = canonical_metric_size(size);
    DIN_974_1_TABLE
        .iter()
        .find(|s| s.size == key)
        .ok_or_else(|| no_guess_err("DIN 974-1:1991", size))
}

pub fn lookup_heat_insert(spec_id: &str) -> Result<HeatInsertLookup, FastenerMiss> {
    get_heat_insert(spec_id)
        .map(|spec| HeatInsertLookup {
            spec,
            provenance: HEAT_INSERT_PROV,
        })
        .ok_or_else(|| no_guess_err("CNC Kitchen / Voron Heat-Set Insert", spec_id))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FastenerStandardKind {
    Iso273(ClearanceSeries),
    Iso4762,
    Din974_1,
    HeatInsert,
}

pub fn parse_fastener_standard(raw: &str) -> Result<FastenerStandardKind, String> {
    let norm = raw.trim().to_ascii_lowercase().replace(['-', ' '], "_");
    match norm.as_str() {
        "iso273:close" | "iso_273:close" | "iso273_close" => Ok(FastenerStandardKind::Iso273(ClearanceSeries::Close)),
        "iso273" | "iso_273" | "iso273:medium" | "iso_273:medium" | "iso273_medium" => {
            Ok(FastenerStandardKind::Iso273(ClearanceSeries::Medium))
        }
        "iso273:coarse" | "iso_273:coarse" | "iso273_coarse" => {
            Ok(FastenerStandardKind::Iso273(ClearanceSeries::Coarse))
        }
        "iso4762" | "iso_4762" => Ok(FastenerStandardKind::Iso4762),
        "din974" | "din974_1" | "din_974_1" | "din974:1" => Ok(FastenerStandardKind::Din974_1),
        "heat_insert" | "heatset" | "heat_set" | "insert" => Ok(FastenerStandardKind::HeatInsert),
        other => Err(format!(
            "unknown fastener standard '{other}' (expected iso273[:close|medium|coarse], iso4762, din974_1, or heat_insert)"
        )),
    }
}

/// Evaluate a measured bore against a published fastener standard.
/// For heat-set inserts on through-holes (`blind_depth_mm == None`), `available_depth_mm`
/// must carry the measured plate thickness along the bore axis so an insert deeper than the
/// part thickness cannot pass silently.
pub fn validate_fastener_bore(
    standard_str: &str,
    size: &str,
    measured_dia_mm: f64,
    tol_mm: f64,
    available_depth_mm: Option<f64>,
    is_through_hole: bool,
) -> Result<FastenerAuditOutcome, String> {
    let kind = parse_fastener_standard(standard_str)?;
    match kind {
        FastenerStandardKind::Iso273(series) => match lookup_iso273(size, series) {
            Ok((req_dia, prov)) => {
                let passed = measured_dia_mm >= req_dia - tol_mm;
                Ok(FastenerAuditOutcome::Checked {
                    standard: format!("ISO 273 ({})", series.as_str()),
                    size: canonical_metric_size(size),
                    passed,
                    measured_mm: measured_dia_mm,
                    required_mm: req_dia,
                    provenance: prov.to_string(),
                    detail: if passed {
                        format!("measured {measured_dia_mm:.3}mm meets clearance >= {req_dia:.2}mm (-{tol_mm:.2}mm tol)")
                    } else {
                        format!("measured {measured_dia_mm:.3}mm is undersized for clearance {req_dia:.2}mm (tol {tol_mm:.2}mm)")
                    },
                })
            }
            Err(miss) => Ok(FastenerAuditOutcome::Unchecked {
                standard: miss.standard,
                size: miss.requested_size,
                reason: miss.reason,
            }),
        },
        FastenerStandardKind::Iso4762 => match lookup_iso4762(size) {
            Ok(spec) => {
                let dia_ok = measured_dia_mm >= spec.dk_max_mm - tol_mm;
                let depth_ok = available_depth_mm.is_none_or(|d| d >= spec.k_max_mm - tol_mm);
                let passed = dia_ok && depth_ok;
                Ok(FastenerAuditOutcome::Checked {
                    standard: "ISO 4762".into(),
                    size: spec.size.to_string(),
                    passed,
                    measured_mm: measured_dia_mm,
                    required_mm: spec.dk_max_mm,
                    provenance: spec.provenance.to_string(),
                    detail: if passed {
                        format!("head dia {measured_dia_mm:.3}mm >= dk_max {:.2}mm", spec.dk_max_mm)
                    } else if !dia_ok {
                        format!("head bore {measured_dia_mm:.3}mm < ISO 4762 dk_max {:.2}mm", spec.dk_max_mm)
                    } else {
                        format!(
                            "head depth {:.3}mm < ISO 4762 k_max {:.2}mm",
                            available_depth_mm.unwrap_or(0.0),
                            spec.k_max_mm
                        )
                    },
                })
            }
            Err(miss) => Ok(FastenerAuditOutcome::Unchecked {
                standard: miss.standard,
                size: miss.requested_size,
                reason: miss.reason,
            }),
        },
        FastenerStandardKind::Din974_1 => match lookup_din974(size) {
            Ok(spec) => {
                let dia_ok = measured_dia_mm >= spec.counterbore_dia_mm - tol_mm;
                let depth_ok = available_depth_mm.is_none_or(|d| d >= spec.counterbore_min_depth_mm - tol_mm);
                let passed = dia_ok && depth_ok;
                Ok(FastenerAuditOutcome::Checked {
                    standard: "DIN 974-1".into(),
                    size: spec.size.to_string(),
                    passed,
                    measured_mm: measured_dia_mm,
                    required_mm: spec.counterbore_dia_mm,
                    provenance: spec.provenance.to_string(),
                    detail: if passed {
                        format!("counterbore {measured_dia_mm:.3}mm >= {:.2}mm", spec.counterbore_dia_mm)
                    } else if !dia_ok {
                        format!("counterbore {measured_dia_mm:.3}mm < DIN 974-1 {:.2}mm", spec.counterbore_dia_mm)
                    } else {
                        format!(
                            "counterbore depth {:.3}mm < DIN 974-1 {:.2}mm",
                            available_depth_mm.unwrap_or(0.0),
                            spec.counterbore_min_depth_mm
                        )
                    },
                })
            }
            Err(miss) => Ok(FastenerAuditOutcome::Unchecked {
                standard: miss.standard,
                size: miss.requested_size,
                reason: miss.reason,
            }),
        },
        FastenerStandardKind::HeatInsert => match lookup_heat_insert(size) {
            Ok(entry) => {
                let spec = entry.spec;
                let pilot_ok = (measured_dia_mm - spec.pilot_hole_mm).abs() <= tol_mm;
                let depth_ok = match available_depth_mm {
                    Some(d) => d >= spec.blind_depth_mm - tol_mm,
                    None => false,
                };
                let passed = pilot_ok && depth_ok;
                let depth_kind = if is_through_hole { "plate thickness" } else { "blind depth" };
                let detail = if !pilot_ok {
                    format!(
                        "pilot dia {measured_dia_mm:.3}mm outside {} pilot {:.2}mm +- {tol_mm:.2}mm",
                        spec.id, spec.pilot_hole_mm
                    )
                } else if !depth_ok {
                    format!(
                        "{depth_kind} {:.3}mm < {} required depth {:.2}mm",
                        available_depth_mm.unwrap_or(0.0),
                        spec.id,
                        spec.blind_depth_mm
                    )
                } else {
                    format!(
                        "pilot {measured_dia_mm:.3}mm (~{:.2}mm) and {depth_kind} {:.3}mm >= {:.2}mm",
                        spec.pilot_hole_mm,
                        available_depth_mm.unwrap_or(0.0),
                        spec.blind_depth_mm
                    )
                };
                Ok(FastenerAuditOutcome::Checked {
                    standard: "heat_insert".into(),
                    size: spec.id.to_string(),
                    passed,
                    measured_mm: measured_dia_mm,
                    required_mm: spec.pilot_hole_mm,
                    provenance: entry.provenance.to_string(),
                    detail,
                })
            }
            Err(miss) => Ok(FastenerAuditOutcome::Unchecked {
                standard: miss.standard,
                size: miss.requested_size,
                reason: miss.reason,
            }),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn published_tables_carry_provenance_and_enforce_no_guess() {
        assert_eq!(ISO_273_TABLE.len(), 9);
        assert_eq!(ISO_4762_TABLE.len(), 9);
        assert_eq!(DIN_974_1_TABLE.len(), 7);

        let (m3_med, prov) = lookup_iso273("m3", ClearanceSeries::Medium).unwrap();
        assert!((m3_med - 3.4).abs() < 1e-9);
        assert!(prov.contains("ISO 273:1979"));

        let (m8_coarse, _) = lookup_iso273("M8", ClearanceSeries::Coarse).unwrap();
        assert!((m8_coarse - 10.0).abs() < 1e-9);

        let shcs_m4 = lookup_iso4762("m4").unwrap();
        assert!((shcs_m4.dk_max_mm - 7.0).abs() < 1e-9);
        assert!(shcs_m4.provenance.contains("ISO 4762"));

        let din_m5 = lookup_din974("M5").unwrap();
        assert!((din_m5.counterbore_dia_mm - 10.0).abs() < 1e-9);
        assert!(din_m5.provenance.contains("DIN 974-1"));

        // No-guess rule: unlisted sizes return Err instead of interpolating
        let miss = lookup_iso273("M7", ClearanceSeries::Medium).unwrap_err();
        assert!(miss.reason.contains("unchecked") && miss.reason.contains("no-guess"));
        assert!(lookup_din974("M2").is_err());
        assert!(lookup_heat_insert("M9").is_err());

        // Heat-set insert in a thin plate fails even if pilot diameter matches
        let thin_plate = validate_fastener_bore("heat_insert", "M3_voron", 4.0, 0.15, Some(3.0), true).unwrap();
        match thin_plate {
            FastenerAuditOutcome::Checked { passed, detail, .. } => {
                assert!(!passed);
                assert!(detail.contains("plate thickness") && detail.contains("5.00mm"));
            }
            other => panic!("expected checked failure, got {other:?}"),
        }

        // Absent size produces Unchecked rather than failing or guessing
        let unk = validate_fastener_bore("iso273:medium", "M7", 7.4, 0.2, None, true).unwrap();
        assert!(matches!(unk, FastenerAuditOutcome::Unchecked { .. }));
    }
}
