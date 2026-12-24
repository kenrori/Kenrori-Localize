use localize_adapters::text::extract;
use localize_patcher::{archive, create, install, remove, repair, Result};
use std::fs;
#[test]
fn dialogue_choices_ui_and_byte_safe_removal() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path();
    let game = root.join("game");
    fs::create_dir(&game)?;
    let raw = r#"label day:
    e happy "Hello [hero]" with dissolve
    'Leave now' if can_go:
        return
    $ x = _("File") + _("Exit")
    scene bg
    play music "noise.ogg"
    python:
        "Never run"
"#;
    fs::write(game.join("script.rpy"), raw)?;
    let mut p = extract(root, "renpy", "en", "vi")?;
    assert_eq!(
        p.entries
            .iter()
            .map(|e| e.text.as_str())
            .collect::<Vec<_>>(),
        ["Hello [hero]", "Leave now", "File", "Exit"]
    );
    assert_eq!(p.entries[0].speaker, "e");
    assert_eq!(p.entries[1].kind, "choice");
    p.entries[0].translation = "Chào [hero]".into();
    p.entries[1].translation = "Đi ngay".into();
    let patch = create(&p, "P1", "Thử", true)?;
    archive(&root.join("a.zip"), &patch, b"fixture")?;
    let script = game.join("zz_kenrori_localize.rpy");
    fs::write(&script, "foreign")?;
    assert!(install(root, &patch).is_err());
    fs::remove_file(&script)?;
    install(root, &patch)?;
    let one = fs::read(&script)?;
    assert!(std::str::from_utf8(&one)?.contains("Chào [hero]"));
    fs::remove_file(&script)?;
    repair(root)?;
    assert_eq!(fs::read(&script)?, one);
    p.entries[1].translation = "Rời đi".into();
    let second = create(&p, "P2", "Mới", true)?;
    install(root, &second)?;
    assert!(fs::read_to_string(&script)?.contains("Rời đi"));
    fs::write(game.join("zz_kenrori_localize.rpyc"), "foreign")?;
    assert!(remove(root).is_err());
    fs::remove_file(game.join("zz_kenrori_localize.rpyc"))?;
    let owned = fs::read(&script)?;
    fs::write(&script, "mod")?;
    assert!(remove(root).is_err());
    assert_eq!(fs::read(&script)?, b"mod");
    fs::write(&script, owned)?;
    fs::write(game.join("script.rpy"), "new build")?;
    assert!(remove(root).is_err());
    fs::write(game.join("script.rpy"), raw)?;
    remove(root)?;
    remove(root)?;
    assert!(!script.exists());
    assert_eq!(fs::read_to_string(game.join("script.rpy"))?, raw);
    Ok(())
}
#[test]
fn divergent_same_text_not_silently_merged() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path();
    fs::create_dir(root.join("game"))?;
    fs::write(root.join("game/main.rpy"), "a \"Yes\"\nb \"Yes\"")?;
    let mut p = extract(root, "renpy", "en", "vi")?;
    p.entries[0].translation = "Ừ".into();
    p.entries[1].translation = "Vâng".into();
    assert!(create(&p, "P1", "Test", true)
        .and_then(|p| install(root, &p))
        .is_err());
    assert!(!root.join("game/zz_kenrori_localize.rpy").exists());
    Ok(())
}

#[test]
fn compiled_game_keeps_every_original_byte() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let game = root.join("game");
    fs::create_dir(&game)?;
    let script = game.join("script.rpyc");
    // Our own short story, compiled by Ren'Py 8.1.3. See the adapter tests.
    let raw = include_bytes!("../../adapters/tests/renpy/8.1/game/script.rpyc");
    fs::write(&script, raw)?;
    let mut p = extract(&root, "renpy", "en", "vi")?;
    let line = "Rain falls on [place].";
    let e = p.entries.iter_mut().find(|e| e.text == line).unwrap();
    e.translation = "Mưa rơi trên [place].".into();
    let patch = create(&p, "P1", "Thử", true)?;
    install(&root, &patch)?;
    let filter = fs::read_to_string(game.join("zz_kenrori_localize.rpy"))?;
    assert!(filter.contains("\"Rain falls on [place].\": \"Mưa rơi trên [place].\""));
    // The installed filter is not part of the game that is scanned.
    assert_eq!(extract(&root, "renpy", "en", "vi")?.extra, p.extra);
    assert_eq!(fs::read(&script)?, raw);
    remove(&root)?;
    assert_eq!(fs::read(&script)?, raw);
    assert!(!game.join("zz_kenrori_localize.rpy").exists());
    install(&root, &patch)?;
    fs::write(&script, "new build")?;
    assert!(remove(&root).is_err());
    Ok(())
}
/// Pictures come out of stage.rpa, which holds drawings made for the tests.
#[test]
fn pictures_go_beside_the_archive_and_leave_with_the_text() -> Result<()> {
    use base64::{prelude::BASE64_STANDARD as b64, Engine};
    use localize_patcher::{status, Patch, Picture};
    use sha2::{Digest, Sha256};
    use std::collections::BTreeMap;
    let hash = |raw: &[u8]| format!("{:x}", Sha256::digest(raw));
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let game = root.join("game");
    fs::create_dir_all(game.join("gui"))?;
    let raw = include_bytes!("../../adapters/tests/renpy/stage.rpa");
    fs::write(game.join("stage.rpa"), raw)?;
    let inside = localize_adapters::text::renpy_packed(&root, &|n| n.ends_with(".png"))?.0;
    let picture = |name: &str| inside.iter().find(|f| f.name == name).unwrap().read();
    let (pier, an) = ("game/scenes/pier at dusk.png", "game/sprites/an.png");
    let (dusk, face) = (picture(pier)?, picture(an)?);
    // This one has a loose original.
    let menu = "game/gui/menu.png";
    fs::write(root.join(menu), &face)?;

    let mut p = extract(&root, "renpy", "en", "vi")?;
    let e = p
        .entries
        .iter_mut()
        .find(|e| e.text == "You came.")
        .unwrap();
    e.translation = "Cậu đến rồi.".into();
    let plain = create(&p, "P1", "Thử", true)?;
    let new = |source: &[u8], image: &[u8]| Picture {
        source: hash(source),
        image: b64.encode(image),
    };
    let set = |rows: &[(&str, Picture)]| -> BTreeMap<String, Picture> {
        rows.iter()
            .map(|(n, p)| (n.to_string(), p.clone()))
            .collect()
    };
    let both = set(&[(pier, new(&dusk, &face)), (menu, new(&face, &dusk))]);
    let patch = plain.clone().with_images(both)?;
    // The package survives the trip through patch.json.
    let patch: Patch = serde_json::from_slice(&serde_json::to_vec(&patch)?)?;
    patch.validate()?;
    install(&root, &patch)?;
    assert_eq!(fs::read(root.join(pier))?, face);
    assert_eq!(fs::read(root.join(menu))?, dusk);
    assert_eq!(fs::read(game.join("stage.rpa"))?, raw);
    assert_eq!(status(&root)?["files"], 3);
    // The text of the game is still the same build.
    assert_eq!(extract(&root, "renpy", "en", "vi")?.extra, p.extra);
    // Someone lost a picture. Repair puts it back.
    fs::remove_file(root.join(pier))?;
    repair(&root)?;
    assert_eq!(fs::read(root.join(pier))?, face);
    // The next version drops one picture and brings another.
    let other = set(&[(an, new(&face, &dusk)), (menu, new(&face, &dusk))]);
    install(&root, &plain.clone().with_images(other)?)?;
    assert!(!game.join("scenes").exists());
    assert_eq!(fs::read(root.join(an))?, dusk);
    // A picture that another tool changed stops the removal.
    fs::write(root.join(an), "mod")?;
    assert!(remove(&root).is_err());
    fs::write(root.join(an), &dusk)?;
    remove(&root)?;
    assert_eq!(fs::read(root.join(menu))?, face);
    assert!(!game.join("sprites").exists());
    assert!(!game.join("zz_kenrori_localize.rpy").exists());

    // Another build of the picture, or none at all.
    for (name, source) in [(pier, &face), ("game/scenes/none.png", &dusk)] {
        let wrong = plain.clone().with_images(set(&[(
            name,
            new(source, &picture("game/sprites/bo_body.png")?),
        )]))?;
        let error = install(&root, &wrong).unwrap_err().to_string();
        assert!(error.contains(name), "{error}");
        assert!(!root.join(".kenrori-localize").exists());
    }
    // Names that a package may not write to.
    for name in [
        "game/../out.png",
        "game/script.rpy",
        "game/saves/slot.png",
        "game/renpy/x.png",
        "game/gui/con.png",
        "game/gui/a:b.png",
        "game/gui\\x.png",
        "game//x.png",
        "/game/x.png",
        "x.png",
    ] {
        let images = set(&[(name, new(&face, &dusk))]);
        assert!(plain.clone().with_images(images).is_err(), "{name}");
    }
    let text = Picture {
        source: hash(&face),
        image: b64.encode("not a picture"),
    };
    assert!(plain.clone().with_images(set(&[(menu, text)])).is_err());
    Ok(())
}
