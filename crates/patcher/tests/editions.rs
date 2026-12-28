//! A translation made from a language that an MV/MZ game ships with.
use localize_adapters::{extract, parallel, text::Edition, trial};
use localize_core::{Entry, Project};
use localize_patcher::{create, install, remove, repair, status, Patch, Result};
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs, path::Path};

fn talk(who: &str, lines: &[&str]) -> Vec<Value> {
    let head = json!({"code":101,"indent":0,"parameters":["Face",0,0,2,who]});
    let text = |l: &&str| json!({"code":401,"indent":0,"parameters":[l]});
    std::iter::once(head)
        .chain(lines.iter().map(text))
        .collect()
}
fn choice(words: [&str; 2], branch: &str) -> Vec<Value> {
    vec![
        json!({"code":102,"indent":0,"parameters":[words,1,0,2,0]}),
        json!({"code":402,"indent":0,"parameters":[0,words[0]]}),
        json!({"code":402,"indent":0,"parameters":[1,branch]}),
        json!({"code":404,"indent":0,"parameters":[]}),
    ]
}
fn map(title: &str, commands: &[Vec<Value>]) -> String {
    let mut list = commands.concat();
    list.push(json!({"code":0,"indent":0,"parameters":[]}));
    json!({"displayName":title,"events":[null,{"id":1,"pages":[{"conditions":{},"list":list}]}]})
        .to_string()
}
fn wait(n: u8) -> Vec<Value> {
    vec![json!({"code":230,"indent":0,"parameters":[n]})]
}
/// Every kind of difference: more messages and other line breaks in English, a
/// name that only a table has in English, and a map that has no English file.
fn game(root: &Path, folder: &str) -> Result<()> {
    let actors = r#"[null, {"id":1,"name":"ヒカリ","nickname":"","profile":"勇者"}]"#;
    let items = |a: &str, b: &str| {
        format!("[null, {{\"id\":1, \"name\":\"{a}\", \"description\":\"{b}\"}}]\r\n")
    };
    let japanese = [
        talk("ヒカリ", &["おはよう。", "いい天気ですね。"]),
        wait(1),
        choice(["はい", "いいえ"], "いいえ"),
        wait(2),
        talk("村長", &["ようこそ。"]),
    ];
    let english = [
        talk(
            "ヒカリ",
            &[
                "Good morning. The weather",
                "is so nice today,",
                "isn't it?",
            ],
        ),
        wait(1),
        // The game goes by the number of a branch, its text may be left.
        choice(["Yes", "No"], "いいえ"),
        wait(2),
        talk("Chief", &["Welcome."]),
        talk("Chief", &["This only exists in English."]),
        wait(3),
        talk("Chief", &["私はまだ日本語です。"]),
    ];
    let korean = [
        talk("히카리", &["안녕.", "날씨가 좋네요."]),
        wait(1),
        choice(["네", "아니요"], "아니요"),
        wait(2),
        talk("촌장", &["어서 오세요."]),
    ];
    let en = |name: &str| format!("{folder}/{name}");
    for (file, text) in [
        ("js/rmmz_core.js".into(), "core".into()),
        (
            "js/plugins.js".into(),
            "var $plugins =\n[{\"name\":\"Shop\",\"status\":true,\"description\":\"\",\"parameters\":{\"title\":\"Shop\"}}];\n".to_owned(),
        ),
        ("data/System.json".into(), r#"{"gameTitle":"豆の村"}"#.into()),
        ("data/Actors.json".into(), actors.into()),
        ("data/Items.json".into(), items("豆", "体力を５０回復する。")),
        ("data/Map001.json".into(), map("村", &japanese)),
        ("data/Map002.json".into(), map("森", &[talk("", &["静かだ。"])])),
        (en("System.json"), "\u{feff}{\"gameTitle\": \"Bean Village\"}".into()),
        (en("Actors.json"), actors.replace("勇者", "Hero")),
        (en("Items.json"), items("豆", "Restores 50 HP.")),
        (en("Map001.json"), map("Village", &english)),
        ("data_ko/System.json".into(), r#"{"gameTitle":"콩 마을"}"#.into()),
        ("data_ko/Map001.json".into(), map("마을", &korean)),
        ("ndata/names.csv".into(), "ja,en,ko\r\nヒカリ,Hikari,히카리\r\n豆,Beans,콩\r\n".into()),
        ("ndata/en/Items.json".into(), items("Beans", "Restores 50 HP.")),
    ] {
        let path = root.join(file);
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(path, text)?;
    }
    Ok(())
}
fn read(root: &Path) -> Result<Project> {
    let mut p = extract(root, "rpgmaker_mz", "ja", "vi")?;
    parallel::languages(root, &mut p);
    let from = Edition {
        lang: "en".into(),
        main: "ja".into(),
    };
    parallel::edition(root, p, &from)
}
fn files(root: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut dirs = vec![root.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        for item in fs::read_dir(dir).unwrap() {
            let path = item.unwrap().path();
            let name = path.strip_prefix(root).unwrap().to_string_lossy();
            if name.starts_with(".kenrori") {
                continue;
            }
            if path.is_dir() {
                dirs.push(path)
            } else {
                out.insert(name.replace('\\', "/"), fs::read(&path).unwrap());
            }
        }
    }
    out
}
fn changed(a: &BTreeMap<String, Vec<u8>>, b: &BTreeMap<String, Vec<u8>>) -> Vec<String> {
    let other = |(f, raw): (&String, &Vec<u8>)| (b.get(f) != Some(raw)).then(|| f.clone());
    a.iter().filter_map(other).collect()
}
fn beside<'a>(e: &'a Entry, lang: &str) -> Option<(&'static str, &'a str)> {
    ["parallel", "parallel_warning", "parallel_loose"]
        .into_iter()
        .find_map(|k| Some((k, e.extra.get(k)?.get(lang)?.as_str()?)))
}
fn line<'a>(p: &'a Project, text: &str) -> &'a Entry {
    p.entries.iter().find(|e| e.text == text).expect(text)
}

#[test]
fn every_line_of_the_folder_is_read_with_the_others_beside() -> Result<()> {
    for folder in ["data_en", "languages/en/data", "data/en"] {
        let temp = tempfile::tempdir()?;
        let root = &temp.path().canonicalize()?;
        game(root, folder)?;
        let p = read(root)?;
        assert_eq!((&*p.source_lang, &*p.target_lang), ("en", "vi"));
        assert_eq!(p.extra["edition"], json!({"lang":"en","main":"ja"}));
        let story: Vec<_> = p
            .entries
            .iter()
            .filter(|e| e.file == format!("{folder}/Map001.json"))
            .map(|e| &*e.text)
            .collect();
        assert_eq!(
            story,
            [
                "Village",
                "Hikari",
                "Good morning. The weather",
                "is so nice today,",
                "isn't it?",
                "Yes",
                "No",
                "Chief",
                "Welcome.",
                "Chief",
                "This only exists in English.",
                "Chief",
                "私はまだ日本語です。",
            ]
        );
        assert_eq!(beside(line(&p, "Village"), "ja"), Some(("parallel", "村")));
        assert_eq!(beside(line(&p, "Yes"), "ko"), Some(("parallel", "네")));
        let first = line(&p, "Good morning. The weather");
        assert_eq!(first.speaker, "Hikari");
        assert_eq!(beside(first, "ja"), Some(("parallel_loose", "おはよう。")));
        // Another number of messages, so the pair may be off by one.
        assert_eq!(
            beside(line(&p, "Welcome."), "ja"),
            Some(("parallel_loose", "ようこそ。"))
        );
        // The Japanese line above stands for both.
        assert_eq!(
            beside(line(&p, "This only exists in English."), "ja"),
            Some(("parallel_loose", ""))
        );
        let name = p
            .entries
            .iter()
            .find(|e| e.id == format!("{folder}/Actors.json:/1/name"))
            .unwrap();
        assert_eq!(
            (&*name.text, &name.extra["original"]),
            ("Hikari", &json!("ヒカリ"))
        );
        assert_eq!(beside(name, "ja"), Some(("parallel", "ヒカリ")));
        assert_eq!(beside(name, "ko"), Some(("parallel", "히카리")));
        // Japanese in the English game, and files that all languages share.
        let left: Vec<_> = p
            .entries
            .iter()
            .filter(|e| e.extra.contains_key("unshipped"))
            .map(|e| (&*e.file, &*e.text))
            .collect();
        let own = format!("{folder}/Map001.json");
        assert_eq!(
            left,
            [
                (&*own, "私はまだ日本語です。"),
                ("data/Map002.json", "森"),
                ("data/Map002.json", "静かだ。"),
            ]
        );
        assert_eq!(p.entries.last().unwrap().text, "Shop");
    }
    Ok(())
}
fn translate(p: &mut Project, mark: &str) {
    for e in &mut p.entries {
        e.translation = match &*e.text {
            "Hikari" => format!("Ánh Dương{mark}"),
            "Beans" => format!("Đậu, xanh{mark}"),
            // Stays as it is in the game.
            "Welcome." => String::new(),
            text => format!("{text} · Việt{mark}"),
        };
    }
}
fn package(p: &Project, version: &str) -> Result<Patch> {
    create(p, version, "Dịch từ tiếng Anh", true)
}

#[test]
fn the_folder_is_translated_line_by_line_and_comes_back() -> Result<()> {
    for folder in ["data_en", "languages/en/data", "data/en"] {
        let temp = tempfile::tempdir()?;
        let root = &temp.path().canonicalize()?.join("game");
        game(root, folder)?;
        let clean = files(root);
        let mut p = read(root)?;
        translate(&mut p, "");
        let one = package(&p, "P1")?;
        assert_eq!(one.slot().unwrap().folder, folder);
        assert_eq!(install(root, &one)?, 0);
        assert_eq!(status(root)?["conflicts"], json!([]));
        let first = files(root);
        let mut expected: Vec<_> = ["Actors", "Items", "Map001", "System"]
            .iter()
            .map(|n| format!("{folder}/{n}.json"))
            .chain(
                [
                    "data/Map002.json",
                    "js/plugins.js",
                    "ndata/en/Items.json",
                    "ndata/names.csv",
                ]
                .map(String::from),
            )
            .collect();
        expected.sort();
        assert_eq!(changed(&clean, &first), expected);
        let text =
            |all: &BTreeMap<String, Vec<u8>>, f: &str| String::from_utf8(all[f].clone()).unwrap();
        // Each line stands where it was, and nothing around it moves.
        let mut story = text(&clean, &format!("{folder}/Map001.json"));
        for e in p.entries.iter().filter(|e| e.file.ends_with("Map001.json")) {
            let old = e.extra.get("original").and_then(Value::as_str);
            let old = json!(old.unwrap_or(&e.text)).to_string();
            if !e.translation.is_empty() {
                story = story.replace(&old, &json!(e.translation).to_string());
            }
        }
        assert_eq!(text(&first, &format!("{folder}/Map001.json")), story);
        assert!(story.contains("Welcome.") && story.contains("in English. · Việt"));
        assert_eq!(
            text(&first, "ndata/names.csv"),
            "ja,en,ko\r\nヒカリ,Ánh Dương,히카리\r\n豆,\"Đậu, xanh\",콩\r\n"
        );
        let copy = text(&first, "ndata/en/Items.json");
        assert!(copy.contains("Đậu, xanh") && copy.contains("Restores 50 HP. · Việt"));
        assert!(text(&first, "data/Map002.json").contains("静かだ。 · Việt"));

        // The trial is the same game in another place.
        let out = trial(&p, root, temp.path(), None);
        assert!(out.is_err(), "the game is translated already");
        translate(&mut p, " mới");
        install(root, &package(&p, "P2")?)?;
        assert_eq!(changed(&clean, &files(root)), expected);
        repair(root)?;
        remove(root)?;
        assert_eq!(files(root), clean);
        translate(&mut p, "");
        let out = trial(&p, root, temp.path(), None)?;
        let built = files(&out);
        for file in &expected {
            assert_eq!(built[file], first[file], "{file}");
        }
        assert!(changed(&built, &first).is_empty());
    }
    Ok(())
}
#[test]
fn only_the_files_of_the_chosen_language_are_written() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = &temp.path().canonicalize()?;
    game(root, "data_en")?;
    let clean = files(root);
    let mut p = read(root)?;
    translate(&mut p, "");
    let forge = |from: &str, to: &str| -> Result<Patch> {
        let mut p = p.clone();
        for e in &mut p.entries {
            if e.file == from {
                e.id = e.id.replacen(from, to, 1);
            }
        }
        package(&p, "P1")
    };
    for (from, to) in [
        ("data_en/Items.json", "data_ko/Items.json"),
        ("data_en/Items.json", "data_ko/System.json"),
        ("data_en/Items.json", "data_en/../package.json"),
        ("data_en/Items.json", "data_en/Weapons.json"),
        ("data_en/Items.json", "ndata/en/Items.json"),
    ] {
        let patch = forge(from, to);
        assert!(patch.and_then(|p| install(root, &p)).is_err(), "{to}");
        assert_eq!(files(root), clean, "{to}");
    }
    // The folder is no longer the one that was read.
    let patch = package(&p, "P1")?;
    fs::write(root.join("data_en/Weapons.json"), "[null]")?;
    assert!(install(root, &patch).is_err());
    fs::remove_file(root.join("data_en/Weapons.json"))?;
    assert!(patch.clone().with_switch().is_err());
    install(root, &patch)?;
    // Another project of the same game waits until this one is gone.
    let other = create(&read(root)?, "P1", "Khác", true);
    assert!(other.is_err());
    remove(root)?;
    assert_eq!(files(root), clean);
    Ok(())
}
#[test]
fn a_translation_that_only_suits_the_table_goes_there_alone() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = &temp.path().canonicalize()?;
    game(root, "data_en")?;
    // The English name has a color that the Japanese one has not.
    fs::write(
        root.join("ndata/names.csv"),
        "ja,en\nヒカリ,\\C[2]Hikari\n豆,Beans\n",
    )?;
    let mut p = read(root)?;
    for e in &mut p.entries {
        if e.text == "\\C[2]Hikari" {
            e.translation = "\\C[2]Ánh".into();
        } else if e.text == "Beans" {
            e.translation = "Đậu".into();
        }
    }
    install(root, &package(&p, "P1")?)?;
    let now = files(root);
    let text = |f: &str| String::from_utf8(now[f].clone()).unwrap();
    assert_eq!(text("ndata/names.csv"), "ja,en\nヒカリ,\\C[2]Ánh\n豆,Đậu\n");
    assert!(text("data_en/Actors.json").contains("ヒカリ"));
    assert!(text("data_en/Items.json").contains("Đậu"));
    Ok(())
}
#[test]
fn a_language_without_a_folder_is_no_source() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = &temp.path().canonicalize()?;
    game(root, "data_en")?;
    let mut p = extract(root, "rpgmaker_mz", "ja", "vi")?;
    parallel::languages(root, &mut p);
    let from = Edition {
        lang: "fr".into(),
        main: "ja".into(),
    };
    assert!(parallel::edition(root, p, &from).is_err());
    Ok(())
}
