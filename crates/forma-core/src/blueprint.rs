//! Feature annotations for `forma draw` blueprints: ordinate position dimensions on the
//! orthographic views plus a feature schedule table listing every hole and cutout.
//!
//! Positions are always measured from the part's minimum bounding-box corner so a drawing can be
//! checked against a datum (e.g. a board's lower-left corner) without any mental offsets.

use crate::features::{Feature, FeatureKind};
use crate::math::{Aabb, Vec3};
use crate::units::Unit;

const AXIS_NAMES: [&str; 3] = ["X", "Y", "Z"];
const VIEW_NAMES: [&str; 3] = ["RIGHT (Y-Z)", "FRONT (X-Z)", "TOP (X-Y)"];
const FONT: &str = "ui-monospace, Menlo, monospace";

/// Most ordinate labels drawn per direction in one view; the schedule always lists everything.
const MAX_ORDINATES: usize = 10;
/// Schedule rows drawn before the remainder is summarised.
pub(crate) const MAX_SCHEDULE_ROWS: usize = 40;
const ROW_H: f64 = 17.0;

/// Decimal places that are meaningful for a length in `unit` (0.01 mm, 0.001 cm, ...).
fn length_decimals(unit: Unit) -> usize {
    match unit {
        Unit::Micrometer => 1,
        Unit::Millimeter => 2,
        Unit::Centimeter | Unit::Inch => 3,
        Unit::Meter | Unit::Foot => 4,
    }
}

fn volume_decimals(unit: Unit) -> usize {
    match unit {
        Unit::Micrometer => 0,
        Unit::Millimeter => 1,
        Unit::Centimeter | Unit::Inch => 2,
        Unit::Meter | Unit::Foot => 4,
    }
}

fn trim_decimals(v: f64, decimals: usize) -> String {
    let s = format!("{v:.decimals$}");
    let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s };
    if s == "-0" { "0".into() } else { s }
}

/// Length without the unit suffix, trailing zeros trimmed (`85`, `56.5`, `2.75`).
pub(crate) fn fmt_len(unit: Unit, v: f64) -> String {
    trim_decimals(v, length_decimals(unit))
}

/// Length with the unit suffix (`85 mm`).
pub(crate) fn fmt_len_unit(unit: Unit, v: f64) -> String {
    format!("{} {unit}", fmt_len(unit, v))
}

/// Volume with the cubed unit suffix (`21350.5 mm^3`).
pub(crate) fn fmt_volume_unit(unit: Unit, v: f64) -> String {
    format!("{} {unit}^3", trim_decimals(v, volume_decimals(unit)))
}

/// Stable labels (`H1`.., `C1`..) in feature order.
pub(crate) fn feature_ids(features: &[Feature]) -> Vec<String> {
    let (mut h, mut c) = (0, 0);
    features
        .iter()
        .map(|f| match f.kind {
            FeatureKind::Hole => {
                h += 1;
                format!("H{h}")
            }
            FeatureKind::Cutout => {
                c += 1;
                format!("C{c}")
            }
        })
        .collect()
}

/// Extra drawing height needed below the main sheet for the feature schedule.
pub(crate) fn schedule_height(n_features: usize) -> f64 {
    if n_features == 0 {
        return 0.0;
    }
    let rows = n_features.min(MAX_SCHEDULE_ROWS) + usize::from(n_features > MAX_SCHEDULE_ROWS);
    76.0 + rows as f64 * ROW_H
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;")
}

/// Which orthographic view to annotate and how it is scaled.
#[derive(Clone, Copy)]
pub(crate) struct ViewSpec<'a> {
    /// Model axis the view looks along (0 = X/RIGHT, 1 = Y/FRONT, 2 = Z/TOP).
    pub axis: usize,
    pub bb: &'a Aabb,
    pub unit: Unit,
    /// Pixels per model unit.
    pub scale: f64,
}

/// Crosshair + tag on every feature seen along `axis`, and ordinate dimensions (distance from the
/// part's min corner) for their centres. `proj` maps a model point to view pixels.
pub(crate) fn view_annotations(
    out: &mut String,
    features: &[Feature],
    ids: &[String],
    view: &ViewSpec,
    proj: &dyn Fn(Vec3) -> (f64, f64),
) {
    let ViewSpec { axis, bb, unit, scale } = *view;
    let mine: Vec<(&Feature, &String)> = features.iter().zip(ids).filter(|(f, _)| f.axis == axis).collect();
    if mine.is_empty() {
        return;
    }
    // Horizontal / vertical model axes of this orthographic view (see `render` view table).
    let (ha, va) = match axis {
        0 => (1, 2),
        1 => (0, 2),
        _ => (0, 1),
    };
    let ((x0, y0), (x1, y1)) = (proj(bb.min), proj(bb.max));
    let (left, top, bottom) = (x0.min(x1), y0.min(y1), y0.max(y1));
    let bmin = bb.min.to_array();

    out.push_str(&format!(
        r##"<g font-family="{FONT}" font-size="10" fill="#dc2626" stroke="#dc2626" stroke-width="1">
"##
    ));
    for (f, id) in &mine {
        let (sx, sy) = proj(Vec3::from_array(f.center));
        out.push_str(&format!(
            r#"<line x1="{:.1}" y1="{sy:.1}" x2="{:.1}" y2="{sy:.1}"/><line x1="{sx:.1}" y1="{:.1}" x2="{sx:.1}" y2="{:.1}"/>"#,
            sx - 4.0,
            sx + 4.0,
            sy - 4.0,
            sy + 4.0
        ));
        // Holes: tag beside the circle. Cutouts: tag centred above the outline.
        let (tx, ty, anchor) = match f.kind {
            FeatureKind::Hole => {
                let r = (0.5 * f.size[0] * scale).max(3.0);
                (sx + r + 2.0, sy - r - 2.0, "start")
            }
            FeatureKind::Cutout => (sx, sy - (0.5 * f.size_along(va) * scale).max(3.0) - 3.0, "middle"),
        };
        out.push_str(&format!(
            r#"<text x="{tx:.1}" y="{ty:.1}" text-anchor="{anchor}" stroke="none" font-weight="700">{id}</text>"#
        ));
        out.push('\n');
    }

    // Horizontal ordinates: distance from the left edge, labels above the part.
    let centres: Vec<(f64, f64, f64, f64)> = mine
        .iter()
        .map(|(f, _)| {
            let (sx, sy) = proj(Vec3::from_array(f.center));
            (sx, sy, f.center[ha] - bmin[ha], f.center[va] - bmin[va])
        })
        .collect();
    let hs = distinct(centres.iter().map(|c| (c.0, c.2, c.1)), f64::max);
    let base_y = top - 20.0;
    out.push_str(&format!(
        r#"<line x1="{left:.1}" y1="{base_y:.1}" x2="{:.1}" y2="{base_y:.1}" stroke-opacity="0.5"/><circle cx="{left:.1}" cy="{base_y:.1}" r="2" stroke="none"/>"#,
        hs.last().map_or(left, |h| h.0.max(left))
    ));
    let mut last_top_row_x = f64::NEG_INFINITY;
    for &(sx, d, far_y) in hs.iter().take(MAX_ORDINATES) {
        // Labels closer than ~30 px would overprint: put the next one on a second row.
        let row = usize::from(sx - last_top_row_x < 30.0);
        if row == 0 {
            last_top_row_x = sx;
        }
        out.push_str(&format!(
            r#"<line x1="{sx:.1}" y1="{:.1}" x2="{sx:.1}" y2="{base_y:.1}" stroke-opacity="0.5"/><line x1="{sx:.1}" y1="{base_y:.1}" x2="{sx:.1}" y2="{far_y:.1}" stroke-opacity="0.25" stroke-dasharray="3,3"/><text x="{sx:.1}" y="{:.1}" text-anchor="middle" stroke="none">{}</text>"#,
            base_y - 4.0,
            base_y - 6.0 - 11.0 * row as f64,
            fmt_len(unit, d)
        ));
    }
    out.push('\n');

    // Vertical ordinates: distance from the bottom edge, labels left of the part.
    let vs = distinct(centres.iter().map(|c| (c.1, c.3, c.0)), f64::max);
    let base_x = left - 20.0;
    out.push_str(&format!(
        r#"<line x1="{base_x:.1}" y1="{:.1}" x2="{base_x:.1}" y2="{bottom:.1}" stroke-opacity="0.5"/><circle cx="{base_x:.1}" cy="{bottom:.1}" r="2" stroke="none"/>"#,
        vs.first().map_or(bottom, |v| v.0.min(bottom))
    ));
    let mut last_y = f64::NEG_INFINITY;
    for &(sy, d, far_x) in vs.iter().take(MAX_ORDINATES) {
        out.push_str(&format!(
            r#"<line x1="{base_x:.1}" y1="{sy:.1}" x2="{:.1}" y2="{sy:.1}" stroke-opacity="0.5"/><line x1="{:.1}" y1="{sy:.1}" x2="{far_x:.1}" y2="{sy:.1}" stroke-opacity="0.25" stroke-dasharray="3,3"/>"#,
            base_x + 4.0,
            base_x + 4.0
        ));
        // Keep every tick but skip a label that would overprint the previous one.
        if sy - last_y >= 11.0 {
            last_y = sy;
            out.push_str(&format!(
                r#"<text x="{:.1}" y="{:.1}" text-anchor="end" stroke="none">{}</text>"#,
                base_x - 4.0,
                sy + 3.5,
                fmt_len(unit, d)
            ));
        }
    }
    out.push_str("\n</g>\n");
}

/// Sorted `(pixel, value, other)` triples with same-pixel duplicates merged; `other` is combined
/// with `pick` so a shared extension line reaches the farthest feature.
fn distinct(items: impl Iterator<Item = (f64, f64, f64)>, pick: fn(f64, f64) -> f64) -> Vec<(f64, f64, f64)> {
    let mut v: Vec<(f64, f64, f64)> = items.collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<(f64, f64, f64)> = Vec::with_capacity(v.len());
    for t in v {
        match out.last_mut() {
            Some(last) if (last.0 - t.0).abs() < 0.5 => last.2 = pick(last.2, t.2),
            _ => out.push(t),
        }
    }
    out
}

/// Feature schedule table drawn below the main sheet starting at `y0`.
pub(crate) fn schedule_svg(features: &[Feature], ids: &[String], bb: &Aabb, unit: Unit, y0: f64) -> String {
    let bmin = bb.min.to_array();
    let rows = features.len().min(MAX_SCHEDULE_ROWS);
    let panel_h = schedule_height(features.len()) - 20.0;
    let mut s = String::new();
    s.push_str(&format!(
        r##"<g font-family="{FONT}" fill="#0f172a">
<rect x="20" y="{:.1}" width="1160" height="{panel_h:.1}" fill="#ffffff" stroke="#1e293b" stroke-width="1.5"/>
<text x="36" y="{:.1}" font-size="13" font-weight="700">FEATURE SCHEDULE</text>
<text x="1164" y="{:.1}" text-anchor="end" font-size="11" fill="#475569">centres measured from part min corner (X0 Y0 Z0) | units: {unit}</text>
"##,
        y0 + 6.0,
        y0 + 28.0,
        y0 + 28.0
    ));
    let hy = y0 + 50.0;
    s.push_str(&format!(
        r##"<line x1="36" y1="{:.1}" x2="1164" y2="{:.1}" stroke="#1e293b"/>
<g font-size="11" font-weight="700" fill="#475569"><text x="40" y="{hy:.1}">ID</text><text x="100" y="{hy:.1}">TYPE</text><text x="200" y="{hy:.1}">SIZE</text><text x="420" y="{hy:.1}">POSITION</text><text x="680" y="{hy:.1}">DEPTH</text><text x="860" y="{hy:.1}">VIEW</text></g>
"##,
        hy + 5.0,
        hy + 5.0
    ));
    s.push_str(r#"<g font-size="11">"#);
    for (i, (f, id)) in features.iter().zip(ids).take(rows).enumerate() {
        let y = hy + 5.0 + ROW_H * (i as f64 + 1.0) - 3.0;
        let (ua, va) = f.plane_axes();
        let (kind, size) = match f.kind {
            FeatureKind::Hole => ("HOLE", format!("&#216;{} {unit}", fmt_len(unit, f.size[0]))),
            FeatureKind::Cutout => (
                "CUTOUT",
                format!(
                    "{} x {} {unit} ({} x {}){}",
                    fmt_len(unit, f.size[0]),
                    fmt_len(unit, f.size[1]),
                    AXIS_NAMES[ua],
                    AXIS_NAMES[va],
                    if f.rectangular { "" } else { " bbox" }
                ),
            ),
        };
        let pos = format!(
            "{}={}  {}={}",
            AXIS_NAMES[ua],
            fmt_len(unit, f.center[ua] - bmin[ua]),
            AXIS_NAMES[va],
            fmt_len(unit, f.center[va] - bmin[va])
        );
        let depth = format!("{} {}", if f.through { "thru" } else { "blind" }, fmt_len_unit(unit, f.depth));
        s.push_str(&format!(
            r##"<text x="40" y="{y:.1}" font-weight="700" fill="#dc2626">{}</text><text x="100" y="{y:.1}">{kind}</text><text x="200" y="{y:.1}">{size}</text><text x="420" y="{y:.1}">{pos}</text><text x="680" y="{y:.1}">{depth}</text><text x="860" y="{y:.1}">{} along {}</text>
"##,
            xml_escape(id),
            VIEW_NAMES[f.axis],
            AXIS_NAMES[f.axis]
        ));
    }
    if features.len() > rows {
        let y = hy + 5.0 + ROW_H * (rows as f64 + 1.0) - 3.0;
        s.push_str(&format!(
            r##"<text x="40" y="{y:.1}" fill="#475569">... +{} more not shown</text>"##,
            features.len() - rows
        ));
    }
    s.push_str("</g></g>\n");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_are_trimmed_and_unit_scaled() {
        assert_eq!(fmt_len(Unit::Millimeter, 85.0), "85");
        assert_eq!(fmt_len(Unit::Millimeter, 56.5), "56.5");
        assert_eq!(fmt_len(Unit::Millimeter, 2.7500000001), "2.75");
        assert_eq!(fmt_len(Unit::Millimeter, -0.000001), "0");
        assert_eq!(fmt_len(Unit::Meter, 0.12345678), "0.1235");
        assert_eq!(fmt_len_unit(Unit::Millimeter, 1.6), "1.6 mm");
        assert_eq!(fmt_len_unit(Unit::Inch, 3.0), "3 in");
        assert_eq!(fmt_volume_unit(Unit::Millimeter, 7578.231), "7578.2 mm^3");
    }
}
