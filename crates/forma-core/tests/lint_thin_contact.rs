use forma_core::math::Vec3;
use forma_core::primitives::make_box;
use forma_core::spatial::{classify_contact, clearance, ContactKind};

#[test]
fn classify_contact_and_clearance_detect_buried_and_coincident_thin_parts() {
    let big = make_box(100.0, 100.0, 10.0, 1);
    let thin_buried = make_box(10.0, 10.0, 0.01, 2);
    assert_eq!(classify_contact(&big, &thin_buried, 5e-4, None).0, ContactKind::Intersecting);
    assert!(clearance(&big, &thin_buried).intersecting);

    let plate_a = make_box(100.0, 100.0, 0.005, 3);
    let plate_b = make_box(100.0, 100.0, 0.005, 4);
    assert_eq!(classify_contact(&plate_a, &plate_b, 5e-4, None).0, ContactKind::Intersecting);
    assert!(clearance(&plate_a, &plate_b).intersecting);

    let mut flush_top = thin_buried;
    flush_top.translate(Vec3::new(0.0, 0.0, 5.005));
    assert_eq!(classify_contact(&big, &flush_top, 5e-4, None).0, ContactKind::FlushContact);
    let clr = clearance(&big, &flush_top);
    assert!(clr.flush_contact && !clr.intersecting);
}
