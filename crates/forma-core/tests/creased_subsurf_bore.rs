use forma_core::boolean::{boolean_op, has_self_intersections, BoolOp};
use forma_core::invariants::MeshInvariants;
use forma_core::math::Vec3;
use forma_core::mesh::PolyMesh;
use forma_core::ops::subsurf_catmull_clark_creased;
use forma_core::primitives::{make_box, make_cylinder, make_gear};

#[test]
fn creased_subsurf_preserves_flat_bored_plates_without_cap_folding() {
    let assert_clean_creased = |label: &str, mesh: &PolyMesh, levels: usize, expected_genus: i64| {
        let sub = subsurf_catmull_clark_creased(mesh, levels, Some(55.0), 10);
        let inv = MeshInvariants::compute(&sub);
        assert!(
            inv.watertight && inv.non_manifold_edges == 0 && inv.boundary_edges == 0,
            "{label} lvl={levels} invalid topology: {inv:?}"
        );
        assert_eq!(inv.genus, expected_genus, "{label} lvl={levels} genus mismatch: {inv:?}");
        assert!(
            !has_self_intersections(&sub),
            "{label} lvl={levels} self-intersects after creased subsurf"
        );
        sub
    };

    for segs in [8usize, 32] {
        let plate = make_box(2.0, 2.0, 1.0, 1);
        let bore = make_cylinder(0.4, 2.0, segs, 2);
        let bored = boolean_op(&plate, &bore, BoolOp::Difference, None, 3).expect("plate bore cut");
        for levels in [1usize, 2] {
            let sub = assert_clean_creased(&format!("plate_bore_{segs}"), &bored, levels, 1);
            let bb = sub.aabb();
            assert!((bb.min - Vec3::new(-1.0, -1.0, -0.5)).len() < 1e-6);
            assert!((bb.max - Vec3::new(1.0, 1.0, 0.5)).len() < 1e-6);
        }
    }

    let outer = make_cylinder(1.0, 1.0, 8, 1);
    let inner = make_cylinder(0.4, 2.0, 8, 2);
    let pipe8 = boolean_op(&outer, &inner, BoolOp::Difference, None, 3).expect("pipe8 cut");
    assert_clean_creased("pipe8", &pipe8, 1, 1);
    assert_clean_creased("pipe8", &pipe8, 2, 1);

    let gear8 = make_gear(8, 0.5, 0.4, 20.0, 0.4, 1).expect("gear8");
    assert_clean_creased("gear8", &gear8, 1, 1);

    let micro_plate = make_box(2e-5, 2e-5, 1e-5, 1);
    let micro_bore = make_cylinder(4e-6, 2e-5, 8, 2);
    let micro_bored = boolean_op(&micro_plate, &micro_bore, BoolOp::Difference, None, 3).expect("micro plate bore");
    assert_clean_creased("micro_plate_bore_8", &micro_bored, 1, 1);
}
