use forma_core::invariants::{lint_part_invariants, LintOptions, MeshInvariants};
use forma_core::ops::extrude_faces;
use forma_core::primitives::make_box;
use forma_core::selector::FaceSelector;

#[test]
fn zero_distance_extrude_is_clean_noop_without_degenerate_walls() {
    let b = make_box(2.0, 2.0, 1.0, 0);
    let out = extrude_faces(&b, &FaceSelector::Top, 0.0, None, 1).expect("zero distance extrude");
    assert_eq!(out.verts.len(), b.verts.len());
    assert_eq!(out.faces.len(), b.faces.len());
    let inv = MeshInvariants::compute(&out);
    assert!(inv.watertight && inv.non_manifold_edges == 0 && inv.boundary_edges == 0);
    assert_eq!(inv.degenerate_faces, 0);
    assert!((inv.volume - 4.0).abs() < 1e-9);

    let mut findings = Vec::new();
    lint_part_invariants("box", &inv, 1, LintOptions::default(), &mut findings);
    assert!(
        !findings.iter().any(|f| f.code == "DEGENERATE_FACES"),
        "zero-distance extrude should not emit degenerate wall faces: {findings:?}"
    );

    let out_eps = extrude_faces(&b, &FaceSelector::Top, -1e-16, None, 1).expect("eps extrude");
    assert_eq!(out_eps.faces.len(), b.faces.len());
    assert!(extrude_faces(&b, &FaceSelector::Top, f64::NAN, None, 1).is_err());
    assert!(extrude_faces(&b, &FaceSelector::Tag("missing".into()), 0.0, None, 1).is_err());
}
