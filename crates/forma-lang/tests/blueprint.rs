use forma_core::features::{detect_features, FeatureKind};
use forma_core::units::LengthUnit;
use forma_core::Scene;
use forma_lang::{eval_script, Dialect};

const PI_BOARD: &str = r#"
units("mm")
board = box(85, 56, 1.6, at=(42.5, 28, 0.8))
 | cut(cyl(1.375, 4), at=[(3.5,3.5,0.8), (61.5,3.5,0.8), (3.5,52.5,0.8), (61.5,52.5,0.8)])
board
"#;

fn eval(dialect: Dialect, src: &str) -> Result<Scene, String> {
    let mut s = Scene::new();
    s.strict_manifold = true;
    eval_script(&mut s, dialect, src).map(|_| s)
}

#[test]
fn units_statement_sets_scene_unit() {
    assert_eq!(eval(Dialect::Pipe, "box(1,1,1)").unwrap().unit, LengthUnit::Meter);
    assert_eq!(eval(Dialect::Pipe, "units(\"mm\")\nbox(1,1,1)").unwrap().unit, LengthUnit::Millimeter);
    assert_eq!(eval(Dialect::Pipe, "unit(\"in\")\nbox(1,1,1)").unwrap().unit, LengthUnit::Inch);
    assert_eq!(eval(Dialect::Compact, "units cm\nbox a 1 1 1").unwrap().unit, LengthUnit::Centimeter);
}

#[test]
fn unknown_unit_is_a_clear_error() {
    let err = eval(Dialect::Pipe, "units(\"parsec\")").unwrap_err();
    assert!(err.contains("unknown unit 'parsec'") && err.contains("mm"), "{err}");
}

#[test]
fn pi_board_blueprint_is_in_mm_with_all_mounting_holes() {
    let s = eval(Dialect::Pipe, PI_BOARD).unwrap();
    let feats = detect_features(&s.merged_mesh(None).unwrap());
    assert_eq!(feats.len(), 4, "{feats:?}");
    assert!(feats.iter().all(|f| f.kind == FeatureKind::Hole && f.through && (f.size[0] - 2.75).abs() < 1e-6));

    let svg = s.blueprint_svg_string(None).unwrap();
    assert!(svg.contains(">85 mm<") && svg.contains(">56 mm<") && svg.contains("SIZE: 85 x 56 x 1.6 mm"));
    assert!(!svg.contains(" m<"), "no metre labels in a mm drawing");
    for pos in ["X=3.5  Y=3.5", "X=61.5  Y=3.5", "X=3.5  Y=52.5", "X=61.5  Y=52.5"] {
        assert!(svg.contains(pos), "missing position {pos}");
    }
    assert_eq!(svg.matches("&#216;2.75 mm").count(), 4);
}
