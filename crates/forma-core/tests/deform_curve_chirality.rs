use forma_core::deform::deform_curve;
use forma_core::invariants::MeshInvariants;
use forma_core::math::Vec3;
use forma_core::mesh::PolyMesh;
use smallvec::smallvec;

#[test]
fn deform_curve_preserves_right_handed_chirality_on_all_axes() {
    let mut tet = PolyMesh::new();
    let v0 = tet.add_vert(Vec3::new(0.0, 0.0, 0.0));
    let v1 = tet.add_vert(Vec3::new(4.0, 0.0, 0.0));
    let v2 = tet.add_vert(Vec3::new(0.0, 3.0, 0.0));
    let v3 = tet.add_vert(Vec3::new(0.0, 0.0, 2.0));
    tet.add_face(smallvec![v0, v2, v1], 1, None);
    tet.add_face(smallvec![v0, v1, v3], 1, None);
    tet.add_face(smallvec![v1, v2, v3], 1, None);
    tet.add_face(smallvec![v2, v0, v3], 1, None);

    for (axis, p2) in [
        ('x', Vec3::new(4.0, 0.0, 0.0)),
        ('y', Vec3::new(0.0, 3.0, 0.0)),
        ('z', Vec3::new(0.0, 0.0, 2.0)),
    ] {
        let out = deform_curve(&tet, &[Vec3::ZERO, p2], axis, 2).expect("deform curve");
        let inv = MeshInvariants::compute(&out);
        assert!(inv.watertight && (inv.volume - 4.0).abs() < 1e-4, "axis={axis}: {inv:?}");

        let find_corner = |max_d2: f64, req: [f64; 3]| -> Vec3 {
            out.verts
                .iter()
                .copied()
                .find(|&p| {
                    let mut has = [false; 3];
                    let mut mx = 0.0f64;
                    for &q in &out.verts {
                        let d2 = (p - q).len_sq();
                        mx = mx.max(d2);
                        for (k, r) in req.iter().enumerate() {
                            if (d2 - r).abs() < 1e-3 {
                                has[k] = true;
                            }
                        }
                    }
                    (mx - max_d2).abs() < 1e-3 && has == [true, true, true]
                })
                .expect("corner present")
        };
        let c0 = find_corner(16.0, [4.0, 9.0, 16.0]);
        let c1 = find_corner(25.0, [16.0, 20.0, 25.0]);
        let c2 = find_corner(25.0, [9.0, 13.0, 25.0]);
        let c3 = find_corner(20.0, [4.0, 13.0, 20.0]);
        let det = (c1 - c0).dot((c2 - c0).cross(c3 - c0));
        assert!((det - 24.0).abs() < 1e-4, "axis={axis} flipped chirality: det={det}");
    }
}
