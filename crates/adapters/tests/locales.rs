//! Language versions of one MV/MZ game, with the changes that translators make.
use localize_adapters::{extract, parallel, Result};
use serde_json::{json, Value};
use std::{fs, path::Path};

fn head(who: &str) -> Value {
    json!({"code":101,"indent":0,"parameters":["Actor1",0,0,2,who]})
}
fn line(text: &str) -> Value {
    json!({"code":401,"indent":0,"parameters":[text]})
}
fn choice(texts: [&str; 2]) -> Vec<Value> {
    let mut out = vec![json!({"code":102,"indent":0,"parameters":[texts,1,0,2,0]})];
    for (i, t) in texts.iter().enumerate() {
        out.push(json!({"code":402,"indent":0,"parameters":[i,t]}));
        out.push(json!({"code":121,"indent":1,"parameters":[i + 1,i + 1,0]}));
        out.push(json!({"code":0,"indent":1,"parameters":[]}));
    }
    out.push(json!({"code":404,"indent":0,"parameters":[]}));
    out
}
fn save(root: &Path, folder: &str, title: &str, commands: Vec<Value>, items: Value) -> Result<()> {
    let dir = root.join(folder);
    fs::create_dir_all(&dir)?;
    let map = json!({"displayName":title,"events":[null,
        {"id":1,"name":"EV001","note":"","pages":[{"conditions":{},"list":commands}]}]});
    for (name, data) in [
        ("System.json", json!({"gameTitle":title})),
        ("Map001.json", map),
        ("Items.json", items),
    ] {
        fs::write(dir.join(name), data.to_string())?;
    }
    Ok(())
}
#[test]
fn language_columns_follow_messages_that_a_translation_reshaped() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    fs::create_dir_all(root.join("js"))?;
    fs::write(root.join("js/rmmz_core.js"), "")?;
    let mut ja = vec![
        head("村長"),
        line("よく来たな。"),
        line("薬は５０Ｇだ。"),
        json!({"code":230,"indent":0,"parameters":[30]}),
        head("アキラ"),
        line("ありがとう、"),
        line("村長さん。"),
        json!({"code":250,"indent":0,"parameters":[{"name":"Bell"}]}),
        head("アキラ"),
        line("行こう。"),
    ];
    ja.extend(choice(["はい", "いいえ"]));
    ja.extend([head("村長"), line("\\C[2]気をつけて\\C[0]、\\N[1]。")]);
    // Renamed speakers, a line more, a line less, an added command.
    let mut en = vec![
        head("Village Chief"),
        line("Welcome to our"),
        line("little village."),
        line("Medicine is 50 G."),
        json!({"code":230,"indent":0,"parameters":[30]}),
        head("Akira"),
        line("Thank you, Chief."),
        json!({"code":250,"indent":0,"parameters":[{"name":"Bell"}]}),
        json!({"code":230,"indent":0,"parameters":[5]}),
        head("Akira"),
        line("Let's go."),
    ];
    en.extend(choice(["Yes", "No"]));
    en.extend([head("Village Chief"), line("Take care, \\N[1].")]);
    let items = |name: &str, about: &str| json!([null,{"id":1,"name":name,"description":about,"note":""},{"id":2,"name":"HP","description":"","note":""}]);
    let source = items("ナオルビーンズ", "ＨＰを５０回復する");
    save(&root, "data", "冒険", ja, source.clone())?;
    save(&root, "data_en", "Adventure", en, source)?;

    let mut p = extract(&root, "rpgmaker_mz", "ja", "vi")?;
    parallel::attach(&root, &mut p.entries, "ja");
    let cell = |text: &str| -> Vec<(&str, &str)> {
        let rows = p.entries.iter().filter(|e| e.text == text);
        rows.flat_map(|e| {
            ["parallel", "parallel_loose", "parallel_warning"]
                .into_iter()
                .filter_map(|k| Some((&k[8..], e.extra.get(k)?.get("en")?.as_str()?)))
        })
        .collect()
    };
    assert_eq!(cell("冒険"), [("", "Adventure"); 2]);
    assert_eq!(cell("村長"), [("", "Village Chief"); 2]);
    assert_eq!(cell("アキラ"), [("", "Akira"); 2]);
    assert_eq!(cell("よく来たな。"), [("_loose", "Welcome to our")]);
    assert_eq!(
        cell("薬は５０Ｇだ。"),
        [("_loose", "little village.\nMedicine is 50 G.")]
    );
    assert_eq!(cell("ありがとう、"), [("_loose", "Thank you, Chief.")]);
    assert_eq!(cell("村長さん。"), [("_loose", "")]);
    assert_eq!(cell("行こう。"), [("", "Let's go.")]);
    assert_eq!(cell("はい"), [("", "Yes")]);
    assert_eq!(cell("いいえ"), [("", "No")]);
    assert_eq!(
        cell("\\C[2]気をつけて\\C[0]、\\N[1]。"),
        [("", "Take care, \\N[1].")]
    );
    let seen = localize_adapters::language::inspect(&root, "rpgmaker_mz")?;
    let all = p.entries.iter().filter(|e| !e.skip).count();
    // The two item texts are still Japanese in the English folder.
    assert_eq!(seen["localeCounts"]["en"], all - 2);
    Ok(())
}
#[test]
fn messages_added_or_dropped_do_not_shift_the_rest() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    fs::create_dir_all(root.join("js"))?;
    fs::write(root.join("js/rmmz_core.js"), "")?;
    let talk =
        |texts: &[&str]| -> Vec<Value> { texts.iter().flat_map(|t| [head(""), line(t)]).collect() };
    let ja = [
        "長い長い旅がやっと終わり、皆は村へ帰ることにした。",
        "うん。",
        "それでも空はどこまでも青く、風はとても静かだった。",
        "行こう。",
    ];
    let en = [
        "The long, long journey was over at last, so everyone went back to the village.",
        "Yeah.",
        "Even so the sky was as blue as ever and the wind was very quiet that day.",
        "Let's go.",
        "And they never looked back, not even once, until the sun had set behind the hills.",
    ];
    save(&root, "data", "町", talk(&ja), json!([null]))?;
    save(&root, "data_en", "Town", talk(&en), json!([null]))?;
    let mut p = extract(&root, "rpgmaker_mz", "ja", "vi")?;
    parallel::attach(&root, &mut p.entries, "ja");
    for (source, text) in ja.iter().zip(en) {
        let e = p.entries.iter().find(|e| e.text == *source).unwrap();
        // Paired by length, so it is never presented as certain.
        assert_eq!(e.extra["parallel_loose"], json!({"en":text}));
        assert!(!e.extra.contains_key("parallel"));
    }
    Ok(())
}
/// The folders of a game that names Chinese after its scripts, beside others.
#[test]
fn folders_named_after_a_country_or_script_are_languages() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    fs::create_dir_all(root.join("js"))?;
    fs::write(root.join("js/rmmz_core.js"), "")?;
    for (folder, title) in [
        ("data", "村"),
        ("data_cn", "村庄"),
        ("data_en", "Village"),
        ("data_ko", "마을"),
        ("data_tc", "村莊"),
        // Not a language: its role is unknown.
        ("ndata", "?"),
    ] {
        save(&root, folder, title, vec![], json!([null]))?;
    }
    for empty in ["fonts", "icon", "img", "save"] {
        fs::create_dir_all(root.join(empty))?;
    }
    let found: Vec<_> = parallel::folders(&root).into_keys().collect();
    assert_eq!(found, ["en", "ko", "zh-CN", "zh-TW"]);
    let mut p = extract(&root, "rpgmaker_mz", "ja", "vi")?;
    parallel::attach(&root, &mut p.entries, "ja");
    assert_eq!(
        p.entries[0].extra["parallel"],
        json!({"en":"Village","ko":"마을","zh-CN":"村庄","zh-TW":"村莊"})
    );
    for (name, code) in [
        ("data-JP", "ja"),
        ("dataKR", "ko"),
        ("cht_data", "zh-TW"),
        ("data_English", "en"),
        ("data_pt-BR", "pt-BR"),
    ] {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().canonicalize()?;
        save(&root, name, "x", vec![], json!([null]))?;
        let found: Vec<_> = parallel::folders(&root).into_keys().collect();
        assert_eq!(found, [code], "{name}");
    }
    Ok(())
}
/// Write Vietnamese for the lines that `of` picks into the English file.
fn put(
    root: &Path,
    file: &str,
    of: impl Fn(&str) -> Option<String>,
) -> Result<(Value, String, Vec<String>)> {
    let p = extract(root, "rpgmaker_mz", "ja", "vi")?;
    let rows = p
        .entries
        .iter()
        .filter(|e| e.file == format!("data/{file}"));
    let edits = rows
        .filter_map(|e| Some((e.id.clone(), of(&e.text)?)))
        .collect();
    let source = fs::read(root.join("data").join(file))?;
    let other = fs::read(root.join("data_en").join(file))?;
    let name = format!("data/{file}");
    let done = parallel::place("rpgmaker_mz", &name, &source, &other, &edits)?;
    let text = String::from_utf8(done.bytes)?;
    let data = serde_json::from_str(text.trim_start_matches('\u{feff}'))?;
    Ok((data, text, done.missing))
}
fn list(map: &Value) -> &Vec<Value> {
    map["events"][1]["pages"][0]["list"].as_array().unwrap()
}
fn talk(map: &Value) -> Vec<&str> {
    let shown = list(map).iter().filter_map(|c| match c["code"].as_u64() {
        Some(101) => c["parameters"][4].as_str(),
        Some(401) => c["parameters"][0].as_str(),
        _ => None,
    });
    shown.collect()
}
#[test]
fn a_translation_takes_the_place_of_a_shipped_language() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    fs::create_dir_all(root.join("js"))?;
    fs::write(root.join("js/rmmz_core.js"), "")?;
    let mut ja = vec![
        head("村長"),
        line("よく来たな。"),
        line("薬は安いぞ。"),
        json!({"code":230,"indent":0,"parameters":[30]}),
        head("アキラ"),
        line("ありがとう。"),
        head("村長"),
        line("気をつけて。"),
        json!({"code":250,"indent":0,"parameters":[{"name":"Bell"}]}),
        head("アキラ"),
        line("行こう。"),
    ];
    ja.extend(choice(["はい", "いいえ"]));
    let script = |s: &str| json!({"code":355,"indent":0,"parameters":[s]});
    ja.push(script("$gameMessage.add(\"おわり\");"));
    let mut en = vec![
        head("Village Chief"),
        line("Welcome to our"),
        line("little village."),
        line("Medicine is cheap."),
        json!({"code":230,"indent":0,"parameters":[30]}),
        head("Akira"),
        line("Thank you, Chief."),
        json!({"code":250,"indent":0,"parameters":[{"name":"Bell"}]}),
        json!({"code":231,"indent":0,"parameters":[1,"Title_en",0]}),
        head("Akira"),
        line("Let's go."),
    ];
    en.extend(choice(["Yes", "No"]));
    en.push(script("  $gameMessage.add(\"The End\") ;"));
    let items = |name: &str| json!([null,{"id":1,"name":name,"description":"豆","note":""}]);
    save(&root, "data", "町", ja, items("ナオルビーンズ"))?;
    save(
        &root,
        "data_en",
        "Town",
        en.clone(),
        items("ナオルビーンズ"),
    )?;
    let path = root.join("data_en/Map001.json");
    let raw = fs::read_to_string(&path)?.replace("\"note\":\"\"", "\"note\" : \"\"\r\n");
    fs::write(&path, format!("\u{feff}{raw}"))?;

    let words = [
        ("町", "Thị trấn"),
        ("村長", "Trưởng làng"),
        ("よく来たな。", "Đến rồi à."),
        ("薬は安いぞ。", "Thuốc rẻ lắm."),
        ("アキラ", "Akira-vi"),
        ("ありがとう。", "Cảm ơn."),
        ("気をつけて。", "Cẩn thận nhé."),
        ("行こう。", "Đi thôi."),
        ("はい", "Có"),
        ("いいえ", "Không"),
        ("おわり", "Hết \"rồi\""),
        ("ナオルビーンズ", "Đậu hồi máu"),
    ];
    let known = |s: &str| {
        let hit = words.iter().find(|w| w.0 == s);
        hit.map(|w| w.1.to_owned())
    };
    let (map, text, missing) = put(&root, "Map001.json", known)?;
    assert!(missing.is_empty(), "{missing:?}");
    assert_eq!(map["displayName"], "Thị trấn");
    assert_eq!(
        talk(&map),
        [
            "Trưởng làng",
            "Đến rồi à.",
            "Thuốc rẻ lắm.",
            "Akira-vi",
            "Cảm ơn.",
            // English says both in one message. All of the translation shows.
            "Trưởng làng",
            "Cẩn thận nhé.",
            "Akira-vi",
            "Đi thôi."
        ]
    );
    // The logic, the pictures and the layout of the English file stay.
    let logic = |all: &[Value]| -> Vec<Value> {
        let kept = |c: &&Value| !matches!(c["code"].as_u64(), Some(101 | 401 | 102 | 402 | 355));
        all.iter().filter(kept).cloned().collect()
    };
    assert_eq!(logic(list(&map)), logic(&en));
    assert!(text.starts_with('\u{feff}') && text.contains("\"note\" : \"\"\r\n"));
    let all = list(&map);
    let find = |code: u64| all.iter().filter(move |c| c["code"] == code);
    assert_eq!(
        find(102).next().unwrap()["parameters"][0],
        json!(["Có", "Không"])
    );
    let branches: Vec<_> = find(402).map(|c| c["parameters"][1].clone()).collect();
    assert_eq!(branches, ["Có", "Không"]);
    assert_eq!(
        find(355).next().unwrap()["parameters"][0],
        "  $gameMessage.add(\"Hết \\\"rồi\\\"\") ;"
    );
    let (items, _, missing) = put(&root, "Items.json", known)?;
    assert!(missing.is_empty());
    assert_eq!(items[1]["name"], "Đậu hồi máu");
    assert_eq!(items[1]["description"], "豆");

    // Lines without a translation keep the shipped English.
    let some = |s: &str| known(s).filter(|_| matches!(s, "行こう。" | "はい" | "気をつけて。"));
    let (map, _, missing) = put(&root, "Map001.json", some)?;
    assert!(missing.is_empty(), "{missing:?}");
    let shown = talk(&map);
    assert_eq!(
        shown[..4],
        [
            "Village Chief",
            "Welcome to our",
            "little village.",
            "Medicine is cheap."
        ]
    );
    assert_eq!(shown[shown.len() - 2..], ["Akira", "Đi thôi."]);
    let (same, raw, _) = put(&root, "Map001.json", |_| None)?;
    assert_eq!(list(&same), &en);
    assert_eq!(raw.as_bytes(), fs::read(&path)?);
    Ok(())
}
