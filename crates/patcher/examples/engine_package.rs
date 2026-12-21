//! Local-only validation. Write a delta to a fresh path from user-authorized material.
use localize_patcher::{create, Result};
use std::{collections::BTreeMap, fs, io::Write, path::Path};
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let [_, engine, root, pairs, out, rest @ ..] = args.as_slice() else {
        return Err("engine root pairs.json patch.json [font]".into());
    };
    let p = if matches!(engine.as_str(), "rpgmaker_mv" | "rpgmaker_mz") {
        localize_adapters::extract(Path::new(root), engine, "en", "vi")?
    } else {
        localize_adapters::text::extract(
            Path::new(root),
            engine,
            &std::env::var("SAMPLE_SOURCE").unwrap_or_else(|_| "en".into()),
            "vi",
        )?
    };
    let temp = tempfile::tempdir()?;
    let mut db = localize_store::Store::open(&temp.path().join("test.sqlite"))?;
    let id = db.import_bytes(&serde_json::to_vec(&p)?, "sample", false)?;
    let mut bundle = db.export(id)?;
    let mapping: BTreeMap<String, String> = serde_json::from_slice(&fs::read(pairs)?)?;
    for (text, to) in mapping {
        let mut found = false;
        for row in &mut bundle.rows {
            if row.text == text {
                row.translation.clone_from(&to);
                found = true;
            }
        }
        if !found {
            return Err("Thiếu câu đã chọn.".into());
        }
    }
    db.exchange(id, &bundle)?;
    let mut patch = create(&db.project(id)?, "preview", "Kiểm thử cục bộ", true)?;
    if let Some(file) = rest.first().filter(|s| s.as_str() != "--switch") {
        patch = patch.with_font(&fs::read(file)?)?;
    }
    if rest.iter().any(|s| s == "--switch") {
        patch = patch.with_switch()?;
    }
    fs::File::create_new(out)?.write_all(&serde_json::to_vec(&patch)?)?;
    println!("{} entries, {} edits", p.entries.len(), patch.edits.len());
    Ok(())
}
