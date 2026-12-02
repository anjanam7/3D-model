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
fn strict_rejects_a_sheet_so_thin_it_has_no_volume_to_speak_of() {
    // 1e-12 thick: the volume is below 1e-9 of the bounding box diagonal cubed.
    let (_, res) = eval("p = box(1,1,0.000000000001)", true);
    assert!(res.unwrap_err().contains("zero-volume"));
}

#[test]
fn strict_rejects_a_part_flattened_to_nothing_without_blaming_a_primitive() {
    let (_, res) = eval("p = box(1,1,1) | scale(1,1,0)", true);
    let err = res.unwrap_err();
    assert!(err.contains("zero-volume") && err.contains("scale"), "{err}");
}

#[test]
fn distant_and_elongated_solids_are_not_mistaken_for_zero_volume() {
    // The volume floor looks at thickness (volume / surface area), not at the bounding box, so parts
    // that are spread out or long and thin still pass.
    for src in [
        "p = box(1,1,1) | pattern_linear(2, step=(10000,0,0))",
        "p = box(1,1,1) | pattern_linear(64, step=(1000,0,0))",
        "p = box(1000,1,0.001)",
        "p = box(100000,1,1)",
        "p = tube([(0,0,0),(100,0,0)], r=0.001)",
    ] {
        let (scene, res) = eval(src, true);
        res.unwrap_or_else(|e| panic!("{src}: {e}"));
        assert!(part(&scene, "p").volume > 0.0);
    }
}

#[test]
fn a_tiny_but_real_solid_still_passes_strict() {
    // The floor is relative to the part's own size, so small units are not mistaken for zero.
    for src in ["p = box(0.001,0.001,0.001)", "p = box(1,1,0.0001)", "p = box(0.000001,0.000001,0.000001)"] {
        let (scene, res) = eval(src, true);
        res.unwrap_or_else(|e| panic!("{src}: {e}"));
        assert!(part(&scene, "p").volume > 0.0);
    }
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
fn explicit_union_true_is_obeyed_even_when_the_copies_are_apart() {
    // Disjoint copies give the same mesh either way. The union path has a lower copy limit (32, against
    // 64), so a count of 40 shows which path ran: a union by default would not be asked for it.
    let (scene, res) = eval("p = box(1,1,1) | pattern_linear(40, step=(2,0,0))", true);
    res.unwrap();
    assert_eq!(part(&scene, "p").components, 40);
    for src in [
        "p = box(1,1,1) | pattern_linear(40, step=(2,0,0), union=true)",
        "p = box(1,1,1) | pattern_linear(40, (2,0,0), true)",
        "p = cyl(0.05,0.1) | move(1,0,0) | pattern_radial(40, union=true)",
        "p = cyl(0.05,0.1) | move(1,0,0) | pattern_radial(40, true)",
    ] {
        let err = eval(src, true).1.unwrap_err();
        assert!(err.contains("limit (32)"), "{src}: {err}");
    }
    let (scene, res) = eval("p = cyl(0.05,0.1) | move(1,0,0) | pattern_radial(40)", true);
    res.unwrap();
    assert_eq!(part(&scene, "p").components, 40);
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
fn strict_rejects_copies_that_meet_at_a_point_even_after_the_default_union() {
    // A union cannot merge solids that touch at one point: the result keeps a pinch vertex. Strict
    // names the problem instead of passing it.
    for src in [
        "p = sphere(1) | pattern_linear(2, step=(2,0,0))",
        "p = box(1,1,1) | pattern_linear(2, step=(1,1,1))",
        "p = box(1,1,1) | pattern_linear(2, step=(1,1,1), union=true)",
    ] {
        let err = eval(src, true).1.unwrap_err();
        assert!(err.contains("shells overlap or touch") && err.contains("edge or a point"), "{src}: {err}");
    }
}

#[test]
fn the_message_gives_each_case_its_own_fix() {
    let err = eval("p = box(1,1,1) | pattern_linear(3, step=(0.5,0,0), union=false)", true).1.unwrap_err();
    assert!(err.contains("If they overlap") && err.contains("union them"), "{err}");
    assert!(err.contains("If they only meet at an edge or a point") && err.contains("move them apart"), "{err}");
}

#[test]
fn the_spec_agents_read_names_the_pattern_ops_and_their_default() {
    for needle in ["pattern_linear", "pattern_radial", "union=false", "strict"] {
        assert!(forma_lang::SPEC_PIPE.contains(needle), "SPEC_PIPE lacks {needle}");
    }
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
