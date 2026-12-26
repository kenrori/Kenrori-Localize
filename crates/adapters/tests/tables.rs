//! Names in other languages that a game keeps outside its language folders.
use localize_adapters::{extract, language, parallel, Result};
use localize_core::Project;
use serde_json::{json, Value};
use std::{fs, path::Path};

fn write(root: &Path, file: &str, text: impl AsRef<[u8]>) {
    let path = root.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}
const ITEMS: &str = r#"[null,{"id":1,"name":"ナオルビーンズ","description":"ＨＰを５０回復する","note":""},{"id":2,"name":"豆菓子","description":"","note":""}]"#;
/// A game in Japanese with these files besides.
fn game(files: &[(&str, &str)]) -> Result<(tempfile::TempDir, Project, parallel::Sources)> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    write(&root, "js/rmmz_core.js", "");
    write(&root, "data/System.json", r#"{"gameTitle":"冒険"}"#);
    write(&root, "data/Items.json", ITEMS);
    for (file, text) in files {
        write(&root, file, text);
    }
    let mut p = extract(&root, "rpgmaker_mz", "ja", "vi")?;
    let found = parallel::attach(&root, &mut p.entries, "ja");
    p.extra
        .insert("language_writes".into(), json!(found.writes));
    Ok((tmp, p, found.files))
}
/// The cell beside this text, with the way it was found.
fn cell(p: &Project, text: &str, lang: &str) -> Option<(&'static str, String)> {
    let e = p.entries.iter().find(|e| e.text == text)?;
    let mut all = ["parallel", "parallel_loose", "parallel_warning"]
        .into_iter()
        .filter_map(|k| Some((k, e.extra.get(k)?.get(lang)?.as_str()?.to_owned())));
    let found = all.next();
    assert_eq!(all.next(), None, "one cell for each language");
    found
}
fn sure(text: &str) -> Option<(&'static str, String)> {
    Some(("parallel", text.into()))
}

#[test]
fn names_are_found_in_every_way_that_games_keep_them() -> Result<()> {
    let copy = ITEMS
        .replace("ナオルビーンズ", "Healing Beans")
        .replace("ＨＰを５０回復する", "Restores 50 HP")
        .replace("豆菓子", "Bean Candy");
    let note = ITEMS
        .replacen(
            r#""note":"""#,
            r#""note":"<cost:5>\n<name_en:Healing Beans>\n<EN Description>Restores 50 HP</EN Description>""#,
            1,
        )
        .replacen(r#""note":"""#, r#""note":"<nameEN: Bean Candy>""#, 1);
    let field = ITEMS
        .replace(
            r#""name":"ナオルビーンズ""#,
            r#""name":"ナオルビーンズ","name_en":"Healing Beans","description_en":"Restores 50 HP""#,
        )
        .replace(r#""name":"豆菓子""#, r#""name":"豆菓子","enName":"Bean Candy""#);
    let settings = json!([{"name":"Lang","status":true,"parameters":{"List":json!([
        json!({"Japanese":"ナオルビーンズ","English":"Healing Beans"}).to_string(),
        json!({"Japanese":"ＨＰを５０回復する","English":json!("Restores 50 HP").to_string()}).to_string(),
        json!({"Japanese":"豆菓子","English":"Bean Candy"}).to_string(),
    ]).to_string()}}]);
    let settings = format!("// Generated\nvar $plugins =\n{settings};\n");
    let ways: [&[(&str, &str)]; 18] = [
        &[("data/Items_en.json", &copy)],
        &[("data/en_Items.json", &copy)],
        &[("data/ItemsEN.json", &copy)],
        &[("ndata/en/Items.json", &copy)],
        &[("ndata_en/Items.json", &copy)],
        &[("data/Items.json", &note)],
        &[("data/Items.json", &field)],
        &[("js/plugins.js", &settings)],
        // The text of the game is the key.
        &[(
            "data/lang_en.json",
            r#"{"ナオルビーンズ":"Healing Beans","ＨＰを５０回復する":"Restores 50 HP","豆菓子":"Bean Candy"}"#,
        )],
        &[(
            "locales/names.json",
            r#"{"ナオルビーンズ":{"en":"Healing Beans"},"ＨＰを５０回復する":{"en":"Restores 50 HP"},"豆菓子":{"en":"Bean Candy","icon":"en.png"}}"#,
        )],
        &[(
            "data/Names.json",
            r#"{"ja":{"a":"ナオルビーンズ","b":["ＨＰを５０回復する","豆菓子"]},"en":{"a":"Healing Beans","b":["Restores 50 HP","Bean Candy"]}}"#,
        )],
        // Data of a plugin in the folder of each language.
        &[
            (
                "data/Book.json",
                r#"[{"id":7,"t":"ナオルビーンズ"},{"id":8,"t":["ＨＰを５０回復する","豆菓子"]}]"#,
            ),
            (
                "data_en/Book.json",
                r#"[{"id":8,"t":["Restores 50 HP","Bean Candy"]},{"id":7,"t":"Healing Beans"}]"#,
            ),
        ],
        // Both languages have a file, and the lines have names of their own.
        &[
            (
                "locales/ja.json",
                r#"{"i.1":"ナオルビーンズ","i.2":"ＨＰを５０回復する","i.3":"豆菓子"}"#,
            ),
            (
                "locales/en.json",
                r#"{"i.3":"Bean Candy","i.2":"Restores 50 HP","i.1":"Healing Beans"}"#,
            ),
        ],
        &[(
            "ndata/names.csv",
            "\u{feff}ja,en\nナオルビーンズ,Healing Beans\nＨＰを５０回復する,Restores 50 HP\n豆菓子,Bean Candy\n",
        )],
        &[(
            "game_messages.csv",
            "Original;en;id\r\nナオルビーンズ;Healing Beans;\r\n\"ＨＰを５０回復する\";\"Restores 50 HP\";\r\n豆菓子;Bean Candy;\r\n",
        )],
        &[(
            "data/Goods.csv",
            "id,name_jp,desc_jp,name_en,desc_en\n1,ナオルビーンズ,ＨＰを５０回復する,Healing Beans,Restores 50 HP\n2,豆菓子,,Bean Candy,\n",
        )],
        &[(
            "ndata/en.csv",
            "ナオルビーンズ,Healing Beans\nＨＰを５０回復する,Restores 50 HP\n豆菓子,Bean Candy\n",
        )],
        &[(
            "lang/english.txt",
            "ナオルビーンズ=Healing Beans\nＨＰを５０回復する=Restores 50 HP\n豆菓子=Bean Candy\n",
        )],
    ];
    for files in ways {
        let way = files[0].0;
        let (tmp, p, sources) = game(files)?;
        for (text, other) in [
            ("ナオルビーンズ", "Healing Beans"),
            ("ＨＰを５０回復する", "Restores 50 HP"),
            ("豆菓子", "Bean Candy"),
        ] {
            assert_eq!(cell(&p, text, "en"), sure(other), "{way}: {text}");
        }
        assert_eq!(cell(&p, "冒険", "en"), None, "{way}");
        assert_eq!(sources.keys().collect::<Vec<_>>(), ["en"], "{way}");
        let from = files.last().unwrap().0;
        assert!(sources["en"].contains(from), "{way}: {sources:?}");
        // The languages are offered before the source language is chosen.
        let seen = language::inspect(&tmp.path().canonicalize()?, "rpgmaker_mz")?;
        assert_eq!(seen["localeCounts"]["en"], 3, "{way}: {seen}");
        written(files)?;
    }
    Ok(())
}
const FOLDER: [(&str, &str); 2] = [
    ("data_en/System.json", r#"{"gameTitle":"Quest"}"#),
    ("data_en/Items.json", ITEMS),
];
/// A game whose folder for English has the Japanese names, with these files.
/// The translation goes to every place that had the English text.
fn written(files: &[(&str, &str)]) -> Result<()> {
    let way = files[0].0;
    let (tmp, mut p, _) = game(&[&FOLDER[..], files].concat())?;
    let new = [
        ("ナオルビーンズ", "Đậu \"chữa\", lành; 'tốt'"),
        ("ＨＰを５０回復する", "Hồi máu"),
        ("豆菓子", "Kẹo đậu"),
    ];
    for (text, vi) in new {
        let e = p.entries.iter_mut().find(|e| e.text == text).unwrap();
        e.translation = vi.into();
    }
    let root = tmp.path().canonicalize()?;
    let all = parallel::filled(&p, "en")?;
    assert!(!all.is_empty(), "{way}");
    for (file, table) in &all {
        let raw = fs::read(root.join(file))?;
        let bytes = match &table.copy {
            Some(name) => {
                let rows = p.entries.iter().filter(|e| !e.translation.is_empty());
                let rows = rows.map(|e| (e.id.clone(), e.translation.clone()));
                let source = fs::read(root.join(name))?;
                parallel::place(&p.engine, name, &source, &raw, &rows.collect())?.bytes
            }
            None => parallel::write(file, &raw, &table.cells)?,
        };
        assert_ne!(raw, bytes, "{way}");
        // Nothing but the English text is gone.
        let (old, now) = (String::from_utf8(raw)?, String::from_utf8(bytes.clone())?);
        for word in ["Healing Beans", "Restores 50 HP", "Bean Candy"] {
            assert!(!now.contains(word), "{way}: {now}");
        }
        for (text, _) in new {
            assert_eq!(old.matches(text).count(), now.matches(text).count());
        }
        assert_eq!(old.lines().count(), now.lines().count());
        fs::write(root.join(file), bytes)?;
    }
    let mut again = extract(&root, "rpgmaker_mz", "ja", "vi")?;
    parallel::attach(&root, &mut again.entries, "ja");
    for (text, vi) in new {
        assert_eq!(cell(&again, text, "en"), sure(vi), "{way}: {text}");
    }
    Ok(())
}

/// As in a game whose folder for English still has the Japanese names.
#[test]
fn a_table_fills_what_the_language_folder_left_in_japanese() -> Result<()> {
    let folder = ITEMS.replace("豆菓子", "Bean Candy");
    let (_tmp, p, sources) = game(&[
        ("data_en/System.json", r#"{"gameTitle":"Quest"}"#),
        ("data_en/Items.json", &folder),
        (
            "ndata/names.csv",
            "ja,en,ko\nナオルビーンズ,Healing Beans,콩\n豆菓子,Sweets,콩과자\n冒険,Trip,모험\n",
        ),
    ])?;
    assert_eq!(cell(&p, "ナオルビーンズ", "en"), sure("Healing Beans"));
    // The folder is what the game reads, so its text stays.
    assert_eq!(cell(&p, "豆菓子", "en"), sure("Bean Candy"));
    assert_eq!(cell(&p, "冒険", "en"), sure("Quest"));
    assert_eq!(
        cell(&p, "ＨＰを５０回復する", "en"),
        sure("ＨＰを５０回復する")
    );
    assert_eq!(cell(&p, "ナオルビーンズ", "ko"), sure("콩"));
    assert_eq!(json!(sources)["en"], json!(["ndata/names.csv"]));
    Ok(())
}

#[test]
fn messages_in_a_table_are_put_beside_their_lines() -> Result<()> {
    let say = |t: &str| json!({"code":401,"indent":0,"parameters":[t]});
    let head = json!({"code":101,"indent":0,"parameters":["",0,0,2,"ヒカリ"]});
    let map = json!({"displayName":"","events":[null,{"id":1,"pages":[{"conditions":{},"list":[
        head, say("おはよう。"), say("いい天気だね。"),
        head, say("これは"), say("とても長い"), say("話だ。"),
    ]}]}]});
    let table = "Original,en\n\"おはよう。\nいい天気だね。\",\"Good morning.\nNice weather.\"\n\"これは\nとても長い\n話だ。\",\"This is a very\nlong story.\"\nヒカリ,Hikari\n";
    let (_tmp, p, _) = game(&[("data/Map001.json", &map.to_string()), ("t.csv", table)])?;
    assert_eq!(cell(&p, "ヒカリ", "en"), sure("Hikari"));
    assert_eq!(cell(&p, "おはよう。", "en"), sure("Good morning."));
    assert_eq!(cell(&p, "いい天気だね。", "en"), sure("Nice weather."));
    let loose = |t: &str| Some(("parallel_loose", t.to_owned()));
    assert_eq!(cell(&p, "これは", "en"), loose("This is a very"));
    assert_eq!(cell(&p, "とても長い", "en"), loose("long story."));
    assert_eq!(cell(&p, "話だ。", "en"), loose(""));
    Ok(())
}

#[test]
fn what_only_looks_like_a_language_adds_nothing() -> Result<()> {
    let none = |files: &[(&str, &str)]| -> Result<()> {
        let (_tmp, p, sources) = game(files)?;
        assert_eq!(json!(sources), json!({}), "{files:?}");
        let extra = |k: &str| p.entries.iter().any(|e| e.extra.contains_key(k));
        assert!(!extra("parallel") && !extra("parallel_loose") && !extra("parallel_warning"));
        Ok(())
    };
    // An ID is not Indonesian and a picture is not a name.
    none(&[(
        "data/Shop.json",
        r#"[{"id":"bean","text":"ナオルビーンズ"},{"id":"candy","text":"豆菓子"}]"#,
    )])?;
    none(&[(
        "data/en.json",
        r#"{"ナオルビーンズ":"beans.png","豆菓子":"candy.png"}"#,
    )])?;
    // Still Japanese.
    none(&[(
        "data/lang_en.json",
        r#"{"ナオルビーンズ":"ナオルビーンズ","豆菓子":"豆のお菓子"}"#,
    )])?;
    // Two answers for one text, and one text alone.
    none(&[
        (
            "a/en.json",
            r#"{"ナオルビーンズ":"Beans","豆菓子":"Candy"}"#,
        ),
        ("b/en.json", r#"{"ナオルビーンズ":"Peas","豆菓子":"Sweet"}"#),
    ])?;
    none(&[("data/lang_en.json", r#"{"豆菓子":"Candy"}"#)])?;
    // What players write, a plugin that is off, broken files.
    none(&[
        (
            "save/en.json",
            r#"{"ナオルビーンズ":"Beans","豆菓子":"Candy"}"#,
        ),
        (
            "js/plugins.js",
            r#"var $plugins=[{"name":"L","status":false,"parameters":{"ja":"豆菓子","en":"Candy","a":"{\"ja\":\"ナオルビーンズ\",\"en\":\"Beans\"}"}}];"#,
        ),
        ("data/lang_en.json", "{\"豆菓子\":"),
        ("data/bad_en.csv", "\"\"\"\u{0},\n,,"),
    ])?;
    Ok(())
}

/// Plugin tables in a game that is written in English.
#[test]
fn words_in_the_text_are_no_language() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let items = json!([null,{"id":1,"name":"Go to it","description":"Name EN","note":""},{"id":2,"name":"De Luxe","description":"","note":""}]);
    write(&root, "js/rmmz_core.js", "");
    write(&root, "data/System.json", r#"{"gameTitle":"Trip"}"#);
    write(&root, "data/Items.json", items.to_string());
    let table: Value =
        json!({"Go to it":{"fr":"Vas-y"},"Name EN":{"fr":"Nom"},"De Luxe":{"fr":"Luxe"}});
    write(&root, "data/names.json", table.to_string());
    let mut p = extract(&root, "rpgmaker_mz", "en", "vi")?;
    let sources = parallel::attach(&root, &mut p.entries, "en").files;
    assert_eq!(json!(sources), json!({"fr":["data/names.json"]}));
    for (text, other) in [
        ("Go to it", "Vas-y"),
        ("Name EN", "Nom"),
        ("De Luxe", "Luxe"),
    ] {
        assert_eq!(cell(&p, text, "fr"), sure(other));
    }
    Ok(())
}

/// The bytes around a text stay, whatever the file is like.
#[test]
fn a_table_keeps_its_own_form() -> Result<()> {
    let set = |file: &str, raw: &[u8], cells: &[(&str, &str)]| {
        let cells = cells.iter().map(|(a, b)| (a.to_string(), b.to_string()));
        parallel::write(file, raw, &cells.collect())
    };
    let csv = "\u{feff}ja;en;ko\r\n\r\n豆; Bean ;콩\r\n\"a;\"\"b\"\"\";\"x\ny\";";
    let out = set(
        "t.csv",
        csv.as_bytes(),
        &[("1,1", "Đậu; \"to\""), ("2,1", "một\nhai")],
    )?;
    assert_eq!(
        String::from_utf8(out)?,
        "\u{feff}ja;en;ko\r\n\r\n豆;\" Đậu; \"\"to\"\" \";콩\r\n\"a;\"\"b\"\"\";\"một\nhai\";"
    );
    for (mark, units) in [
        ([0xff, 0xfe], u16::to_le_bytes as fn(u16) -> [u8; 2]),
        ([0xfe, 0xff], u16::to_be_bytes),
    ] {
        let wide = |s: &str| {
            let letters: Vec<u8> = s.encode_utf16().flat_map(units).collect();
            [&mark[..], &letters].concat()
        };
        let out = set(
            "en.txt",
            &wide("a=Bean\r\nb\tPea \r\n"),
            &[("1", "Đỗ\nxanh")],
        )?;
        assert_eq!(out, wide("a=Bean\r\nb\tĐỗ xanh \r\n"));
    }
    let nested = "{ \"b\" : \"{\\\"en\\\": \\\"\\\\\\\"Bean\\\\\\\"\\\"}\", \"n\": 1.50 }\n";
    let deep = "/b\u{1f}/en\u{1f}";
    let out = String::from_utf8(set("a.json", nested.as_bytes(), &[(deep, "Đậu \"x\"")])?)?;
    assert!(out.starts_with("{ \"b\" : \"{") && out.ends_with("\", \"n\": 1.50 }\n"));
    let doc: Value = serde_json::from_str(&out)?;
    let doc: Value = serde_json::from_str(doc["b"].as_str().unwrap())?;
    let text: String = serde_json::from_str(doc["en"].as_str().unwrap())?;
    assert_eq!(text, "Đậu \"x\"");
    // Nothing is written where the text is not.
    let (sjis, _, _) = encoding_rs::SHIFT_JIS.encode("豆,Bean");
    assert!(set("t.csv", &sjis, &[("0,1", "Đậu")]).is_err());
    assert!(set("t.csv", b"a,b", &[("4,1", "x")]).is_err());
    assert!(set("t.json", b"{\"a\":1}", &[("/a", "x")]).is_err());
    assert!(set("en.txt", b"a=b", &[("7", "x")]).is_err());
    let settings = b"var $plugins =\n[{\"name\":\"L\",\"parameters\":{\"en\":\"Bean\"}}];";
    assert!(set("js/plugins.js", settings, &[("/0/name", "x")]).is_err());
    let out = set("js/plugins.js", settings, &[("/0/parameters/en", "Đậu")])?;
    assert_eq!(
        String::from_utf8(out)?,
        String::from_utf8(settings.to_vec())?.replace("Bean", "Đậu")
    );
    Ok(())
}

/// Which text goes where, when a place is not simply a name.
#[test]
fn messages_and_doubtful_places() -> Result<()> {
    let say = |t: &str| json!({"code":401,"indent":0,"parameters":[t]});
    let head = json!({"code":101,"indent":0,"parameters":["",0,0,2,""]});
    let map = json!({"displayName":"","events":[null,{"id":1,"pages":[{"conditions":{},"list":[
        head, say("おはよう。"), say("いい天気だね。"), head, say("これは"), say("話だ。"),
    ]}]}]});
    let table = "Original,en\n\"おはよう。\nいい天気だね。\",\"Good morning.\nNice weather.\"\n\"これは\n話だ。\",A story.\n豆菓子,bean_candy\nナオルビーンズ,ナオルビーンズ\n";
    let note = ITEMS.replacen(r#""note":"""#, r#""note":"<en:5><desc en: Restores>""#, 1);
    let (_tmp, mut p, _) = game(
        &[
            &FOLDER[..],
            &[
                ("data/Map001.json", &map.to_string()),
                ("t.csv", table),
                ("data/Items.json", &note),
            ],
        ]
        .concat(),
    )?;
    for e in &mut p.entries {
        e.translation = match e.text.as_str() {
            "おはよう。" => "Chào buổi sáng.",
            "いい天気だね。" => "Trời đẹp nhỉ.",
            "これは" => "Đây là",
            "ナオルビーンズ" => "Đậu",
            "豆菓子" => "Kẹo",
            "ＨＰを５０回復する" => "Hồi 50 HP",
            _ => "",
        }
        .into();
    }
    let all = parallel::filled(&p, "en")?;
    // The second message is not translated in full, "bean_candy" is no name.
    assert_eq!(
        json!(all["t.csv"].cells),
        json!({"1,1":"Chào buổi sáng.\nTrời đẹp nhỉ.","4,1":"Đậu"})
    );
    // `<en:5>` can be anything.
    assert_eq!(
        json!(all["data/Items.json"].cells),
        json!({"/1/note\u{1f}<1":"Hồi 50 HP"})
    );
    assert!(parallel::filled(&p, "ko")?.is_empty());

    // One text is enough where it is translated, not where it may be a chance.
    for (line, count) in [("豆菓子,Sweets", 1), ("豆菓子,豆菓子", 0)] {
        let table = format!("ja,en\n{line}\n");
        let (_tmp, p, _) = game(&[&FOLDER[..], &[("t.csv", &table)]].concat())?;
        let writes = &p.extra["language_writes"];
        let found = writes["en"].as_object().map_or(0, |files| files.len());
        assert_eq!(found, count, "{line}");
    }
    Ok(())
}
