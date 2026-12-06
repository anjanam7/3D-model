use forma_core::boolean::has_self_intersections;
use forma_core::invariants::MeshInvariants;
use forma_core::primitives::make_loft_ext;

#[test]
fn hollow_loft_handles_high_sampling_and_rejects_collapsing_thickness() {
    let sq4 = vec![(-4.0, -4.0), (4.0, -4.0), (4.0, 4.0), (-4.0, 4.0)];
    let sq1 = vec![(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let rect4 = vec![(-4.0, -1.0), (4.0, -1.0), (4.0, 1.0), (-4.0, 1.0)];

    let mut prev_vol: Option<f64> = None;
    for segs in [8usize, 16, 25, 30, 32, 64] {
        let m = make_loft_ext(&[(0.0, sq4.clone()), (3.0, sq1.clone())], segs, 0.5, true, 1)
            .unwrap_or_else(|e| panic!("taper hollow loft segs={segs} failed: {e}"));
        let inv = MeshInvariants::compute(&m);
        assert!(
            inv.watertight && inv.non_manifold_edges == 0 && inv.boundary_edges == 0 && inv.genus == 1,
            "invalid invariants at segs={segs}: {inv:?}"
        );
        assert!(!has_self_intersections(&m), "self-intersection at segs={segs}");
        if segs == 8 || segs == 32 || segs == 64 {
            if let Some(v) = prev_vol {
                assert!((inv.volume - v).abs() < 1e-4, "volume drift at segs={segs}: {} vs {v}", inv.volume);
            }
            prev_vol = Some(inv.volume);
        }
    }

    let straight = make_loft_ext(&[(0.0, sq1.clone()), (2.0, sq1.clone())], 32, 0.5, true, 2)
        .expect("straight square hollow loft");
    let inv_s = MeshInvariants::compute(&straight);
    assert!(inv_s.watertight && inv_s.genus == 1 && !has_self_intersections(&straight));
    assert!((inv_s.volume - 6.0).abs() < 1e-4, "expected vol 6.0, got {}", inv_s.volume);

    let rect_taper = make_loft_ext(&[(0.0, rect4), (3.0, sq1)], 32, 0.4, true, 3)
        .expect("rect-to-square hollow loft");
    let inv_r = MeshInvariants::compute(&rect_taper);
    assert!(inv_r.watertight && inv_r.genus == 1 && !has_self_intersections(&rect_taper));

    let dia1 = vec![(-1.0, 0.0), (0.0, -1.0), (1.0, 0.0), (0.0, 1.0)];
    let dia05 = vec![(-0.5, 0.0), (0.0, -0.5), (0.5, 0.0), (0.0, 0.5)];
    assert!(make_loft_ext(&[(0.0, dia1.clone()), (3.0, dia05.clone())], 32, 0.2, true, 4).is_ok());
    assert!(make_loft_ext(&[(0.0, dia1), (3.0, dia05)], 32, 0.5, true, 5).is_err());
}
