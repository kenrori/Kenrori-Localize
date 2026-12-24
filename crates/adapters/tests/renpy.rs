//! Compiled scripts. The fixtures are our own short story in `renpy/source`,
//! compiled by Ren'Py 8.1.3 and by the parser of Ren'Py 8.6.2.
use flate2::{write::ZlibEncoder, Compression};
use localize_adapters::{parallel, text, Result};
use serde_json::json;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

const FILES: [&str; 5] = [
    "script.rpyc",
    "tl/french/script.rpyc",
    "tl/japanese/script.rpyc",
    "art.rpyc",
    "gui.rpyc",
];
fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/renpy")
        .join(name)
}
fn copy(from: &str, root: &Path) -> Result<()> {
    for file in FILES {
        let to = root.join("game").join(file);
        fs::create_dir_all(to.parent().unwrap())?;
        fs::copy(fixture(from).join("game").join(file), to)?;
    }
    Ok(())
}
fn zlib(raw: &[u8]) -> Vec<u8> {
    let mut z = ZlibEncoder::new(vec![], Compression::fast());
    z.write_all(raw).unwrap();
    z.finish().unwrap()
}
/// An archive as each Ren'Py generation writes it, in protocol 2.
fn pack(game: &Path, name: &str, version: u8, files: &[(&str, Vec<u8>)]) {
    let key = if version == 3 { 0xDEADBEEFu64 } else { 0 };
    let mut body = vec![b' '; [0, 25, 40][version as usize - 1]];
    let mut index = b"\x80\x02}(".to_vec();
    let long = |out: &mut Vec<u8>, v: u64| {
        out.extend([0x8a, 9]);
        out.extend(v.to_le_bytes());
        out.push(0);
    };
    for (file, raw) in files {
        index.push(b'X');
        index.extend((file.len() as u32).to_le_bytes());
        index.extend(file.as_bytes());
        index.extend(b"](");
        // The first bytes of a file may live in the index itself.
        let start = if version == 3 { 4 } else { 0 };
        long(&mut index, body.len() as u64 ^ key);
        long(&mut index, (raw.len() - start) as u64 ^ key);
        if version == 3 {
            index.extend([b'U', start as u8]);
            index.extend(&raw[..start]);
        }
        index.extend(b"ta");
        body.extend(&raw[start..]);
    }
    index.extend(b"u.");
    let at = body.len();
    let index = zlib(&index);
    if version == 1 {
        fs::write(game.join(format!("{name}.rpi")), index).unwrap();
    } else {
        body.extend(index);
        let head = if version == 2 {
            format!("RPA-2.0 {at:016x}\n")
        } else {
            format!("RPA-3.0 {at:016x} {key:08x}\n")
        };
        body[..head.len()].copy_from_slice(head.as_bytes());
    }
    fs::write(game.join(format!("{name}.rpa")), body).unwrap();
}
fn story(from: &str) -> Vec<(&'static str, Vec<u8>)> {
    FILES
        .iter()
        .map(|f| (*f, fs::read(fixture(from).join("game").join(f)).unwrap()))
        .collect()
}

#[test]
fn both_formats_match_the_source() -> Result<()> {
    let expected = [
        ("game/script.rpy:1:ui:12", "ui", "", "An"),
        ("game/script.rpy:2:ui:2", "ui", "", "the harbour"),
        (
            "game/script.rpy:7",
            "dialogue",
            "",
            "Rain falls on [place].",
        ),
        (
            "game/script.rpy:8",
            "dialogue",
            "an",
            "Did you bring the \"map\"?\nWe need it.",
        ),
        (
            "game/script.rpy:9",
            "dialogue",
            "Old sailor",
            "A storm is coming.",
        ),
        ("game/script.rpy:11", "dialogue", "", "What do you say?"),
        ("game/script.rpy:12", "choice", "", "Show the map."),
        ("game/script.rpy:14", "choice", "", "Say nothing."),
        ("game/script.rpy:15", "dialogue", "an", "Then we wait."),
        (
            "game/script.rpy:20",
            "dialogue",
            "an",
            "{b}Good.{/b} 100%% sure?",
        ),
        ("game/script.rpy:21:ui:15", "ui", "", "Map found"),
        ("game/script.rpy:24:ui:2", "ui", "", "Notice board"),
        ("game/script.rpy:25", "ui", "", "Today"),
        ("game/script.rpy:26", "ui", "", "Leave"),
        ("game/script.rpy:27:ui:2", "ui", "", "Prices"),
        ("game/script.rpy:30:ui:2", "ui", "", "Ask"),
        ("game/script.rpy:30:ui:9", "ui", "", "Nobody answers."),
    ];
    let source = text::extract(&fixture("source"), "renpy", "en", "vi")?;
    for version in ["8.1", "8.6"] {
        let root = fixture(version).canonicalize()?;
        assert_eq!(
            text::detect(&root)?,
            [("renpy", "game/*.rpyc".to_string(), true)]
        );
        let mut p = text::extract(&root, "renpy", "en", "vi")?;
        let rows: Vec<_> = p
            .entries
            .iter()
            .map(|e| (&*e.id, &*e.kind, &*e.speaker, &*e.text))
            .collect();
        assert_eq!(rows, expected, "{version}");
        // Dialogue and choices keep the IDs that the source files give.
        for e in source.entries.iter().filter(|e| e.kind != "ui") {
            assert!(
                p.entries
                    .iter()
                    .any(|c| (&c.id, &c.text) == (&e.id, &e.text)),
                "{version}: {}",
                e.id
            );
        }
        assert_eq!(
            p.entries[6].extra["scene"],
            json!({"label":"start","bg":"bg harbour","sprite":"an smile","jump":"map"})
        );
        assert_eq!(
            p.entries[2].extra["scene"]["stage"],
            json!([{"scene":"bg harbour"},{"show":"an smile"}])
        );
        assert_eq!(p.entries[9].extra["scene"]["voice"], "an_01.ogg");
        assert_eq!(p.entries[11].extra["scene"]["label"], "board");

        parallel::renpy(&root, &mut p.entries, "en");
        assert_eq!(
            parallel::renpy_languages(&root)
                .into_iter()
                .collect::<Vec<_>>(),
            ["fr", "ja"]
        );
        assert_eq!(p.entries[0].extra["parallel"], json!({"fr":"Anne"}));
        assert_eq!(
            p.entries[2].extra["parallel"],
            json!({"fr":"La pluie tombe sur [place]."})
        );
        assert_eq!(
            p.entries[2].extra["parallel_warning"],
            json!({"ja":"雨が降る。"})
        );
        assert_eq!(
            p.entries[7].extra["parallel"],
            json!({"fr":"Ne rien dire.","ja":"黙っている。"})
        );
        assert_eq!(p.entries[8].extra["parallel"]["ja"], "では待とう。");
    }
    Ok(())
}

#[test]
fn archives_of_every_generation() -> Result<()> {
    let loose = text::extract(&fixture("8.1"), "renpy", "en", "vi")?;
    for version in 1..=3 {
        let temp = tempfile::tempdir()?;
        let root = temp.path().canonicalize()?;
        let game = root.join("game");
        fs::create_dir(&game)?;
        pack(&game, "scripts", version, &story("8.1"));
        assert_eq!(
            text::detect(&root)?,
            [("renpy", "game/scripts.rpa".to_string(), true)]
        );
        let mut p = text::extract(&root, "renpy", "en", "vi")?;
        assert_eq!(p.entries, loose.entries);
        assert_eq!(p.extra["source_hashes"], loose.extra["source_hashes"]);
        parallel::renpy(&root, &mut p.entries, "en");
        assert_eq!(p.entries[0].extra["parallel"]["fr"], "Anne");
        assert_eq!(
            text::renpy_archives(&root).into_iter().collect::<Vec<_>>(),
            ["game/scripts.rpa"]
        );
    }
    Ok(())
}

#[test]
fn the_same_file_wins_as_in_the_engine() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let game = root.join("game");
    fs::create_dir(&game)?;
    let script = story("8.1").remove(0).1;
    let other = story("8.1").remove(1).1;
    // A later archive replaces an earlier one. Files of the patch are not read.
    pack(&game, "a", 3, &[("script.rpyc", other.clone())]);
    pack(
        &game,
        "b",
        2,
        &[
            ("script.rpyc", script.clone()),
            ("zz_kenrori_localize.rpyc", script.clone()),
            ("../evil.rpyc", script.clone()),
        ],
    );
    assert_eq!(text::extract(&root, "renpy", "en", "vi")?.entries.len(), 17);
    fs::write(game.join("script.rpyc"), &other)?;
    fs::write(game.join("extra.rpyc"), &script)?;
    let p = text::extract(&root, "renpy", "en", "vi")?;
    assert!(p.entries.iter().all(|e| e.file == "game/extra.rpy"));
    fs::write(game.join("script.rpy"), "label start:\n    \"Source\"\n")?;
    let p = text::extract(&root, "renpy", "en", "vi")?;
    assert_eq!(p.entries.len(), 18);
    assert_eq!(p.entries[0].text, "Source");
    Ok(())
}

#[test]
fn private_formats_are_named_not_guessed() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let game = root.join("game");
    fs::create_dir(&game)?;
    fs::write(game.join("data.rpa"), "RPA-9.9 000000000000002a 42424242\n")?;
    let hits = text::detect(&root)?;
    assert_eq!(hits.len(), 1);
    assert!(!hits[0].2 && hits[0].1.starts_with("game/data.rpa"));
    fs::write(game.join("odd.rpyc"), b"RENPY RPC2 not a script")?;
    assert!(text::extract(&root, "renpy", "en", "vi").is_err());
    copy("8.6", &root)?;
    let p = text::extract(&root, "renpy", "en", "vi")?;
    assert_eq!(p.entries.len(), 17);
    assert_eq!(p.extra["unread"], json!(["game/odd.rpy"]));
    Ok(())
}

#[test]
fn damaged_files_fail_without_a_crash() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    fs::create_dir(root.join("game"))?;
    let file = root.join("game/script.rpyc");
    // Slot 1 of a script, unpacked, so that damage reaches the pickle itself.
    let script = story("8.6").remove(0).1;
    let word = |at: usize| u32::from_le_bytes(script[at..at + 4].try_into().unwrap()) as usize;
    let mut raw = vec![];
    std::io::Read::read_to_end(
        &mut flate2::read::ZlibDecoder::new(&script[word(14)..word(14) + word(18)]),
        &mut raw,
    )?;
    fs::write(&file, zlib(&raw))?;
    assert_eq!(text::extract(&root, "renpy", "en", "vi")?.entries.len(), 17);
    for i in (0..raw.len()).step_by(raw.len() / 150) {
        fs::write(&file, zlib(&raw[..i]))?;
        let _ = text::extract(&root, "renpy", "en", "vi");
        let mut bent = raw.clone();
        bent[i] = bent[i].wrapping_add(101);
        fs::write(&file, zlib(&bent))?;
        let _ = text::extract(&root, "renpy", "en", "vi");
    }
    Ok(())
}

#[test]
fn pictures_and_sounds_inside_archives() -> Result<()> {
    let wanted = |n: &str| n.ends_with(".png") || n.ends_with(".ogg");
    let mut looks = vec![];
    // The same names come from source files and from both compiled formats.
    for from in ["source", "8.1", "8.6"] {
        let found = text::renpy_stage(&fixture(from).canonicalize()?, &wanted)?;
        assert!(found.files.is_empty());
        looks.push(found.images);
        if from != "source" {
            let lines: Vec<_> = found.gui.lines().map(str::trim).collect();
            assert!(lines.contains(&"gui.init(1920, 1080)"));
            assert!(lines.contains(&"define gui.textbox_height = 278"));
        }
    }
    assert_eq!(looks[0], looks[1]);
    assert_eq!(looks[0], looks[2]);
    let named: Vec<_> = looks[0].iter().map(|(a, b)| (&**a, &**b)).collect();
    assert_eq!(
        named,
        [
            ("an smile", "sprites/an.png"),
            ("bg harbour", "scenes/pier at dusk.png"),
            ("bg night", "#102030"),
            ("bg old harbour", "scenes/pier at dusk.png"),
            ("black", "#000"),
            ("sea", "scenes/sea 1.png"),
        ]
    );
    for version in 1..=3 {
        let temp = tempfile::tempdir()?;
        let root = temp.path().canonicalize()?;
        let game = root.join("game");
        fs::create_dir(&game)?;
        let first = [
            ("images/a.png", b"early".to_vec()),
            ("voice/b.ogg", b"voice".to_vec()),
            ("notes.txt", b"other".to_vec()),
        ];
        pack(&game, "a", version, &first);
        let later = [
            ("images/A.png", b"later".to_vec()),
            ("../evil.png", b"outside".to_vec()),
            ("saves/slot.png", b"a save".to_vec()),
        ];
        pack(&game, "b", version, &later);
        fs::write(game.join("c.rpa"), "RPA-9.9 000000000000002a 42424242\n")?;
        let found = text::renpy_stage(&root, &wanted)?;
        assert_eq!(found.locked, ["game/c.rpa"]);
        let mut files = vec![];
        for f in &found.files {
            files.push((&*f.name, &*f.archive, String::from_utf8(f.read()?)?));
        }
        assert_eq!(
            files,
            [
                ("game/images/A.png", "game/b.rpa", "later".into()),
                ("game/voice/b.ogg", "game/a.rpa", "voice".into()),
            ]
        );
        // An archive that shrinks after the listing gives an error, not a panic.
        fs::write(game.join("b.rpa"), "RPA")?;
        assert!(found.files[0].read().is_err());
    }
    Ok(())
}

#[test]
fn a_character_keeps_its_look_until_it_changes_or_leaves() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    fs::create_dir(root.join("game"))?;
    fs::write(
        root.join("game/script.rpy"),
        r#"label start:
    show an smile at left
    "One"
    show an at right
    "Two"
    hide bo
    "Three"
    show bo
    "Four"
    hide bo with fade
    "Five"
"#,
    )?;
    let p = text::extract(&root, "renpy", "en", "vi")?;
    let looks: Vec<_> = p
        .entries
        .iter()
        .map(|e| e.extra["scene"]["sprite"].as_str().unwrap_or(""))
        .collect();
    assert_eq!(looks, ["an smile", "an smile", "an smile", "bo", ""]);
    Ok(())
}

#[test]
fn layered_characters_read_the_same_from_source_and_compiled() -> Result<()> {
    let wanted = |n: &str| n.ends_with(".png");
    let tags = [("an", "an"), ("m", "mai")].map(|(a, b)| (a.to_string(), b.to_string()));
    let tags = tags.into();
    let loose = [
        "game/images/mai_face_sad.png",
        "game/images/mai/mai_face_smile.png",
        "game/images/mai_face_old look.png",
        "game/images/an sit@2.png",
        "game/other/mai_face_no.png",
    ];
    for from in ["source", "8.1", "8.6"] {
        let root = fixture("cast").join(from).canonicalize()?;
        let mut stage = text::renpy_stage(&root, &wanted)?;
        stage.name(loose.into_iter());
        assert_eq!(stage.actors, tags, "{from}");
        assert_eq!(stage.images["an sit"], "images/an sit@2.png");
        let mai = serde_json::to_value(&stage.sprites["mai"])?;
        assert_eq!(mai["dressed"], true);
        assert_eq!(mai["place"], json!({"oy":10.0}));
        assert_eq!(
            mai["layers"],
            json!([
                {"image":"sprites/mai/mai_back.png"},
                // "outfit" starts as "coat", and "rain" as False.
                {"image":"sprites/mai/mai_coat.png"},
                {"image":"sprites/mai/mai_face_calm.png","attribute":"calm","group":"face","default":true},
                {"image":"sprites/mai/mai_smile.png","attribute":"smile","group":"face","place":{"x":[0.0,0.0],"y":[0.0,0.0]}},
                {"image":"mai_face_sad","attribute":"sad","group":"face"},
                {"image":"sprites/mai/mai_eyes_one_open.png","attribute":"open","group":"eyes","default":true},
                {"image":"sprites/mai/mai_eyes_one_wink.png","attribute":"wink","group":"eyes","when":["or","calm","smile"]},
                {"attribute":"wave"},
                {"image":"sprites/mai/mai_map.png","attribute":"map","place":{"ox":40.0,"oy":60.0}},
                {"image":"sprites/mai/mai_bow.png","attribute":"bow","default":true,"when":["not","hat"]},
                {"image":"sprites/mai/mai_hat.png","attribute":"hat","place":{"x":[0.0,150.0],"zoom":0.5}},
            ]),
            "{from}"
        );
        assert_eq!(
            serde_json::to_value(&stage.sprites["bo"])?,
            json!({"layers":[
                {"image":"sprites/bo_body.png","place":{"x":[0.0,0.0],"y":[0.0,0.0]}},
                {"image":"sprites/bo_arm.png","place":{"x":[0.0,0.0],"y":[0.0,0.0],"zx":-1.0}},
                {"image":"sprites/bo_face.png","place":{"x":[0.0,170.0],"y":[0.0,110.0]}},
            ],"size":[520.0,860.0]})
        );
        assert_eq!(
            serde_json::to_value(&stage.sprites["bo far"])?,
            json!({"layers":[{"image":"bo"}],"place":{"zoom":0.5}})
        );
        let low = |x: f64, y: f64| json!({"x":[x,0.0],"ax":[0.5,0.0],"y":[y,0.0],"ay":[1.0,0.0]});
        let mut near = low(0.25, 1.03);
        near["oy"] = json!(0.0);
        near["zoom"] = json!(1.2);
        let mut spot = low(0.8, 1.03);
        spot["oy"] = json!(0.0);
        spot["zoom"] = json!(1.0);
        assert_eq!(
            serde_json::to_value(&stage.places)?,
            json!({
                "left":[{"x":[0.0,0.0],"ax":[0.0,0.0],"y":[1.0,0.0],"ay":[1.0,0.0]}],
                "near":[near],
                // From the outer transform to the inner one.
                "spot(0.8), Transform(xoffset=50)":[{"ox":50.0}, spot],
                "game/cast.rpy:70":[low(0.5, 1.0)],
            }),
            "{from}"
        );
        let p = text::extract(&root, "renpy", "en", "vi")?;
        let scenes: Vec<_> = p
            .entries
            .iter()
            .filter(|e| e.kind == "dialogue")
            .map(|e| (&*e.text, &e.extra["scene"]))
            .collect();
        assert_eq!(scenes.len(), 2, "{from}");
        assert_eq!(scenes[0].0, "You came.");
        assert_eq!(
            scenes[0].1["stage"],
            json!([
                {"scene":"bg harbour"},
                {"show":"mai","at":"left"},
                {"show":"bo","at":"spot(0.8), Transform(xoffset=50)","z":2},
            ])
        );
        assert_eq!(scenes[0].1["say"], "smile");
        assert_eq!(
            scenes[1].1["stage"],
            json!([{"show":"an smile","at":"game/cast.rpy:70","behind":["bo"]}])
        );
        assert_eq!(scenes[1].1["say"], "-bow hat @ wink");
        assert_eq!(
            scenes[1].1["exit"],
            json!([{"show":"mai map","at":"near"},{"hide":"bo"}])
        );
    }
    Ok(())
}
#[test]
fn pictures_that_need_code_are_left_out() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    fs::create_dir(root.join("game"))?;
    fs::write(
        root.join("game/script.rpy"),
        r##"init:
    $ config.screen_width = 800
    $ config.screen_height = 600
    $ eve = Character("Eve", image="eve")
    $ side = Position(xpos=0.25, xanchor=0.5)
define mood = "calm"
default level = 3
image eve calm = "eve.png"
image eve sad = Solid("#1a2b3c")
image eve red = Solid("red")
image eve odd = "#12"
image eve day = "eve_[day].png"
image eve sum = "eve_" + mood + ".png"
image eve part = Image("eve/%s.png" % mood)
image eve text = Text("Hello")
image eve switch = ConditionSwitch("level > 2", "eve_high.png", True, "eve_low.png")
image eve wait:

    # first
    "eve1.png" with dissolve
    pause 1
    "eve2.png"
image eve film = Movie(play="eve.webm")
layeredimage bo:
    always:
        "bo_base"
    if roll() > 3:
        "bo_a"
    elif persistent.gold:
        "bo_b"
    else:
        "bo_c"
    if roll():
        "bo_scar"
    group hair auto prefix long
    attribute cat DynamicDisplayable(cat)
transform turn(a):
    turn(a)
label start:
    show eve calm at side
    e @ sad "Look up."
    show bo at wave(3), left
    show expression "bo.png" as bo at turn(1)
    show layer master at left
    show screen board
    show text "Title"
    "Done."
"##,
    )?;
    let mut stage = text::renpy_stage(&root, &|_| true)?;
    stage.name(["game/images/bo_hair_red.png"].into_iter());
    assert_eq!(stage.gui, "gui.init(800, 600)");
    assert_eq!(stage.actors, [("eve".into(), "eve".into())].into());
    let named: Vec<_> = stage.images.iter().map(|(a, b)| (&**a, &**b)).collect();
    assert_eq!(
        named,
        [
            ("black", "#000"),
            ("bo_hair_red", "images/bo_hair_red.png"),
            ("eve calm", "eve.png"),
            ("eve sad", "#1a2b3c"),
            ("eve sum", "eve_calm.png"),
            ("eve switch", "eve_high.png"),
            ("eve wait", "eve1.png"),
        ]
    );
    // An unknown condition takes "else". An extra without one stays off.
    assert_eq!(
        serde_json::to_value(&stage.sprites)?,
        json!({"bo":{"dressed":true,"layers":[
            {"image":"bo_base"},
            {"image":"bo_c"},
            {"image":"bo_hair_red","attribute":"long_red","group":"hair"},
            {"attribute":"cat"},
        ]}})
    );
    assert_eq!(stage.places["side"][0].x, Some([0.25, 0.0]));
    assert!(stage.places["wave(3), left"][1].rough);
    assert!(stage.places["turn(1)"][0].rough);
    let p = text::extract(&root, "renpy", "en", "vi")?;
    let line = |text: &str| p.entries.iter().find(|e| e.text == text).unwrap();
    assert_eq!(line("Look up.").speaker, "e");
    assert_eq!(line("Look up.").extra["scene"]["say"], "@ sad");
    assert_eq!(
        line("Done.").extra["scene"]["stage"],
        json!([
            {"show":"bo","at":"wave(3), left"},
            {"show":"bo.png","as":"bo","at":"turn(1)"},
            {"show":"text \"Title\""},
        ])
    );
    Ok(())
}
