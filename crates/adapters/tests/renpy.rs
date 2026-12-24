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

const FILES: [&str; 3] = [
    "script.rpyc",
    "tl/french/script.rpyc",
    "tl/japanese/script.rpyc",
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
