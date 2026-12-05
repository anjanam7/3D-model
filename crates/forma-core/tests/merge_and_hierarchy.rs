//! Tests for non-boolean multi-material `op_merge` and mesh-bearing parent-child glTF node hierarchies.

use forma_core::export::write_glb_bytes;
use forma_core::math::Vec3;
use forma_core::ops::op_merge;
use forma_core::primitives::{make_box, make_cylinder};
use forma_core::{Material, MeshInvariants, Scene};

fn parse_glb_json(glb: &[u8]) -> serde_json::Value {
    assert!(glb.len() >= 20 && &glb[0..4] == b"glTF", "invalid GLB header");
    let json_len = u32::from_le_bytes([glb[12], glb[13], glb[14], glb[15]]) as usize;
    serde_json::from_slice(&glb[20..20 + json_len]).expect("valid GLB JSON")
}

fn mat(name: &str, rgb: [f32; 3]) -> Material {
    Material {
        name: name.into(),
        color: [rgb[0], rgb[1], rgb[2], 1.0],
        ..Default::default()
    }
}

#[test]
fn op_merge_combines_multi_material_touching_parts_into_single_gltf_mesh() {
    let mut brick = make_box(4.0, 2.0, 3.0, 1);
    brick.assign_material(mat("city_wall", [0.65, 0.25, 0.2]), None);

    // Touching directly along z = 1.5 seam (where CSG add() could create coplanar seam edges).
    let mut trim = make_box(4.0, 2.0, 0.3, 2);
    trim.translate(Vec3::new(0.0, 0.0, 1.65));
    trim.assign_material(mat("city_trim", [0.85, 0.85, 0.8]), None);

    let mut glass = make_box(1.0, 0.1, 1.0, 3);
    glass.translate(Vec3::new(0.0, 1.05, 0.0));
    glass.assign_material(mat("city_glass", [0.4, 0.7, 0.9]), None);

    let merged = op_merge(&[&brick, &trim, &glass]).expect("op_merge");
    let inv = MeshInvariants::compute(&merged);
    assert!(
        inv.watertight && inv.non_manifold_edges == 0 && inv.boundary_edges == 0,
        "merged mesh must stay watertight: {inv:?}"
    );
    assert_eq!(merged.materials.len(), 3);

    let glb = write_glb_bytes(&merged, true).expect("write_glb_bytes");
    let doc = parse_glb_json(&glb);
    assert_eq!(doc["meshes"].as_array().expect("meshes").len(), 1);
    assert_eq!(
        doc["meshes"][0]["primitives"].as_array().expect("primitives").len(),
        3,
        "single glTF mesh must have 3 material primitives"
    );
    assert_eq!(doc["materials"].as_array().expect("materials").len(), 3);
}

#[test]
fn scene_glb_unifies_mesh_bearing_parent_node_with_lod_and_col_children() {
    let mut brick = make_box(4.0, 2.0, 3.0, 1);
    brick.assign_material(mat("city_wall", [0.65, 0.25, 0.2]), None);
    let mut trim = make_box(4.0, 2.0, 0.3, 2);
    trim.translate(Vec3::new(0.0, 0.0, 1.65));
    trim.assign_material(mat("city_trim", [0.85, 0.85, 0.8]), None);
    let fire_station = op_merge(&[&brick, &trim]).expect("fire_station");

    let lod1 = make_box(4.0, 2.0, 3.3, 3);
    let lod2 = make_box(3.8, 1.9, 3.2, 4);
    let col = make_box(4.1, 2.1, 3.4, 5);

    let mut scene = Scene::new();
    scene.set_part("fire_station", fire_station).expect("set fire_station");
    scene.set_part("fire_station_LOD1", lod1).expect("set lod1");
    scene.set_part("fire_station_LOD2", lod2).expect("set lod2");
    scene.set_part("fire_station_COL", col).expect("set col");
    scene.set_part_group("fire_station_LOD1", "fire_station").expect("grp lod1");
    scene.set_part_group("fire_station_LOD2", "fire_station").expect("grp lod2");
    scene.set_part_group("fire_station_COL", "fire_station").expect("grp col");

    let glb = scene.export_scene_glb_bytes(true).expect("scene glb");
    let doc = parse_glb_json(&glb);
    let roots = doc["scenes"][0]["nodes"].as_array().expect("root nodes");
    let nodes = doc["nodes"].as_array().expect("nodes");

    assert_eq!(roots.len(), 1, "expected 1 root node (fire_station), got {nodes:?}");
    let root_idx = roots[0].as_u64().expect("root idx") as usize;
    let root = &nodes[root_idx];
    assert_eq!(root["name"].as_str(), Some("fire_station"));
    assert!(root["mesh"].is_u64(), "root fire_station must carry its mesh: {root:?}");

    let mesh_idx = root["mesh"].as_u64().expect("mesh idx") as usize;
    assert_eq!(
        doc["meshes"][mesh_idx]["primitives"].as_array().expect("prims").len(),
        2,
        "fire_station mesh must have 2 material primitives"
    );

    let child_names: Vec<&str> = root["children"]
        .as_array()
        .expect("children array")
        .iter()
        .map(|ci| nodes[ci.as_u64().expect("child idx") as usize]["name"].as_str().expect("name"))
        .collect();
    assert_eq!(child_names, vec!["fire_station_COL", "fire_station_LOD1", "fire_station_LOD2"]);
}

#[test]
fn scene_glb_parent_child_unification_is_order_independent_and_supports_nesting() {
    let mut scene = Scene::new();
    // Child name "aaa_col" sorts BEFORE parent name "zzz_prop" in BTreeMap!
    scene.set_part("aaa_col", make_box(1.0, 1.0, 1.0, 1)).expect("set aaa_col");
    scene.set_part("zzz_prop", make_cylinder(1.0, 2.0, 16, 2)).expect("set zzz_prop");
    scene.set_part_group("zzz_prop", "city").expect("group zzz_prop");
    scene.set_part_group("aaa_col", "city/zzz_prop").expect("group aaa_col");

    let glb = scene.export_scene_glb_bytes(true).expect("scene glb");
    let doc = parse_glb_json(&glb);
    let roots = doc["scenes"][0]["nodes"].as_array().expect("roots");
    let nodes = doc["nodes"].as_array().expect("nodes");

    assert_eq!(roots.len(), 1, "single 'city' root node expected: {nodes:?}");
    let city = &nodes[roots[0].as_u64().expect("city idx") as usize];
    assert_eq!(city["name"].as_str(), Some("city"));
    assert!(city["mesh"].is_null(), "'city' is a container group");

    let city_children = city["children"].as_array().expect("city children");
    assert_eq!(city_children.len(), 1, "city should have 1 child (zzz_prop): {nodes:?}");
    let prop = &nodes[city_children[0].as_u64().expect("prop idx") as usize];
    assert_eq!(prop["name"].as_str(), Some("zzz_prop"));
    assert!(prop["mesh"].is_u64(), "zzz_prop must carry its mesh");

    let prop_children = prop["children"].as_array().expect("prop children");
    assert_eq!(prop_children.len(), 1);
    let col = &nodes[prop_children[0].as_u64().expect("col idx") as usize];
    assert_eq!(col["name"].as_str(), Some("aaa_col"));
    assert!(col["mesh"].is_u64());
}

#[test]
fn op_merge_rejects_empty_list() {
    assert!(op_merge(&[]).is_err());
}
