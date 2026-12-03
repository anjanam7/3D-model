//! Texture passthrough: UVs, base/emissive textures and emissive factors survive
//! GLB import -> transform -> UV-aware decimate -> resize -> GLB export.

use forma_core::export::write_glb_bytes;
use forma_core::import::read_glb_bytes;
use forma_core::math::Vec3;
use forma_core::texture::{decode, encode, resize_mesh_textures, Rgba};
use forma_core::{Material, PolyMesh, Texture};
use std::sync::Arc;

fn checker(n: u32) -> Rgba {
    let mut px = Vec::with_capacity((n * n * 4) as usize);
    for y in 0..n {
        for x in 0..n {
            let on = ((x / 8) + (y / 8)) % 2 == 0;
            px.extend_from_slice(if on { &[230, 120, 40, 255] } else { &[40, 60, 200, 255] });
        }
    }
    Rgba { w: n, h: n, px }
}

/// A UV-unwrapped sphere (has seams) with a PNG base texture and a WebP emissive texture.
fn textured_sphere() -> PolyMesh {
    let mut m = forma_core::primitives::make_sphere(1.0, 32, 16, 1);
    forma_core::uv::unwrap_lscm(&mut m, 45.0, 0.01).unwrap();
    assert!(m.faces.iter().all(|f| f.uvs.len() == f.verts.len()));
    let base = Texture { name: "base".into(), mime: "image/png".into(), data: Arc::new(encode(&checker(64), "image/png", 90.0).unwrap()) };
    let emit = Texture { name: "emit".into(), mime: "image/webp".into(), data: Arc::new(encode(&checker(64), "image/webp", 90.0).unwrap()) };
    m.assign_material(
        Material { name: "painted".into(), emissive: [1.0, 0.8, 0.5], base_color_tex: Some(base), emissive_tex: Some(emit), ..Default::default() },
        None,
    );
    m
}

#[test]
fn glb_round_trip_keeps_uvs_textures_and_emissive() {
    let m = textured_sphere();
    let back = read_glb_bytes(&write_glb_bytes(&m, true).unwrap()).unwrap();
    let tri_count: usize = (0..m.faces.len()).map(|fi| m.triangulate_face(fi).len()).sum();
    assert_eq!(back.faces.len(), tri_count);
    assert!(back.faces.iter().all(|f| f.uvs.len() == 3), "every face keeps per-corner UVs");
    let mat = &back.materials[0];
    assert_eq!(mat.emissive, [1.0, 0.8, 0.5]);
    assert_eq!(mat.base_color_tex.as_ref().unwrap().mime, "image/png");
    assert_eq!(mat.emissive_tex.as_ref().unwrap().mime, "image/webp");
    assert_eq!(mat.base_color_tex, m.materials[0].base_color_tex, "image bytes pass through unchanged");
    // Same set of distinct (rounded) corner UVs on both sides.
    let key = |p: &PolyMesh| {
        let mut v: Vec<(i64, i64)> = p.faces.iter().flat_map(|f| f.uvs.iter().map(|uv| ((uv[0] * 1e4).round() as i64, (uv[1] * 1e4).round() as i64))).collect();
        v.sort();
        v.dedup();
        v
    };
    assert_eq!(key(&back), key(&m));
    assert!(back.smooth_angle_deg.is_some(), "imported glTF with normals stays smooth-shaded");
}

#[test]
fn uv_decimation_keeps_uvs_inside_the_atlas_and_stays_watertight() {
    let m = read_glb_bytes(&write_glb_bytes(&textured_sphere(), true).unwrap()).unwrap();
    let before = m.faces.len();
    let d = forma_core::ops::decimate_mesh(&m, 0.5, None, 2).unwrap();
    assert!(d.faces.len() <= before * 6 / 10, "reduced {} -> {}", before, d.faces.len());
    assert!(d.faces.iter().all(|f| f.uvs.len() == 3));
    let inv = forma_core::MeshInvariants::compute(&d);
    assert!(inv.watertight && inv.non_manifold_edges == 0);
    // UVs never leave the unwrapped [0,1] atlas (interpolated, not extrapolated).
    assert!(d.faces.iter().flat_map(|f| f.uvs.iter()).all(|uv| (-1e-4..=1.0001).contains(&uv[0]) && (-1e-4..=1.0001).contains(&uv[1])));
    assert_eq!(d.materials[0].base_color_tex, m.materials[0].base_color_tex);
    assert!(d.smooth_angle_deg.is_some());
}

#[test]
fn flip_winding_keeps_uvs_on_their_corners() {
    let mut m = textured_sphere();
    let before: Vec<Vec<(usize, [f32; 2])>> = m.faces.iter().map(|f| f.verts.iter().copied().zip(f.uvs.iter().copied()).collect()).collect();
    m.scale(Vec3::new(-1.0, 1.0, 1.0)); // odd negative scale flips winding
    for (f, b) in m.faces.iter().zip(before) {
        let mut now: Vec<(usize, [f32; 2])> = f.verts.iter().copied().zip(f.uvs.iter().copied()).collect();
        let mut was = b;
        now.sort_by_key(|e| e.0);
        was.sort_by_key(|e| e.0);
        assert_eq!(now, was);
    }
}

#[test]
fn resize_downscales_shared_textures_once() {
    let mut m = textured_sphere();
    // Share one image between both slots to check it is re-encoded once.
    let shared = m.materials[0].base_color_tex.clone();
    m.materials[0].emissive_tex = shared;
    let n = resize_mesh_textures(&mut m, 16, None, 85.0).unwrap();
    assert_eq!(n, 1);
    let base = m.materials[0].base_color_tex.as_ref().unwrap();
    assert!(Arc::ptr_eq(&base.data, &m.materials[0].emissive_tex.as_ref().unwrap().data));
    let img = decode(base).unwrap();
    assert_eq!((img.w, img.h), (16, 16));
    assert_eq!(base.mime, "image/png");
    // Forcing WebP re-encodes; already-small images are otherwise left alone.
    assert_eq!(resize_mesh_textures(&mut m, 1024, None, 85.0).unwrap(), 0);
    assert_eq!(resize_mesh_textures(&mut m, 1024, Some("webp"), 85.0).unwrap(), 1);
    assert_eq!(m.materials[0].base_color_tex.as_ref().unwrap().mime, "image/webp");
}
