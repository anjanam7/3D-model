use forma_core::invariants::{lint_part_invariants, LintOptions, MeshInvariants};
use forma_core::math::Vec3;
use forma_core::primitives::make_box;

#[test]
fn degenerate_faces_threshold_is_scale_invariant_across_units() {
    for scale in [5e-7, 1e-5, 1e-3, 1.0, 1e3, 1e6] {
        let b = make_box(scale, scale, scale, 0);
        let inv = MeshInvariants::compute(&b);
        assert_eq!(inv.degenerate_faces, 0, "cube at scale {scale:e} flagged false degenerate_faces");
        let mut findings = Vec::new();
        lint_part_invariants("cube", &inv, 1, LintOptions::default(), &mut findings);
        assert!(
            !findings.iter().any(|f| f.code == "DEGENERATE_FACES"),
            "cube at scale {scale:e} emitted DEGENERATE_FACES: {findings:?}"
        );
    }

    let mut prev_degen = None;
    for scale in [1e-5, 1.0, 1e3, 1e6] {
        let mut b = make_box(scale, scale, scale, 0);
        let base = b.verts.len();
        b.add_vert(Vec3::new(0.0, 0.0, 0.0));
        b.add_vert(Vec3::new(scale * 1e-7, 0.0, 0.0));
        b.add_vert(Vec3::new(0.0, scale * 1e-7, 0.0));
        b.add_face(vec![base, base + 1, base + 2], 1, None);
        let inv = MeshInvariants::compute(&b);
        assert_eq!(inv.degenerate_faces, 1, "micro-sliver should be detected at scale {scale:e}");
        if let Some(prev) = prev_degen {
            assert_eq!(inv.degenerate_faces, prev);
        }
        prev_degen = Some(inv.degenerate_faces);
    }
}
