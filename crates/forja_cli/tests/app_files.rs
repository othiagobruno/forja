//! A Forja game replaces an older app (another engine) under the same store id and reads, once,
//! the save that the old app left in its own data folder. `forja run` points that folder to the project's
//! `.forja/app_files/` and `delete_app_file` keeps the file there, so the next run finds it again. A name with `..`
//! or an absolute path is an error in the Console. `read_app_pref` reads the old app's preferences, from `.forja/app_prefs/`.
use serde_json::{Value, json};
use std::path::Path;
use std::process::Command;

#[test]
fn run_reads_the_old_app_save_once() {
    let player = Path::new(env!("CARGO_BIN_EXE_forja")).with_file_name(format!("forja_player{}", std::env::consts::EXE_SUFFIX));
    if std::env::var_os("FORJA_PLAYER").is_none() && !player.is_file() {
        eprintln!("skipped: {} is missing. Run: cargo build -p forja_player (scripts/check.sh does it)", player.display());
        return;
    }
    let root = std::env::temp_dir().join(format!("forja-prova-app-files-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let forja = |args: &[&str]| -> Value {
        let o = Command::new(env!("CARGO_BIN_EXE_forja")).arg("-p").arg(&root).args(args).output().unwrap();
        serde_json::from_slice(&o.stdout).unwrap_or_else(|_| panic!("{}\n{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)))
    };
    forja(&["new", "Legado", "com.teste.legado"]);
    let old = root.join(".forja/app_files/legacy/progress.json");
    std::fs::create_dir_all(old.parent().unwrap()).unwrap();
    // As the old app wrote it: UTF-8 with a BOM.
    std::fs::write(&old, "\u{feff}{\"coins\": 120, \"cars\": [\"red\", \"blue\"]}").unwrap();
    std::fs::create_dir_all(root.join(".forja/app_prefs")).unwrap();
    std::fs::write(root.join(".forja/app_prefs/com.teste.legado.v2.playerprefs.xml"), "<map><int name=\"Level\" value=\"7\" /><float name=\"Volume\" value=\"0.5\" />\
        <string name=\"Save%20Data\">%7B%22gems%22%3A3%7D</string></map>").unwrap();
    let sf = root.join("scenes/main.scene.json");
    let mut scene: Value = serde_json::from_str(&std::fs::read_to_string(&sf).unwrap()).unwrap();
    scene["objects"].as_array_mut().unwrap().push(json!({"id": "migrate", "components": {"script": {"path": "scripts/migrate.rhai"}}}));
    std::fs::write(&sf, scene.to_string()).unwrap();
    std::fs::write(root.join("scripts/migrate.rhai"), r#"
fn on_start() {
    if !load("migrated", false) && app_file_exists("legacy/progress.json") {
        let old = parse_json(read_app_file("legacy/progress.json"));
        if old != () {
            save("coins", old.coins);
            save("cars", old.cars);
            delete_app_file("legacy/progress.json");
        }
        save("migrated", true);
    }
    log(`coins=${load("coins", 0)} cars=${load("cars", []).len()} none=${read_app_file("nothing.json") == ()} bad=${parse_json("{x") == ()}`);
    log(`level=${read_app_pref("Level") + 1} volume=${read_app_pref("Volume")} gems=${parse_json(read_app_pref("Save Data")).gems} no=${read_app_pref("Nothing") == ()}`);
    app_file_exists("../forja.json");
}
"#).unwrap();
    let r = forja(&["run", r#"{"frames": 3, "seed": 1}"#]);
    let logs: Vec<&str> = r["logs"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert!(logs.contains(&"coins=120 cars=2 none=true bad=true"), "{r:#}");
    assert!(logs.contains(&"level=8 volume=0.5 gems=3 no=true"), "{r:#}");
    assert!(logs.iter().any(|l| l.contains("kept the file")), "{logs:?}");
    assert!(old.is_file(), "the run does not delete the test file");
    let errors = r["errors"].to_string();
    assert!(errors.contains("app file '../forja.json'") && errors.contains("no .."), "{errors}");
    let _ = std::fs::remove_dir_all(&root);
}
