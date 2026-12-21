use localize_patcher::{create, install, remove, Result};
use std::fs;
fn check(
    engine: &str,
    marker: &str,
    file: &str,
    data: &[u8],
    expected: &str,
    dest: &str,
) -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let path = root.join(file);
    fs::create_dir_all(path.parent().unwrap())?;
    fs::write(root.join(marker), b"\x04\x080")?;
    fs::write(&path, data)?;
    let mut p = localize_adapters::text::extract(&root, engine, "en", "vi")?;
    assert_eq!(p.entries.len(), 1);
    assert_eq!(p.entries[0].text, expected);
    p.entries[0].translation = dest.into();
    let patch = create(&p, "test", "fixture", true)?;
    install(&root, &patch)?;
    let changed = fs::read(&path)?;
    assert_ne!(changed, data);
    if !matches!(engine, "wolf" | "livemaker") {
        assert!(String::from_utf8_lossy(&changed).contains(dest))
    }
    install(&root, &patch)?;
    fs::write(&path, b"other")?;
    assert!(remove(&root).is_err());
    assert_eq!(fs::read(&path)?, b"other");
    fs::write(&path, changed)?;
    remove(&root)?;
    assert_eq!(fs::read(&path)?, data);
    Ok(())
}
#[test]
fn rgss_databases() -> Result<()> {
    for (engine, ext) in [
        ("rpgmaker_xp", "rxdata"),
        ("rpgmaker_vx", "rvdata"),
        ("rpgmaker_vxace", "rvdata2"),
    ] {
        let bytes=b"\x04\x08[\x070o:\x0fRPG::Actor\x07:\x0a@nameI\"\x09Hero\x06:\x06ET:\x14@character_name\"\x08NPC";
        check(
            engine,
            &format!("Data/System.{ext}"),
            &format!("Data/Actors.{ext}"),
            bytes,
            "Hero",
            "Dũng sĩ",
        )?;
    }
    Ok(())
}
#[test]
fn catalogs_and_kag() -> Result<()> {
    check(
        "kirikiri",
        "startup.tjs",
        "scenario/main.ks",
        b"*start\r\n[iscript]\ncode\n[endscript]\nHello[p]\n",
        "Hello",
        "Xin chào",
    )?;
    check(
        "godot",
        "project.godot",
        "lang.csv",
        b"keys,en,vi\r\nKEY,\"Hello, world\",\r\n",
        "Hello, world",
        "Chào, bạn",
    )?;
    check(
        "unreal",
        "Example.uproject",
        "Content/Localization/Game/vi/Game.po",
        b"msgctxt \"Story,Door\"\nmsgid \"Open\"\nmsgstr \"\"\n",
        "Open",
        "Mở",
    )
}
#[test]
fn map_and_glyphs() -> Result<()> {
    let mut m = b"\0\0\0\0\0\0\0\0\0\0WOLFM\0\0\0\0\0d\0\0\0e\x01\0\0\0\0".to_vec();
    m.extend([0; 12]);
    m.extend([1, 0, 0, 0, 0x6f, 0x39, 0x30, 0, 0]);
    m.extend([0; 4]);
    m.extend([1, 0, 0, 0, 0]);
    m.extend([0; 8]);
    m.extend([1, 0, 0, 0, 0, 0, 0, 0, 0x79]);
    m.extend([0; 4]);
    m.extend([1, 0, 0, 0, 0]);
    m.extend([0; 51]);
    m.extend([
        1, 0, 0, 0, 1, 101, 0, 0, 0, 0, 1, 3, 0, 0, 0, 72, 105, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0x7a,
        0x70, 0x66,
    ]);
    check(
        "wolf",
        "Game.ini",
        "Data/MapData/Map001.mps",
        &m,
        "Hi",
        "Hello",
    )?;
    let mut l = b"\x2c\0\0\0TpWord105".to_vec();
    l.extend([0; 12]);
    l.extend([1, 0, 0, 0, 1]);
    l.extend([0; 12]);
    l.extend([65, 0, 0, 0, 0, 0]);
    check("livemaker", "gamemain.lsb", "00000001.lsb", &l, "A", "B")
}

#[test]
fn unreal_and_wolf_text_formats() -> Result<()> {
    check("unreal","Game.uproject","Content/Localization/Game/vi/Game.archive",br#"{"FormatVersion":2,"Namespace":"","Children":[{"Key":"Door","Source":{"Text":"Open"},"Translation":{"Text":"Old"}}]}"#,"Open","Mở")?;
    check("wolf","test.txt","texts/MapData/Island/Event_0001.txt",b"EVENT_ID=1\r\nEVENT_PAGE=1\r\n[101][0,1]<0>()(\"Hello\")\r\n[103][0,1]<0>()(\"Skip\")\r\n","Hello","Xin chào")
}

#[test]
fn po_multiline_and_plural_guard() -> Result<()> {
    for (engine, marker, path) in [
        ("godot", "project.godot", "vi.po"),
        (
            "unreal",
            "Demo.uproject",
            "Content/Localization/Story/vi/Story.po",
        ),
    ] {
        check(engine,marker,path,b"msgid \"\"\n\"Hello \"\n\"world\"\nmsgstr \"\"\n\"old \"\n\"value\"\n\nmsgid \"apple\"\nmsgid_plural \"apples\"\nmsgstr[0] \"apples\"\n","Hello world","Xin chào")?;
    }
    Ok(())
}

#[test]
fn lcf_variable_lengths_and_encoding() -> Result<()> {
    let data = b"\x0bLcfDataBase\x0b\x0e\x01\x01\x01\x04Hero\x03\x03NPC\x00\x15\x02ab";
    check(
        "rpgmaker_2k",
        "RPG_RT.lmt",
        "RPG_RT.ldb",
        data,
        "Hero",
        &"Z".repeat(133),
    )?;
    for (bytes, s) in [(&data[..20], "Hero"), (&data[..], "Thử nghiệm")] {
        let edits = std::collections::BTreeMap::from([("RPG_RT.ldb:11/1/1".into(), s.into())]);
        assert!(localize_adapters::extended::render(
            "rpgmaker_2k",
            "RPG_RT.ldb",
            bytes,
            "en",
            "vi",
            &edits
        )
        .is_err());
    }
    Ok(())
}
#[test]
fn gamemaker_language_columns() -> Result<()> {
    check(
        "gamemaker",
        "Game.yyp",
        "datafiles/locale.csv",
        b",English [en],Vietnamese [vi]\r\nhello,Hello,\r\n",
        "Hello",
        "Xin chào",
    )
}

#[test]
fn json_locale_slots_and_references() -> Result<()> {
    for (engine, marker, dir) in [
        ("html5", "index.html", "locales"),
        (
            "cocos2dx",
            ".cocos-project.json",
            "Resources/res/ui/strings",
        ),
    ] {
        let file = format!("{dir}/en.json");
        check(
            engine,
            marker,
            &file,
            br#"{"start":"Begin","info":true}"#,
            "Begin",
            "Bắt đầu",
        )?;
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().canonicalize()?;
        fs::create_dir_all(root.join(dir))?;
        fs::write(root.join(marker), "")?;
        fs::write(root.join(&file), r#"{"a/b":{"start":"Begin"}}"#)?;
        fs::write(
            root.join(dir).join("fr.json"),
            r#"{"a/b":{"start":"Début"}}"#,
        )?;
        let p = localize_adapters::text::extract(&root, engine, "en", "vi")?;
        assert_eq!(p.entries.len(), 1);
        assert_eq!(p.entries[0].extra["parallel"]["fr"], "Début");
        assert!(localize_adapters::text::extract(&root, engine, "ja", "vi").is_err());
    }
    Ok(())
}
#[test]
fn pixel_project_localized_text_only() -> Result<()> {
    let doc=br#"{"gameInformation":{"language":["en_US","ja"]},"textList":[{"id":7,"folder":true,"children":[{"id":9,"folder":false,"text":{"en_US":"Hello","ja":"JP"}}]}],"objectList":[],"sceneList":[],"script":{"text":"Hello"}}"#;
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    fs::create_dir(root.join("data"))?;
    let f = root.join("data/project.json");
    fs::write(&f, doc)?;
    let mut p = localize_adapters::text::extract(&root, "pgmmv", "en-US", "vi")?;
    assert_eq!(p.entries.len(), 1);
    assert_eq!(p.entries[0].extra["parallel"]["ja"], "JP");
    p.entries[0].translation = "Xin chào".into();
    install(&root, &create(&p, "test", "fixture", true)?)?;
    assert_eq!(
        fs::read_to_string(&f)?,
        std::str::from_utf8(doc)?.replacen("Hello", "Xin chào", 1)
    );
    remove(&root)?;
    assert_eq!(fs::read(f)?, doc);
    Ok(())
}
#[test]
fn visual_novel_maker_preserves_scripts_and_mirrors() -> Result<()> {
    let doc=br#"{"uid":"1234567890ABCDEF","items":{"type":"vn.scene","commands":[{"id":"gs.ShowMessage","uid":"0000000000000001","params":{"message":{"lcId":"0123456789012345","defaultText":"Hi"}}},{"id":"gs.Script","params":{"text":{"defaultText":"Hi"}}}],"localizableStrings":{"0123456789012345":{"t":"Hi"}}}}"#;
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    fs::create_dir(root.join("data"))?;
    fs::write(root.join("data/SUMMARIES.json"), "{}")?;
    fs::write(root.join("Game.vnproject"), "")?;
    let file = root.join("data/1234567890ABCDEF.json");
    fs::write(&file, doc)?;
    let mut p = localize_adapters::text::extract(&root, "vnm", "en", "vi")?;
    assert_eq!(p.entries.len(), 1);
    p.entries[0].translation = "Chào".into();
    install(&root, &create(&p, "test", "fixture", true)?)?;
    let after = fs::read_to_string(&file)?;
    assert_eq!(after.matches("Chào").count(), 2);
    assert!(after.contains(r#""defaultText":"Hi""#));
    remove(&root)?;
    assert_eq!(fs::read(file)?, doc);
    Ok(())
}
