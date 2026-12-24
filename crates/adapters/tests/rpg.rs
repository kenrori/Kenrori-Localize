use localize_adapters::{extract, trial};
use localize_store::{Edit, Store};
use serde_json::{json, Value};
use std::{fs, path::Path};
use tempfile::tempdir;

fn game(root: &Path, engine: &str) {
    for dir in ["js/plugins", "data", "save"] {
        fs::create_dir_all(root.join(dir)).unwrap();
    }
    let core = if engine == "rpgmaker_mz" {
        "rmmz_core.js"
    } else {
        "rpg_core.js"
    };
    fs::write(root.join("js").join(core), "/* fixture, no engine */").unwrap();
    fs::write(
        root.join("js/plugins.js"),
        "var $plugins = [{\"name\":\"Mod\"}];",
    )
    .unwrap();
    fs::write(root.join("js/plugins/Mod.js"), "/* unchanged */").unwrap();
    fs::write(root.join("save/file1.rmmzsave"), "private").unwrap();
    fs::write(
        root.join("data/System.json"),
        "{ \"gameTitle\": \"Game\" }\r\n",
    )
    .unwrap();
    let face = if engine == "rpgmaker_mz" {
        json!(["", 0, 0, 2, "Nina"])
    } else {
        json!(["", 0, 0, 2])
    };
    let map = json!({"displayName":"Square","events":[null,{"id":1,"pages":[{"list":[
      {"code":101,"parameters":face,"indent":0},
      {"code":401,"parameters":[r"\C[2]Hello %1"],"indent":0},
      {"code":102,"parameters":[["Yes","No"],1,0,2,0],"indent":0},
      {"code":402,"parameters":[0,"Yes"],"indent":0},
      {"code":102,"parameters":[["Yes","No"],1,0,2,0],"indent":1},
      {"code":402,"parameters":[0,"Yes"],"indent":1},
      {"code":402,"parameters":[1,"No"],"indent":1},
      {"code":404,"parameters":[],"indent":1},
      {"code":402,"parameters":[1,"No"],"indent":0},
      {"code":404,"parameters":[],"indent":0},
      {"code":355,"parameters":["Hello %1"],"indent":0},
      {"code":0,"parameters":[],"indent":0}
    ]}]}]});
    let text = serde_json::to_string_pretty(&map)
        .unwrap()
        .replace('\n', "\r\n");
    fs::write(root.join("data/Map001.json"), format!("\u{feff}{text}\r\n")).unwrap();
}

#[test]
fn build_and_reopen() {
    for engine in ["rpgmaker_mv", "rpgmaker_mz"] {
        let dir = tempdir().unwrap();
        let root = dir.path().join("Game");
        game(&root, engine);
        let path = root.join("data/Map001.json");
        let orig = fs::read_to_string(&path).unwrap();
        let p = extract(&root, engine, "en", "vi").unwrap();
        let dialog = p.entries.iter().find(|e| e.kind == "dialogue").unwrap();
        assert_eq!(
            dialog.speaker,
            if engine == "rpgmaker_mz" { "Nina" } else { "" }
        );
        assert_eq!(p.entries.iter().filter(|e| e.kind == "choice").count(), 4);
        assert!(p.entries.iter().all(|e| e.text != "Hello %1"));
        let clean = trial(&p, &root, dir.path(), None).unwrap();
        assert_eq!(
            fs::read_to_string(clean.join("data/Map001.json")).unwrap(),
            orig
        );
        let mut db = Store::open(&dir.path().join("test.db")).unwrap();
        let id = db
            .import_bytes(&serde_json::to_vec(&p).unwrap(), "Game", false)
            .unwrap();
        db.edit(
            id,
            &[Edit {
                id: dialog.id.clone(),
                revision: 0,
                translation: r"\C[2]Xin chào %1".into(),
                reviewed: true,
            }],
        )
        .unwrap();
        let saved = db.project(id).unwrap();
        let out = trial(&saved, &root, dir.path(), None).unwrap();
        assert_eq!(
            fs::read_to_string(out.join("data/Map001.json")).unwrap(),
            orig.replacen("Hello %1", "Xin chào %1", 1)
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), orig);
        assert!(!out.join("save").exists());
        for file in ["js/plugins.js", "js/plugins/Mod.js", "data/System.json"] {
            assert_eq!(
                fs::read(root.join(file)).unwrap(),
                fs::read(out.join(file)).unwrap()
            );
        }
        let reopened = extract(&out, engine, "vi", "en").unwrap();
        assert!(reopened
            .entries
            .iter()
            .any(|e| e.text == r"\C[2]Xin chào %1"));
        let mut changed = p.clone();
        let inner = changed
            .entries
            .iter_mut()
            .filter(|e| e.text == "Yes")
            .nth(1)
            .unwrap();
        inner.translation = "Có".into();
        let copy = trial(&changed, &root, dir.path(), None).unwrap();
        let json = fs::read_to_string(copy.join("data/Map001.json")).unwrap();
        let map: Value = serde_json::from_str(json.trim_start_matches('\u{feff}')).unwrap();
        let list = &map["events"][1]["pages"][0]["list"];
        assert_eq!(list[2]["parameters"][0][0], "Yes");
        assert_eq!(list[4]["parameters"][0][0], "Có");
        assert_eq!(list[5]["parameters"][1], "Có");
        assert_eq!(list[10]["parameters"][0], "Hello %1");
    }
}

#[test]
fn reject_changed_game_bad_control_codes_and_forged_locations() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("game");
    game(&root, "rpgmaker_mv");
    let p = extract(&root, "rpgmaker_mv", "en", "vi").unwrap();
    assert!(trial(&p, &root, &root, None).is_err());
    let mut bad = p.clone();
    bad.entries
        .iter_mut()
        .find(|e| e.kind == "dialogue")
        .unwrap()
        .translation = "Xin chào".into();
    assert!(trial(&bad, &root, dir.path(), None).is_err());
    bad = p.clone();
    bad.entries[0].loc = json!(["/events/1/pages/0/list/10/parameters/0"]);
    assert!(trial(&bad, &root, dir.path(), None).is_err());
    fs::write(root.join("data/System.json"), "{\"gameTitle\":\"New\"}").unwrap();
    assert!(trial(&p, &root, dir.path(), None).is_err());
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[cfg(unix)]
#[test]
fn reject_linked_files() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("game");
    game(&root, "rpgmaker_mz");
    std::os::unix::fs::symlink(root.join("save/file1.rmmzsave"), root.join("js/alias")).unwrap();
    assert!(extract(&root, "rpgmaker_mz", "en", "vi").is_err());
}

#[test]
fn private_files_and_ambiguous_sources() {
    let tmp = tempdir().unwrap();
    let root = tmp.path().join("game");
    game(&root, "rpgmaker_mz");
    for name in [
        "data/Actors.json.bak",
        "data/file1.RPGSAVE",
        "js/file2.rmmzsave",
    ] {
        fs::write(root.join(name), "private").unwrap();
    }
    let p = extract(&root, "rpgmaker_mz", "en", "vi").unwrap();
    let out = trial(&p, &root, tmp.path(), None).unwrap();
    for name in [
        "data/Actors.json.bak",
        "data/file1.RPGSAVE",
        "js/file2.rmmzsave",
    ] {
        assert!(!out.join(name).exists());
        assert_eq!(fs::read(root.join(name)).unwrap(), b"private");
    }
    assert!(extract(&root, "rpgmaker_mz", " EN ", "en").is_err());
    fs::write(root.join("js/plugins/Mod.js"), "/* update */").unwrap();
    assert!(trial(&p, &root, tmp.path(), None).is_err());
    fs::write(root.join("data/System.json"), "[]").unwrap();
    assert!(extract(&root, "rpgmaker_mz", "en", "vi").is_err());
}

#[test]
fn mz_speaker_and_common_events_are_translated_without_touching_plugin_commands() {
    let tmp = tempdir().unwrap();
    let root = tmp.path().join("game");
    game(&root, "rpgmaker_mz");
    let events = json!([null,{"list":[
        {"code":101,"indent":0,"parameters":["",0,0,2,"Nina"]},
        {"code":401,"indent":0,"parameters":["A message"]},
        {"code":357,"indent":0,"parameters":["Mod","message","Nina",{"key":"A message"}]},
        {"code":0,"indent":0,"parameters":[]}
    ]}]);
    fs::write(root.join("data/CommonEvents.json"), events.to_string()).unwrap();
    let mut p = extract(&root, "rpgmaker_mz", "en", "vi").unwrap();
    for e in p
        .entries
        .iter_mut()
        .filter(|e| e.file == "data/CommonEvents.json")
    {
        e.translation = match e.kind.as_str() {
            "name" => "Ni Na",
            "dialogue" => {
                assert_eq!(e.speaker, "Nina");
                "Một lời nhắn"
            }
            _ => panic!("Mã plugin không được dịch"),
        }
        .to_string();
    }
    let out = trial(&p, &root, tmp.path(), None).unwrap();
    let copy: Value =
        serde_json::from_slice(&fs::read(out.join("data/CommonEvents.json")).unwrap()).unwrap();
    let list = &copy[1]["list"];
    assert_eq!(list[0]["parameters"][4], "Ni Na");
    assert_eq!(list[1]["parameters"][0], "Một lời nhắn");
    assert_eq!(list[2], events[1]["list"][2]);
    let reopened = extract(&out, "rpgmaker_mz", "vi", "en").unwrap();
    assert!(reopened
        .entries
        .iter()
        .any(|e| e.text == "Một lời nhắn" && e.speaker == "Ni Na"));
}
