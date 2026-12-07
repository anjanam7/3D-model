use forma_core::export::write_step_bytes;
use forma_core::import::read_obj_bytes;
use forma_core::primitives::make_box;
use std::collections::HashMap;

#[test]
fn step_export_heals_collinear_sliver_face_or_errors_cleanly() {
    let sliver_obj = b"\
v 0 0 0
v 1 0 0
v 1 1 0
v 0 1 0
v 0 0 1
v 1 0 1
v 1 1 1
v 0 1 1
v 0.5 0 1
f 1 4 3 2
f 1 2 6 5
f 2 3 7 6
f 3 4 8 7
f 4 1 5 8
f 5 9 7
f 5 6 9
f 6 7 9
f 5 7 8
";
    let mesh = read_obj_bytes(sliver_obj).expect("import sliver obj");
    let step = String::from_utf8(write_step_bytes(&mesh).expect("write step"))
        .expect("utf8 step");

    let mut edge_senses: HashMap<&str, Vec<&str>> = HashMap::new();
    for line in step.lines() {
        if let Some(rest) = line.split("=ORIENTED_EDGE(").nth(1) {
            let cols: Vec<&str> = rest.split(',').collect();
            if cols.len() >= 5 {
                let ec = cols[3].trim();
                let sense = cols[4].trim().trim_end_matches(");");
                edge_senses.entry(ec).or_default().push(sense);
            }
        }
    }
    assert_eq!(edge_senses.len(), 15, "expected 15 healed edge curves, got {}", edge_senses.len());
    for (ec, mut senses) in edge_senses {
        senses.sort_unstable();
        assert_eq!(senses, vec![".F.", ".T."], "open or unpaired STEP edge {ec}: {senses:?}");
    }

    let mut outer = make_box(4.0, 4.0, 4.0, 1);
    let mut cavity = make_box(2.0, 2.0, 2.0, 2);
    cavity.flip_winding();
    outer.append_mesh(&cavity);
    let mid = (outer.verts[0] + outer.verts[1]) * 0.5;
    let vm = outer.add_vert(mid);
    outer.add_face(smallvec::smallvec![0, vm, 1], 3, None);
    assert!(write_step_bytes(&outer).is_err());
}
