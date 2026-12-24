//! Local test helper. Caller verifies source version and edit provenance before use.
use localize_adapters::{extract, trial, Result};
use localize_store::{Edit, Store};
use std::{collections::BTreeMap, env, fs, path::PathBuf};

fn main() -> Result<()> {
    let args: Vec<PathBuf> = env::args_os().skip(1).map(PathBuf::from).collect();
    let [root, parent, input] = &args[..] else {
        return Err("Cần ba đường dẫn nguồn MZ, nơi lưu tạm và tệp JSON sửa câu.".into());
    };
    let project = extract(root, "rpgmaker_mz", "en", "vi")?;
    let mut changes: BTreeMap<String, String> = serde_json::from_slice(&fs::read(input)?)?;
    let edits: Vec<_> = project
        .entries
        .iter()
        .filter_map(|entry| {
            changes.remove(&entry.id).map(|translation| Edit {
                id: entry.id.clone(),
                revision: entry.revision,
                translation,
                reviewed: true,
            })
        })
        .collect();
    if edits.is_empty() || !changes.is_empty() {
        return Err("Kiểm tra lại danh sách câu.".into());
    }
    let db = tempfile::tempdir()?;
    let path = db.path().join("check.sqlite");
    let mut store = Store::open(&path)?;
    let id = store.import_bytes(&serde_json::to_vec(&project)?, "MZ", false)?;
    store.edit(id, &edits)?;
    drop(store);
    let saved = Store::open(&path)?.project(id)?;
    let out = trial(&saved, root, parent, None)?;
    eprintln!(
        "MZ: {} entries, {} edits",
        project.entries.len(),
        edits.len()
    );
    println!("{}", out.display());
    Ok(())
}
