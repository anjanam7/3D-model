use serde_json::Value;
use std::{fs, path::Path, process::Command};

fn bake(dir: &Path, levels: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_forma-lod"))
        .current_dir(dir)
        .args(["rim.forma", "rim", "asset.glb"])
        .args(levels)
        .output()
        .unwrap()
}

#[test]
fn separate_scenes_y_up_materials_and_failed_retry() {
    let dir = std::env::temp_dir().join(format!("forma-lod-test-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("rim.forma"), "rim = pipe(0.28,0.25,0.018,segs=lod_segments)\n  | mat(\"steel\",color=(0.1,0.2,0.3))\n  | mat(\"brass\",color=(0.8,0.4,0.1),faces=top)\n").unwrap();
    let first = bake(&dir, &["16", "8"]);
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    let meta: Value = serde_json::from_slice(&first.stdout).unwrap();
    assert_eq!(meta["triangles"], serde_json::json!([128, 64]));
    let path = dir.join("asset.glb");
    let bytes = fs::read(&path).unwrap();
    let len = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
    let gltf: Value = serde_json::from_slice(&bytes[20..20 + len]).unwrap();
    assert_eq!(gltf["scene"], 0);
    assert_eq!(
        gltf["scenes"],
        serde_json::json!([{"name":"LOD0","nodes":[0]},{"name":"LOD1","nodes":[1]}])
    );
    assert_eq!(gltf["materials"].as_array().unwrap().len(), 2);
    let pos = &gltf["accessors"][0];
    assert!((pos["max"][1].as_f64().unwrap() - 0.009).abs() < 1e-7);
    assert!(bake(&dir, &["16", "8"]).status.success());
    assert_eq!(fs::read(&path).unwrap(), bytes);
    assert!(!bake(&dir, &["8", "16"]).status.success());
    assert_eq!(fs::read(&path).unwrap(), bytes);
    fs::remove_dir_all(dir).unwrap();
}
