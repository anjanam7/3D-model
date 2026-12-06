use forma_core::boolean::{boolean_op, check_overlapping_components, BoolOp, OverlapCheck};
use forma_core::invariants::MeshInvariants;
use forma_core::primitives::make_box;

#[test]
fn sealed_cavity_containing_solid_is_clear_while_nested_solid_in_solid_overlaps() {
    let outer = make_box(10.0, 10.0, 10.0, 1);
    let cavity = make_box(6.0, 6.0, 6.0, 2);
    let hollow = boolean_op(&outer, &cavity, BoolOp::Difference, None, 3).expect("hollow shell");
    let inner = make_box(2.0, 2.0, 2.0, 4);
    let combined = boolean_op(&hollow, &inner, BoolOp::Union, None, 5).expect("solid in cavity");
    let inv = MeshInvariants::compute(&combined);
    assert!(inv.watertight && inv.non_manifold_edges == 0 && inv.components == 3, "{inv:?}");
    assert!((inv.volume - 792.0).abs() < 1e-4, "expected 792, got {}", inv.volume);
    assert_eq!(check_overlapping_components(&combined), OverlapCheck::Clear);

    let outer12 = make_box(12.0, 12.0, 12.0, 6);
    let mid_hollow = boolean_op(&outer, &cavity, BoolOp::Difference, None, 7).expect("mid hollow");
    let nested = boolean_op(&outer12, &mid_hollow, BoolOp::Difference, None, 8).expect("nested cavity");
    let inv_n = MeshInvariants::compute(&nested);
    assert!(inv_n.watertight && inv_n.components == 3 && (inv_n.volume - 944.0).abs() < 1e-4, "{inv_n:?}");
    assert_eq!(check_overlapping_components(&nested), OverlapCheck::Clear);

    let mut bad = combined;
    bad.append_mesh(&make_box(1.0, 1.0, 1.0, 9));
    assert_eq!(check_overlapping_components(&bad), OverlapCheck::Overlap);
}
