use localize_patcher::{archive, create, install, remove, repair, Patch};
use std::{fs, path::Path, process::Command};
use tempfile::tempdir;

fn sample(root: &Path, mz: bool) -> (Patch, Patch) {
    for dir in ["data", "js", "save", "data_vi", "BepInEx/plugins"] {
        fs::create_dir_all(root.join(dir)).unwrap();
    }
    for (rel, bytes) in [
        (
            "data/Items.json",
            "\u{feff}[null, { \"name\":\"Heal 100 HP\" }]\r\n",
        ),
        ("data/System.json", "{\"gameTitle\":\"Sample\"}"),
        ("data/Items.json.bak", "unrelated"),
        ("save/slot.rmmzsave", "save"),
        ("data_vi/foreign.json", "mod"),
        ("BepInEx/plugins/foreign.dll", "other"),
        ("js/plugins.js", "/* custom */"),
        (
            if mz {
                "js/rmmz_core.js"
            } else {
                "js/rpg_core.js"
            },
            "core",
        ),
    ] {
        fs::write(root.join(rel), bytes).unwrap();
    }
    let mut project = localize_adapters::extract(
        root,
        if mz { "rpgmaker_mz" } else { "rpgmaker_mv" },
        "en",
        "vi",
    )
    .unwrap();
    project.entries[0].translation = "Hồi 100 HP".into();
    project.entries[1].translation = "Mẫu".into();
    assert!(create(&project, "P1", "Lần đầu", false).is_err());
    let one = create(&project, "P1", "Lần đầu", true).unwrap();
    project.entries[1].translation = "Bản thử".into();
    (one, create(&project, "P2", "Sửa tiêu đề", true).unwrap())
}
#[test]
fn m06_independent_copy_and_zip() {
    for mz in [true, false] {
        let dir = tempdir().unwrap();
        let (one, two) = sample(&dir.path().join("author"), mz);
        let game = dir.path().join("player");
        sample(&game, mz);
        let read = |s: &str| fs::read(game.join(s)).unwrap();
        let original = read("data/Items.json");
        let zip = dir.path().join("test.zip");
        archive(&zip, &one, b"installer").unwrap();
        let mut z = zip::ZipArchive::new(fs::File::open(&zip).unwrap()).unwrap();
        assert_eq!(z.len(), 4);
        let raw = std::io::read_to_string(z.by_name("patch.json").unwrap()).unwrap();
        assert!(
            !raw.contains("Heal 100 HP")
                && !raw.contains("Sample")
                && !raw.contains("author")
                && !raw.contains("custom")
        );
        install(&game, &one).unwrap();
        assert!(String::from_utf8(read("data/System.json"))
            .unwrap()
            .contains("Mẫu"));
        install(&game, &two).unwrap();
        assert!(String::from_utf8(read("data/System.json"))
            .unwrap()
            .contains("Bản thử"));
        fs::write(game.join("data/Items.json"), &original).unwrap();
        repair(&game).unwrap();
        assert_ne!(read("data/Items.json"), original);
        remove(&game).unwrap();
        remove(&game).unwrap();
        assert_eq!(read("data/Items.json"), original);
        for (file, text) in [
            ("data/System.json", "{\"gameTitle\":\"Sample\"}"),
            ("data/Items.json.bak", "unrelated"),
            ("save/slot.rmmzsave", "save"),
            ("js/plugins.js", "/* custom */"),
            ("data_vi/foreign.json", "mod"),
            ("BepInEx/plugins/foreign.dll", "other"),
        ] {
            assert_eq!(read(file), text.as_bytes());
        }
    }
}
#[test]
fn m06_mod_build_conflict_and_corrupt_backup() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    let (one, two) = sample(root, true);
    install(root, &one).unwrap();
    let active = fs::read(root.join("data/Items.json")).unwrap();
    for file in ["js/plugins.js", "data/System.json", "js/rmmz_core.js"] {
        let path = root.join(file);
        let prev = fs::read(&path).unwrap();
        fs::write(&path, "external").unwrap();
        assert!(install(root, &two).is_err());
        assert!(remove(root).is_err());
        assert!(repair(root).is_err());
        assert_eq!(fs::read(root.join("data/Items.json")).unwrap(), active);
        assert_eq!(fs::read(&path).unwrap(), b"external");
        fs::write(path, prev).unwrap();
    }
    let backup = fs::read_dir(root.join(".kenrori-localize").join(&one.build))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    fs::write(&backup, "broken").unwrap();
    assert!(remove(root).is_err());
    assert!(install(root, &two).is_err());
    fs::remove_file(&backup).unwrap();
    assert!(remove(root).is_err());
    assert_eq!(fs::read(root.join("data/Items.json")).unwrap(), active);
}
#[test]
fn bad_manifest_and_exe() {
    let dir = tempdir().unwrap();
    let game = dir.path().join("Player");
    let (one, _) = sample(&game, false);
    let file = dir.path().join("patch.json");
    let mut bad = one.clone();
    bad.edits.insert("../save/a".into(), "x".into());
    assert!(install(&game, &bad).is_err());
    assert!(!game.join(".kenrori-localize").exists());
    fs::write(&file, serde_json::to_vec(&one).unwrap()).unwrap();
    for cmd in ["install", "repair", "remove", "remove"] {
        let mut exe = Command::new(env!("CARGO_BIN_EXE_kenrori-localize-patcher"));
        exe.arg(cmd).arg(&game);
        if cmd == "install" {
            exe.arg(&file);
        }
        assert!(exe.status().unwrap().success());
    }
}

#[test]
fn switchable_roundtrip_both_generations() {
    for mz in [true, false] {
        let d = tempdir().unwrap();
        let root = d.path();
        let (plain, update) = sample(root, mz);
        let plugin = root.join("js/plugins.js");
        let data = root.join("data/Items.json");
        let old = fs::read(&data).unwrap();
        let dynamic = update.with_switch().unwrap();
        install(root, &dynamic).unwrap();
        assert_eq!(fs::read(&data).unwrap(), old);
        let script = fs::read_to_string(&plugin).unwrap();
        assert!(script.is_ascii() && script.contains(r"H\u1ed3i 100 HP"));
        install(root, &plain).unwrap();
        assert_eq!(fs::read(&plugin).unwrap(), b"/* custom */");
        install(root, &dynamic).unwrap();
        assert_eq!(fs::read(&data).unwrap(), old);
        fs::write(&plugin, b"external").unwrap();
        assert!(remove(root).is_err());
        fs::write(&plugin, b"/* custom */").unwrap();
        repair(root).unwrap();
        remove(root).unwrap();
        assert_eq!(fs::read(&plugin).unwrap(), b"/* custom */");
    }
}
