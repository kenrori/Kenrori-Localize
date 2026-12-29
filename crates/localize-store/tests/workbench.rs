use localize_store::{Edit, Result, Store};
use serde_json::json;
#[test]
fn migrate_eight_page_and_back_up_without_losing_edits() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("test.sqlite");
    let mut db = Store::open(&path)?;
    let entries:Vec<_>=(0..208).map(|n|json!({"id":n.to_string(),"file":"line.rpy","speaker":"Lan","text":format!("Test {n}")})).collect();
    let raw = serde_json::to_vec(
        &json!({"engine":"renpy","entries":entries,"source_lang":"en","target_lang":"vi"}),
    )?;
    let id = db.import_bytes(&raw, "qa", false)?;
    db.edit(
        id,
        &[Edit {
            id: "1".into(),
            revision: 0,
            translation: "Thử 1".into(),
            reviewed: true,
        }],
    )?;
    drop(db);
    rusqlite::Connection::open(&path)?.execute_batch(
        "DROP TABLE workbench;DROP INDEX reviewed_examples;PRAGMA user_version=8;",
    )?;
    let db = Store::open(&path)?;
    let (items, next) = db.page(id, 0, "", |e| e.todo())?;
    assert_eq!(items.len(), 100);
    assert_eq!(next, Some(101));
    assert_eq!(db.page(id, 101, "", |_| true)?.0[0].id, "101");
    assert_eq!(db.page(id, 0, "Thử", |_| true)?.0.len(), 1);
    assert_eq!(db.examples(id, &items[1])?.len(), 1);
    assert!(db.examples(id, &items[0])?.is_empty());
    assert!(db
        .note(id, "art", Some(&json!({"apiKey":"redacted"})))
        .is_err());
    db.note(id, "art", Some(&json!(["A"])))?;
    let copy = Store::open(&dir.path().join(db.backup_library()?))?;
    assert_eq!(copy.note(id, "art", None)?, json!(["A"]));
    assert!(copy.row(id, "1")?.reviewed);
    assert_eq!(copy.source(id)?, raw);
    Ok(())
}

#[test]
fn recovery_checks_the_entire_row_and_never_commits_a_draft() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("library.sqlite");
    let mut db = Store::open(&path)?;
    let data = json!({"engine":"renpy","source_lang":"en","target_lang":"vi","entries":[{"file":"game/a.rpy","text":"Hello","id":"a"}]});
    let id = db.import_bytes(&serde_json::to_vec(&data)?, "a", false)?;
    db.quick_draft(id, Some(("a".into(), 0, "Chào bạn".into())), false)?;
    drop(db);
    let mut db = Store::open(&path)?;
    let incoming = db.quick_draft(id, None, false)?;
    assert_eq!(incoming["conflict"], false);
    assert_eq!(incoming["draft"], "Chào bạn");
    assert_eq!(db.project(id)?.entries[0].translation, "");
    db.edit(
        id,
        &[Edit {
            id: "a".into(),
            revision: 0,
            translation: "Xin chào".into(),
            reviewed: true,
        }],
    )?;
    assert_eq!(db.quick_draft(id, None, false)?["conflict"], true);
    assert!(db
        .quick_draft(id, Some(("a".into(), 0, "Chào".into())), false)
        .is_err());
    db.quick_draft(id, None, true)?;
    assert_eq!(db.quick_draft(id, None, false)?, serde_json::Value::Null);
    Ok(())
}
