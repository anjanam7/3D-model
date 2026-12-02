//! Bake several mesh detail levels from one Forma-Pipe recipe into a Y-up GLB.
use forma_core::{export::write_lod_glb_bytes, PolyMesh, Scene};
use forma_lang::{eval_script, Dialect};
use std::{
    env, fs,
    io::{self, Write},
    path::Path,
    sync::Arc,
};

const USAGE: &str = "forma-lod SOURCE.forma PART OUT.glb SEGMENTS [SEGMENTS ...]\nThe recipe receives lod_segments. Each level becomes a separate Y-up glTF scene, highest detail first.";

fn atomic_write(path: &Path, data: &[u8]) -> io::Result<()> {
    let name = path
        .file_name()
        .ok_or(io::ErrorKind::InvalidInput)?
        .to_string_lossy();
    for seq in 0u32.. {
        let tmp = path.with_file_name(format!(".{name}.forma-{}-{seq}", std::process::id()));
        let mut file = match fs::File::create_new(&tmp) {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        };
        let written = file.write_all(data);
        drop(file);
        let result = written.and_then(|_| fs::rename(&tmp, path));
        if result.is_err() {
            let _ = fs::remove_file(tmp);
        }
        return result;
    }
    Err(io::ErrorKind::AlreadyExists.into())
}

fn evaluate(src: &str, part: &str, segments: u32) -> Result<(Arc<PolyMesh>, usize), String> {
    let mut scene = Scene::new();
    scene.strict_manifold = true;
    let program = format!("lod_segments = {segments}\n{src}");
    let state = eval_script(&mut scene, Dialect::Pipe, &program)?;
    if !state.ok {
        return Err(state.warnings.join(", "));
    }
    let mesh = scene.get_part(part).map_err(|e| e.to_string())?;
    Ok((Arc::clone(mesh), state.parts[part].tris))
}

fn run(args: &[String]) -> Result<(), String> {
    if args.len() < 4 {
        return Err(USAGE.into());
    }
    let file = Path::new(&args[0])
        .canonicalize()
        .map_err(|e| e.to_string())?;
    let src = fs::read_to_string(&file).map_err(|e| e.to_string())?;
    let out = env::current_dir()
        .map_err(|e| e.to_string())?
        .join(&args[2]);
    env::set_current_dir(file.parent().ok_or("missing recipe directory")?)
        .map_err(|e| e.to_string())?;
    let mut levels = Vec::new();
    let mut counts = Vec::new();
    for value in &args[3..] {
        let segments = value
            .parse::<u32>()
            .map_err(|_| format!("invalid segment count '{value}'"))?;
        if segments < 3 {
            return Err("segment count must be at least three".into());
        }
        let (mesh, tris) =
            evaluate(&src, &args[1], segments).map_err(|e| format!("LOD{}: {e}", levels.len()))?;
        if counts.last().is_some_and(|prev| tris > *prev) {
            return Err("triangle count increased at a lower detail level".into());
        }
        counts.push(tris);
        levels.push(mesh);
    }
    let bytes = write_lod_glb_bytes(&levels)?;
    atomic_write(&out, &bytes).map_err(|e| format!("write {}: {e}", out.display()))?;
    println!(
        "{}",
        serde_json::json!({"triangles":counts,"bytes":bytes.len()})
    );
    Ok(())
}

fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "--help" || a == "-h") {
        println!("{USAGE}");
    } else if let Err(e) = run(&args) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
