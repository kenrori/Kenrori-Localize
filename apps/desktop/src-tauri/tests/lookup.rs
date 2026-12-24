use kenrori_localize::{lookup::Found, scan, Library};
use localize_store::Result;
use std::{fs, io::Write, path::Path};

fn write(root: &Path, file: &str, bytes: impl AsRef<[u8]>) {
    let path = root.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}
fn names(found: &Found) -> Vec<(&str, bool)> {
    let of = |h: &'_ kenrori_localize::lookup::Hit| h.known;
    found
        .files
        .iter()
        .map(|h| (h.file.as_str(), of(h)))
        .collect()
}

#[test]
fn finds_where_the_game_keeps_a_name() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    // The game sits in `data` beside its browser, as on Steam.
    let outer = tmp.path().join("YARI");
    let game = outer.join("data");
    for (file, text) in [
        ("js/rmmz_core.js", "core"),
        (
            "js/plugins.js",
            r#"var $plugins=[{"parameters":{"n":"Hikari!"}}];"#,
        ),
        ("data/System.json", r#"{"gameTitle":"冒険"}"#),
        ("data/Actors.json", r#"[null,{"id":1,"name":"ヒカリ"}]"#),
        ("data_en/System.json", r#"{"gameTitle":"Quest"}"#),
        (
            "data_en/Actors.json",
            r#"[null,{"id":1,"name":"ヒカリ","note":"<en:HIKARI>"}]"#,
        ),
        ("ndata/names.csv", "ヒカリ,Hikari\nレオ,Leo"),
        (
            "ndata/escaped.json",
            r#"{"\u30d2\u30ab\u30ea":"Star\nDisk"}"#,
        ),
        ("img/hikari.png", "Hikari"),
    ] {
        write(&game, file, text);
    }
    let wide: Vec<u8> = [0xff, 0xfe]
        .into_iter()
        .chain("name=Hikari".encode_utf16().flat_map(u16::to_le_bytes))
        .collect();
    write(&outer, "lng.txt", wide);
    let (sjis, _, _) = encoding_rs::SHIFT_JIS.encode("ヒカリは Hikari です");
    write(&outer, "ReadMe.txt", sjis);
    let mut packed = flate2::write::ZlibEncoder::new(vec![], flate2::Compression::default());
    packed.write_all(b"{\"name\":\"Hikari\"}")?;
    write(&game, "ndata/packed.dat", packed.finish()?);
    // Bytes without words, and data written in the letters of base64.
    let noise: Vec<u8> = (0..4000u32).map(|i| (i * i * 7 + i / 3) as u8).collect();
    write(&game, "ndata/secret/a.bin", &noise);
    write(&game, "ndata/secret/b.json", "Qk9PSw9aHR0".repeat(40));
    let mut table = noise.clone();
    table.extend("Hikari".encode_utf16().flat_map(u16::to_le_bytes));
    write(&game, "save/table.ldb", table);

    let hit = scan(&outer)?.remove(0);
    let mut lib = Library::open(&tmp.path().join("db"))?;
    let id = lib.extract_game(&hit, "ja", "vi")?;
    // Copies that an installed translation keeps are not the game.
    write(&game, ".kenrori-localize/backup.json", "Hikari");
    write(&game, ".kenrori-localize-archive-1/2/3", "Hikari");
    let found = lib.lookup(id, &outer)?.find(" hikari ")?;
    assert_eq!(
        names(&found),
        [
            ("ReadMe.txt", false),
            ("data/js/plugins.js", false),
            ("data/ndata/names.csv", false),
            ("data/ndata/packed.dat", false),
            ("data/save/table.ldb", false),
            ("lng.txt", false),
            ("data/data_en/Actors.json", true),
        ]
    );
    assert_eq!(found.folder, "YARI");
    assert_eq!(found.closed, [("data/ndata/secret".to_string(), 2)]);
    assert!(!found.partial);
    let csv = &found.files[2];
    assert_eq!(
        csv.samples,
        [["ヒカリ,", "Hikari", " レオ,Leo"].map(String::from)]
    );

    // The game folder itself will do, and words may be broken or escaped.
    let scope = lib.lookup(id, &game)?;
    assert_eq!(
        names(&scope.find("Star Disk")?),
        [("ndata/escaped.json", false)]
    );
    assert_eq!(
        names(&scope.find("ヒカリ")?),
        [
            ("ndata/escaped.json", false),
            ("ndata/names.csv", false),
            ("data/Actors.json", true),
            ("data_en/Actors.json", true),
        ]
    );
    assert!(scope.find("(.*)")?.files.is_empty());
    assert!(scope.find("a").is_err() && scope.find("  ").is_err());

    // The folder kept in the project, without the prefix that Windows adds.
    let kept = lib.list()?.remove(0).root;
    let scope = lib.lookup(id, kept.trim_start_matches(r"\\?\").as_ref())?;
    assert_eq!(scope.find("Star Disk")?.files.len(), 1);

    // Only this game, not a folder beside it or a whole library.
    write(tmp.path(), "other/x.txt", "Hikari");
    assert!(lib.lookup(id, &tmp.path().join("other")).is_err());
    assert!(lib.lookup(id, &game.join("ndata")).is_err());
    Ok(())
}
