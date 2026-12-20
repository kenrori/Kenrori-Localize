use kenrori_localize::{scan, Library};
use localize_store::{Bundle, Result};
use std::fs;

fn game() -> Result<tempfile::TempDir> {
    let dir = tempfile::tempdir()?;
    fs::create_dir_all(dir.path().join("Demo_Data/StreamingAssets"))?;
    fs::write(dir.path().join("Demo_Data/globalgamemanagers"), "demo")?;
    Ok(dir)
}

#[test]
fn deep_unity_scan_and_correct_source_without_reimport() -> Result<()> {
    let tmp = game()?;
    let d = tmp.path().join("Demo_Data");
    let mut raw = Vec::new();
    for text in [
        "UnityEngine.Camera",
        "Assets/こんにちは.png",
        "红龙归来2",
        "菜单界面2",
        "灵魂挑战2",
    ] {
        raw.extend((text.len() as u32).to_le_bytes());
        raw.extend(text.as_bytes());
        raw.resize(raw.len().next_multiple_of(4), 0);
    }
    fs::write(d.join("sharedassets1.assets"), raw)?;
    fs::write(d.join("bad.bundle"), b"UnityFS\0bad")?;
    fs::write(
        d.join("StreamingAssets/menu.json"),
        r#"{"start":"开始游戏","resume":"读取进度"}"#,
    )?;
    let hit = scan(tmp.path())?.remove(0);
    let profile = hit.inspect_language()?;
    assert_eq!(profile["code"], "zh-CN");
    assert_eq!(profile["skipped"], 1);
    assert_eq!(profile["checked"], 5);
    let db = tmp.path().join("library.db");
    let mut lib = Library::open(&db)?;
    let id = lib.extract_game(&hit, "ja", "vi")?;
    let mut data: Bundle = serde_json::from_slice(&lib.export_rows(id)?)?;
    data.rows[0].translation = "Bắt đầu".into();
    lib.import_rows(id, &serde_json::to_vec(&data)?)?;
    let before = lib.export_rows(id)?;
    let current = lib.open_project(id)?.entries.remove(0);
    lib.resume(id, &current.file, &current.id)?;
    for code in ["vi", "VI", "../", "", "auto"] {
        assert!(lib.correct_source(id, "ja", code).is_err());
    }
    lib.correct_source(id, "ja", "zh-CN")?;
    assert!(lib.correct_source(id, "ja", "en").is_err());
    let mut lib = Library::open(&db)?;
    let summary = lib.list()?.remove(0);
    assert_eq!(summary.source, "zh-CN");
    assert_eq!(summary.last_id, current.id);
    assert!(lib.exchange_preview(id, &before).is_err());
    let mut expected: Bundle = serde_json::from_slice(&before)?;
    expected.source = "zh-CN".into();
    assert_eq!(lib.export_rows(id)?, serde_json::to_vec_pretty(&expected)?);
    Ok(())
}

#[test]
fn mixed_or_shared_han_is_not_a_japanese_default() -> Result<()> {
    let tmp = game()?;
    let hit = scan(tmp.path())?.remove(0);
    let file = tmp.path().join("Demo_Data/StreamingAssets/story.txt");
    for (text, code) in [
        ("開始\n世界\n東京", None),
        (
            "这是我的游戏。\nようこそ！\n游戏开始\nまた会いましょう",
            None,
        ),
        ("これはゲームです。\nようこそ！\n開始", Some("ja")),
        ("讀取遊戲\n選擇語言\n謝謝你", Some("zh-TW")),
        ("现在开始游戏\n读取存档\n欢迎回来", Some("zh-CN")),
        ("안녕하세요\n계속하기", Some("ko")),
        ("A/very/long/path.png", None),
    ] {
        fs::write(&file, text)?;
        assert_eq!(hit.inspect_language()?["code"].as_str(), code, "{text}");
    }
    let mut utf16 = vec![0xff, 0xfe];
    utf16.extend(
        "开始游戏\n欢迎你回来"
            .encode_utf16()
            .flat_map(u16::to_le_bytes),
    );
    fs::write(&file, utf16)?;
    assert_eq!(hit.inspect_language()?["code"], "zh-CN");
    let mut lib = Library::open(&tmp.path().join("db"))?;
    let id = lib.extract_game(&hit, "zh-CN", "vi")?;
    assert_eq!(lib.open_project(id)?.entries.len(), 2);
    Ok(())
}
