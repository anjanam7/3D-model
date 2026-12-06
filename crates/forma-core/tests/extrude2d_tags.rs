use forma_core::curves::make_extrude_2d_with_holes;
use forma_core::invariants::MeshInvariants;
use forma_core::mesh::PolyMesh;
use forma_core::primitives::make_extrude_2d;

#[test]
fn reversed_extrude_2d_preserves_bottom_at_min_z_and_top_at_max_z() {
    let check_caps = |mesh: &PolyMesh, expected_lo: f64, expected_hi: f64| {
        let inv = MeshInvariants::compute(mesh);
        assert!(inv.watertight && inv.non_manifold_edges == 0 && inv.boundary_edges == 0);
        assert!(inv.signed_volume > 0.0);
        let mut bottom_count = 0usize;
        let mut top_count = 0usize;
        for (fi, f) in mesh.faces.iter().enumerate() {
            let n = mesh.face_normal(fi);
            if f.tags.iter().any(|t| t == "bottom") {
                bottom_count += 1;
                assert!(n.z < -0.9, "bottom normal should point -Z, got {n:?}");
                for &vi in &f.verts {
                    assert!((mesh.verts[vi].z - expected_lo).abs() < 1e-9);
                }
            } else if f.tags.iter().any(|t| t == "top") {
                top_count += 1;
                assert!(n.z > 0.9, "top normal should point +Z, got {n:?}");
                for &vi in &f.verts {
                    assert!((mesh.verts[vi].z - expected_hi).abs() < 1e-9);
                }
            }
        }
        assert!(bottom_count > 0 && top_count > 0);
    };

    let ccw_sq = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];
    let cw_sq = [(0.0, 0.0), (0.0, 2.0), (2.0, 2.0), (2.0, 0.0)];
    let hole = vec![(0.5, 0.5), (1.5, 0.5), (1.5, 1.5), (0.5, 1.5)];

    check_caps(&make_extrude_2d(&ccw_sq, 2.0, 0.0, 0).expect("rev ccw"), 0.0, 2.0);
    check_caps(&make_extrude_2d(&cw_sq, -1.0, -5.0, 0).expect("rev cw"), -5.0, -1.0);
    check_caps(&make_extrude_2d_with_holes(&ccw_sq, &[hole], 2.0, 0.0, 0).expect("rev holes"), 0.0, 2.0);
}
