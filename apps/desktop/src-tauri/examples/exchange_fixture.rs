//! Two processes against a temporary PC library with a real, versioned exchange file.
use kenrori_localize::Library;
use serde_json::{json, Value};
use std::{fs, path::PathBuf};
fn main() -> localize_store::Result<()> {
    let mut args = std::env::args_os().skip(1);
    let dir = PathBuf::from(args.next().unwrap());
    let db = dir.join("pc.sqlite");
    let mut pc = Library::open(&db)?;
    if let Some(file) = args.next() {
        let id = pc.list()?[0].id;
        let bytes = fs::read(file)?;
        let sent: Value = serde_json::from_slice(&fs::read(dir.join("pc.json"))?)?;
        let received: Value = serde_json::from_slice(&bytes)?;
        assert_eq!(sent["project_id"], received["project_id"]);
        assert_eq!(sent["rows"][0]["revision"], received["rows"][0]["revision"]);
        assert_eq!(received["rows"][0]["translation"], "Hồi 100 HP");
        pc.import_rows(id, &bytes)?;
        drop(pc);
        let mut pc = Library::open(&db)?;
        let rows = pc.open_project(id)?.entries;
        assert_eq!(rows[0].revision, 1);
        assert_eq!(rows[0].translation, "Hồi 100 HP");
        assert!(!rows[0].reviewed);
        let mut stale = received.clone();
        stale["rows"][0]["translation"] = json!("Cũ 100 HP");
        stale["rows"][1]["translation"] = json!("Không ghi");
        let conflict = pc.exchange_preview(id, &serde_json::to_vec(&stale)?)?;
        assert_eq!(conflict["conflicts"][0]["pc"], "Hồi 100 HP");
        assert_eq!(conflict["conflicts"][0]["incoming"], "Cũ 100 HP");
        assert_eq!(pc.open_project(id)?.entries, rows);
        for key in ["schema", "project_id", "target"] {
            let mut bad = received.clone();
            bad[key] = json!(9);
            assert!(pc.import_rows(id, &serde_json::to_vec(&bad)?).is_err());
        }
        println!("PC SQLite import, reopen, conflict and atomic rejection OK");
    } else {
        assert!(pc.list()?.is_empty());
        let p = json!({"engine":"tyrano","root":"private/root","source_lang":"en","target_lang":"vi","entries":[{"id":"a","file":"m.ks","text":"Heal 100 HP"},{"id":"b","file":"m.ks","text":"Exit"}]});
        let id = pc.import(&serde_json::to_vec(&p)?, "fixture", false)?;
        fs::write(dir.join("pc.json"), pc.export_rows(id)?)?;
    }
    Ok(())
}
