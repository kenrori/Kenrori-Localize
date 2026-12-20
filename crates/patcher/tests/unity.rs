use localize_adapters::text::extract;
use localize_patcher::{create, install, remove, repair, Result};
use std::fs;
fn sample() -> Result<tempfile::TempDir> {
    let t = tempfile::tempdir()?;
    let d = t.path().join("Story_Data");
    fs::create_dir_all(d.join("StreamingAssets"))?;
    fs::write(d.join("globalgamemanagers"), "1")?;
    let mut v = vec![0; 4];
    for s in [
        "開始",
        "Assets/立ち絵.png",
        ";ignore\nMio: おはよう！\n@jump label\nハル：またね。",
    ] {
        v.extend_from_slice(&(s.len() as u32).to_le_bytes());
        v.extend_from_slice(s.as_bytes());
        v.resize(v.len().next_multiple_of(4), 0);
    }
    fs::write(d.join("resources.assets"), v)?;
    fs::write(
        d.join("StreamingAssets/scene.json"),
        r#"{"list":["ありがとう！","line"]}"#,
    )?;
    Ok(t)
}
#[test]
fn assets_dialogue_and_capture() -> Result<()> {
    let t = sample()?;
    let r = t.path();
    let p = extract(r, "unity", "ja", "vi")?;
    assert!(p
        .entries
        .iter()
        .any(|e| e.text == "おはよう！" && e.speaker == "Mio"));
    assert!(p
        .entries
        .iter()
        .any(|e| e.text == "またね。" && e.speaker == "ハル"));
    assert!(p.entries.iter().any(|e| e.text == "ありがとう！"));
    assert!(!p.entries.iter().any(|e| e.text.contains("Assets/")));
    let folder = r.join("BepInEx/Translation/vi/Text");
    fs::create_dir_all(&folder)?;
    fs::write(folder.join("_capture.txt"), "開始=Bắt đầu\nA\\=B=Hai\n")?;
    let other = extract(r, "unity", "ja", "vi")?;
    assert_eq!(p.extra["build_id"], other.extra["build_id"]);
    assert_eq!(p.entries.len() + 1, other.entries.len());
    assert!(other
        .entries
        .iter()
        .any(|e| e.text == "開始" && e.translation == "Bắt đầu" && e.kind == "ui"));
    Ok(())
}
#[test]
fn unity_patch_live_conflict_and_clean_restore() -> Result<()> {
    let t = sample()?;
    let r = t.path();
    let folder = r.join("BepInEx/Translation/vi/Text");
    fs::create_dir_all(&folder)?;
    let cfg = r.join("BepInEx/config/AutoTranslatorConfig.ini");
    fs::create_dir_all(cfg.parent().unwrap())?;
    let original = "\u{feff}[Service]\r\nEndpoint=MyService\r\n[Custom]\r\nUrl=private\r\n";
    fs::write(&cfg, original)?;
    let other = r.join("BepInEx/other.dll");
    fs::write(&other, "mod")?;
    let mut p = extract(r, "unity", "ja", "vi")?;
    let entry = p
        .entries
        .iter_mut()
        .find(|e| e.text == "開始")
        .ok_or("Thiếu nhãn")?;
    entry.translation = "Bắt=đầu".into();
    let one = create(&p, "P1", "Mẫu", true)?;
    let live = folder.join("_KenroriGT_live.txt");
    let data = "開始=Máy\r\n他=Khác\r\n";
    fs::write(&live, data)?;
    install(r, &one)?;
    repair(r)?;
    let txt = folder.join("KenroriLocalize.txt");
    assert_eq!(fs::read_to_string(&txt)?, "開始=Bắt\\=đầu\n");
    assert!(fs::read_to_string(&cfg)?.contains("Endpoint=MyService"));
    assert!(!serde_json::to_string(&one)?.contains("private"));
    assert_eq!(fs::read_to_string(&live)?, "他=Khác\r\n");
    fs::write(&txt, "mod")?;
    assert!(remove(r).is_err());
    fs::write(&txt, "開始=Bắt\\=đầu\n")?;
    let build = r.join("Story_Data/globalgamemanagers");
    fs::write(&build, "2")?;
    assert!(remove(r).is_err());
    fs::write(&build, "1")?;
    remove(r)?;
    remove(r)?;
    assert!(!txt.exists());
    assert_eq!(fs::read_to_string(&cfg)?, original);
    assert_eq!(fs::read_to_string(&live)?, data);
    assert_eq!(fs::read_to_string(&other)?, "mod");
    Ok(())
}
#[test]
fn unity_backend_and_explicit_verified_packages() -> Result<()> {
    use localize_patcher::unity::{plugins, status};
    let t = sample()?;
    let root = t.path();
    let mut exe = [0u8; 512];
    exe[..2].copy_from_slice(b"MZ");
    exe[60] = 128;
    exe[128..134].copy_from_slice(b"PE\0\0\x4c\x01");
    fs::write(root.join("Story.exe"), exe)?;
    let info = status(root)?;
    assert_eq!((info.backend, info.arch), ("mono", "x86"));
    fs::write(root.join("GameAssembly.dll"), "")?;
    assert_eq!(status(root)?.backend, "il2cpp");
    let z = root.join("fake.zip");
    fs::write(&z, "not signed")?;
    assert!(plugins(root, "install", &[z.clone(), z]).is_err());
    assert!(!root.join("BepInEx").exists());
    Ok(())
}
