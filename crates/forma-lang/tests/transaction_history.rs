use forma_core::Scene;
use forma_lang::{eval_script, Dialect};

#[test]
fn failed_script_restores_parts_and_checkpoint_history() {
    let mut scene = Scene::new();
    eval_script(&mut scene, Dialect::Pipe, "base = box(1,1,1)").unwrap();
    scene.checkpoint("base");
    eval_script(&mut scene, Dialect::Pipe, "current = box(1,1,1)").unwrap();

    let result = eval_script(
        &mut scene,
        Dialect::Pipe,
        "scratch = box(1,1,1)\ncheckpoint(\"scratch\")\nrollback(\"base\")\nmissing()",
    );
    assert!(result.is_err());
    assert_eq!(scene.part_names(), ["base", "current"]);
    assert!(scene.rollback("scratch").is_err());
    scene.undo().unwrap();
    assert_eq!(scene.part_names(), ["base"]);
}
