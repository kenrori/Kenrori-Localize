use kenrori_localize::Library;
use localize_store::Result;
use serde_json::{json, Value};
#[test]
fn isolated_editions_fallback_and_qa() -> Result<()> {
    let root = tempfile::tempdir()?;
    let mut lib = Library::open(&root.path().join("db"))?;
    let id = lib.import(
        &serde_json::to_vec(
            &json!({"engine":"renpy","source_lang":"ja","target_lang":"vi","entries":[
            {"id":"one","text":"セーブ","translation":"Lưu","file":"a","parallel":{"en":"Save"}},
            {"id":"two","text":"冒険 3","file":"a","parallel":{"en":"Quest 4","fr":"Jeu 3"}},
            {"id":"three","text":"こんにちは","file":"a","parallel":{"en":"Hello","fr":"Bonjour"}}
            ]}),
        )?,
        "Cảnh",
        false,
    )?;
    lib.configure(
        id,
        serde_json::from_value(json!({"locales":["en","fr"],"fallback":["local-en","local-fr"]}))?,
    )?;
    let exported: Value = serde_json::from_slice(&lib.catalog(id, "json", false)?)?;
    assert_eq!(exported, json!({"one":"Lưu","two":"Jeu 3","three":"Hello"}));
    assert_eq!(lib.open_project(id)?.entries[1].translation, "");
    assert_eq!(
        lib.open_project(id)?.studio["coverage"]["en"],
        json!({"total":3,"matched":2,"loose":0,"differs":1,"untranslated":0,"files":[]})
    );
    assert_eq!(lib.resolve(id, true)?.entries[2].translation, "");
    let alt = lib.edition(id, "fr")?;
    assert!(lib.edition(id, "FR").is_err() && lib.edition(id, "ja").is_err());
    assert_eq!(lib.open_project(alt)?.entries[0].translation, "");
    assert_eq!(
        lib.open_project(id)?.studio["editions"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert!(String::from_utf8(lib.catalog(alt, "po", false)?)?.contains("Language: fr"));
    Ok(())
}
#[test]
fn scene_hints_and_spoiler_scope() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().join("game");
    std::fs::create_dir(&root)?;
    std::fs::write(
        root.join("script.rpy"),
        r#"label street:
    scene bg park
    show mai happy
    voice "v.ogg"
    m "Hello"
    menu:
        "Yes":
            jump yes
label yes:
    m "Future"
"#,
    )?;
    let mut lib = Library::open(&tmp.path().join("db"))?;
    let hit = kenrori_localize::scan(tmp.path())?.remove(0);
    let id = lib.extract_game(&hit, "en", "vi")?;
    let entries = lib.open_project(id)?.entries;
    assert_eq!(entries[0].extra["scene"]["voice"], "v.ogg");
    assert_eq!(entries[0].extra["scene"]["bg"], "bg park");
    assert_eq!(entries[1].extra["scene"]["jump"], "yes");
    let french = lib.edition(id, "fr")?;
    let save = |rev, reviewed| {
        serde_json::from_value(serde_json::json!({"action":"save","edits":[{"id":entries[0].id,"translation":"Bonjour","reviewed":reviewed,"revision":rev}]})).unwrap()
    };
    lib.editor(french, save(0, false))?;
    lib.configure(
        id,
        serde_json::from_value(
            json!({"references":[french],"fallback":[french],"roles":{french.to_string():"tone"}}),
        )?,
    )?;
    assert_eq!(lib.resolve(id, false)?.entries[0].translation, "");
    lib.editor(french, save(1, true))?;
    assert_eq!(lib.resolve(id, false)?.entries[0].translation, "Bonjour");
    let reference = lib.task(id, Some(&entries[0].id), Some(0), true)?.extra;
    assert_eq!(reference["referencePriority"], json!([["fr", "Bonjour"]]));
    assert_eq!(reference["referenceRoles"], json!([["fr", "tone"]]));
    assert_eq!(lib.open_project(id)?.entries[0].translation, "");
    lib.configure(
        id,
        serde_json::from_value(json!({"story":"secret","spoiler_safe":true}))?,
    )?;
    let t = lib.task(id, Some(&entries[0].id), Some(0), true)?;
    assert_eq!(t.extra["nearby"], json!([]));
    assert_eq!(t.extra["story"], "");
    Ok(())
}

#[test]
fn indexed_assets_locale_variants_and_reversible_image() -> Result<()> {
    use base64::{prelude::BASE64_STANDARD as b64, Engine};
    use std::fs;
    let d = tempfile::tempdir()?;
    let root = d.path();
    let game = root.join("game");
    for dir in ["tl/vi", "gui", "saves"] {
        fs::create_dir_all(game.join(dir))?
    }
    fs::write(game.join("script.rpy"), "label start:\n    \"Hello\"\n")?;
    fs::write(
        game.join("gui.rpy"),
        "    gui.init(1280, 720)\ndefine gui.text_size = 34",
    )?;
    let raw=b64.decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=")?;
    for name in ["menu.png", "tl/vi/menu.png", "saves/slot.png"] {
        fs::write(game.join(name), &raw)?
    }
    let mut lib = Library::open(&root.join("app.sqlite"))?;
    let hit = kenrori_localize::scan(root)?.remove(0);
    let id = lib.extract_game(&hit, "en", "vi")?;
    assert!(lib.media(id, &game).is_err());
    let mut m = lib.media(id, root)?;
    assert_eq!(m.layout["size"], 34);
    assert_eq!(m.files.len(), 2);
    assert_eq!(m.files[0].group, m.files[1].group);
    assert_eq!(m.files[1].locale, "vi");
    assert!(m.load(2).is_err());
    let encoded="iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+jRZkAAAAASUVORK5CYII=";
    // Not in its shortest form, as the folder of the app on Windows.
    let dir = game.join("../backups");
    let digest = |m: &kenrori_localize::media::Media| -> Result<String> {
        Ok(m.load(0)?["digest"].as_str().unwrap().into())
    };
    let first = digest(&m)?;
    let package = m.package(0, &dir, &first, encoded.into())?;
    let file = root.join("patch.klimage");
    fs::write(&file, package)?;
    let file = file.canonicalize()?;
    assert!(m.change(1, &dir, Some(&file)).is_err());
    m.change(0, &dir, Some(&file))?;
    let path = game.join("menu.png");
    assert_eq!(fs::read(&path)?, b64.decode(encoded)?);
    fs::write(&path, "mod")?;
    assert!(m.change(0, &dir, None).is_err());
    fs::write(&path, b64.decode(encoded)?)?;
    // The same package again, then a newer image. The way back stays the original.
    m.change(0, &dir, Some(&file))?;
    let third="iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==";
    let newer = root.canonicalize()?.join("newer.klimage");
    fs::write(&newer, m.package(0, &dir, &digest(&m)?, third.into())?)?;
    m.change(0, &dir, Some(&newer))?;
    assert_eq!(fs::read(&path)?, b64.decode(third)?);
    m.change(0, &dir, None)?;
    assert_eq!(fs::read(&path)?, raw);
    assert!(m.change(0, &dir, None).is_err());
    // A game update after that is a new original.
    fs::write(&path, b64.decode(third)?)?;
    let update = m.package(0, &dir, &digest(&m)?, encoded.into())?;
    fs::write(root.join("update.klimage"), update)?;
    let update = root.join("update.klimage").canonicalize()?;
    m.change(0, &dir, Some(&update))?;
    m.change(0, &dir, None)?;
    assert_eq!(fs::read(&path)?, b64.decode(third)?);
    let mut rgb = [99; 36];
    rgb[16] = 0;
    assert_eq!(
        kenrori_localize::media::fill(3, 3, &b64.encode(rgb))?,
        b64.encode([99; 36])
    );
    Ok(())
}

#[test]
fn windows_line_breaks_in_catalogs_and_textarea_edits() -> Result<()> {
    use localize_core::qa;
    let root = tempfile::tempdir()?;
    let mut lib = Library::open(&root.path().join("db"))?;
    let text = "Item 10\r\nCost 20";
    let id=lib.import(&serde_json::to_vec(&json!({"engine":"rpgmaker_vxace","source_lang":"en","target_lang":"vi","entries":[{"id":"a","file":"Data/Items.rvdata2","text":text}]}))?,"VX Ace",false)?;
    let original: Value = serde_json::from_slice(&lib.catalog(id, "json", false)?)?;
    assert_eq!(original["a"], text);
    for bad in [
        "Vật 10 Giá 20",
        "Vật 10\rGiá 20",
        "Vật 10\nGiá 21",
        "Vật 10\r\nGiá 20\u{0000}",
    ] {
        assert!(!qa("rpgmaker_vxace", text, bad).errors.is_empty())
    }
    let edit = "Vật 10\nGiá 20";
    lib.editor(id,serde_json::from_value(json!({"action":"save","edits":[{"id":"a","revision":0,"translation":edit,"reviewed":true}]}))?)?;
    assert_eq!(lib.open_project(id)?.entries[0].text, text);
    let value: Value = serde_json::from_slice(&lib.catalog(id, "json", true)?)?;
    assert_eq!(value["a"], edit);
    assert!(String::from_utf8(lib.catalog(id, "csv", false)?)?.contains(edit));
    assert!(String::from_utf8(lib.catalog(id, "po", false)?)?.contains("Vật 10\\nGiá 20"));
    Ok(())
}

#[test]
fn tyrano_reference_requires_matching_scene_actor_and_controls() -> Result<()> {
    use std::fs;
    let temp = tempfile::tempdir()?;
    let root = temp.path();
    for (folder, text) in [
        (
            "data",
            "*start\n#A\n你好\n价格 20\n#B\n明天见\n*room\n继续\n",
        ),
        (
            "data_en",
            "*start\n#A\nHello\nCost 21\n#C\nSee you\n*park\nContinue\n",
        ),
    ] {
        let path = root.join(folder).join("scenario");
        fs::create_dir_all(&path)?;
        fs::write(path.join("scene.ks"), text)?;
    }
    let hit = kenrori_localize::scan(root)?.remove(0);
    let info = hit.inspect_language()?;
    assert_eq!(info["localeCounts"]["en"], 2);
    let mut lib = Library::open(&root.join("library.sqlite"))?;
    let id = lib.extract_game(&hit, "zh-CN", "vi")?;
    lib.configure(
        id,
        serde_json::from_value(json!({"locales":["en"],"fallback":["local-en"]}))?,
    )?;
    let v = lib.open_project(id)?;
    assert_eq!(
        v.studio["coverage"]["en"],
        json!({"total":4,"matched":1,"loose":0,"differs":1,"untranslated":0,"files":[["data/scenario/scene.ks",[2,4]]]})
    );
    let p = lib.resolve(id, false)?;
    assert_eq!(p.entries[0].translation, "Hello");
    assert!(p.entries[1..].iter().all(|e| e.translation.is_empty()));
    Ok(())
}
