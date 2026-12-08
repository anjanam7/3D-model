use sculta_tex::{
    bake_scene_pbr, export_textured_glb_bytes, load_input_or_inline_with_roots, mcp,
    render_pbr_preview_png_bytes, write_maps_directory, BakeOptions, MaterialPreset, PbrMaterialSpec,
};
use serde_json::{json, Value};
use std::collections::BTreeMap;

const FLANGE_SCRIPT: &str = r#"
flange = box(4, 2, 0.4)
  | bevel(vertical, 0.12, segs=2)
  | cut(cyl(0.5, 1.0))
  | cut(cyl(0.22, 1.0), at=[(-1.4,-0.5,0), (-1.4,0.5,0), (1.4,-0.5,0), (1.4,0.5,0)])
"#;

const L_BRACKET_SCRIPT: &str = r#"
bracket = box(2.0, 2.0, 0.3, z0=0)
  | add(box(0.3, 2.0, 1.8, at=(-0.85, 0, 0.9)))
"#;

#[test]
fn tangents_are_orthonormal_and_valid_handedness() {
    let loaded = load_input_or_inline_with_roots(FLANGE_SCRIPT, &[]).expect("load flange");
    let opts = BakeOptions {
        resolution: 128,
        ao_samples: 8,
        ..Default::default()
    };
    let spec = PbrMaterialSpec::from_preset(MaterialPreset::BrushedSteel);
    let bundle = bake_scene_pbr(&loaded, Some(&spec), &BTreeMap::new(), &opts).expect("bake");
    let rm = &bundle.textured_parts[0].mesh;
    assert!(!rm.positions.is_empty());
    assert_eq!(rm.positions.len(), rm.normals.len());
    assert_eq!(rm.positions.len(), rm.uvs.len());
    assert_eq!(rm.positions.len(), rm.tangents.len());

    for (n, t) in rm.normals.iter().zip(&rm.tangents) {
        let nlen = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        let tlen = (t[0] * t[0] + t[1] * t[1] + t[2] * t[2]).sqrt();
        assert!((nlen - 1.0).abs() < 1e-3, "normal not unit: {nlen}");
        assert!((tlen - 1.0).abs() < 1e-3, "tangent not unit: {tlen}");
        let dot = (n[0] * t[0] + n[1] * t[1] + n[2] * t[2]).abs();
        assert!(dot < 1e-3, "tangent not orthogonal to normal: dot={dot}");
        assert!(
            (t[3].abs() - 1.0).abs() < 1e-5,
            "tangent handedness must be +/-1, got {}",
            t[3]
        );
    }
}

#[test]
fn baker_ao_darkens_concave_corner_and_detects_sharp_edges() {
    let loaded = load_input_or_inline_with_roots(L_BRACKET_SCRIPT, &[]).expect("load bracket");
    let opts = BakeOptions {
        resolution: 128,
        ao_samples: 16,
        ..Default::default()
    };
    let spec = PbrMaterialSpec::from_preset(MaterialPreset::RustedSteel);
    let bundle = bake_scene_pbr(&loaded, Some(&spec), &BTreeMap::new(), &opts).expect("bake");
    let (_, bm) = &bundle.baked_maps[0];

    let mut min_ao = 1.0f32;
    let mut max_ao = 0.0f32;
    let mut has_edge = false;
    let mut has_flat = false;
    for i in 0..bm.coverage.len() {
        if !bm.coverage[i] {
            continue;
        }
        min_ao = min_ao.min(bm.ao[i]);
        max_ao = max_ao.max(bm.ao[i]);
        if bm.edge_wear[i] > 0.5 {
            has_edge = true;
        }
        if bm.edge_wear[i] < 0.05 {
            has_flat = true;
        }
    }
    assert!(
        min_ao < 0.72 && max_ao > 0.90,
        "expected concave L-bracket AO contrast, got min={min_ao} max={max_ao}"
    );
    assert!(has_edge, "expected nonzero edge_wear along sharp convex corners");
    assert!(has_flat, "expected near-zero edge_wear in flat face interiors");
}

#[test]
fn rust_parameter_physically_shifts_metallic_and_roughness() {
    let loaded = load_input_or_inline_with_roots(FLANGE_SCRIPT, &[]).expect("load");
    let opts = BakeOptions {
        resolution: 128,
        ao_samples: 8,
        ..Default::default()
    };
    let mut clean_spec = PbrMaterialSpec::from_preset(MaterialPreset::RustedSteel);
    clean_spec.rust = Some(0.0);
    let clean = bake_scene_pbr(&loaded, Some(&clean_spec), &BTreeMap::new(), &opts).expect("clean");

    let mut rusty_spec = PbrMaterialSpec::from_preset(MaterialPreset::RustedSteel);
    rusty_spec.rust = Some(0.95);
    let rusty = bake_scene_pbr(&loaded, Some(&rusty_spec), &BTreeMap::new(), &opts).expect("rusty");

    let s_clean = &clean.summary.parts[0].stats;
    let s_rusty = &rusty.summary.parts[0].stats;
    assert!(
        s_clean.mean_metallic > 0.85,
        "clean steel should stay metallic: {}",
        s_clean.mean_metallic
    );
    assert!(
        s_rusty.mean_metallic < s_clean.mean_metallic - 0.35,
        "heavy rust should lower metallic: clean={} rusty={}",
        s_clean.mean_metallic,
        s_rusty.mean_metallic
    );
    assert!(
        s_rusty.mean_roughness > s_clean.mean_roughness + 0.25,
        "heavy rust should raise roughness: clean={} rusty={}",
        s_clean.mean_roughness,
        s_rusty.mean_roughness
    );
}

#[test]
fn glb_export_embeds_valid_gltf2_pbr_textures_and_tangents() {
    let script = r#"
plate = box(1.2, 0.8, 0.2, z0=0) | mat("painted", color=(0.75, 0.25, 0.15))
pin = cyl(0.15, 0.5, z0=0.2) | mat("steel", metallic=0.9, roughness=0.25)
"#;
    let loaded = load_input_or_inline_with_roots(script, &[]).expect("load multi-part");
    let opts = BakeOptions {
        resolution: 128,
        ao_samples: 8,
        ..Default::default()
    };
    // Auto mode infers per-part presets across both parts
    let bundle = bake_scene_pbr(&loaded, None, &BTreeMap::new(), &opts).expect("bake auto");
    assert_eq!(bundle.textured_parts.len(), 2);

    let glb = export_textured_glb_bytes(&bundle.textured_parts, bundle.unit).expect("export glb");
    assert_eq!(&glb[0..4], b"glTF");
    let version = u32::from_le_bytes(glb[4..8].try_into().expect("4 bytes"));
    let total_len = u32::from_le_bytes(glb[8..12].try_into().expect("4 bytes")) as usize;
    assert_eq!(version, 2);
    assert_eq!(total_len, glb.len());

    let jlen = u32::from_le_bytes(glb[12..16].try_into().expect("4 bytes")) as usize;
    assert_eq!(&glb[16..20], b"JSON");
    let gltf: Value = serde_json::from_slice(&glb[20..20 + jlen]).expect("parse glTF JSON");

    let b_off = 20 + jlen;
    assert_eq!(&glb[b_off + 4..b_off + 8], b"BIN\0");
    let bin = &glb[b_off + 8..];

    let meshes = gltf["meshes"].as_array().expect("meshes");
    assert_eq!(meshes.len(), 2);
    for m in meshes {
        let attrs = &m["primitives"][0]["attributes"];
        assert!(attrs.get("POSITION").is_some());
        assert!(attrs.get("NORMAL").is_some());
        assert!(attrs.get("TEXCOORD_0").is_some());
        assert!(attrs.get("TANGENT").is_some());
    }

    let mats = gltf["materials"].as_array().expect("materials");
    assert_eq!(mats.len(), 2);
    for mat in mats {
        assert!(mat["pbrMetallicRoughness"]["baseColorTexture"]["index"].is_u64());
        assert!(mat["pbrMetallicRoughness"]["metallicRoughnessTexture"]["index"].is_u64());
        assert!(mat["occlusionTexture"]["index"].is_u64());
        assert!(mat["normalTexture"]["index"].is_u64());
    }

    // Verify every embedded image bufferView starts with a valid PNG signature
    let imgs = gltf["images"].as_array().expect("images");
    let bvs = gltf["bufferViews"].as_array().expect("bufferViews");
    assert_eq!(imgs.len(), 6); // 3 textures (albedo, orm, normal) * 2 parts
    for img in imgs {
        let bv_i = img["bufferView"].as_u64().expect("bv idx") as usize;
        let off = bvs[bv_i]["byteOffset"].as_u64().expect("offset") as usize;
        let len = bvs[bv_i]["byteLength"].as_u64().expect("len") as usize;
        assert!(off + len <= bin.len());
        assert_eq!(&bin[off..off + 8], b"\x89PNG\r\n\x1a\n");
    }

    // Also verify GGX preview PNG renders cleanly
    let preview = render_pbr_preview_png_bytes(&bundle.textured_parts, 256, "quad").expect("preview");
    assert_eq!(&preview[0..8], b"\x89PNG\r\n\x1a\n");
    assert!(preview.len() > 2000);
}

#[test]
fn all_presets_roundtrip_and_maps_export_to_disk() {
    let loaded = load_input_or_inline_with_roots("b = box(1, 1, 1)", &[]).expect("load box");
    let opts = BakeOptions {
        resolution: 64,
        ao_samples: 4,
        ..Default::default()
    };
    for &preset in MaterialPreset::ALL {
        let parsed = MaterialPreset::parse(preset.id()).expect("parse id");
        assert_eq!(parsed, preset);
        let spec = PbrMaterialSpec::from_preset(preset);
        let bundle = bake_scene_pbr(&loaded, Some(&spec), &BTreeMap::new(), &opts).expect("bake");
        let tex = &bundle.textured_parts[0].textures;
        assert_eq!(tex.albedo_rgb.len(), 64 * 64 * 3);
        assert_eq!(tex.orm_rgb.len(), 64 * 64 * 3);
        assert_eq!(tex.normal_rgb.len(), 64 * 64 * 3);
    }

    // Verify maps directory output
    let tmp = std::env::temp_dir().join(format!("sculta_tex_test_{}", std::process::id()));
    let spec = PbrMaterialSpec::from_preset(MaterialPreset::WeatheredCopper);
    let bundle = bake_scene_pbr(&loaded, Some(&spec), &BTreeMap::new(), &opts).expect("bake");
    let paths = write_maps_directory(&bundle, &tmp).expect("write maps");
    assert_eq!(paths.len(), 5);
    for p in &paths {
        let bytes = std::fs::read(p).expect("read png");
        assert_eq!(&bytes[0..8], b"\x89PNG\r\n\x1a\n");
    }
    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn mcp_dispatch_lists_presets_and_enforces_root_sandbox() {
    let presets = mcp::dispatch_tool("tex_presets", &json!({}), &[]).expect("presets");
    assert_eq!(
        presets["presets"].as_array().expect("array").len(),
        MaterialPreset::ALL.len()
    );

    let inspected = mcp::dispatch_tool(
        "tex_inspect",
        &json!({ "input": "housing = box(2, 1, 1) | mat(\"steel\", metallic=0.9)" }),
        &[],
    )
    .expect("inspect");
    assert_eq!(inspected["part_count"], 1);
    assert_eq!(inspected["parts"][0]["inferred_preset"], "brushed_steel");

    // Root sandbox blocks writes outside allowed root
    let root = std::env::temp_dir().join(format!("sculta_tex_root_{}", std::process::id()));
    std::fs::create_dir_all(&root).expect("mkdir");
    let err = mcp::dispatch_tool(
        "tex_bake",
        &json!({
            "input": "b = box(1, 1, 1)",
            "resolution": 64,
            "ao_samples": 4,
            "out": "/etc/evil.glb"
        }),
        std::slice::from_ref(&root),
    )
    .expect_err("must reject outside root");
    assert!(
        err.to_ascii_lowercase().contains("outside")
            || err.to_ascii_lowercase().contains("root"),
        "unexpected error: {err}"
    );
    let _ = std::fs::remove_dir_all(&root);
}
