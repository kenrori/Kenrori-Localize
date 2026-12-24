//! Local harness for tools/verify_mv.py. Only the synthetic event is translated.
use localize_adapters::{extract, trial, Result};
use localize_store::{Edit, Store};
use std::{env, path::PathBuf};

fn main() -> Result<()> {
    let mut args = env::args_os().skip(1);
    let game = PathBuf::from(args.next().ok_or("Thiếu thư mục mẫu")?);
    let parent = PathBuf::from(args.next().ok_or("Thiếu thư mục tạm")?);
    let (engine, label, rows) = match args.next().and_then(|s| s.into_string().ok()).as_deref() {
        None | Some("MV") => ("rpgmaker_mv", "MV", 6),
        Some("MZ") => ("rpgmaker_mz", "MZ", 9),
        _ => return Err("Cần chọn MV hoặc MZ.".into()),
    };
    let project = extract(&game, engine, "en", "vi")?;
    let db = tempfile::tempdir()?;
    let path = db.path().join("trial.sqlite");
    let mut store = Store::open(&path)?;
    let id = store.import_bytes(&serde_json::to_vec(&project)?, label, false)?;
    let edits = project
        .entries
        .iter()
        .map(|row| {
            let text = match row.text.as_str() {
                r"\C[2]Coins: \V[1]" => r"\C[2]Số xu: \V[1]",
                "Enter" => "Đi vào",
                "Return" => "Quay lại",
                "Camp" => "Trại",
                "Gate" => "Cổng",
                "Visit" => "Ghé thăm",
                "Guide" if label == "MZ" => "Hướng dẫn viên",
                _ => return Err("Chỉ dùng dữ liệu tự sinh của phép thử này.".into()),
            };
            Ok(Edit {
                id: row.id.clone(),
                translation: text.into(),
                reviewed: true,
                revision: row.revision,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    assert_eq!(edits.len(), rows);
    store.edit(id, &edits)?;
    drop(store);
    let saved = Store::open(&path)?.project(id)?;
    let out = trial(&saved, &game, &parent, None)?;
    println!("{}", out.display());
    Ok(())
}
