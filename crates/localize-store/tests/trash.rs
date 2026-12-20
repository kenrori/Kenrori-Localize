use localize_store::{Dictionary, Edit, Result, Store, TrashAction::*, TrashItem};
use rusqlite::{params, Connection};
use serde_json::json;
use std::fs;
use uuid::Uuid;

fn item(store: &Store, id: Uuid) -> TrashItem {
    let p = store
        .list()
        .unwrap()
        .into_iter()
        .find(|p| p.id == id)
        .unwrap();
    TrashItem {
        id,
        trash_token: p.trash_token,
    }
}

#[test]
fn restored_projects_keep_all_payload_and_never_touch_external_files() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    let path = dir.join("library.sqlite");
    let input = dir.join("Game.json");
    let raw = serde_json::to_vec(
        &json!({"engine":"tyrano","root":dir,"source_lang":"zh-CN","target_lang":"vi",
        "entries":[{"id":"k","file":"story.ks","text":"你好"},{"id":"s","file":"story.ks","text":"隐藏","skip":true}]}),
    )?;
    fs::write(&input, &raw)?;
    for name in ["story.ks", "save.dat", "patch.json"] {
        fs::write(dir.join(name), name)?;
    }
    let mut db = Store::open(&path)?;
    let id = db.import(&input, false)?;
    let other = db.import(&input, true)?;
    let summary = |s: &Store| s.list().unwrap().into_iter().find(|p| p.id == id).unwrap();
    let before = summary(&db);
    assert!(before.storage_bytes > raw.len() as u64);
    assert_eq!(before.total, 1);
    db.set_flags(id, true, true)?;
    db.resume(id, "story.ks", "k")?;
    let mut dict = Dictionary::default();
    dict.terms.insert("你好".into(), "Xin chào".into());
    db.set_dictionary(id, &dict)?;
    let edit = Edit {
        id: "k".into(),
        revision: 0,
        translation: "Xin chào".into(),
        reviewed: true,
    };
    db.edit(id, std::slice::from_ref(&edit))?;
    let original = db.project(id)?;
    let saved = summary(&db);
    assert!(saved.storage_bytes > before.storage_bytes);
    let exported = serde_json::to_vec(&db.export(id)?)?;
    fs::write(dir.join("translations.json"), &exported)?;
    db.change_trash(Move, &[item(&db, id)])?;
    drop(db);
    let mut db = Store::open(&path)?;
    let trashed = item(&db, id);
    assert!(trashed.trash_token.is_some());
    assert!(summary(&db).trashed_at.is_some());
    assert_eq!(summary(&db).storage_bytes, saved.storage_bytes);
    assert!(db.project(id).is_err());
    assert!(db.set_flags(id, false, false).is_err());
    assert!(db.set_dictionary(id, &Dictionary::default()).is_err());
    assert!(db.resume(id, "story.ks", "k").is_err());
    assert!(db.correct_source(id, "zh-CN", "en").is_err());
    assert!(db
        .edit(
            id,
            &[Edit {
                revision: 1,
                ..edit
            }]
        )
        .is_err());
    assert!(db.undo(id).is_err());
    assert!(db.import(&input, false).is_err());
    db.change_trash(Restore, &[trashed])?;
    assert!(summary(&db).pinned && summary(&db).archived);
    assert_eq!(summary(&db).last_id, "k");
    assert_eq!(summary(&db).reviewed, 1);
    assert_eq!(db.dictionary(id)?, dict);
    assert_eq!(db.project(id)?, original);
    assert_eq!(db.source(id)?, raw);
    assert_eq!(db.undo(id)?[0].translation, "");
    db.change_trash(Move, &[item(&db, id)])?;
    db.change_trash(Purge, &[item(&db, id)])?;
    drop(db);
    let db = Store::open(&path)?;
    assert_eq!(db.count()?, 1);
    assert!(db.project(id).is_err());
    assert_eq!(db.source(other)?, raw);
    assert_eq!(db.project(other)?.entries[0].translation, "");
    assert_eq!(fs::read(&input)?, raw);
    assert_eq!(fs::read(dir.join("translations.json"))?, exported);
    for name in ["story.ks", "save.dat", "patch.json"] {
        assert_eq!(fs::read(dir.join(name))?, name.as_bytes());
    }
    Ok(())
}

#[test]
fn atomic_batches_stale_confirmations_and_immutable_snapshots() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let path = tmp.path().join("projects.db");
    let mut db = Store::open(&path)?;
    let raw = include_bytes!("fixtures/v031.json");
    let a = db.import_bytes(raw, "Game", false)?;
    let b = db.import_bytes(raw, "Game", true)?;
    let two = [item(&db, a), item(&db, b)];
    let conn = Connection::open(&path)?;
    let snapshot = Uuid::new_v4().to_string();
    let old = db
        .list()?
        .into_iter()
        .find(|p| p.id == a)
        .unwrap()
        .storage_bytes;
    conn.execute("INSERT INTO snapshots(id,project,build,digest,data) VALUES(?1,?2,'game','digest',zeroblob(8192))",params![snapshot,a.to_string()])?;
    assert!(
        db.list()?
            .into_iter()
            .find(|p| p.id == a)
            .unwrap()
            .storage_bytes
            >= old + 8192
    );
    assert!(conn
        .execute("DELETE FROM projects WHERE id=?", [a.to_string()])
        .is_err());
    assert!(db.change_trash(Move, &[]).is_err());
    assert!(db.change_trash(Purge, &two).is_err());
    assert!(db.change_trash(Restore, &two).is_err());
    assert!(db.change_trash(Move, &[two[0], two[0]]).is_err());
    assert!(db
        .change_trash(
            Move,
            &[
                two[0],
                TrashItem {
                    id: Uuid::new_v4(),
                    trash_token: None
                }
            ]
        )
        .is_err());
    assert!(db.project(a).is_ok());
    db.change_trash(Move, &two)?;
    let stale = [item(&db, a), item(&db, b)];
    assert!(db.change_trash(Purge, &two).is_err());
    assert!(conn.execute("DELETE FROM snapshots", []).is_err());
    assert!(conn
        .execute("UPDATE snapshots SET build='changed'", [])
        .is_err());
    db.change_trash(Restore, &stale)?;
    assert_eq!(db.history(a)?.len(), 1);
    db.change_trash(Move, &two)?;
    let fresh = [item(&db, a), item(&db, b)];
    assert!(db.change_trash(Purge, &[fresh[0], stale[1]]).is_err());
    assert_eq!(db.count()?, 2);
    assert_eq!(
        conn.query_row("SELECT count(*) FROM snapshots", [], |r| r
            .get::<_, usize>(0))?,
        1
    );
    conn.execute_batch("CREATE TRIGGER fail_batch BEFORE DELETE ON projects WHEN (SELECT COUNT(*) FROM projects)=1 BEGIN SELECT RAISE(ABORT,'test rollback'); END;")?;
    assert!(db.change_trash(Purge, &fresh).is_err());
    assert_eq!(db.count()?, 2);
    conn.execute_batch("DROP TRIGGER fail_batch")?;
    db.change_trash(Purge, &fresh)?;
    for table in ["projects", "segments", "changes", "snapshots"] {
        assert_eq!(
            conn.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r
                .get::<_, usize>(0))?,
            0
        );
    }
    assert_eq!(
        conn.query_row("SELECT count(*) FROM pragma_foreign_key_check", [], |r| {
            r.get::<_, usize>(0)
        })?,
        0
    );
    db.import_bytes(raw, "Game", false)?;
    Ok(())
}
