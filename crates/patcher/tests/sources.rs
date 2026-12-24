//! Self-authored source snippets. These do not validate proprietary runtimes.
use localize_adapters::text;
use localize_patcher::{create, install, remove, Result};
use std::fs;

fn roundtrip(engine: &str, files: &[(&str, &str)], translation: &str) -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path().canonicalize()?;
    for (path, body) in files {
        let p = root.join(path);
        fs::create_dir_all(p.parent().unwrap())?;
        fs::write(p, body)?;
    }
    assert!(text::detect(&root)?
        .iter()
        .any(|(e, _, read)| *e == engine && *read));
    let mut p = text::extract(&root, engine, "en", "vi")?;
    assert_eq!(p.entries.len(), 1);
    let e = &mut p.entries[0];
    assert_eq!(e.text, "Welcome");
    if engine == "naninovel" || e.file.starts_with("KenroriDialogue/") {
        assert_eq!(e.speaker, "Sky")
    }
    if e.file.starts_with("KenroriScenes/") {
        assert_eq!(e.speaker, "Sky");
        assert_eq!(e.extra["parallel"]["zh-CN"], "欢迎");
        assert_eq!(e.extra["parallel"]["ja"], "ようこそ");
    }
    if e.file.starts_with("KenroriStrings/") {
        assert_eq!(e.extra["parallel"]["zh"], "欢迎")
    }
    let path = root.join(&e.file);
    let before = fs::read_to_string(&path)?;
    e.translation = translation.into();
    let patch = create(&p, "9", "local", true)?;
    install(&root, &patch)?;
    let status = localize_patcher::status(&root)?;
    assert_eq!(status["installed"], true);
    assert_eq!(status["conflicts"], serde_json::json!([]));
    assert_eq!(
        fs::read_to_string(&path)?,
        before.replace("Welcome", translation)
    );
    remove(&root)?;
    assert_eq!(localize_patcher::status(&root)?["installed"], false);
    for (path, body) in files {
        assert_eq!(fs::read_to_string(root.join(path))?, *body)
    }
    Ok(())
}
#[test]
fn authored_sources_keep_commands_and_undo() -> Result<()> {
    roundtrip(
        "naninovel",
        &[(
            "Assets/Resources/Scripts/Start.nani",
            "@back Coast\r\nSky: Welcome\r\n@stop",
        )],
        "Xin chào",
    )?;
    roundtrip(
        "nscripter",
        &[("0.txt", "*define\ngame\n*start\n\x60Welcome@\nend\n")],
        "Xin chào",
    )?;
    roundtrip("srpgstudio",&[("Script/constants/constants-stringtable.js","var StringTable = {\r\n Title: 'Welcome',\r\n};\r\nvar Other = {\n Title: 'Forbidden'\n};")],"Xin chào")?;
    roundtrip(
        "srpgstudio",
        &[(
            "Script/constants/constants-stringtable.js",
            "var StringTable = {\n Greeting: \"Welcome\",\n Title: getName()\n};",
        )],
        "Chào mừng",
    )?;
    roundtrip(
        "rpgmaker_unite",
        &[(
            "Assets/RPGMaker/Storage/Item/JSON/item.json",
            r#"[{"basic":{"id":"abc","name":"Welcome","icon":"icon.png"}}]"#,
        )],
        "Xin chào",
    )
}
#[test]
fn unite_event_edits_only_message_text_and_restores_original_bytes() -> Result<()> {
    roundtrip(
        "rpgmaker_unite",
        &[
            (
                "Assets/RPGMaker/Storage/Event/JSON/Event/abc-0.json",
                r#"{"eventCommands":[{"code":241,"parameters":["Theme.wav"]},{"code":101,"parameters":["portrait"]},{"code":401,"parameters":["Welcome","0"]},{"code":355,"parameters":["name"]},{"code":401,"parameters":[]},{"code":0}],"name":"Scene"}"#,
            ),
            (
                "Assets/RPGMaker/Storage/AssetManage/JSON/assetsData.json",
                r#"[{"name":"keep.png"}]"#,
            ),
        ],
        "Xin chào",
    )
}
#[test]
fn declarative_catalogs_are_isolated_and_reversible() -> Result<()> {
    for engine in ["bgi", "siglus", "artemis", "yuris", "community"] {
        let manifest = format!(r#"{{"format":"dialogue/v1","engine":"{engine}"}}"#);
        roundtrip(
            engine,
            &[
                ("kenrori-reader.json", &manifest),
                (
                    "KenroriDialogue/Intro.json",
                    r#"[{"name":"Sky","message":"Welcome","voice":"s1"}]"#,
                ),
            ],
            "Xin chào",
        )?;
        let manifest = format!(r#"{{"format":"dialogue/v2","engine":"{engine}"}}"#);
        roundtrip(
            engine,
            &[
                ("kenrori-reader.json", &manifest),
                (
                    "KenroriScenes/Intro.json",
                    r#"[{"id":"s-1","speaker":"Sky","text":"Welcome","references":{"zh_CN":"欢迎","ja":"ようこそ"},"voice":"s1.ogg"}]"#,
                ),
            ],
            "Xin chào",
        )?;
        let manifest = format!(r#"{{"format":"locales/v1","engine":"{engine}"}}"#);
        roundtrip(
            engine,
            &[
                ("kenrori-reader.json", &manifest),
                ("KenroriStrings/en.json", r#"{"scene":{"hello":"Welcome"}}"#),
                ("KenroriStrings/zh.json", r#"{"scene":{"hello":"欢迎"}}"#),
            ],
            "Chào bạn",
        )?;
    }
    Ok(())
}
#[test]
fn reject_commands_and_arbitrary_reader_paths() -> Result<()> {
    for (engine, file, raw, key, value) in [
        (
            "srpgstudio",
            "Script/constants/constants-stringtable.js",
            "var StringTable = {\n title: 'Hello',\n};",
            "title",
            "' + run() + '",
        ),
        (
            "srpgstudio",
            "Script/constants/constants-stringtable.js",
            "var StringTable = {\n title: \"Hello\",\n};",
            "title",
            "\" + run() + \"",
        ),
        (
            "nscripter",
            "0.txt",
            "*start\n\x60Welcome@",
            "1",
            "Test@\nend",
        ),
        (
            "naninovel",
            "Assets/Start.nani",
            "Sky: Welcome",
            "0",
            "[goto Secret]",
        ),
    ] {
        assert!(localize_adapters::extended::render(
            engine,
            file,
            raw.as_bytes(),
            "en",
            "vi",
            &[(format!("{file}:{key}"), value.into())].into()
        )
        .is_err());
    }
    let tmp = tempfile::tempdir()?;
    fs::create_dir(tmp.path().join("KenroriStrings"))?;
    fs::write(
        tmp.path().join("kenrori-reader.json"),
        r#"{"engine":"community","format":"locales/v1","path":"../"}"#,
    )?;
    assert!(text::detect(&tmp.path().canonicalize()?)?.is_empty());
    Ok(())
}

#[test]
fn reject_ambiguous_scene_rows() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path().canonicalize()?;
    fs::create_dir(root.join("KenroriScenes"))?;
    fs::write(
        root.join("kenrori-reader.json"),
        r#"{"engine":"community","format":"dialogue/v2"}"#,
    )?;
    for raw in [
        r#"[{"id":"q","text":"one"},{"id":"q","text":"two"}]"#,
        r#"[{"id":"a","text":"x","references":{"zh-CN":"a","zh_cn":"b"}}]"#,
        r#"[{"id":"a","text":"x","references":{"../en":"a"}}]"#,
        r#"[{"id":"../a","text":"x"}]"#,
    ] {
        fs::write(root.join("KenroriScenes/a.json"), raw)?;
        assert!(text::extract(&root, "community", "en", "vi").is_err())
    }
    Ok(())
}
