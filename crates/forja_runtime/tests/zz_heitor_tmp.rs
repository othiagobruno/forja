include!("retarget.rs");
#[test]
fn tmp_pose() {
    let dir = std::path::PathBuf::from("/tmp/heitor-rt");
    let anim = std::env::var("ANIM").unwrap();
    let files: Vec<(std::path::PathBuf, &str)> = ["passos.glb", "samba.glb", "mixamo.glb", "zumbi.glb"].iter().map(|f| (dir.join(f), *f)).collect();
    let files: Vec<(&Path, &str)> = files.iter().map(|(p, f)| (p.as_path(), *f)).collect();
    let mut o = vec![json!({"id": "camera", "position": [0, 1.2, -5], "rotation": [0, 180, 0]})];
    for (i, body) in ["samba.glb", "mixamo.glb", "zumbi.glb"].iter().enumerate() {
        o.push(json!({"id": format!("p{i}"), "position": [i as f32 * 1.4 - 1.4, 0, 0], "components": {"model": {"path": format!("models/{body}"), "animations_from": ["models/passos.glb"], "animation": anim}}}));
    }
    let (r, _) = run(&format!("pose-{anim}"), 70, &files, Value::Array(o), "", &[], vec![5, 30, 65]);
    assert_eq!(r["ok"], true);
}
