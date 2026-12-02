//! `--strict` must only pass valid solids: closed, positive volume, shells that stand clear of each other.
//! These are the scripts from issue #1 plus the legal cases that must keep passing.

use forma_core::{MeshInvariants, Observation, Scene};
use forma_lang::{eval_script, Dialect};

fn eval(src: &str, strict: bool) -> (Scene, Result<Observation, String>) {
    let mut scene = Scene::new();
    scene.strict_manifold = strict;
    let res = eval_script(&mut scene, Dialect::Pipe, src);
    (scene, res)
}

fn part(scene: &Scene, name: &str) -> MeshInvariants {
    MeshInvariants::compute(scene.get_part(name).unwrap())
}

fn assert_volume(inv: &MeshInvariants, expected: f64) {
    assert!((inv.volume - expected).abs() < 1e-4, "vol={} expected {expected}", inv.volume);
}

#[test]
fn strict_rejects_overlapping_pattern_copies_and_rolls_back() {
    let (scene, res) = eval("p = box(1,1,1) | pattern_linear(3, step=(0.5,0,0), union=false)", true);
    let err = res.unwrap_err();
    assert!(err.contains("shells overlap or touch"), "{err}");
    assert!(scene.part_names().is_empty(), "failed strict eval must leave no part behind");
}

#[test]
fn strict_rejects_overlapping_radial_copies_with_union_false() {
    let (_, res) = eval("p = cyl(1,0.2,segs=12) | pattern_radial(6, union=false)", true);
    assert!(res.unwrap_err().contains("shells overlap or touch"));
}

#[test]
fn strict_rejects_touching_copies_with_union_false() {
    for step in ["(1,0,0)", "(1,1,0)", "(1,1,1)"] {
        let (_, res) = eval(&format!("p = box(1,1,1) | pattern_linear(2, step={step}, union=false)"), true);
        assert!(res.is_err(), "touching copies with step {step} passed strict");
    }
}

#[test]
fn strict_rejects_zero_volume_primitives() {
    for src in ["p = box(0,1,1)", "p = box(1,0,1)", "p = box(1,1,0)"] {
        let (scene, res) = eval(src, true);
        let err = res.unwrap_err();
        assert!(err.contains("zero-volume"), "{src}: {err}");
        assert!(scene.part_names().is_empty());
    }
}

#[test]
fn a_tiny_but_real_solid_still_passes_strict() {
    let (scene, res) = eval("p = box(0.001,0.001,0.001)", true);
    res.unwrap();
    assert!(part(&scene, "p").volume > 0.0);
}

#[test]
fn pattern_default_unions_overlapping_copies_into_one_solid() {
    // Issue #1: the true union volume of three unit cubes stepped by 0.5 is 2.0, not 3.0.
    let (scene, res) = eval("p = box(1,1,1) | pattern_linear(3, step=(0.5,0,0))", true);
    res.unwrap();
    let inv = part(&scene, "p");
    assert_volume(&inv, 2.0);
    assert_eq!(inv.components, 1);
}

#[test]
fn pattern_default_unions_touching_copies_into_one_solid() {
    let (scene, res) = eval("p = box(1,1,1) | pattern_linear(3, step=(1,0,0))", true);
    res.unwrap();
    let inv = part(&scene, "p");
    assert_volume(&inv, 3.0);
    assert_eq!(inv.components, 1);
}

#[test]
fn pattern_default_unions_overlapping_radial_copies() {
    // Issue #1 used cyl(1,0.2): six copies about the same axis are one disc, not six.
    // Twelve segments keep the boolean quick in a debug build; the area of a 12-gon of radius 1 is 3.
    let (scene, res) = eval("p = cyl(1,0.2,segs=12) | pattern_radial(6, r=0)", true);
    res.unwrap();
    let inv = part(&scene, "p");
    assert_volume(&inv, 3.0 * 0.2);
    assert_eq!(inv.components, 1);
}

#[test]
fn pattern_default_keeps_separated_copies_as_separate_shells() {
    let (scene, res) = eval("p = box(1,1,1) | pattern_linear(3, step=(2,0,0))", true);
    res.unwrap();
    let inv = part(&scene, "p");
    assert_volume(&inv, 3.0);
    assert_eq!(inv.components, 3);
}

#[test]
fn explicit_union_flag_is_obeyed() {
    let (scene, res) = eval("p = box(1,1,1) | pattern_linear(3, step=(2,0,0), union=true)", true);
    res.unwrap();
    assert_eq!(part(&scene, "p").components, 3, "disjoint copies stay three shells even when unioned");
    let (scene, res) = eval("p = box(1,1,1) | pattern_linear(3, step=(0.5,0,0), true)", true);
    res.unwrap();
    assert_volume(&part(&scene, "p"), 2.0);
}

#[test]
fn many_overlapping_copies_past_the_union_limit_say_what_to_do() {
    let (_, res) = eval("p = box(1,1,1) | pattern_linear(40, step=(0.5,0,0))", false);
    let err = res.unwrap_err();
    assert!(err.contains("limit (32)") && err.contains("union=false"), "{err}");
    // The escape hatch still works outside strict mode.
    let (scene, res) = eval("p = box(1,1,1) | pattern_linear(40, step=(0.5,0,0), union=false)", false);
    res.unwrap();
    assert_eq!(part(&scene, "p").components, 40);
}

#[test]
fn a_part_with_a_cavity_still_passes_strict() {
    let (scene, res) = eval("p = box(4,4,4) | cut(box(2,2,2))", true);
    res.unwrap();
    let inv = part(&scene, "p");
    assert_eq!(inv.components, 2, "outer shell plus the cavity shell");
    assert_volume(&inv, 64.0 - 8.0);
}

#[test]
fn non_strict_keeps_the_part_but_warns() {
    let (scene, res) = eval("p = box(1,1,1) | pattern_linear(3, step=(0.5,0,0), union=false)", false);
    let obs = res.unwrap();
    assert!(obs.warnings.iter().any(|w| w.contains("overlap")), "{:?}", obs.warnings);
    assert_eq!(part(&scene, "p").components, 3);

    let (_, res) = eval("p = box(0,1,1)", false);
    let obs = res.unwrap();
    assert!(obs.warnings.iter().any(|w| w.contains("zero volume")), "{:?}", obs.warnings);

    let (_, res) = eval("p = box(1,1,1) | pattern_linear(3, step=(2,0,0))", false);
    assert!(res.unwrap().warnings.is_empty());
}
