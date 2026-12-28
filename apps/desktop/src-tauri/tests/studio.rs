use kenrori_localize::{cloud::Service, scan, Library};
use localize_store::{Details, Result, Studio};
use serde_json::{json, Value};
use std::{fs, path::Path};
#[test]
fn steam_identity_rename_and_backup() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let steam = tmp.path().join("steamapps");
    let root = steam.join("common/ISLAND/data/www");
    fs::create_dir_all(root.join("data"))?;
    fs::create_dir_all(root.join("js"))?;
    fs::create_dir_all(root.join("icon"))?;
    fs::write(
        root.join("icon/icon.png"),
        include_bytes!("../icons/icon.ico"),
    )?;
    fs::write(root.join("js/rpg_core.js"), "")?;
    fs::write(root.join("data/System.json"), r#"{"gameTitle":"Via Game"}"#)?;
    let hit = scan(&root)?.remove(0);
    assert_eq!(hit.display_name(), "Via Game");
    fs::write(
        steam.join("appmanifest_101.acf"),
        "\"installdir\" \"ISLAND\"\n\"name\" \"Steam Island\"\n\"buildid\" \"88\"",
    )?;
    assert_eq!(hit.display_name(), "Steam Island");
    let mut app = Library::open(&tmp.path().join("library.sqlite"))?;
    let id = app.extract_named(&hit, "en", "vi", Some("My island".into()), None)?;
    let p = app.list()?.remove(0);
    assert_eq!(p.name, "My island");
    assert_eq!(p.details.version, "88");
    assert!(!p.details.icon.is_empty());
    let before = app.export_rows(id)?;
    app.describe(
        id,
        "Đảo",
        &Details {
            note: "Note".into(),
            ..p.details
        },
    )?;
    assert_eq!(before, app.export_rows(id)?);
    assert_eq!(app.list()?[0].name, "Đảo");
    Ok(())
}
fn sample(src: &str, text: &str) -> Value {
    json!({"engine":"rpgmaker_mv","root":"private/path","source_lang":src,"target_lang":"vi","entries":[{"id":"hero","loc":["/1/name"],"object_id":1,"text":text,"file":"data/Actors.json","kind":"db"},{"id":"farewell","text":"Bye","loc":["/1/1"],"file":"data/Actors.json","kind":"dialogue"}]})
}
#[test]
fn references_queue_and_revision() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let file = tmp.path().join("db");
    let mut app = Library::open(&file)?;
    let id = app.import(&serde_json::to_vec(&sample("ja", "勇者"))?, "a", false)?;
    let mut other = sample("en", "Hero");
    other["entries"][1]["speaker"] = json!("Different");
    let b = app.import(&serde_json::to_vec(&other)?, "b", false)?;
    app.configure(
        id,
        Studio {
            references: vec![b],
            prompt: "Prefer glossary".into(),
            shared: [("勇者".into(), "Anh hùng".into())].into(),
            ..Default::default()
        },
    )?;
    let v = app.open_project(id)?;
    assert_eq!(v.studio["columns"][0]["rows"], json!({"hero":"Hero"}));
    assert_eq!(
        app.queue(id, vec!["hero".into(), "farewell".into(), "hero".into()])?,
        2
    );
    drop(app);
    let mut app = Library::open(&file)?;
    let t = app.task(id, None, None, true)?;
    assert_eq!(t.extra["referencePriority"], json!([["en", "Hero"]]));
    assert_eq!(t.extra["glossary"]["勇者"], "Anh hùng");
    assert!(app.task(id, None, None, false)?.extra.is_null());
    app.finish(id, &t.entry, "勇者")?;
    assert_eq!(app.audit(id)?[0]["score"], 70);
    let stale = app.task(id, None, None, false)?;
    app.editor(id,serde_json::from_value(json!({"action":"save","edits":[{"id":"farewell","revision":0,"translation":"Chào","reviewed":true}]}))?)?;
    assert!(app.finish(id, &stale.entry, "Khác").is_err());
    assert_eq!(app.open_project(id)?.studio["pending"], 0);
    assert_eq!(app.open_project(id)?.entries[1].translation, "Chào");
    Ok(())
}
#[test]
fn services_off_by_default_and_wire_formats() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let mut app = Library::open(&tmp.path().join("db"))?;
    let id = app.import(
        &serde_json::to_vec(&sample("en", "Heal 100"))?,
        "game",
        false,
    )?;
    let task = app.task(id, Some("hero"), Some(0), false)?;
    for provider in [
        "ollama",
        "lmstudio",
        "openai",
        "claude",
        "gemini",
        "deepl",
        "deepl-free",
        "google",
        "grok",
        "qwen",
        "mistral",
        "groq",
        "openrouter",
        "deepseek",
        "custom",
    ] {
        let mut s = Service {
            provider: provider.into(),
            model: "test".into(),
            endpoint: "https://example.com/v1/chat/completions".into(),
            ..Default::default()
        };
        if !matches!(provider, "ollama" | "lmstudio") {
            assert!(s.address().is_err());
            s.online = true;
            assert!(s.address()?.starts_with("https://"))
        }
        let body = s.body(&task, None)?.to_string();
        assert!(
            body.contains("Heal 100") && !body.contains("private/path") && !body.contains("Bye")
        );
        let data = match provider {
            "claude" => json!({"content":[{"text":"Hồi 100"}]}),
            "gemini" => json!({"candidates":[{"content":{"parts":[{"text":"Hồi 100"}]}}]}),
            "google" => json!({"data":{"translations":[{"translatedText":"Hồi 100"}]}}),
            "deepl" | "deepl-free" => json!({"translations":[{"text":"Hồi 100"}]}),
            "ollama" => json!({"message":{"content":"Hồi 100"}}),
            _ => json!({"choices":[{"message":{"content":"Hồi 100"}}]}),
        };
        assert_eq!(s.parse(&task, &data)?, "Hồi 100");
        assert!(s
            .parse(
                &task,
                &serde_json::from_str(&data.to_string().replace("100", "200"))?
            )
            .is_err());
        if provider == "custom" {
            for url in [
                "http://example.org/v1/chat/completions",
                "https://127.0.0.1/chat/completions",
                "https://user:key@example.org/chat/completions",
            ] {
                s.endpoint = url.into();
                assert!(s.credential().is_err())
            }
        }
    }
    Ok(())
}

#[test]
fn embedded_languages_and_shared_reviewed_memory() -> Result<()> {
    let d = tempfile::tempdir()?;
    fs::write(d.path().join("project.godot"), "config_version=5")?;
    fs::write(
        d.path().join("messages.csv"),
        "keys,en,ja,vi\nSTART,Start,開始,\n",
    )?;
    let hit = scan(d.path())?.remove(0);
    let mut app = Library::open(&d.path().join("library.sqlite"))?;
    let id = app.extract_game(&hit, "en", "vi")?;
    app.configure(
        id,
        Studio {
            locales: vec!["ja".into()],
            ..Default::default()
        },
    )?;
    let v = app.open_project(id)?;
    assert_eq!(v.studio["columns"][0]["rows"][&v.entries[0].id], "開始");
    let mut other = sample("en", "Start");
    other["entries"][0]["kind"] = json!("ui");
    let b = app.import(&serde_json::to_vec(&other)?, "ref", false)?;
    app.editor(b,serde_json::from_value(json!({"action":"save","edits":[{"id":"hero","revision":0,"translation":"Bắt đầu","reviewed":true}]}))?)?;
    let matches = app.editor(
        id,
        serde_json::from_value(json!({"action":"memory","segment":v.entries[0].id}))?,
    )?;
    assert_eq!(matches, json!(["Bắt đầu"]));
    let command =
        || serde_json::from_value(json!({"action":"find_reviewed","query":"đầu"})).unwrap();
    assert_eq!(app.editor(id, command())?[0]["project"], "ref");
    assert_eq!(app.editor(id, command())?[0]["text"], "Start");
    Ok(())
}

#[test]
fn discovers_parallel_assets_rejects_numbers_and_preserves_quests() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().join("game");
    for f in ["js", "data", "locales/en/data", "data_zh-CN"] {
        fs::create_dir_all(root.join(f))?
    }
    fs::write(root.join("js/rpg_core.js"), "")?;
    fs::write(root.join("data/System.json"), r#"{"gameTitle":"冒険 10"}"#)?;
    fs::write(
        root.join("data/Quests.json"),
        r#"[null,{"id":1,"title":"冒険","objective":"海","internal":"do_not_edit"}]"#,
    )?;
    fs::write(
        root.join("locales/en/data/System.json"),
        r#"{"gameTitle":"Adventure 10"}"#,
    )?;
    fs::write(
        root.join("data_zh-CN/System.json"),
        r#"{"gameTitle":"冒险 11"}"#,
    )?;
    let hit = scan(&root)?.remove(0);
    assert_eq!(hit.inspect_language()?["locales"], json!(["en", "zh-CN"]));
    let mut lib = Library::open(&tmp.path().join("db"))?;
    let id = lib.extract_game(&hit, "ja", "vi")?;
    let key = "data/System.json:/gameTitle";
    lib.configure(
        id,
        Studio {
            locales: vec!["zh-CN".into(), "en".into()],
            priority: vec!["local-en".into()],
            ..Default::default()
        },
    )?;
    let view = lib.open_project(id)?;
    assert_eq!(view.studio["columns"][0]["rows"][key], "Adventure 10");
    assert_eq!(view.studio["columns"][1]["conflicts"][key], "冒险 11");
    let task = lib.task(id, Some(key), Some(0), true)?;
    assert_eq!(
        task.extra["referencePriority"],
        json!([["en", "Adventure 10"]])
    );
    assert_eq!(view.entries.len(), 3);
    lib.editor(id,serde_json::from_value(json!({"action":"save","edits":[{"id":"data/Quests.json:/1/title","revision":0,"translation":"Phiêu lưu","reviewed":false}]}))?)?;
    let trial = lib.build_trial(id, &root, tmp.path())?;
    assert!(fs::read_to_string(trial.join("data/Quests.json"))?.contains("Phiêu lưu"));
    assert!(fs::read_to_string(root.join("data/Quests.json"))?.contains("冒険"));
    Ok(())
}
#[test]
fn story_rules_limited_to_speaker_and_arc() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let mut lib = Library::open(&tmp.path().join("db"))?;
    let mut game = sample("en", "Hello");
    for e in game["entries"].as_array_mut().unwrap() {
        e["speaker"] = json!("Mai");
    }
    let id = lib.import(&serde_json::to_vec(&game)?, "Arc", false)?;
    lib.configure(id,serde_json::from_value(json!({"story":"Friends","rules":[{"from":"Mai","to":"Lan","address":"tớ-cậu","start":"farewell"}]}))?)?;
    assert_eq!(
        lib.task(id, Some("hero"), Some(0), true)?.extra["speech"],
        json!([])
    );
    assert_eq!(
        lib.task(id, Some("farewell"), Some(0), true)?.extra["speech"],
        json!([{"from":"Mai","to":"Lan","address":"tớ-cậu"}])
    );
    assert!(lib
        .task(id, Some("farewell"), Some(0), false)?
        .extra
        .is_null());
    Ok(())
}

#[test]
fn search_across_files_safe_revisions_history_flags_and_restore() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let file = tmp.path().join("library");
    let mut app = Library::open(&file)?;
    let mut data = sample("en", "Heal 5");
    data["entries"][0]["translation"] = json!("Hồi 5");
    data["entries"][1]["file"] = json!("data/Text.json");
    data["entries"][1]["translation"] = json!("Hồi");
    data["entries"][1]["reviewed"] = json!(true);
    let id = app.import(&serde_json::to_vec(&data)?, "Story", false)?;
    let mut cmd = |v| app.editor(id, serde_json::from_value(v)?);
    cmd(json!({"action":"mark","segment":"hero","star":true,"later":false}))?;
    cmd(json!({"action":"checkpoint","auto":true}))?;
    let copies = cmd(json!({"action":"checkpoint","auto":null}))?;
    let snapshot = &copies["copies"][0]["id"];
    let q = |r: &str| json!({"action":"search","query":r"^hồi(.*)$","sensitive":false,"regex":true,"replacement":r,"offset":0});
    assert_eq!(cmd(q("Phục hồi 9"))?["edits"], json!([]));
    let changes = cmd(q("Phục hồi$1"))?;
    assert_eq!(changes["found"], 2);
    assert_eq!(changes["edits"].as_array().unwrap().len(), 1);
    let v = cmd(json!({"action":"save","edits":changes["edits"]}))?;
    assert_eq!(v["rows"][0]["translation"], "Phục hồi 5");
    assert!(cmd(json!({"action":"save","edits":changes["edits"]})).is_err());
    assert_eq!(
        cmd(json!({"action":"segment_history","segment":"hero"}))?[0]["text"],
        "Hồi 5"
    );
    assert_eq!(cmd(json!({"action":"activity"}))?["days"][0][1], 1);
    let mut app = Library::open(&file)?;
    assert_eq!(
        app.open_project(id)?.studio["flags"]["hero"],
        json!([true, false])
    );
    app.restore(id, serde_json::from_value(snapshot.clone())?)?;
    assert_eq!(app.open_project(id)?.entries[0].translation, "Hồi 5");
    Ok(())
}
#[test]
fn one_page_at_a_time_knows_kinds_of_text_and_repeats() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let mut app = Library::open(&tmp.path().join("library.sqlite"))?;
    let line = |id: &str, text: &str, kind: &str, translation: &str| json!({"id":id,"file":"game/a.rpy","text":text,"kind":kind,"translation":translation});
    let mut entries = vec![
        line("yes", "Yes", "dialogue", "Ừ"),
        line("right", "Right", "ui", "Phải"),
        line("right2", "Right", "ui", "Đúng"),
        line("right3", "Right", "ui", ""),
        // Lost its variable in an older version of the project.
        line("hello", "Hi [name]", "dialogue", "Chào"),
        line("hello2", "Hi [name]", "dialogue", ""),
        line("file", "door_key", "ui", ""),
    ];
    for i in 0..150 {
        entries.push(line(&format!("yes{i}"), "Yes", "ui", ""));
    }
    let raw = serde_json::to_vec(
        &json!({"engine":"renpy","source_lang":"en","target_lang":"vi","entries":entries}),
    )?;
    let id = app.import(&raw, "Lines", false)?;
    let mut ask = |command: Value| app.editor(id, serde_json::from_value(command)?);
    let page = |area: Value, from: u64, todo: bool| json!({"action":"page","from":from,"query":"","todo":todo,"area":area});
    let ids = |v: &Value| -> Vec<String> {
        v["entries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["id"].as_str().unwrap().into())
            .collect()
    };
    let story = ask(page(json!("story"), 0, false))?;
    assert_eq!(ids(&story), ["yes", "hello", "hello2"]);
    assert_eq!(story["next"], Value::Null);
    assert_eq!(ids(&ask(page(json!("story"), 0, true))?), ["hello2"]);
    assert_eq!(ids(&ask(page(json!("outside"), 0, false))?), ["file"]);
    // The second page starts at the line that did not fit on the first one.
    let first = ask(page(json!("interface"), 0, true))?;
    let second = ask(page(
        json!("interface"),
        first["next"].as_u64().unwrap(),
        true,
    ))?;
    assert_eq!((ids(&first).len(), ids(&second).len()), (100, 51));
    assert_eq!(ids(&second)[0], "yes99");
    assert_eq!(
        ask(json!({"action":"overview"}))?,
        json!({"areas":{"story":[3,1],"interface":[153,151],"outside":[1,1]},"repeats":150})
    );
    // Two translations for one text, or one that fails the checks, are not spread.
    assert_eq!(ask(json!({"action":"fill_repeats"}))?, 150);
    assert_eq!(
        ids(&ask(page(Value::Null, 0, true))?),
        ["right3", "hello2", "file"]
    );
    let filled = ask(page(json!("interface"), 0, false))?;
    assert_eq!(filled["entries"][3]["translation"], "Ừ");
    assert_eq!(filled["entries"][3]["reviewed"], false);
    assert_eq!(ask(json!({"action":"fill_repeats"}))?, 0);
    assert_eq!(ask(json!({"action":"undo","brief":true}))?, 150);
    assert_eq!(ask(json!({"action":"overview"}))?["repeats"], 150);
    ask(json!({"action":"fill_repeats"}))?;
    let rows = ask(json!({"action":"undo"}))?;
    assert_eq!(rows["rows"].as_array().unwrap().len(), 150);
    Ok(())
}
#[test]
fn interchange_preserves_keys_escaping_and_revision() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let mut lib = Library::open(&tmp.path().join("db"))?;
    let mut p = sample("en", "=HYPERLINK() & <a>, \" \n");
    p["entries"][0]["translation"] = json!("'Xin <a> & chào\n");
    let id = lib.import(&serde_json::to_vec(&p)?, "Draft", false)?;
    let other = lib.import(&serde_json::to_vec(&p)?, "Other", true)?;
    for ext in ["xlsx", "xliff", "tmx", "csv"] {
        let bytes = lib.export_format(id, ext)?;
        assert!(lib.import_format(other, ext, &bytes).is_err());
        assert_eq!(lib.import_format(id, ext, &bytes)?["rows"], json!([]));
        if ext == "csv" {
            assert!(String::from_utf8(bytes)?.contains("'=HYPERLINK"))
        }
    }
    let csv = String::from_utf8(lib.export_format(id, "csv")?)?.replace("chào", "chào bạn");
    assert_eq!(
        lib.import_format(id, "csv", csv.as_bytes())?["rows"][0]["translation"],
        "'Xin <a> & chào bạn\n"
    );
    assert!(lib.import_format(id, "csv", csv.as_bytes())?["conflicts"].is_array());
    assert!(lib
        .import_format(
            id,
            "tmx",
            b"<!DOCTYPE tmx [<!ENTITY x 'foo'>]><tmx>&x;</tmx>"
        )
        .is_err());
    Ok(())
}

#[test]
fn localized_streaming_assets_and_renpy_tl() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().join("Game");
    fs::create_dir_all(root.join("Demo_Data/StreamingAssets"))?;
    fs::write(root.join("Demo_Data/globalgamemanagers"), "fixture")?;
    fs::write(root.join("Demo_Data/StreamingAssets/dialog.csv"),"Key,Id,Japanese(ja),English(en),Chinese(zh-CN)\nGREET,123,こんばんは,Good evening,晚上好\n")?;
    let mut app = Library::open(&tmp.path().join("db"))?;
    let id = app.extract_game(&scan(&root)?.remove(0), "ja", "vi")?;
    let v = app.open_project(id)?;
    assert_eq!(v.entries.len(), 1);
    assert_eq!(v.entries[0].text, "こんばんは");
    assert_eq!(v.studio["locales"], json!(["en", "zh-CN"]));
    fs::create_dir_all(root.join("game/tl/french"))?;
    fs::write(
        root.join("game/script.rpy"),
        "label start:\n    a \"Hello!\"\n    a \"Goodbye!\"\n    menu:\n        \"Go home\":\n            pass\n        \"Pay [n] coins\":\n            pass\n        \"Stay\":\n            pass\n",
    )?;
    fs::write(root.join("game/tl/french/script.rpy"),"# game/script.rpy:2\ntranslate french start_abc:\n    # a \"Hello!\"\n    a \"Bonjour !\"\n# game/script.rpy:3\ntranslate french start_efg:\n    # a \"Other!\"\n    a \"Autre !\"\n")?;
    // Ren'Py keeps choices and menus apart from dialogue, in any file.
    fs::write(root.join("game/tl/french/menus.rpy"), "translate french strings:\n    # game/script.rpy:5\n    old \"Go home\"\n    new \"Rentrer\"\n\n    old \"Pay [n] coins\"\n    new \"Payer\"\n    old \"Stay\"\n    new \"Rester\"\n    old \"Stay\"\n    new \"Attendre\"\n")?;
    let hit = scan(&root)?
        .into_iter()
        .find(|h| h.engine == "renpy")
        .unwrap();
    let id = app.extract_game(&hit, "en", "vi")?;
    app.configure(
        id,
        Studio {
            locales: vec!["fr".into()],
            ..Default::default()
        },
    )?;
    let v = app.open_project(id)?;
    let rows = &v.studio["columns"][0]["rows"];
    assert_eq!(rows.as_object().unwrap().len(), 2);
    assert_eq!(rows[&v.entries[0].id], "Bonjour !");
    assert_eq!(v.entries[2].text, "Go home");
    assert_eq!(rows[&v.entries[2].id], "Rentrer");
    let warned = &v.studio["columns"][0]["conflicts"];
    assert_eq!(warned[&v.entries[3].id], "Payer");
    assert!(warned[&v.entries[4].id].is_null());
    assert_eq!(v.entries[2].extra["area"], "story");
    Ok(())
}
#[test]
fn compiled_renpy_game_from_scan_to_columns() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().join("Harbour");
    let story =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../crates/adapters/tests/renpy/8.6/game");
    for file in [
        "script.rpyc",
        "tl/french/script.rpyc",
        "tl/japanese/script.rpyc",
    ] {
        let to = root.join("game").join(file);
        fs::create_dir_all(to.parent().unwrap())?;
        fs::copy(story.join(file), to)?;
    }
    fs::write(root.join("game/odd.rpyc"), "RENPY RPC2")?;
    let hit = scan(&root)?.remove(0);
    assert_eq!(hit.engine, "renpy");
    assert!(hit.capabilities.extract && hit.capabilities.patch && hit.capabilities.font);
    let seen = hit.inspect_language()?;
    assert_eq!(seen["locales"], json!(["fr", "ja"]));
    assert_eq!(seen["skipped"], 1);
    assert_eq!(seen["exceptions"][0]["file"], "game/odd.rpyc");
    let mut app = Library::open(&tmp.path().join("db"))?;
    let id = app.extract_game(&hit, "en", "vi")?;
    app.configure(
        id,
        Studio {
            locales: vec!["fr".into(), "ja".into()],
            ..Default::default()
        },
    )?;
    let v = app.open_project(id)?;
    assert_eq!(v.entries.len(), 17);
    let french = &v.studio["columns"][0]["rows"];
    assert_eq!(french[&v.entries[2].id], "La pluie tombe sur [place].");
    let japanese = &v.studio["columns"][1]["rows"];
    assert_eq!(japanese[&v.entries[7].id], "黙っている。");
    assert_eq!(v.entries[2].extra["area"], "story");
    assert_eq!(v.entries[13].extra["area"], "interface");
    // The paged editor shows the same languages without opening the project.
    let page = json!({"action":"page","from":0,"query":"Rain","todo":false});
    let page = app.editor(id, serde_json::from_value(page)?)?;
    assert_eq!(
        page["others"][&v.entries[2].id],
        json!([
            ["fr", "La pluie tombe sur [place].", ""],
            ["ja", "雨が降る。", "⚠ "]
        ])
    );
    Ok(())
}
/// stage.rpa holds the story of `renpy/source` with drawings made for this test,
/// packed as RPA-3.0 by Python's own pickle and zlib.
#[test]
fn packed_renpy_pictures_are_read_and_never_written() -> Result<()> {
    use base64::{prelude::BASE64_STANDARD as b64, Engine};
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().join("Harbour");
    let game = root.join("game");
    let packed = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../crates/adapters/tests/renpy/stage.rpa");
    fs::create_dir_all(&game)?;
    fs::copy(&packed, game.join("stage.rpa"))?;
    let mut app = Library::open(&tmp.path().join("db"))?;
    let id = app.extract_game(&scan(&root)?.remove(0), "en", "vi")?;
    let entries = app.open_project(id)?.entries;
    let line = |text: &str| {
        let found = entries.iter().find(|e| e.text.starts_with(text));
        found.unwrap().extra["scene"].clone()
    };
    assert_eq!(line("Rain falls on")["bg"], "bg harbour");
    assert_eq!(line("You came.")["say"], "smile");
    assert_eq!(
        line("You came.")["stage"][1],
        json!({"show":"mai","at":"left"})
    );
    let media = app.media(id, &root)?;
    let at = |name: &str| media.files.iter().position(|f| f.name == name).unwrap();
    let pier = at("game/scenes/pier at dusk.png");
    let dusk = at("game/tl/japanese/scenes/pier at dusk.png");
    let an = at("game/sprites/an.png");
    assert_eq!(media.files.len(), 19);
    assert_eq!(media.files[at("game/audio/an_01.ogg")].mime, "audio/ogg");
    assert_eq!(media.images["bg harbour"], "scenes/pier at dusk.png");
    assert_eq!(media.layout["w"], 1920);
    assert_eq!(media.layout["height"], 278);
    assert_eq!(media.files[dusk].locale, "japanese");
    assert_eq!(media.files[dusk].group, media.files[pier].group);
    let sent = serde_json::to_value(&media)?;
    assert_eq!(sent["files"][pier]["archive"], "game/stage.rpa");
    // Characters made of layers. "sad" is a file that only its name announces.
    assert_eq!(sent["sprites"]["mai"]["layers"][4]["image"], "mai_face_sad");
    assert_eq!(sent["images"]["mai_face_sad"], "images/mai_face_sad.png");
    assert_eq!(sent["sprites"]["bo"]["size"], json!([520.0, 860.0]));
    assert_eq!(sent["places"]["near"][0]["zoom"], 1.2);
    assert_eq!(sent["actors"]["m"], "mai");
    let named = media.sprites.values().flat_map(|s| &s.layers);
    for image in named.map(|l| &l.image).filter(|i| i.ends_with(".png")) {
        at(&format!("game/{image}"));
    }
    let picture = |i: usize| -> Result<Vec<u8>> {
        let value = media.load(i)?;
        let uri = value["uri"].as_str().unwrap();
        Ok(b64.decode(uri.strip_prefix("data:image/png;base64,").unwrap())?)
    };
    let bytes = picture(pier)?;
    assert!(bytes.starts_with(b"\x89PNG") && bytes != picture(dusk)?);
    assert!(media.font(pier).is_err());
    assert_eq!(fs::read(game.join("stage.rpa"))?, fs::read(&packed)?);
    assert_eq!(fs::read_dir(&game)?.count(), 1);
    // A loose file wins, as in the engine.
    fs::create_dir(game.join("scenes"))?;
    fs::write(game.join("scenes/Pier at dusk.png"), picture(an)?)?;
    let media = app.media(id, &root)?;
    let loose: Vec<_> = media.files.iter().filter(|f| f.archive.is_none()).collect();
    assert_eq!(media.files.len(), 19);
    assert_eq!(loose.len(), 1);
    assert_eq!(loose[0].name, "game/scenes/Pier at dusk.png");
    assert_eq!(loose[0].over.as_deref(), Some("game/stage.rpa"));
    Ok(())
}
/// A new image for a packed one stands beside the archive, and taking it away
/// leaves the game folder as it was.
#[test]
fn packed_picture_is_replaced_by_a_loose_file_and_comes_back() -> Result<()> {
    use base64::{prelude::BASE64_STANDARD as b64, Engine};
    use kenrori_localize::media::Media;
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().join("Harbour");
    let game = root.join("game");
    let packed = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../crates/adapters/tests/renpy/stage.rpa");
    fs::create_dir_all(&game)?;
    fs::copy(&packed, game.join("stage.rpa"))?;
    let mut app = Library::open(&tmp.path().join("db"))?;
    let id = app.extract_game(&scan(&root)?.remove(0), "en", "vi")?;
    let at = |m: &Media, name: &str| m.files.iter().position(|f| f.name == name).unwrap();
    let look = |m: &Media, i: usize| -> Result<(Vec<u8>, String)> {
        let value = m.load(i)?;
        let raw = value["uri"].as_str().unwrap().split_once(',').unwrap().1;
        Ok((b64.decode(raw)?, value["digest"].as_str().unwrap().into()))
    };
    let tree = || -> Vec<_> {
        let mut found: Vec<_> = walk(&root).into_iter().collect();
        found.sort();
        found
    };
    let before = tree();
    let store = tmp.path().join("backups");
    let mut m = app.media(id, &root)?;
    let pier = at(&m, "game/scenes/pier at dusk.png");
    let (original, digest) = look(&m, pier)?;
    let one = look(&m, at(&m, "game/sprites/an.png"))?.0;
    let two = look(&m, at(&m, "game/tl/japanese/scenes/pier at dusk.png"))?.0;
    let make = |m: &Media, from: &str, to: &[u8], name: &str| -> Result<std::path::PathBuf> {
        let file = tmp.path().canonicalize()?.join(name);
        fs::write(&file, m.package(pier, &store, from, b64.encode(to))?)?;
        Ok(file)
    };
    // Nothing to go back to, a stale digest, no change.
    assert!(m.change(pier, &store, None).is_err());
    assert!(make(&m, &"0".repeat(64), &one, "stale").is_err());
    assert!(make(&m, &digest, &original, "none").is_err());
    let first = make(&m, &digest, &one, "one.klimage")?;
    // The package names its image and is not taken for another one.
    let other = at(&m, "game/sprites/an.png");
    assert!(m.change(other, &store, Some(&first)).is_err());
    assert_eq!(tree(), before);

    let loose = game.join("scenes/pier at dusk.png");
    let file = m.change(pier, &store, Some(&first))?;
    assert_eq!(file.name, "game/scenes/pier at dusk.png");
    assert_eq!(
        (file.archive.as_deref(), file.over.as_deref()),
        (None, Some("game/stage.rpa"))
    );
    assert_eq!(fs::read(&loose)?, one);
    assert_eq!(look(&m, pier)?.0, one);
    assert_eq!(fs::read(game.join("stage.rpa"))?, fs::read(&packed)?);

    // The same after the app is opened again. The list keeps its order.
    let mut m = app.media(id, &root)?;
    assert_eq!(m.files.len(), 19);
    assert_eq!(at(&m, "game/scenes/pier at dusk.png"), pier);
    assert_eq!(m.files[pier].over.as_deref(), Some("game/stage.rpa"));
    // A better version, made on top of the installed one, also fits a clean game.
    let second = make(&m, &look(&m, pier)?.1, &two, "two.klimage")?;
    let patch: serde_json::Value = serde_json::from_slice(&fs::read(&second)?)?;
    assert_eq!(patch["source"], digest);
    assert!(make(&m, &look(&m, pier)?.1, &original, "back").is_err());
    m.change(pier, &store, Some(&second))?;
    assert_eq!(fs::read(&loose)?, two);
    // The first package again, then back to the archive.
    m.change(pier, &store, Some(&first))?;
    m.change(pier, &store, None)?;
    assert_eq!(tree(), before);
    assert_eq!(look(&m, pier)?.0, original);
    assert_eq!(m.files[pier].archive.as_deref(), Some("game/stage.rpa"));
    assert_eq!(fs::read_dir(&store)?.count(), 0);

    // Two images share the new folder. The last one to go takes it along.
    let bo = at(&m, "game/sprites/bo_body.png");
    let an = at(&m, "game/sprites/an.png");
    for i in [bo, an] {
        let digest = look(&m, i)?.1;
        let file = tmp.path().canonicalize()?.join(format!("{i}.klimage"));
        fs::write(&file, m.package(i, &store, &digest, b64.encode(&original))?)?;
        m.change(i, &store, Some(&file))?;
    }
    m.change(bo, &store, None)?;
    assert_eq!(fs::read(game.join("sprites/an.png"))?, original);
    let mut m = app.media(id, &root)?;
    m.change(an, &store, None)?;
    assert_eq!(tree(), before);
    assert_eq!(fs::read_dir(&store)?.count(), 0);

    // The image and the translated text do not get in each other's way.
    let title = app.open_project(id)?.entries;
    let line = title.iter().find(|e| e.text == "You came.").unwrap();
    let edit = json!({"id":line.id,"revision":0,"translation":"Cậu đến rồi.","reviewed":true});
    let save = json!({"action":"save","edits":[edit]});
    app.editor(id, serde_json::from_value(save)?)?;
    m.change(pier, &store, Some(&second))?;
    app.native_patch(id, &root, "install", None)?;
    let mut m = app.media(id, &root)?;
    m.change(pier, &store, None)?;
    assert!(!loose.exists());
    app.native_patch(id, &root, "remove", None)?;

    // Another tool changed the image. Leave it.
    m.change(pier, &store, Some(&first))?;
    fs::write(&loose, "mod")?;
    assert!(m.change(pier, &store, None).is_err());
    assert!(m.change(pier, &store, Some(&second)).is_err());
    assert_eq!(fs::read(&loose)?, b"mod");
    // Someone deleted it. The archive counts again.
    fs::remove_file(&loose)?;
    let mut m = app.media(id, &root)?;
    assert!(m.change(pier, &store, None).is_err());
    // A folder of the player stays, whatever the case of its name.
    fs::remove_dir(game.join("scenes"))?;
    fs::create_dir(game.join("Scenes"))?;
    fs::write(game.join("Scenes/note.txt"), "mine")?;
    let file = m.change(pier, &store, Some(&first))?;
    assert_eq!(file.name, "game/Scenes/pier at dusk.png");
    let mut m = app.media(id, &root)?;
    let moved = at(&m, "game/Scenes/pier at dusk.png");
    // The archive is gone, so the loose image is the only one left.
    fs::rename(game.join("stage.rpa"), tmp.path().join("aside"))?;
    assert!(m.change(moved, &store, None).is_err());
    fs::rename(tmp.path().join("aside"), game.join("stage.rpa"))?;
    m.change(moved, &store, None)?;
    assert_eq!(fs::read(game.join("Scenes/note.txt"))?, b"mine");
    assert_eq!(fs::read_dir(game.join("Scenes"))?.count(), 1);
    // A file that appeared after the list was made is not written over.
    fs::write(game.join("Scenes/Pier at dusk.png"), "new")?;
    let index = m
        .files
        .iter()
        .position(|f| f.archive.is_some() && f.name.ends_with("Scenes/pier at dusk.png"));
    assert!(m.change(index.unwrap(), &store, Some(&first)).is_err());
    assert_eq!(fs::read(game.join("Scenes/Pier at dusk.png"))?, b"new");
    Ok(())
}
/// What the translator sees in the game is what a player gets from the package.
#[test]
fn translated_pictures_travel_with_the_text() -> Result<()> {
    use base64::{prelude::BASE64_STANDARD as b64, Engine};
    let tmp = tempfile::tempdir()?;
    let packed = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../crates/adapters/tests/renpy/stage.rpa");
    let copy = |name: &str| -> Result<std::path::PathBuf> {
        let root = tmp.path().join(name);
        fs::create_dir_all(root.join("game"))?;
        fs::copy(&packed, root.join("game/stage.rpa"))?;
        Ok(root)
    };
    let (mine, other, player) = (copy("Mine")?, copy("Other")?, copy("Player")?);
    let store = tmp.path().join("backups");
    let mut app = Library::open(&tmp.path().join("db"))?;
    let id = app.extract_game(&scan(&mine)?.remove(0), "en", "vi")?;
    let second = app.extract_game(&scan(&other)?.remove(0), "en", "vi")?;
    assert!(app.pictures(id, &store)?.is_empty());
    let entries = app.open_project(id)?.entries;
    let line = entries.iter().find(|e| e.text == "You came.").unwrap();
    let edit = json!({"id":line.id,"revision":0,"translation":"Cậu đến rồi.","reviewed":true});
    let save = json!({"action":"save","edits":[edit]});
    app.editor(id, serde_json::from_value(save)?)?;
    let names = ["game/scenes/pier at dusk.png", "game/sprites/an.png"];
    let mut m = app.media(id, &mine)?;
    let at = names.map(|n| m.files.iter().position(|f| f.name == n).unwrap());
    let raw = |i: usize| -> Result<(String, String)> {
        let value = m.load(at[i])?;
        let uri = value["uri"].as_str().unwrap().split_once(',').unwrap().1;
        Ok((uri.into(), value["digest"].as_str().unwrap().into()))
    };
    let originals = [raw(0)?, raw(1)?];
    for (i, index) in at.into_iter().enumerate() {
        let file = tmp.path().canonicalize()?.join(format!("{i}.klimage"));
        let image = originals[1 - i].0.clone();
        fs::write(&file, m.package(index, &store, &originals[i].1, image)?)?;
        m.change(index, &store, Some(&file))?;
    }
    let images = app.pictures(id, &store)?;
    assert_eq!(images.keys().map(String::as_str).collect::<Vec<_>>(), names);
    assert_eq!(images[names[0]].source, originals[0].1);
    // Another copy of the game has none of them.
    assert!(app.pictures(second, &store)?.is_empty());

    let patch = app
        .package(id, "P1", "Thử", true, true)?
        .with_images(images)?;
    localize_patcher::install(&player, &patch)?;
    for (i, name) in names.iter().enumerate() {
        let want = b64.decode(&originals[1 - i].0)?;
        assert_eq!(fs::read(player.join(name))?, want);
        assert_eq!(fs::read(mine.join(name))?, want);
    }
    localize_patcher::remove(&player)?;
    assert_eq!(fs::read_dir(player.join("game"))?.count(), 1);
    // The translator's own copy already has loose pictures. They are not touched.
    let error = localize_patcher::install(&mine, &patch)
        .unwrap_err()
        .to_string();
    assert!(error.contains(names[0]), "{error}");
    // Changed or taken off by hand, a picture does not go into the package.
    fs::write(mine.join(names[0]), "mod")?;
    m.change(at[1], &store, None)?;
    assert!(app.pictures(id, &store)?.is_empty());
    Ok(())
}
fn walk(folder: &Path) -> Vec<(std::path::PathBuf, Vec<u8>)> {
    let mut out = vec![];
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            out.push((path.clone(), vec![]));
            out.extend(walk(&path));
        } else {
            out.push((path.clone(), fs::read(&path).unwrap()));
        }
    }
    out
}
#[test]
fn steam_multiple_libraries_and_portable_opt_in() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let dir = tmp.path();
    let base = dir.join("Steam");
    let second = dir.join("Games");
    fs::create_dir_all(base.join("steamapps"))?;
    fs::create_dir_all(second.join("steamapps/common/Sky"))?;
    fs::write(
        base.join("steamapps/libraryfolders.vdf"),
        format!("\"path\" \"{}\"", second.display()),
    )?;
    for (id, folder) in [(123, "Sky"), (456, "../Sky")] {
        fs::write(
            second.join(format!("steamapps/appmanifest_{id}.acf")),
            format!("\"name\" \"Sky Village\"\n\"installdir\" \"{folder}\""),
        )?;
    }
    let games = kenrori_localize::profile::steam_library(&base)?;
    assert_eq!(games.len(), 1);
    assert_eq!(games[0].appid, "123");
    let exe = dir.join("app.exe");
    assert_eq!(kenrori_localize::data_dir(&exe, base.clone())?, base);
    fs::write(dir.join("portable.flag"), "")?;
    assert_eq!(
        kenrori_localize::data_dir(&exe, base)?,
        dir.canonicalize()?.join("KenroriData")
    );
    Ok(())
}
#[test]
fn credential_names_are_separate_and_backwards_compatible() -> Result<()> {
    let mut s = Service {
        provider: "openai".into(),
        online: true,
        ..Default::default()
    };
    assert_eq!(s.credential()?, "KenroriLocalize/openai");
    s.profile = "Team_A".into();
    assert_eq!(s.credential()?, "KenroriLocalize/openai/profile/Team_A");
    s.profile = "../B".into();
    assert!(s.credential().is_err());
    Ok(())
}
#[test]
fn mz_translation_takes_the_place_of_a_game_language() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let game = tmp.path().join("game");
    for (file, text) in [
        ("js/rmmz_core.js", "core"),
        ("js/plugins.js", "var $plugins = [];\n"),
        ("data/System.json", r#"{"gameTitle":"冒険"}"#),
        ("data/Items.json", r#"[null,{"id":1,"name":"豆"}]"#),
        ("data_en/System.json", r#"{"gameTitle":"Adventure"}"#),
        ("data_en/Items.json", r#"[null,{"id":1,"name":"Bean"}]"#),
        ("data_tc/System.json", r#"{"gameTitle":"冒險"}"#),
    ] {
        let path = game.join(file);
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(path, text)?;
    }
    let read = |root: &Path, file: &str| fs::read_to_string(root.join(file)).unwrap();
    let hit = scan(&game)?.remove(0);
    let root = game.canonicalize()?;
    let mut lib = Library::open(&tmp.path().join("db"))?;
    let id = lib.extract_game(&hit, "ja", "vi")?;
    let view = lib.open_project(id)?;
    assert!(view.native_patch && view.trial_available);
    let folders = json!({"en":"data_en","zh-TW":"data_tc"});
    assert_eq!(view.studio["folders"], folders);
    assert_eq!(view.studio["settings"].get("slot"), None);
    lib.editor(id,serde_json::from_value(json!({"action":"save","edits":[{"id":"data/System.json:/gameTitle","revision":0,"translation":"Phiêu lưu","reviewed":true}]}))?)?;

    // Without a choice the source language is replaced, as before.
    assert_eq!(lib.native_patch(id, &root, "install", None)?, 0);
    assert!(read(&root, "data/System.json").contains("Phiêu lưu"));
    assert!(read(&root, "data_en/System.json").contains("Adventure"));
    let choose = |slot: &str| serde_json::from_value::<Studio>(json!({"slot":slot}));
    assert!(lib.configure(id, choose("../x")?).is_err());
    lib.configure(id, choose("en")?)?;
    assert_eq!(lib.native_patch(id, &root, "install", None)?, 0);
    assert!(read(&root, "data/System.json").contains("冒険"));
    assert!(read(&root, "data_en/System.json").contains("Phiêu lưu"));
    assert_eq!(lib.patch_status(id, &root)?["folder"], "data_en");
    // What is in the game now is not a source to read again.
    assert!(lib.preview_update(id, &root).is_err());
    lib.native_patch(id, &root, "remove", None)?;
    assert!(read(&root, "data_en/System.json").contains("Adventure"));

    // The package and the copy for trials follow the same choice.
    let patch = lib.package(id, "P1", "Bản đầu", true, true)?;
    assert_eq!(patch.slot().map(|s| s.folder.as_str()), Some("data_en"));
    let trial = lib.build_trial(id, &root, tmp.path())?;
    assert!(read(&trial, "data/System.json").contains("冒険"));
    assert!(read(&trial, "data_en/System.json").contains("Phiêu lưu"));
    for same in ["data_en/Items.json", "data_tc/System.json"] {
        assert_eq!(read(&trial, same), read(&root, same));
    }
    lib.configure(id, choose("ko")?)?;
    assert!(lib.package(id, "P1", "Bản đầu", true, true).is_err());
    assert!(lib.build_trial(id, &root, tmp.path()).is_err());

    // A project from before this choice existed learns the folders on update.
    let mut old = localize_adapters::clean_extract(&root, "rpgmaker_mz", "ja", "vi")?;
    old.extra.remove("language_folders");
    let id = lib.import(&serde_json::to_vec(&old)?, "Cũ", true)?;
    assert_eq!(lib.open_project(id)?.studio["folders"], json!({}));
    lib.configure(id, choose("en")?)?;
    assert!(lib.package(id, "P1", "Bản đầu", true, false).is_err());
    let plan = lib.preview_update(id, &root)?;
    lib.apply_update(id, &root, &plan.token)?;
    assert_eq!(lib.open_project(id)?.studio["folders"], folders);
    Ok(())
}
#[test]
fn a_column_shows_what_the_file_of_that_language_holds() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let game = tmp.path().join("game");
    for (file, text) in [
        ("js/rmmz_core.js", "core"),
        ("data/System.json", r#"{"gameTitle":"冒険"}"#),
        (
            "data/Actors.json",
            r#"[null,{"id":1,"name":"主人公"},{"id":2,"name":"ヒカリ"},{"id":3,"name":"レオ"},{"id":4,"name":"サナエ"}]"#,
        ),
        (
            "data_en/Actors.json",
            r#"[null,{"id":1,"name":"主人公"},{"id":2,"name":"ヒカリ"},{"id":3,"name":"レオくん"},{"id":4,"name":"Sanae"}]"#,
        ),
    ] {
        let path = game.join(file);
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(path, text)?;
    }
    let hit = scan(&game)?.remove(0);
    let mut lib = Library::open(&tmp.path().join("db"))?;
    let id = lib.extract_game(&hit, "ja", "vi")?;
    lib.configure(id, serde_json::from_value(json!({"locales":["en"]}))?)?;
    let studio = lib.open_project(id)?.studio;
    let name = |i: usize| format!("data/Actors.json:/{i}/name");
    let column = &studio["columns"][0];
    for i in [1, 2, 3] {
        assert_eq!(column["notes"][name(i)], "source");
        assert_eq!(column["rows"].get(name(i)), None);
    }
    assert_eq!(column["rows"][name(4)], "Sanae");
    // Sent apart only where the line itself would not show it.
    assert_eq!(column["kept"], json!({ name(3): "レオくん" }));
    assert_eq!(studio["coverage"]["en"]["untranslated"], 3);
    Ok(())
}
#[test]
fn names_from_a_table_reach_a_project_of_an_older_version() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let game = tmp.path().join("game");
    for (file, text) in [
        ("js/rmmz_core.js", "core"),
        ("data/System.json", r#"{"gameTitle":"冒険"}"#),
        (
            "data/Actors.json",
            r#"[null,{"id":1,"name":"ヒカリ"},{"id":2,"name":"レオ"}]"#,
        ),
        (
            "data_en/Actors.json",
            r#"[null,{"id":1,"name":"ヒカリ"},{"id":2,"name":"レオ"}]"#,
        ),
        (
            "ndata/names.csv",
            "ja,en,ko\nヒカリ,Hikari,히카리\nレオ,Leo,레오\n",
        ),
    ] {
        let path = game.join(file);
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(path, text)?;
    }
    let hit = scan(&game)?.remove(0);
    // Korean has no folder, only the table.
    assert_eq!(hit.inspect_language()?["locales"], json!(["en", "ko"]));
    let root = game.canonicalize()?;
    let mut lib = Library::open(&tmp.path().join("db"))?;
    // As Beta 11 read this game.
    let mut old = localize_adapters::clean_extract(&root, "rpgmaker_mz", "ja", "vi")?;
    for e in old.entries.iter_mut().filter(|e| e.file.contains("Actors")) {
        let text = e.text.clone();
        e.extra.insert("parallel".into(), json!({ "en": text }));
        e.translation = "Tên".into();
    }
    let id = lib.import(&serde_json::to_vec(&old)?, "Cũ", true)?;
    lib.configure(id, serde_json::from_value(json!({"locales":["en","ko"]}))?)?;
    let studio = lib.open_project(id)?.studio;
    assert_eq!(studio["tables"], json!(null));
    assert_eq!(studio["coverage"]["en"]["untranslated"], 2);

    let plan = lib.preview_update(id, &root)?;
    lib.apply_update(id, &root, &plan.token)?;
    let view = lib.open_project(id)?;
    let studio = view.studio;
    let files = json!(["ndata/names.csv"]);
    assert_eq!(studio["tables"], json!({"en":files,"ko":files}));
    let name = |i: usize| format!("data/Actors.json:/{i}/name");
    for (column, names) in [(0, ["Hikari", "Leo"]), (1, ["히카리", "레오"])] {
        let rows = &studio["columns"][column]["rows"];
        assert_eq!([&rows[name(1)], &rows[name(2)]], names);
    }
    assert!(view
        .entries
        .iter()
        .filter(|e| e.file.contains("Actors"))
        .all(|e| e.translation == "Tên"));
    // Read in full now, so there is nothing more to update.
    assert!(lib.preview_update(id, &root).is_err());
    // The search says that the table is known.
    let found = lib.lookup(id, &game)?.find("Hikari")?;
    assert_eq!(found.files.len(), 1);
    assert!(found.files[0].known);

    // Korean has no folder to take the place of, so only English is written.
    assert_eq!(studio["writes"], json!({"en":files}));
    let mut p = localize_adapters::clean_extract(&root, "rpgmaker_mz", "ja", "vi")?;
    let found = localize_adapters::parallel::attach(&root, &mut p.entries, "ja");
    p.extra.insert("language_tables".into(), json!(found.files));
    let old = lib.import(&serde_json::to_vec(&p)?, "Beta 12", true)?;
    assert_eq!(lib.open_project(old)?.studio["writes"], json!(null));
    // Reading again is what a project of Beta 12 needs.
    lib.preview_update(old, &root)?;

    let choose = |slot: &str| serde_json::from_value::<Studio>(json!({"slot":slot}));
    let csv = |root: &Path| fs::read_to_string(root.join("ndata/names.csv")).unwrap();
    let clean = csv(&root);
    let vietnamese = "ja,en,ko\nヒカリ,Tên,히카리\nレオ,Tên,레오\n";
    let trial = lib.build_trial(id, &root, tmp.path())?;
    // A copy to play has the table, also when nothing is written there.
    assert_eq!(csv(&trial), clean);
    lib.configure(id, choose("en")?)?;
    let trial = lib.build_trial(id, &root, tmp.path())?;
    assert_eq!(csv(&trial), vietnamese);
    assert_eq!(csv(&root), clean);
    let patch = lib.package(id, "P1", "Bản đầu", true, false)?;
    assert_eq!(
        patch.tables().keys().collect::<Vec<_>>(),
        ["ndata/names.csv"]
    );
    lib.native_patch(id, &root, "install", None)?;
    assert_eq!(csv(&root), vietnamese);
    lib.native_patch(id, &root, "remove", None)?;
    assert_eq!(csv(&root), clean);
    // A table that is gone matters only where it is written.
    fs::remove_file(root.join("ndata/names.csv"))?;
    let error = lib.build_trial(id, &root, tmp.path()).unwrap_err();
    assert!(error.to_string().contains("ndata/names.csv"), "{error}");
    lib.configure(id, choose("")?)?;
    lib.build_trial(id, &root, tmp.path())?;
    lib.configure(id, choose("en")?)?;
    // Another build of the game has to be read first.
    fs::write(root.join("ndata/names.csv"), "ja,en\nヒカリ,Light\n")?;
    assert!(lib.build_trial(id, &root, tmp.path()).is_err());
    assert!(lib.native_patch(id, &root, "install", None).is_err());
    Ok(())
}
/// A novel translated from its English version, from the scan to the installed game.
#[test]
fn a_novel_from_one_of_its_languages() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let game = tmp.path().join("Cafe");
    fs::create_dir_all(game.join("game/tl/english"))?;
    let root = game.canonicalize()?;
    fs::write(
        root.join("game/script.rpy"),
        "label start:\n    e \"雨だ。\"\n    menu:\n        \"行く\":\n            return\n        \"帰る\":\n            return\n",
    )?;
    let tl = root.join("game/tl/english/script.rpy");
    let english = "# game/script.rpy:2\ntranslate english start_1:\n    # e \"雨だ。\"\n    e \"It rains.\"\n\ntranslate english strings:\n    old \"行く\"\n    new \"Go\"\n";
    fs::write(&tl, english)?;
    let hit = scan(&game)?.remove(0);
    let found = hit.inspect_language()?;
    assert_eq!(
        (&found["code"], &found["locales"], &found["localeCounts"]),
        (&json!("ja"), &json!(["en"]), &json!({"en":2}))
    );
    let mut lib = Library::open(&tmp.path().join("db"))?;
    let id = lib.extract_named(&hit, "en", "vi", None, Some("ja"))?;
    let v = lib.open_project(id)?;
    let texts: Vec<_> = v.entries.iter().map(|e| &*e.text).collect();
    assert_eq!(texts, ["It rains.", "Go", "帰る"]);
    assert_eq!(v.studio["edition"], json!({"lang":"en","main":"ja"}));
    assert_eq!(v.studio["unshipped"], 1);
    assert_eq!(v.studio["locales"], json!(["ja"]));
    let config = Studio {
        locales: vec!["ja".into()],
        ..Default::default()
    };
    lib.configure(id, config)?;
    let v = lib.open_project(id)?;
    let ja = &v.studio["columns"][0]["rows"];
    assert_eq!(ja[&v.entries[0].id], "雨だ。");
    assert_eq!(ja[&v.entries[1].id], "行く");

    let e = &v.entries[0];
    let edit = json!({"id":e.id,"revision":0,"translation":"Trời mưa.","reviewed":true});
    lib.editor(
        id,
        serde_json::from_value(json!({"action":"save","edits":[edit]}))?,
    )?;
    assert_eq!(lib.native_patch(id, &root, "install", None)?, 0);
    let script = root.join("game/zz_kenrori_localize.rpy");
    assert!(fs::read_to_string(&script)?.contains("\"It rains.\": \"Trời mưa.\","));
    assert!(lib.preview_update(id, &root).is_err());
    lib.native_patch(id, &root, "remove", None)?;

    // An update reads the same version of the game again.
    fs::write(
        &tl,
        format!("{english}    old \"帰る\"\n    new \"Leave\"\n"),
    )?;
    let plan = lib.preview_update(id, &root)?;
    lib.apply_update(id, &root, &plan.token)?;
    let v = lib.open_project(id)?;
    let texts: Vec<_> = v
        .entries
        .iter()
        .map(|e| (&*e.text, &*e.translation))
        .collect();
    assert_eq!(
        texts,
        [("It rains.", "Trời mưa."), ("Go", ""), ("Leave", "")]
    );
    assert_eq!(v.studio["unshipped"], 0);
    // Without a known main language the project still says so.
    let other = lib.extract_named(&hit, "en", "vi", Some("B".into()), Some(""))?;
    assert_eq!(lib.open_project(other)?.studio["edition"]["main"], "und");
    assert!(lib
        .extract_named(&hit, "fr", "vi", None, Some("ja"))
        .is_err());
    Ok(())
}
/// An RPG Maker game translated from the folder of one of its languages.
#[test]
fn an_mz_game_from_one_of_its_languages() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let game = tmp.path().join("game");
    let map = |lines: &[&str]| {
        let mut list = vec![json!({"code":101,"indent":0,"parameters":["",0,0,2,"ヒカリ"]})];
        list.extend(
            lines
                .iter()
                .map(|l| json!({"code":401,"indent":0,"parameters":[l]})),
        );
        json!({"displayName":"","events":[null,{"id":1,"pages":[{"conditions":{},"list":list}]}]})
            .to_string()
    };
    let actors = r#"[null,{"id":1,"name":"ヒカリ"}]"#;
    let plugins = r#"var $plugins = [
{"name":"Menu","status":true,"description":"","parameters":{"Help Text":"移動する"}}
];
"#;
    let write = |file: &str, text: &str| -> Result<()> {
        let path = game.join(file);
        fs::create_dir_all(path.parent().unwrap())?;
        Ok(fs::write(path, text)?)
    };
    for (file, text) in [
        ("js/rmmz_core.js", "core"),
        ("js/plugins.js", plugins),
        ("data/System.json", r#"{"gameTitle":"冒険"}"#),
        ("data/Actors.json", actors),
        ("data/Map001.json", &*map(&["おはよう。"])),
        ("data/Map002.json", &*map(&["静かだ。"])),
        ("data_en/System.json", r#"{"gameTitle":"Quest"}"#),
        ("data_en/Actors.json", actors),
        (
            "data_en/Map001.json",
            &*map(&["Good morning,", "my friend."]),
        ),
        (
            "ndata/names.csv",
            "ja,en,ko\nヒカリ,Hikari,히카리\n冒険,Quest,모험\n",
        ),
    ] {
        write(file, text)?;
    }
    let root = game.canonicalize()?;
    let hit = scan(&game)?.remove(0);
    let found = hit.inspect_language()?;
    // Korean is only in the table, so there is no Korean text to start from.
    assert_eq!(found["locales"], json!(["en", "ko"]));
    assert_eq!(found["sources"], json!(["en"]));
    let mut lib = Library::open(&tmp.path().join("db"))?;
    assert!(lib
        .extract_named(&hit, "ko", "vi", None, Some("ja"))
        .is_err());
    let id = lib.extract_named(&hit, "en", "vi", None, Some("ja"))?;
    let v = lib.open_project(id)?;
    let texts: Vec<_> = v.entries.iter().map(|e| (&*e.file, &*e.text)).collect();
    assert_eq!(
        texts,
        [
            ("data_en/Actors.json", "Hikari"),
            ("data_en/Map001.json", "Hikari"),
            ("data_en/Map001.json", "Good morning,"),
            ("data_en/Map001.json", "my friend."),
            ("data_en/System.json", "Quest"),
            ("data/Map002.json", "Hikari"),
            ("data/Map002.json", "静かだ。"),
            ("js/plugins.js", "移動する"),
        ]
    );
    assert_eq!(v.entries[2].speaker, "Hikari");
    assert!(v.native_patch && v.trial_available);
    assert_eq!(v.studio["edition"], json!({"lang":"en","main":"ja"}));
    assert_eq!(v.studio["unshipped"], 2);
    let shared = json!(["data/Map002.json", "js/plugins.js"]);
    assert_eq!(v.studio["shared"], shared);
    assert_eq!(v.studio["writes"], json!({"en":["ndata/names.csv"]}));
    assert_eq!(v.studio["locales"], json!(["ja", "ko"]));
    let mut edits = vec![];
    for (i, text) in [
        (0, "Ánh"),
        (2, "Chào buổi sáng,"),
        (3, "bạn tôi."),
        (7, "Di chuyển"),
    ] {
        edits.push(json!({"id":v.entries[i].id,"revision":0,"translation":text,"reviewed":true}));
    }
    let save = json!({"action":"save","edits":edits});
    lib.editor(id, serde_json::from_value(save)?)?;
    // Settings that belong to a project of the main data change nothing here.
    lib.configure(id, serde_json::from_value(json!({"switchable":true}))?)?;
    let read = |root: &Path, file: &str| fs::read_to_string(root.join(file)).unwrap();
    let before = walk(&root);
    assert_eq!(lib.native_patch(id, &root, "install", None)?, 0);
    assert_eq!(lib.patch_status(id, &root)?["folder"], "data_en");
    let shown = read(&root, "data_en/Map001.json");
    assert!(shown.contains("Chào buổi sáng,") && shown.contains("bạn tôi."));
    assert!(read(&root, "data_en/Actors.json").contains("Ánh"));
    assert!(read(&root, "ndata/names.csv").contains("ヒカリ,Ánh,히카리"));
    assert!(read(&root, "js/plugins.js").contains("Di chuyển"));
    assert_eq!(read(&root, "data/Actors.json"), actors);
    assert!(lib.preview_update(id, &root).is_err());
    lib.native_patch(id, &root, "remove", None)?;
    let kept = |all: Vec<(std::path::PathBuf, Vec<u8>)>| -> Vec<_> {
        let mine = |p: &Path| p.to_string_lossy().contains(".kenrori");
        all.into_iter().filter(|(p, _)| !mine(p)).collect()
    };
    assert_eq!(kept(walk(&root)), kept(before));
    let trial = lib.build_trial(id, &root, tmp.path())?;
    assert_eq!(read(&trial, "data_en/Map001.json"), shown);
    assert!(read(&trial, "js/plugins.js").contains("Di chuyển"));
    // What was read once has nothing new.
    assert!(lib.preview_update(id, &root).is_err());

    // The next version of the game says more, only in English.
    write(
        "data_en/Map001.json",
        &map(&["Good morning,", "my friend.", "Ready?"]),
    )?;
    let plan = lib.preview_update(id, &root)?;
    lib.apply_update(id, &root, &plan.token)?;
    let v = lib.open_project(id)?;
    let texts: Vec<_> = v.entries[2..5]
        .iter()
        .map(|e| (&*e.text, &*e.translation))
        .collect();
    assert_eq!(
        texts,
        [
            ("Good morning,", "Chào buổi sáng,"),
            ("my friend.", "bạn tôi."),
            ("Ready?", "")
        ]
    );
    assert_eq!(lib.native_patch(id, &root, "install", None)?, 0);
    lib.native_patch(id, &root, "remove", None)?;

    // The main language may be unknown, or the one that is translated to.
    for (target, main, name) in [("vi", "", "B"), ("ja", "ja", "C")] {
        let id = lib.extract_named(&hit, "en", target, Some(name.into()), Some(main))?;
        let v = lib.open_project(id)?;
        assert_eq!(v.entries[0].text, "Hikari", "{name}");
        assert!(lib.package(id, "P1", "Thử", true, false).is_err());
    }
    Ok(())
}
