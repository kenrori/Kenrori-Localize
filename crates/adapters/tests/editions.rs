//! Translating from a language that the game ships with, not from its main script.
use localize_adapters::{
    parallel,
    text::{self, Edition},
    Result,
};
use serde_json::json;
use std::{
    fs,
    path::{Path, PathBuf},
};

fn write(root: &Path, files: &[(&str, &str)]) {
    for (name, body) in files {
        let path = root.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, body).unwrap();
    }
}
fn edition(lang: &str, main: &str) -> Edition {
    Edition {
        lang: lang.into(),
        main: main.into(),
    }
}
fn novel() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    (dir, root)
}

#[test]
fn a_renpy_story_from_its_french_version() -> Result<()> {
    for version in ["source", "8.1", "8.6"] {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/renpy")
            .join(version)
            .canonicalize()?;
        let main = text::extract(&root, "renpy", "en", "vi")?;
        let from = edition("fr", "en");
        let mut p = text::extract_edition(&root, "renpy", "fr", "vi", Some(&from))?;
        assert_eq!(Edition::of(&p), Some(from));
        assert_ne!(p.extra["build_id"], main.extra["build_id"]);
        // Places and scenes stay those of the main script.
        let ids = |p: &localize_core::Project| -> Vec<_> {
            p.entries
                .iter()
                .map(|e| (e.id.clone(), e.extra["scene"].clone()))
                .collect()
        };
        if version != "source" {
            assert_eq!(ids(&p), ids(&main), "{version}");
        }
        let find = |p: &localize_core::Project, text: &str| {
            p.entries.iter().find(|e| e.text == text).cloned()
        };
        parallel::novel(&root, &mut p);
        let rain = find(&p, "La pluie tombe sur [place].").expect(version);
        assert_eq!(rain.extra["original"], "Rain falls on [place].");
        assert_eq!(
            rain.extra["parallel"],
            json!({"en":"Rain falls on [place]."})
        );
        assert_eq!(rain.extra["parallel_warning"], json!({"ja":"雨が降る。"}));
        let quiet = find(&p, "Ne rien dire.").expect(version);
        assert_eq!(
            (&*quiet.kind, &quiet.extra["parallel"]),
            ("choice", &json!({"en":"Say nothing.","ja":"黙っている。"}))
        );
        // A line without a French version shows as it does in the game.
        let show = find(&p, "Show the map.").expect(version);
        assert_eq!(show.extra["unshipped"], true);
        assert_eq!(show.extra["parallel"]["en"], "Show the map.");
        assert!(!show.extra.contains_key("original"));
        assert!(find(&p, "Say nothing.").is_none());
        assert!(
            text::extract_edition(&root, "renpy", "de", "vi", Some(&edition("de", "en"))).is_err()
        );
    }
    Ok(())
}

/// Names of blocks as Ren'Py gives them, checked against its own translations.
#[test]
fn renpy_blocks_are_found_by_name() -> Result<()> {
    let (_dir, root) = novel();
    write(
        &root,
        &[
            (
                "game/script.rpy",
                concat!(
                    "label start:\n",
                    "    e happy \"やあ、[name]。\"\n",
                    "    \"雨だ。\"\n",
                    "    \"雨だ。\"\n",
                    "    voice \"a.ogg\"\n",
                    "    e \"100%% 本当？\" with dissolve\n",
                    "    menu:\n",
                    "        \"どうする？\"\n",
                    "        \"行く\":\n",
                    "            e \"はい。\"\n",
                    "        \"帰る\" if name:\n",
                    "            return\n",
                    "screen info():\n",
                    "    hbox style_prefix \"info\"\n",
                    "    frame:\n",
                    "        size_group \"info\"\n",
                    "        text \"天気\"\n",
                ),
            ),
            (
                "game/tl/english/script.rpy",
                concat!(
                    "translate english start_e4a2e5a5:\n\n",
                    "    # e happy \"やあ、[name]。\"\n",
                    "    e happy \"Hi, [name].\"\n",
                    "    e \"How are you?\"\n\n",
                    "# game/script.rpy:3\n",
                    "translate english start_changed:\n\n",
                    "    # \"雨だ。\"\n",
                    "    \"Rain.\"\n\n",
                    "translate english strings:\n\n",
                    "    old \"どうする？\"\n",
                    "    new \"What now?\"\n\n",
                    "    old \"行く\"\n",
                    "    new \"Go\"\n",
                ),
            ),
        ],
    );
    let p = text::extract(&root, "renpy", "ja", "vi")?;
    let texts: Vec<_> = p.entries.iter().map(|e| (&*e.kind, &*e.text)).collect();
    assert_eq!(
        texts,
        [
            ("dialogue", "やあ、[name]。"),
            ("dialogue", "雨だ。"),
            ("dialogue", "雨だ。"),
            ("dialogue", "100%% 本当？"),
            ("dialogue", "どうする？"),
            ("choice", "行く"),
            ("dialogue", "はい。"),
            ("choice", "帰る"),
            ("ui", "天気"),
        ]
    );
    let name = p.entries[0].extra["renpy_id"][0]
        .as_str()
        .unwrap()
        .to_owned();
    let tl = root.join("game/tl/english/script.rpy");
    let raw = fs::read_to_string(&tl)?.replace("start_e4a2e5a5", &name);
    fs::write(&tl, raw)?;
    let from = edition("en", "ja");
    let p = text::extract_edition(&root, "renpy", "en", "vi", Some(&from))?;
    let rows: Vec<_> = p.entries.iter().map(|e| (&*e.id, &*e.text)).collect();
    assert_eq!(
        rows[..4],
        [
            ("game/script.rpy:2", "Hi, [name]."),
            ("game/script.rpy:2:+1", "How are you?"),
            ("game/script.rpy:3", "Rain."),
            ("game/script.rpy:4", "雨だ。"),
        ]
    );
    let shown: Vec<_> = rows[5..].iter().map(|r| r.1).collect();
    assert_eq!(shown, ["What now?", "Go", "はい。", "帰る", "天気"]);
    // Another edition of the same file is another build.
    let build = p.extra["build_id"].clone();
    fs::write(&tl, fs::read_to_string(&tl)?.replace("Rain.", "It rains."))?;
    let p = text::extract_edition(&root, "renpy", "en", "vi", Some(&from))?;
    assert_ne!(p.extra["build_id"], build);
    Ok(())
}

const MAIN: &str = "*start|始まり\n#アキラ\nこんにちは。[l]元気？[p]\n#\n[glink text=\"はい\" target=*yes]\n[glink text=\"いいえ\" target=*no]\n_　雨だ\\[笑\\]。[p]\n#ユキ\nうん。\n";

#[test]
fn a_tyrano_story_from_a_language_file() -> Result<()> {
    let (_dir, root) = novel();
    let table = json!({"scenes":{"first.ks":{
        "scenario":{"こんにちは。":"Hello.","元気？":"How are you?","　雨だ[笑]。":"Rain [lol]."},
        "tag":{"glink":{"text":{"はい":"Yes"}}}
    }},"charas":{"アキラ":"Akira"}});
    write(
        &root,
        &[
            ("data/scenario/first.ks", MAIN),
            (
                "data/scenario/config.ks",
                "[button graphic=\"&tf.a[1]\" exp='tf.b = [2]']\n[image storage=&tf.a[tf.b]]\n",
            ),
            ("data/others/lang/en.json", &table.to_string()),
            ("data/others/lang/notes.json", "{}"),
        ],
    );
    let mut p = text::extract(&root, "tyrano", "ja", "vi")?;
    parallel::novel(&root, &mut p);
    let en = |i: usize| p.entries[i].extra["parallel"]["en"].as_str();
    assert_eq!(en(0), Some("Hello.[l]How are you?[p]"));
    assert_eq!(en(1), Some("Yes"));
    assert!(!p.entries[2].extra.contains_key("parallel"));
    assert_eq!(en(3), Some("_Rain \\[lol\\].[p]"));

    let from = edition("en", "ja");
    let mut p = text::extract_edition(&root, "tyrano", "en", "vi", Some(&from))?;
    parallel::novel(&root, &mut p);
    let texts: Vec<_> = p.entries.iter().map(|e| &*e.text).collect();
    assert_eq!(
        texts,
        [
            "Hello.[l]How are you?[p]",
            "Yes",
            "いいえ",
            "_Rain \\[lol\\].[p]",
            "うん。"
        ]
    );
    assert_eq!(
        p.entries[0].extra["parallel"],
        json!({"ja":"こんにちは。[l]元気？[p]"})
    );
    assert_eq!(p.entries[2].extra["unshipped"], true);
    assert!(p.extra["source_hashes"]
        .get("data/others/lang/en.json")
        .is_some());
    Ok(())
}

#[test]
fn a_tyrano_story_from_a_folder() -> Result<()> {
    let (_dir, root) = novel();
    let english = MAIN
        .replace("始まり", "Beginning")
        .replace("アキラ", "Akira")
        .replace("ユキ", "Yuki")
        .replace("こんにちは。", "Hello.")
        .replace("元気？", "How are you?")
        .replace("はい", "Yes")
        .replace("いいえ", "No")
        .replace("うん。", "Yeah.");
    write(
        &root,
        &[
            ("www/data/scenario/first.ks", MAIN),
            ("www/data_en/scenario/first.ks", &english),
            (
                "www/data_kr/scenario/first.ks",
                &MAIN.replace("うん。", "응."),
            ),
        ],
    );
    let mut p = text::extract(&root, "tyrano", "ja", "vi")?;
    parallel::novel(&root, &mut p);
    // Names of speakers are translated too.
    let last = p.entries.last().unwrap();
    assert_eq!(last.extra["parallel"], json!({"en":"Yeah.","ko":"응."}));

    let from = edition("en", "ja");
    let mut p = text::extract_edition(&root, "tyrano", "en", "vi", Some(&from))?;
    parallel::novel(&root, &mut p);
    let last = p.entries.last().unwrap();
    assert_eq!(last.file, "www/data_en/scenario/first.ks");
    assert_eq!((&*last.speaker, &*last.text), ("Yuki", "Yeah."));
    assert_eq!(last.extra["parallel"], json!({"ja":"うん。","ko":"응."}));
    assert!(text::scenario_file(&last.file, Some("en")));
    for (file, lang) in [
        ("www/data_en/scenario/first.ks", None),
        ("www/data_en/scenario/first.ks", Some("ko")),
        ("data_en/scenario/../first.ks", Some("en")),
        ("data_en/scenario/save/first.ks", Some("en")),
        ("other/data_en/scenario/first.ks", Some("en")),
        ("data_en/system/Config.tjs", Some("en")),
    ] {
        assert!(!text::scenario_file(file, lang), "{file}");
    }
    assert!(text::scenario_file("data/scenario/a/b.ks", None));
    Ok(())
}
