use forma_core::boolean::{check_overlapping_components, OverlapCheck};
use forma_core::import::read_obj_bytes;
use forma_core::math::Vec3;
use forma_core::primitives::make_box;
use forma_core::scene::Scene;

#[test]
fn strict_mode_rejects_inward_exterior_shell_while_allowing_cavities() {
    let mut outer = make_box(2.0, 2.0, 2.0, 1);
    let mut disjoint_inward = make_box(1.0, 1.0, 1.0, 2);
    disjoint_inward.translate(Vec3::new(3.5, 0.0, 0.0));
    disjoint_inward.flip_winding();
    outer.append_mesh(&disjoint_inward);

    assert_eq!(check_overlapping_components(&outer), OverlapCheck::Overlap);

    let mut scene = Scene::new();
    scene.strict_manifold = true;
    assert!(scene.set_part("mixed", outer.clone()).is_err());

    let mut obj = String::new();
    for v in &outer.verts {
        obj.push_str(&format!("v {} {} {}\n", v.x, v.y, v.z));
    }
    for f in &outer.faces {
        obj.push('f');
        for &vi in &f.verts {
            obj.push_str(&format!(" {}", vi + 1));
        }
        obj.push('\n');
    }
    let imported = read_obj_bytes(obj.as_bytes()).expect("import obj");
    assert!(scene.set_part("mixed_obj", imported).is_err());

    let mut hollow = make_box(4.0, 4.0, 4.0, 3);
    let mut cavity = make_box(2.0, 2.0, 2.0, 4);
    cavity.flip_winding();
    hollow.append_mesh(&cavity);
    assert_eq!(check_overlapping_components(&hollow), OverlapCheck::Clear);
    assert!(scene.set_part("hollow", hollow).is_ok());
}
