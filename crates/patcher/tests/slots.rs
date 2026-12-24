//! A translation that a game shows instead of one of the languages it ships.
use localize_core::Project;
use localize_patcher::{create, install, remove, repair, status, Patch, Slot};
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs, path::Path};
use tempfile::tempdir;

fn talk(who: &str, lines: &[&str]) -> Vec<Value> {
    let head = json!({"code":101,"indent":0,"parameters":["",0,0,2,who]});
    let line = |s: &&str| json!({"code":401,"indent":0,"parameters":[s]});
    [head].into_iter().chain(lines.iter().map(line)).collect()
}
fn map(title: &str, mut commands: Vec<Value>) -> String {
    commands.push(json!({"code":0,"indent":0,"parameters":[]}));
    json!({"displayName":title,"events":[null,{"id":1,"pages":[{"list":commands}]}]}).to_string()
}
fn game(root: &Path, mz: bool) -> Project {
    let items = r#"[null, {"id":1,"name":"豆","description":"回復"}]"#;
    let core = if mz { "rmmz_core" } else { "rpg_core" };
    for (file, text) in [
        (format!("js/{core}.js"), "core".to_owned()),
        ("js/plugins.js".into(), "var $plugins = [];\n".into()),
        ("save/file1.rmmzsave".into(), "save".into()),
        ("ndata/other.json".into(), "{}".into()),
        ("data/System.json".into(), r#"{"gameTitle":"冒険"}"#.into()),
        ("data/Items.json".into(), items.into()),
        (
            "data/Map001.json".into(),
            map("町", talk("村長", &["ようこそ。", "町へ。"])),
        ),
        // Not in English at all.
        (
            "data/Map002.json".into(),
            map("森", talk("", &["静かだ。"])),
        ),
        (
            "data_en/System.json".into(),
            "\u{feff}{ \"gameTitle\" : \"Adventure\" }\r\n".into(),
        ),
        // Shipped with the source text in it.
        ("data_en/Items.json".into(), items.into()),
        (
            "data_en/Map001.json".into(),
            map("Town", talk("Chief", &["Welcome to town."])),
        ),
        (
            "data_cn/System.json".into(),
            r#"{"gameTitle":"冒险"}"#.into(),
        ),
    ] {
        let path = root.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    let engine = if mz { "rpgmaker_mz" } else { "rpgmaker_mv" };
    let mut p = localize_adapters::extract(root, engine, "ja", "vi").unwrap();
    for e in &mut p.entries {
        e.translation = match e.text.as_str() {
            "冒険" => "Phiêu lưu",
            "豆" => "Đậu",
            "回復" => "Hồi máu",
            "町" => "Thị trấn",
            "村長" => "Trưởng làng",
            "ようこそ。" => "Chào mừng",
            "町へ。" => "đến thị trấn.",
            "森" => "Khu rừng",
            "静かだ。" => "Yên tĩnh quá.",
            _ => "",
        }
        .into();
    }
    p
}
fn slot(p: &Project, lang: &str) -> Slot {
    serde_json::from_value(p.extra["language_folders"][lang].clone()).unwrap()
}
fn files(root: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut dirs = vec![root.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        for item in fs::read_dir(dir).unwrap() {
            let path = item.unwrap().path();
            let name = path.strip_prefix(root).unwrap().to_string_lossy();
            if name.starts_with(".kenrori-localize") {
                continue;
            }
            if path.is_dir() {
                dirs.push(path)
            } else {
                out.insert(name.replace('\\', "/"), fs::read(path).unwrap());
            }
        }
    }
    out
}
fn changed(a: &BTreeMap<String, Vec<u8>>, b: &BTreeMap<String, Vec<u8>>) -> Vec<String> {
    assert_eq!(a.keys().collect::<Vec<_>>(), b.keys().collect::<Vec<_>>());
    let names = a.keys().filter(|k| a[*k] != b[*k]);
    names.cloned().collect()
}
#[test]
fn a_shipped_language_shows_the_translation_and_comes_back() {
    for mz in [true, false] {
        let dir = tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let p = game(&root, mz);
        let clean = files(&root);
        let folders = p.extra["language_folders"].as_object().unwrap();
        assert_eq!(folders.keys().collect::<Vec<_>>(), ["en", "zh-CN"]);
        let plain = create(&p, "P1", "Bản đầu", true).unwrap();
        let english = plain.clone().with_slot(slot(&p, "en")).unwrap();

        // Map002 has a title and a line, and English has no such file.
        assert_eq!(install(&root, &english).unwrap(), 2);
        let now = files(&root);
        let touched = [
            "data_en/Items.json",
            "data_en/Map001.json",
            "data_en/System.json",
        ];
        assert_eq!(changed(&clean, &now), touched);
        assert_eq!(
            now["data_en/System.json"],
            "\u{feff}{ \"gameTitle\" : \"Phiêu lưu\" }\r\n".as_bytes()
        );
        let text = String::from_utf8(now["data_en/Map001.json"].clone()).unwrap();
        for part in ["Thị trấn", "Trưởng làng", "Chào mừng", "đến thị trấn."] {
            assert!(text.contains(part), "{part}");
        }
        assert!(!text.contains("Welcome") && !text.contains("Chief"));
        let seen = status(&root).unwrap();
        assert_eq!(seen["folder"], "data_en");
        assert_eq!(seen["files"], 3);
        assert_eq!(seen["conflicts"], json!([]));

        // The same package again, then the source language instead, and back.
        assert_eq!(install(&root, &english).unwrap(), 2);
        assert_eq!(files(&root), now);
        assert_eq!(install(&root, &plain).unwrap(), 0);
        let source = changed(&clean, &files(&root));
        assert!(source.len() == 4 && source.iter().all(|f| f.starts_with("data/")));
        assert_eq!(status(&root).unwrap()["folder"], Value::Null);
        install(&root, &english).unwrap();
        assert_eq!(files(&root), now);

        // A file put back by hand is repaired. One from elsewhere is not touched.
        let path = root.join("data_en/Items.json");
        fs::write(&path, &clean["data_en/Items.json"]).unwrap();
        assert_eq!(
            status(&root).unwrap()["conflicts"],
            json!(["data_en/Items.json"])
        );
        repair(&root).unwrap();
        assert_eq!(files(&root), now);
        fs::write(&path, "[]").unwrap();
        assert!(remove(&root).is_err() && install(&root, &plain).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"[]");
        fs::write(&path, &now["data_en/Items.json"]).unwrap();
        remove(&root).unwrap();
        assert_eq!(files(&root), clean);
        assert_eq!(status(&root).unwrap()["installed"], false);
    }
}
#[test]
fn only_the_same_language_files_of_the_same_game_are_written() {
    let dir = tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let p = game(&root, true);
    let plain = create(&p, "P1", "Bản đầu", true).unwrap();
    let good = slot(&p, "en");
    let with = |folder: &str, build: &str| {
        let slot = Slot {
            folder: folder.into(),
            build: build.into(),
        };
        plain.clone().with_slot(slot)
    };
    for bad in [
        "data",
        "",
        "../data_en",
        "/data_en",
        ".git",
        "a//b",
        "C:/x",
        "data_en/",
    ] {
        assert!(with(bad, &good.build).is_err(), "{bad}");
    }
    assert!(with("data_en", "short").is_err());
    let switch = plain.clone().with_slot(good.clone()).unwrap().with_switch();
    assert!(switch.is_err());
    let clean = files(&root);
    // A folder that is not a language of this game, or not the one described.
    for folder in ["ndata", "save", "js", "data_ko", "data_cn"] {
        let patch = with(folder, &good.build).unwrap();
        assert!(install(&root, &patch).is_err(), "{folder}");
        assert_eq!(files(&root), clean);
        assert!(!root.join(".kenrori-localize").exists());
    }
    // The player has another English version of the same build.
    let english = plain.with_slot(good).unwrap();
    let raw = serde_json::to_vec(&english).unwrap();
    let english: Patch = serde_json::from_slice(&raw).unwrap();
    let path = root.join("data_en/Items.json");
    fs::write(&path, "[null]").unwrap();
    assert!(install(&root, &english).is_err());
    assert!(!root.join(".kenrori-localize").exists());
    fs::write(&path, &clean["data_en/Items.json"]).unwrap();
    install(&root, &english).unwrap();
    remove(&root).unwrap();
    assert_eq!(files(&root), clean);
}
