use localize_adapters::text::extract;
use localize_patcher::{create, install, remove, repair, Result};
use std::fs;
#[test]
fn p003_preserve_bytes_and_repeated_buttons() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path();
    let scenario = root.join("data/scenario");
    fs::create_dir_all(&scenario)?;
    let file = scenario.join("start.ks");
    let raw="\u{feff}*begin\r\n#May\r\n  Heal 100 HP[p]  \r\n[glink text = \"Go\" target=\"*a\"][glink text=\"Go\" target=\"*b\"]\r\n[iscript]\r\nignore\r\n[endscript]\r\n";
    fs::write(&file, raw)?;
    let mut p = extract(root, "tyrano", "en", "vi")?;
    assert_eq!(p.entries.len(), 3);
    for (e, t) in p.entries.iter_mut().zip(["Hồi 100 HP[p]", "Đi", "Qua"]) {
        e.translation = t.into();
    }
    let one = create(&p, "P1", "Mẫu", true)?;
    let bak = scenario.join("start.ks.bak");
    fs::write(&bak, "mod")?;
    assert!(install(root, &one).is_err());
    assert_eq!(fs::read(&bak)?, b"mod");
    fs::remove_file(&bak)?;
    install(root, &one)?;
    let result = fs::read_to_string(&file)?;
    assert_eq!(
        result,
        raw.replace("Heal", "Hồi")
            .replacen("Go", "Đi", 1)
            .replace("Go", "Qua")
    );
    assert!(extract(root, "tyrano", "en", "vi").is_err());
    p.entries[1].translation = "Chọn".into();
    let two = create(&p, "P2", "Mới", true)?;
    install(root, &two)?;
    assert!(fs::read_to_string(&file)?.contains("Chọn"));
    fs::write(&file, "Heal 200 HP")?;
    assert!(install(root, &one).is_err());
    assert!(remove(root).is_err());
    assert!(repair(root).is_err());
    assert_eq!(fs::read(&file)?, b"Heal 200 HP");
    fs::write(&file, result.replace("Đi", "Chọn"))?;
    remove(root)?;
    remove(root)?;
    assert_eq!(fs::read(&file)?, raw.as_bytes());
    Ok(())
}
#[test]
fn cp932_and_hostile_text() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path();
    let scenario = root.join("data/scenario");
    fs::create_dir_all(&scenario)?;
    let file = scenario.join("start.ks");
    let raw = b"\x82\xa0[p]\r\n[glink text=\"Go\"]\r\n";
    fs::write(&file, raw)?;
    let mut p = extract(root, "tyrano", "ja", "vi")?;
    assert_eq!(p.entries[0].text, "あ[p]");
    for attack in ["a\" target=\"*wrong", "&f.code", "<img>", "[jump]"] {
        p.entries[1].translation = attack.into();
        assert!(create(&p, "P1", "test", true)
            .and_then(|v| install(root, &v))
            .is_err());
        assert_eq!(fs::read(&file)?, raw);
    }
    p.entries[1].translation = "Qua".into();
    p.entries[0].translation = "Đã đến[p]".into();
    install(root, &create(&p, "P1", "T", true)?)?;
    assert!(fs::read_to_string(&file)?.starts_with("Đã đến[p]\r\n"));
    remove(root)?;
    assert_eq!(fs::read(&file)?, raw);
    Ok(())
}
#[test]
fn packaged_scenarios_and_newlines() -> Result<()> {
    for prefix in ["www", "resources/app"] {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path();
        let d = root.join(prefix).join("data/scenario");
        fs::create_dir_all(&d)?;
        let path = d.join("opening.ks");
        fs::write(&path, "Welcome back[p]")?;
        assert!(localize_adapters::text::detect(&root.canonicalize()?)?
            .iter()
            .any(|v| v.0 == "tyrano"));
        let mut project = extract(root, "tyrano", "en", "vi")?;
        project.entries[0].translation = "Chào\nmừng[p]".into();
        install(root, &create(&project, "P1", "T", true)?)?;
        assert_eq!(fs::read_to_string(&path)?, "Chào[r]mừng[p]");
        remove(root)?;
        assert_eq!(fs::read_to_string(&path)?, "Welcome back[p]");
    }
    Ok(())
}

/// Text of the language file is translated, the scenario is what changes.
#[test]
fn a_translation_from_another_language() -> Result<()> {
    use localize_adapters::text::{extract_edition, Edition};
    let tmp = tempfile::tempdir()?;
    let root = &tmp.path().canonicalize()?;
    let main = "*start\n#アキラ\n雨だ。[l]行く？[p]\n[glink text=\"はい\" target=*a]\nうん。\n";
    let english = main
        .replace("雨だ。[l]行く？", "It rains.[l]Go?")
        .replace("はい", "Yes");
    let table = r#"{"scenes":{"a.ks":{"scenario":{"雨だ。":"It rains.","行く？":"Shall we go?"},"tag":{"glink":{"text":{"はい":"Yes"}}}}}}"#;
    for folder in ["data/scenario", "data/others/lang", "data_en/scenario"] {
        fs::create_dir_all(root.join(folder))?;
    }
    let file = root.join("data/scenario/a.ks");
    let other = root.join("data_en/scenario/a.ks");
    fs::write(&file, main)?;
    fs::write(&other, &english)?;
    let from = Edition {
        lang: "en".into(),
        main: "ja".into(),
    };

    // A folder for the language is changed instead of the main one.
    let mut p = extract_edition(root, "tyrano", "en", "vi", Some(&from))?;
    p.entries[0].translation = "Mưa rồi.[l]Đi chứ?[p]".into();
    p.entries[1].translation = "Có".into();
    install(root, &create(&p, "P1", "Thử", true)?)?;
    assert_eq!(fs::read_to_string(&file)?, main);
    let vi = english
        .replace("It rains.[l]Go?", "Mưa rồi.[l]Đi chứ?")
        .replace("Yes", "Có");
    assert_eq!(fs::read_to_string(&other)?, vi);
    remove(root)?;
    assert_eq!(fs::read_to_string(&other)?, english);

    // With a language file, its lines stand in the main scenario.
    fs::write(root.join("data/others/lang/en.json"), table)?;
    let mut p = extract_edition(root, "tyrano", "en", "vi", Some(&from))?;
    assert_eq!(p.entries[0].text, "It rains.[l]Shall we go?[p]");
    p.entries[0].translation = "Mưa rồi. Đi chứ?".into();
    assert!(create(&p, "P1", "Thử", true).is_err());
    p.entries[0].translation = "Mưa rồi.[l]Đi chứ?[p]".into();
    p.entries[1].translation = "Có".into();
    install(root, &create(&p, "P1", "Thử", true)?)?;
    let vi = main
        .replace("雨だ。[l]行く？", "Mưa rồi.[l]Đi chứ?")
        .replace("はい", "Có");
    assert_eq!(fs::read_to_string(&file)?, vi);
    p.entries[1].translation = "Được".into();
    install(root, &create(&p, "P2", "Thử", true)?)?;
    assert!(fs::read_to_string(&file)?.contains("Được"));
    remove(root)?;
    assert_eq!(fs::read_to_string(&file)?, main);
    Ok(())
}
