use forma_core::boolean::BoolOp;
use forma_core::features::{detect_features, FeatureKind};
use forma_core::math::Vec3;
use forma_core::render::{render_blueprint_svg_string, render_blueprint_svg_with, BlueprintOptions};
use forma_core::units::LengthUnit;
use forma_core::Scene;

/// 85 x 56 x 1.6 board with its min corner at the origin and one M2.5 mounting hole at (3.5, 3.5).
/// (Multi-hole boards are covered through the language front end in `forma-lang/tests/blueprint.rs`.)
fn board_with_hole() -> Scene {
    let mut s = Scene::new();
    s.strict_manifold = true;
    s.add_box("board", 85.0, 56.0, 1.6, Vec3::new(42.5, 28.0, 0.8)).unwrap();
    s.add_cyl("h", 1.375, 4.0, 32, Vec3::new(3.5, 3.5, 0.8), 'z').unwrap();
    s.boolean_parts("board", "h", BoolOp::Difference, false).unwrap();
    s
}

fn mm_options() -> BlueprintOptions {
    BlueprintOptions { unit: LengthUnit::Millimeter, ..Default::default() }
}

#[test]
fn unit_parse_and_formatting() {
    assert_eq!(LengthUnit::parse("mm").unwrap(), LengthUnit::Millimeter);
    assert_eq!(LengthUnit::parse(" Millimetres ").unwrap(), LengthUnit::Millimeter);
    assert_eq!(LengthUnit::parse("inch").unwrap(), LengthUnit::Inch);
    assert!(LengthUnit::parse("parsec").is_err());
    assert_eq!(LengthUnit::default(), LengthUnit::Meter);

    let mm = LengthUnit::Millimeter;
    assert_eq!(mm.fmt_len(85.0), "85");
    assert_eq!(mm.fmt_len(56.5), "56.5");
    assert_eq!(mm.fmt_len(2.7500000001), "2.75");
    assert_eq!(mm.fmt_len(-0.000001), "0");
    assert_eq!(mm.fmt_len_unit(1.6), "1.6 mm");
    assert_eq!(mm.fmt_volume_unit(7578.231), "7578.2 mm^3");
}

#[test]
fn blueprint_labels_follow_model_unit() {
    let s = board_with_hole();
    let mesh = s.merged_mesh(None).unwrap();

    let svg = render_blueprint_svg_with(&mesh, "board", &mm_options()).unwrap();
    assert!(svg.contains(">85 mm<") && svg.contains(">56 mm<") && svg.contains(">1.6 mm<"), "overall dims must be in mm");
    assert!(svg.contains("SIZE: 85 x 56 x 1.6 mm"));
    assert!(svg.contains("mm^3"));
    assert!(!svg.contains(" m<") && !svg.contains(" m^3") && !svg.contains(" m</"), "no metre labels for a mm model");

    let default_svg = render_blueprint_svg_string(&mesh, "board").unwrap();
    assert!(default_svg.contains(">85 m<"), "unit defaults to metres, matching the exporters");
}

#[test]
fn scene_unit_reaches_blueprint() {
    let mut s = board_with_hole();
    s.unit = LengthUnit::Inch;
    let svg = s.blueprint_svg_string(None).unwrap();
    assert!(svg.contains(">85 in<"), "scene unit must label the drawing");
    let path = std::env::temp_dir().join("forma_unit_blueprint.svg");
    s.export(&path, None).unwrap();
    assert!(std::fs::read_to_string(&path).unwrap().contains(">85 in<"), ".svg export goes through the blueprint writer");
}

#[test]
fn detects_mounting_hole_with_diameter_and_position() {
    let mesh = board_with_hole().merged_mesh(None).unwrap();
    let feats = detect_features(&mesh);
    assert_eq!(feats.len(), 1, "{feats:?}");
    let f = &feats[0];
    assert_eq!((f.kind, f.axis, f.through), (FeatureKind::Hole, 2, true));
    assert!((f.center[0] - 3.5).abs() < 1e-3 && (f.center[1] - 3.5).abs() < 1e-3, "centre {:?}", f.center);
    assert!((f.size[0] - 2.75).abs() < 1e-6, "diameter {}", f.size[0]);
    assert!((f.depth - 1.6).abs() < 1e-6);
}

#[test]
fn blueprint_lists_hole_and_position() {
    let mesh = board_with_hole().merged_mesh(None).unwrap();
    let svg = render_blueprint_svg_with(&mesh, "board", &mm_options()).unwrap();
    assert!(svg.contains("FEATURE SCHEDULE") && svg.contains("units: mm"));
    assert!(svg.contains("&#216;2.75 mm") && svg.contains("X=3.5  Y=3.5") && svg.contains("thru 1.6 mm"));
    assert!(!svg.contains("height=\"900\""), "sheet grows to hold the schedule");

    let plain = render_blueprint_svg_with(&mesh, "board", &BlueprintOptions { features: false, ..mm_options() }).unwrap();
    assert!(!plain.contains("FEATURE SCHEDULE") && plain.contains("height=\"900\""));
}

#[test]
fn plain_box_has_no_features_and_keeps_sheet_size() {
    let mut s = Scene::new();
    s.add_box("b", 4.0, 2.0, 0.4, Vec3::ZERO).unwrap();
    let mesh = s.merged_mesh(None).unwrap();
    assert!(detect_features(&mesh).is_empty());
    let svg = render_blueprint_svg_string(&mesh, "b").unwrap();
    assert!(svg.contains("height=\"900\"") && !svg.contains("FEATURE SCHEDULE"));
}

#[test]
fn blind_pocket_is_not_reported_as_through() {
    let mut s = Scene::new();
    s.add_box("plate", 40.0, 40.0, 10.0, Vec3::new(20.0, 20.0, 5.0)).unwrap();
    // Drill from the top, 4 mm deep (cylinder spans z=6..12 so it leaves a 6 mm floor).
    s.add_cyl("drill", 3.0, 6.0, 32, Vec3::new(20.0, 20.0, 9.0), 'z').unwrap();
    s.boolean_parts("plate", "drill", BoolOp::Difference, false).unwrap();
    let feats = detect_features(&s.merged_mesh(None).unwrap());
    assert_eq!(feats.len(), 1, "{feats:?}");
    assert_eq!(feats[0].kind, FeatureKind::Hole);
    assert!(!feats[0].through);
    assert!((feats[0].depth - 4.0).abs() < 1e-6, "depth {}", feats[0].depth);
}

#[test]
fn rectangular_port_in_a_wall_is_a_cutout() {
    let mut s = Scene::new();
    s.add_box("case", 93.0, 64.0, 24.0, Vec3::new(46.5, 32.0, 12.0)).unwrap();
    s.shell("case", 2.0, true).unwrap();
    // USB-style port through the +X wall, 16 wide (Y) x 8 tall (Z), centred at y=20, z=10.
    s.add_box("port", 6.0, 16.0, 8.0, Vec3::new(93.0, 20.0, 10.0)).unwrap();
    s.boolean_parts("case", "port", BoolOp::Difference, false).unwrap();
    let feats = detect_features(&s.merged_mesh(None).unwrap());
    assert_eq!(feats.len(), 1, "{feats:?}");
    let f = &feats[0];
    assert_eq!((f.kind, f.axis, f.rectangular, f.through), (FeatureKind::Cutout, 0, true, true));
    assert!((f.size[0] - 16.0).abs() < 1e-6 && (f.size[1] - 8.0).abs() < 1e-6, "size {:?}", f.size);
    assert!((f.center[1] - 20.0).abs() < 1e-6 && (f.center[2] - 10.0).abs() < 1e-6, "centre {:?}", f.center);
    assert!((f.depth - 2.0).abs() < 1e-6, "wall thickness {}", f.depth);

    let svg = render_blueprint_svg_with(&s.merged_mesh(None).unwrap(), "case", &mm_options()).unwrap();
    assert!(svg.contains("16 x 8 mm (Y x Z)") && svg.contains("Y=20  Z=10"), "schedule row for the port");
}
