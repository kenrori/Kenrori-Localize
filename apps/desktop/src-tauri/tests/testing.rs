use kenrori_localize::Library;
use localize_store::{Result, Studio};
use serde_json::{json, Value};
#[test]
fn guided_mode_is_local_and_grades_expire_on_change() -> Result<()> {
    let t = tempfile::tempdir()?;
    let path = t.path().join("library.sqlite");
    let mut app = Library::open(&path)?;
    let raw = json!({"engine":"renpy","build_id":"f".repeat(64),"source_lang":"ja","target_lang":"vi","entries":[
 {"file":"game/main.rpy","id":"a","speaker":"Mei","text":"こんにちは","parallel":{"en":"Hello","zh":"你好"},"translation":"Chào bạn","reviewed":true},
 {"file":"game/main.rpy","id":"b","speaker":"Mei","text":"またね","parallel":{"en":"See you","zh":"再见"}}]});
    let id = app.import(&serde_json::to_vec(&raw)?, "Game", false)?;
    let plan = app.prepare_translation(id)?;
    assert_eq!(plan["characters"], 1);
    assert_eq!(plan["locales"], json!(["en", "zh"]));
    assert_eq!(app.testing(id, None)?["pending"], 0);
    let task = app.task(id, Some("b"), Some(0), true)?;
    assert!(task.extra["reviewedStyleExamples"].is_null());
    let mut cfg: Studio = serde_json::from_value(app.open_project(id)?.studio["settings"].clone())?;
    cfg.examples = true;
    app.configure(id, cfg)?;
    assert_eq!(
        app.task(id, Some("b"), Some(0), true)?.extra["reviewedStyleExamples"][0][1],
        "Chào bạn"
    );
    assert_eq!(app.task(id, Some("b"), Some(0), false)?.extra, Value::Null);
    let before = app.testing(id, None)?;
    assert_eq!(before["grade"], "Bronze");
    let key = before["digest"].as_str().unwrap();
    assert!(app
        .testing(id, Some((key.into(), [false, true, false, false])))
        .is_err());
    assert_eq!(
        app.testing(id, Some((key.into(), [true; 4])))?["grade"],
        "Gold"
    );
    let edit = json!({"action":"save","edits":[{"id":"b","revision":0,"translation":"Hẹn gặp lại","reviewed":true}]});
    app.editor(id, serde_json::from_value(edit)?)?;
    assert!(app.testing(id, Some((key.into(), [true; 4]))).is_err());
    assert_eq!(app.testing(id, None)?["grade"], "Bronze");
    let key = app.testing(id, None)?["digest"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(
        app.testing(id, Some((key, [true; 4])))?["grade"],
        "Platinum"
    );
    let digest = "0".repeat(64);
    app.editor(
        id,
        serde_json::from_value(
            json!({"action":"layers","digest":digest,"data":[{"target":"abc"}]}),
        )?,
    )?;
    drop(app);
    let mut app = Library::open(&path)?;
    assert_eq!(
        app.editor(
            id,
            serde_json::from_value(json!({"action":"layers","digest":digest}))?
        )?[0]["target"],
        "abc"
    );
    assert_eq!(app.testing(id, None)?["grade"], "Platinum");
    Ok(())
}
