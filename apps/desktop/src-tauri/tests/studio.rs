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
    let id = app.extract_named(&hit, "en", "vi", Some("My island".into()))?;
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
            ["fr", "La pluie tombe sur [place].", false],
            ["ja", "雨が降る。", true]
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
    // Image packages replace a loose file. There is none here.
    let digest = media.load(pier)?["digest"].as_str().unwrap().to_string();
    let other = b64.encode(picture(an)?);
    assert!(media.package(pier, &digest, other).is_err());
    assert!(media
        .change(pier, &tmp.path().join("backups"), None)
        .is_err());
    assert!(media.font(pier).is_err());
    assert_eq!(fs::read(game.join("stage.rpa"))?, fs::read(&packed)?);
    assert_eq!(fs::read_dir(&game)?.count(), 1);
    // A loose file wins, as in the engine, and can be replaced as before.
    fs::create_dir(game.join("scenes"))?;
    fs::write(game.join("scenes/Pier at dusk.png"), picture(an)?)?;
    let media = app.media(id, &root)?;
    let loose: Vec<_> = media.files.iter().filter(|f| f.archive.is_none()).collect();
    assert_eq!(media.files.len(), 19);
    assert_eq!(loose.len(), 1);
    assert_eq!(loose[0].name, "game/scenes/Pier at dusk.png");
    Ok(())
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
