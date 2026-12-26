//! A translation in the place of a language that keeps names outside its folder.
use localize_adapters::{extract, parallel};
use localize_core::Project;
use localize_patcher::{create, install, remove, repair, status, Patch, Result, Table};
use serde_json::json;
use std::{collections::BTreeMap, fs, path::Path};

const ITEMS: &str = r#"[null,{"id":1,"name":"豆","description":"回復","note":"<desc_en:Heals>"},{"id":2,"name":"飴","description":"","note":""}]"#;
const PLUGINS: &str = "// Generated\nvar $plugins =\n[{\"name\":\"Names\",\"status\":true,\"description\":\"\",\"parameters\":{\"List\":\"[\\\"{\\\\\\\"jp\\\\\\\":\\\\\\\"飴\\\\\\\",\\\\\\\"en\\\\\\\":\\\\\\\"Candy\\\\\\\"}\\\"]\",\"title\":\"店\"}}];\n";
fn files() -> BTreeMap<String, Vec<u8>> {
    let copy = ITEMS.replace("豆", "Beans").replace("回復", "Heals");
    // Data of a plugin, in the folder of the language itself.
    let book = r#"[{"id":7,"t":"Beans"},{"id":8,"t":"Candy"}]"#;
    let all: [(&str, &str); 13] = [
        ("data/Book.json", r#"[{"id":7,"t":"豆"},{"id":8,"t":"飴"}]"#),
        ("data_en/Book.json", book),
        ("js/rmmz_core.js", "core"),
        ("js/plugins.js", PLUGINS),
        ("data/System.json", r#"{"gameTitle":"冒険"}"#),
        ("data/Items.json", ITEMS),
        ("data_en/System.json", r#"{"gameTitle":"Quest"}"#),
        ("data_en/Items.json", ITEMS),
        ("data_ko/System.json", r#"{"gameTitle":"모험"}"#),
        ("data_ko/Items.json", ITEMS),
        (
            "ndata/names.csv",
            "\u{feff}ja,en,ko\r\n豆,Beans,콩\r\n飴,Candy,사탕\r\n",
        ),
        ("ndata/en/Items.json", &copy),
        ("ndata/readme.txt", "豆 Beans"),
    ];
    all.map(|(f, t)| (f.to_owned(), t.as_bytes().to_vec()))
        .into_iter()
        .collect()
}
fn put(root: &Path, files: &BTreeMap<String, Vec<u8>>) -> Result<()> {
    for (file, raw) in files {
        let path = root.join(file);
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(path, raw)?;
    }
    Ok(())
}
fn now(root: &Path) -> BTreeMap<String, Vec<u8>> {
    let read = |f: String| (f.clone(), fs::read(root.join(f)).unwrap());
    files().into_keys().map(read).collect()
}
fn project(root: &Path) -> Result<Project> {
    let mut p = extract(root, "rpgmaker_mz", "ja", "vi")?;
    let found = parallel::attach(root, &mut p.entries, "ja");
    p.extra.insert("language_tables".into(), json!(found.files));
    p.extra
        .insert("language_writes".into(), json!(found.writes));
    Ok(p)
}
fn translate(p: &mut Project, words: [(&str, &str); 3]) {
    for e in &mut p.entries {
        let word = words.iter().find(|w| w.0 == e.text);
        e.translation = word.map(|w| w.1).unwrap_or_default().into();
    }
}
fn package(p: &Project, lang: &str) -> Result<Patch> {
    let slot = serde_json::from_value(p.extra["language_folders"][lang].clone())?;
    create(p, "P1", "Bản đầu", true)?
        .with_slot(slot)?
        .with_tables(parallel::filled(p, lang)?)
}
const ONE: [(&str, &str); 3] = [("豆", "Đậu, xanh"), ("飴", "Kẹo"), ("回復", "Hồi máu")];
const TWO: [(&str, &str); 3] = [("豆", "Đỗ"), ("飴", "Kẹo"), ("回復", "")];

#[test]
fn names_outside_the_folder_are_translated_and_come_back() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = &temp.path().canonicalize()?;
    let clean = files();
    put(root, &clean)?;
    let mut p = project(root)?;
    translate(&mut p, ONE);
    let one = package(&p, "en")?;
    assert_eq!(
        one.tables().keys().collect::<Vec<_>>(),
        [
            "data/Items.json",
            "data_en/Book.json",
            "js/plugins.js",
            "ndata/en/Items.json",
            "ndata/names.csv"
        ]
    );
    assert_eq!(install(root, &one)?, 0);
    let first = now(root);
    let text = |all: &BTreeMap<String, Vec<u8>>, f: &str| String::from_utf8(all[f].clone());
    assert_eq!(
        text(&first, "ndata/names.csv")?,
        "\u{feff}ja,en,ko\r\n豆,\"Đậu, xanh\",콩\r\n飴,Kẹo,사탕\r\n"
    );
    assert_eq!(
        text(&first, "js/plugins.js")?,
        PLUGINS.replace("Candy", "Kẹo")
    );
    assert_eq!(
        text(&first, "data_en/Book.json")?,
        r#"[{"id":7,"t":"Đậu, xanh"},{"id":8,"t":"Kẹo"}]"#
    );
    // The Japanese game keeps its names, only the tag for English is another.
    assert_eq!(
        text(&first, "data/Items.json")?,
        ITEMS.replace("Heals", "Hồi máu")
    );
    let copy = text(&first, "ndata/en/Items.json")?;
    assert!(copy.contains("Đậu, xanh") && copy.contains("\"Hồi máu\""));
    for same in [
        "js/rmmz_core.js",
        "data/System.json",
        "data/Book.json",
        "data_ko/Items.json",
        "ndata/readme.txt",
    ] {
        assert_eq!(first[same], clean[same], "{same}");
    }
    let seen = status(root)?;
    assert_eq!(seen["conflicts"], json!([]));
    assert_eq!(seen["files"], 6);

    // Another version, then a version for another language.
    translate(&mut p, TWO);
    install(root, &package(&p, "en")?)?;
    let second = text(&now(root), "ndata/names.csv")?;
    assert!(second.contains("豆,Đỗ,콩") && second.contains("飴,Kẹo,사탕"));
    assert!(text(&now(root), "data/Items.json")?.contains("Heals"));
    install(root, &package(&p, "ko")?)?;
    let third = now(root);
    assert_eq!(
        text(&third, "ndata/names.csv")?,
        "\u{feff}ja,en,ko\r\n豆,Beans,Đỗ\r\n飴,Candy,Kẹo\r\n"
    );
    for same in [
        "js/plugins.js",
        "ndata/en/Items.json",
        "data_en/Items.json",
        "data_en/Book.json",
    ] {
        assert_eq!(third[same], clean[same], "{same}");
    }
    // Without a language again. The tables of before are not in this package.
    install(root, &create(&p, "P2", "Bản hai", true)?)?;
    assert_eq!(now(root)["ndata/names.csv"], clean["ndata/names.csv"]);
    assert!(text(&now(root), "data/Items.json")?.contains("Đỗ"));
    assert_eq!(status(root)?["conflicts"], json!([]));
    remove(root)?;
    assert_eq!(now(root), clean);
    Ok(())
}

#[test]
fn a_table_that_changed_is_never_overwritten() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = &temp.path().canonicalize()?;
    let clean = files();
    put(root, &clean)?;
    let mut p = project(root)?;
    translate(&mut p, ONE);
    let patch = package(&p, "en")?;
    let table = root.join("ndata/names.csv");
    // Another build of the game, or none of the file.
    fs::write(&table, "ja,en\n豆,Peas\n")?;
    let before = now(root);
    let error = install(root, &patch).unwrap_err().to_string();
    assert!(error.contains("ndata/names.csv"), "{error}");
    assert_eq!(now(root), before);
    assert!(!root.join(".kenrori-localize").exists());
    fs::remove_file(&table)?;
    let error = install(root, &patch).unwrap_err().to_string();
    assert!(error.contains("ndata/names.csv"), "{error}");

    fs::write(&table, &clean["ndata/names.csv"])?;
    install(root, &patch)?;
    let done = now(root);
    // Edited by hand after the installation. Clean again is fine to repair.
    fs::write(&table, "ja,en\n豆,Mine\n")?;
    assert_eq!(status(root)?["conflicts"], json!(["ndata/names.csv"]));
    assert!(remove(root).is_err() && install(root, &patch).is_err());
    assert!(fs::read_to_string(&table)?.contains("Mine"));
    fs::write(&table, &clean["ndata/names.csv"])?;
    repair(root)?;
    assert_eq!(now(root), done);
    remove(root)?;
    assert_eq!(now(root), clean);
    Ok(())
}

#[test]
fn a_package_names_only_tables() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = &temp.path().canonicalize()?;
    put(root, &files())?;
    let mut p = project(root)?;
    translate(&mut p, ONE);
    let good = package(&p, "en")?;
    let table = good.tables()["ndata/names.csv"].clone();
    let with = |name: &str, table: &Table| {
        let all = BTreeMap::from([(name.to_owned(), table.clone())]);
        good.clone().with_tables(all)
    };
    assert!(with("ndata/names.csv", &table).is_ok());
    for name in [
        "../names.csv",
        "/names.csv",
        "C:/names.csv",
        "ndata\\names.csv",
        "ndata//names.csv",
        ".kenrori-localize/journal.json",
        "package.json",
        "js/main.js",
        "index.html",
        "nw.exe",
        "nul.csv",
    ] {
        assert!(with(name, &table).is_err(), "{name}");
    }
    let mut other = table.clone();
    other.build = "x".into();
    assert!(with("ndata/names.csv", &other).is_err());
    let mut other = table.clone();
    other.copy = Some("data/Items.json".into());
    assert!(with("ndata/a.json", &other).is_err());
    // Tables belong to a language.
    let plain = create(&p, "P1", "Bản đầu", true)?;
    assert!(plain.with_tables(good.tables().clone()).is_err());
    // A changed package is refused.
    let raw = serde_json::to_string(&good)?.replace("Kẹo", "Khác");
    assert!(serde_json::from_str::<Patch>(&raw)?.validate().is_err());
    Ok(())
}
