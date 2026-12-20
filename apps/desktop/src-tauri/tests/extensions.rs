use kenrori_localize::{scan, Library};
use serde_json::{json, Value};
use std::{fs, path::Path};

fn lifecycle(root: &Path, engine: &str, text: &str, tr: &str, count: usize) {
    let hit = scan(root)
        .unwrap()
        .into_iter()
        .find(|h| h.engine == engine)
        .unwrap();
    assert!(hit.capabilities.detect && hit.capabilities.extract);
    let supported = matches!(engine, "renpy" | "tyrano" | "unity");
    assert_eq!(hit.capabilities.write, supported);
    assert_eq!(hit.capabilities.patch, supported);
    assert_eq!(hit.capabilities.remove, supported);
    assert_eq!(hit.capabilities.font, engine == "renpy");
    let db = root.join("library.db");
    let mut app = Library::open(&db).unwrap();
    let id = app.extract_game(&hit, "en", "vi").unwrap();
    let data = app.export_rows(id).unwrap();
    let mut v: Value = serde_json::from_slice(&data).unwrap();
    assert_eq!(v["rows"].as_array().unwrap().len(), count);
    assert_eq!(v["rows"][0]["text"], text);
    v["rows"][0]["translation"] = json!(tr);
    app.import_rows(id, &serde_json::to_vec(&v).unwrap())
        .unwrap();
    assert!(app.import_rows(id, &data).is_err());
    drop(app);
    let app = Library::open(&db).unwrap();
    let view = app.open_project(id).unwrap();
    assert_eq!(view.entries[0].translation, tr);
    assert!(!view.trial_available);
    if count > 1 && engine != "unity" {
        assert!(view.entries[1].translation.is_empty());
    }
    assert_eq!(
        app.list().unwrap()[0].translated,
        if engine == "unity" { 2 } else { 1 }
    );
}
#[test]
fn renpy_plain_source() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("game/tl/vi")).unwrap();
    fs::write(root.join("game/tl/vi/old.rpy"), r#""Ignored""#).unwrap();
    let source = r#"init python:
    "Ignored"
label start:
    e "Welcome [name]"
    b "Welcome [name]"
    play music "sound.ogg"
    menu:
        "Leave":
            return
"#;
    fs::write(root.join("game/script.rpy"), source).unwrap();
    lifecycle(root, "renpy", "Welcome [name]", "Xin chào [name]", 3);
    assert_eq!(
        fs::read_to_string(root.join("game/script.rpy")).unwrap(),
        source
    );
}

#[test]
fn tyrano_script_boundaries() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("data/scenario")).unwrap();
    let source="\u{feff}*start\r\n#May\r\nHeal 100 HP[p]\r\n[iscript]\r\nignore()\r\n[endscript]\r\n[glink text=\"Go\" target=\"*end\"]\r\n;ignore";
    let file = root.join("data/scenario/start.ks");
    fs::write(&file, source).unwrap();
    lifecycle(root, "tyrano", "Heal 100 HP[p]", "Hồi 100 HP[p]", 2);
    let p = localize_adapters::text::extract(root, "tyrano", "en", "vi").unwrap();
    assert_eq!(p.entries[0].speaker, "May");
    assert_eq!(p.entries[1].text, "Go");
    assert_eq!(fs::read_to_string(file).unwrap(), source);
}

#[test]
fn unity_keeps_capture_and_isolates_target() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir(root.join("Demo_Data")).unwrap();
    fs::write(root.join("Demo_Data/globalgamemanagers"), "fixture").unwrap();
    for tgt in ["vi", "de"] {
        let folder = root.join("BepInEx/Translation").join(tgt).join("Text");
        fs::create_dir_all(&folder).unwrap();
        fs::write(
            folder.join("_captured.txt"),
            "// comment\nA\\=B=\nHello=Chào\nr:pattern=skip",
        )
        .unwrap();
    }
    lifecycle(root, "unity", "A=B", "A bằng B", 2);
    let p = localize_adapters::text::extract(root, "unity", "en", "vi").unwrap();
    assert_eq!(p.entries[1].translation, "Chào");
    assert!(p
        .entries
        .iter()
        .all(|e| !e.reviewed && e.file.contains("/vi/")));
    assert!(localize_adapters::text::extract(root, "unity", "en", "../de").is_err());
    assert_eq!(
        fs::read(root.join("Demo_Data/globalgamemanagers")).unwrap(),
        b"fixture"
    );
}

#[test]
fn packaged_scenario_shown_once() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir_all(root.path().join("resources/app/data/scenario")).unwrap();
    let hits = scan(root.path()).unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].root, root.path().canonicalize().unwrap());
}
