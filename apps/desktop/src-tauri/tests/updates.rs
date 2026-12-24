use localize_adapters::{extract, trial};
use localize_store::{Edit, Store};
use serde_json::json;
use std::{fs, path::Path};

fn game(path: &Path, name: &str, second: bool) -> localize_core::Project {
    fs::create_dir_all(path.join("data")).unwrap();
    fs::create_dir_all(path.join("js")).unwrap();
    fs::write(path.join("js/rmmz_core.js"), "core").unwrap();
    fs::write(
        path.join("data/System.json"),
        json!({"gameTitle":name,"advanced":{"gameId":1234}}).to_string(),
    )
    .unwrap();
    let mut commands = json!([
    {"code":101,"parameters":["",0,0,0,"May"]},
    {"code":401,"parameters":["Heal 100 HP"]},
    {"code":102,"parameters":[["Yes","No"]]},
    {"code":402,"parameters":[0,"Yes"]},
    {"code":401,"parameters":["Same"]},
    {"code":402,"parameters":[1,"No"]},
    {"code":401,"parameters":["Same"]},
    {"code":404},
    {"code":401,"parameters":["Anchor"]},
    {"code":401,"parameters":["Gone"]}
    ]);
    if second {
        commands[1]["parameters"][0] = json!("Heal 150 HP");
        commands.as_array_mut().unwrap().pop();
        commands
            .as_array_mut()
            .unwrap()
            .insert(5, json!({"code":401,"parameters":["Inserted"]}));
    }
    fs::write(
        path.join("data/Map001.json"),
        json!({"events":[null,{"id":1,"pages":[{"list":commands}]}]}).to_string(),
    )
    .unwrap();
    extract(path, "rpgmaker_mz", "en", "vi").unwrap()
}
#[test]
fn m03_review_restore_and_stale_writes() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("A/Game");
    let path = temp.path().join("db");
    let mut db = Store::open(&path).unwrap();
    let mut a = game(&root, "A", false);
    for e in &mut a.entries {
        e.translation = match e.text.as_str() {
            "Same" => "Trùng",
            "Anchor" => "Neo",
            "Heal 100 HP" => "Hồi 100 HP",
            _ => "",
        }
        .into();
    }
    let raw = serde_json::to_vec(&a).unwrap();
    let id = db.import_bytes(&raw, "Game", false).unwrap();
    assert!(db.import_bytes(&raw, "Game", false).is_err());
    let b = game(&temp.path().join("B/Game"), "B", false);
    let other = db
        .import_bytes(&serde_json::to_vec(&b).unwrap(), "Game", false)
        .unwrap();
    assert!(db.preview_update(id, b.clone()).is_err());
    let stale = db.export(id).unwrap();
    let new = game(&root, "A", true);
    let plan = db.preview_update(id, new.clone()).unwrap();
    assert_eq!(plan.counts, [5, 1, 1, 2, 1]);
    assert!(plan.rows.iter().any(|r| r.before == "Heal 100 HP"
        && r.translation == "Hồi 100 HP"
        && r.after == "Heal 150 HP"));
    assert_eq!(db.project(id).unwrap(), a);
    db.apply_update(id, new, &plan.token).unwrap();
    drop(db);
    let mut db = Store::open(&path).unwrap();
    let current = db.project(id).unwrap();
    for e in &current.entries {
        if e.text == "Anchor" {
            assert_eq!(e.translation, "Neo")
        } else {
            assert_eq!(e.translation, "")
        }
    }
    assert_eq!(db.project(other).unwrap(), b);
    assert!(db.exchange(id, &stale).is_err());
    let history = db.history(id).unwrap();
    assert_eq!(history.len(), 2);
    assert!(db.restore(other, history[1].id).is_err());
    db.restore(id, history[1].id).unwrap();
    let restored = db.project(id).unwrap();
    assert_eq!(restored.entries[1].translation, "Hồi 100 HP");
    assert_eq!(restored.extra, a.extra);
    assert_eq!(db.source(id).unwrap(), raw);
    assert!(db.exchange(id, &stale).is_err());
    assert!(fs::read_to_string(root.join("data/Map001.json"))
        .unwrap()
        .contains("150 HP"));
}
#[test]
fn unsafe_base_and_stale_preview() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("Game");
    let mut db = Store::open(&temp.path().join("db")).unwrap();
    let a = game(&root, "A", false);
    let id = db
        .import_bytes(&serde_json::to_vec(&a).unwrap(), "Game", false)
        .unwrap();
    let out = trial(&a, &root, temp.path(), None).unwrap();
    assert!(localize_adapters::clean_extract(&out, "rpgmaker_mz", "en", "vi").is_err());
    assert!(db.preview_update(id, game(&root, "B", true)).is_err());
    let mut new = game(&root, "A", true);
    new.target_lang = "de".into();
    assert!(db.preview_update(id, new.clone()).is_err());
    new.target_lang = "vi".into();
    new.entries.last_mut().unwrap().speaker = "Bob".into();
    let plan = db.preview_update(id, new.clone()).unwrap();
    assert_eq!(plan.counts[3], 3);
    db.edit(
        id,
        &[Edit {
            id: a.entries[0].id.clone(),
            revision: 0,
            translation: "Tên".into(),
            reviewed: false,
        }],
    )
    .unwrap();
    assert!(db.apply_update(id, new, &plan.token).is_err());
    assert!(db.history(id).unwrap().is_empty());
    fs::create_dir(root.join("data_vi")).unwrap();
    assert!(localize_adapters::clean_extract(&root, "rpgmaker_mz", "en", "vi").is_err());
}

#[test]
fn p0_legacy_same_slug_and_stale_csv() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("library.db");
    let mut app = kenrori_localize::Library::open(&path).unwrap();
    let mut ids = vec![];
    for (folder, name, text, tr) in [
        ("A/Game", "Game", "Heal 100 HP", "Hồi 100 HP"),
        ("B/Game", "Game", "Exit", ""),
        ("C/Game!", "Game!", "Exit", ""),
        ("D/Game#", "Game#", "Exit", ""),
    ] {
        let root = dir.path().join(folder);
        fs::create_dir_all(root.join("data/scenario")).unwrap();
        fs::write(root.join("data/scenario/start.ks"), text).unwrap();
        let raw=serde_json::to_vec(&json!({"engine":"tyrano","source_lang":"en","target_lang":"vi","root":root,"entries":[{"file":"data/scenario/start.ks","id":"start.ks:1","text":text,"translation":tr}]})).unwrap();
        let id = app.import(&raw, name, false).unwrap();
        assert!(app.import(&raw, name, false).is_err());
        ids.push(id);
    }
    drop(app);
    let mut app = kenrori_localize::Library::open(&path).unwrap();
    let bytes = app.export_rows(ids[0]).unwrap();
    assert_eq!(app.list().unwrap().len(), 4);
    for &id in &ids[1..] {
        assert!(app.import_rows(id, &bytes).is_err());
        let err = app
            .import_rows(id, "id,translation\nstart.ks:1,Hồi 100 HP".as_bytes())
            .unwrap_err();
        assert!(err.to_string().contains("CSV"));
        assert!(app.open_project(id).unwrap().entries[0]
            .translation
            .is_empty());
    }
    assert_eq!(
        app.open_project(ids[0]).unwrap().entries[0].translation,
        "Hồi 100 HP"
    );
}
#[test]
fn new_script_build_requires_identical_resource_and_freezes_history() -> localize_store::Result<()>
{
    let tmp = tempfile::tempdir()?;
    let path = tmp.path().join("novel");
    let dir = path.join("Assets/Source");
    fs::create_dir_all(&dir)?;
    fs::write(dir.join("Menu.nani"), "Shop: Welcome")?;
    fs::write(dir.join("Story.nani"), "Sky: Hello")?;
    let game = kenrori_localize::scan(&path)?.remove(0);
    let mut lib = kenrori_localize::Library::open(&tmp.path().join("library.sqlite"))?;
    let id = lib.extract_game(&game, "en", "vi")?;
    fs::write(dir.join("Story.nani"), "Sky: Goodbye\nMoon: Farewell")?;
    let plan = lib.preview_update(id, &game.root)?;
    assert_eq!(plan.counts, [1, 1, 1, 0, 0]);
    fs::write(dir.join("Story.nani"), "Sky: Hello there")?;
    assert!(lib.apply_update(id, &game.root, &plan.token).is_err());
    let plan = lib.preview_update(id, &game.root)?;
    lib.apply_update(id, &game.root, &plan.token)?;
    let history = lib.history(id)?;
    assert_eq!(history.len(), 2);
    assert!(lib
        .open_project(id)?
        .entries
        .iter()
        .any(|e| e.needs_review && e.text == "Hello there"));
    fs::write(dir.join("Story.nani"), "Sky: End")?;
    fs::write(dir.join("Menu.nani"), "Shop: New Game")?;
    assert!(lib.preview_update(id, &game.root).is_err());
    lib.restore(
        id,
        history.iter().find(|s| s.build == plan.from).unwrap().id,
    )?;
    assert!(lib
        .open_project(id)?
        .entries
        .iter()
        .any(|e| e.text == "Hello"));
    Ok(())
}
/// Older versions named one picture for a line and no stage directions.
#[test]
fn more_detail_about_pictures_keeps_a_translation() -> localize_adapters::Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().join("Cast");
    fs::create_dir_all(root.join("game"))?;
    let story = "crates/adapters/tests/renpy/cast/source/game/cast.rpy";
    let story = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .join(story);
    fs::copy(story, root.join("game/cast.rpy"))?;
    let mut old = localize_adapters::text::extract(&root, "renpy", "en", "vi")?;
    let new = old.clone();
    for e in &mut old.entries {
        e.translation = format!("Dịch {}", e.text);
        if let Some(scene) = e.extra.get_mut("scene").and_then(|s| s.as_object_mut()) {
            for key in ["stage", "exit", "say"] {
                scene.remove(key);
            }
            scene.insert("sprite".into(), "someone else".into());
        }
    }
    let mut db = Store::open(&tmp.path().join("db"))?;
    let id = db.import_bytes(&serde_json::to_vec(&old)?, "Cast", false)?;
    let plan = db.preview_update(id, new.clone())?;
    assert_eq!(plan.counts, [old.entries.len(), 0, 0, 0, 0]);
    db.apply_update(id, new, &plan.token)?;
    let now = db.project(id)?;
    let line = now.entries.iter().find(|e| e.text == "You came.").unwrap();
    assert_eq!(line.translation, "Dịch You came.");
    assert_eq!(line.extra["scene"]["stage"][1]["show"], "mai");
    // Reading the same game again with the same version changes nothing.
    let again = localize_adapters::text::extract(&root, "renpy", "en", "vi")?;
    let refused = db.preview_update(id, again).err().unwrap().to_string();
    assert_eq!(refused, "Bản game chưa thay đổi.");
    Ok(())
}
/// Up to Beta 10 a renamed speaker kept a line out of the language columns.
#[test]
fn reading_an_mz_game_again_fills_the_columns_and_keeps_a_translation(
) -> localize_adapters::Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?.join("Village");
    fs::create_dir_all(root.join("js"))?;
    fs::write(root.join("js/rmmz_core.js"), "")?;
    for (folder, title, who, texts) in [
        ("data", "村", "村長", ["うむ。", "行け。", "うむ。"]),
        ("data_en", "Village", "Chief", ["Hm.", "Go.", "Right."]),
    ] {
        let list: Vec<_> = texts
            .iter()
            .flat_map(|t| {
                [
                    json!({"code":101,"indent":0,"parameters":["",0,0,2,who]}),
                    json!({"code":401,"indent":0,"parameters":[t]}),
                ]
            })
            .collect();
        fs::create_dir_all(root.join(folder))?;
        fs::write(
            root.join(folder).join("System.json"),
            json!({"gameTitle":title}).to_string(),
        )?;
        fs::write(
            root.join(folder).join("Map001.json"),
            json!({"events":[null,{"id":1,"name":"","note":"","pages":[{"conditions":{},"list":list}]}]})
                .to_string(),
        )?;
    }
    let read = || -> localize_adapters::Result<_> {
        let mut p = localize_adapters::extract(&root, "rpgmaker_mz", "ja", "vi")?;
        localize_adapters::parallel::attach(&root, &mut p.entries, "ja");
        Ok(p)
    };
    let mut old = read()?;
    for (i, e) in old.entries.iter_mut().enumerate() {
        e.translation = format!("Dịch {i}");
        e.reviewed = true;
        if e.file.ends_with("Map001.json") {
            e.extra.remove("parallel");
        }
    }
    let mut db = Store::open(&tmp.path().join("db"))?;
    let id = db.import_bytes(&serde_json::to_vec(&old)?, "Village", false)?;
    let new = read()?;
    let plan = db.preview_update(id, new.clone())?;
    // Equal lines stay apart by their place, so none has to be checked again.
    assert_eq!(plan.counts, [old.entries.len(), 0, 0, 0, 0]);
    db.apply_update(id, new, &plan.token)?;
    let now = db.project(id)?;
    for (a, b) in old.entries.iter().zip(&now.entries) {
        assert_eq!((&a.id, &a.translation), (&b.id, &b.translation));
        assert!(b.reviewed && !b.needs_review);
    }
    let right = now.entries.iter().filter(|e| e.text == "うむ。").nth(1);
    assert_eq!(right.unwrap().extra["parallel"]["en"], "Right.");
    assert!(db.preview_update(id, read()?).is_err());
    Ok(())
}
