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
