//! Exercise a locally supplied copy. Never run scripts, executables or plugins.
use kenrori_localize::{scan, Library};
use localize_store::Result;
use std::path::Path;
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let root = &std::path::absolute(Path::new(&args[1]))?;
    let engine = &args[2];
    let temp = tempfile::tempdir()?;
    let mut db = Library::open(&temp.path().join("lib"))?;
    let hit = scan(root)?
        .into_iter()
        .find(|h| h.engine == *engine)
        .ok_or("Không nhận diện được")?;
    let target = args.get(4).map(String::as_str).unwrap_or("vi");
    let id = db.extract_game(&hit, &args[3], target)?;
    let view = db.open_project(id)?;
    println!("{engine}: {} segments", view.entries.len());
    if matches!(engine.as_str(), "renpy" | "tyrano" | "kirikiri" | "vnm") {
        let indexed = db.media(id, root)?;
        let marked = view
            .entries
            .iter()
            .filter(|e| e.extra.contains_key("scene"))
            .count();
        let count = |key: &str| {
            view.entries
                .iter()
                .filter(|e| e.extra.get("scene").and_then(|s| s.get(key)).is_some())
                .count()
        };
        let mut decoded = 0;
        for (i, a) in indexed.files.iter().enumerate().take(60) {
            if a.mime.starts_with("image/") && indexed.load(i)?["uri"].as_str().is_some() {
                decoded += 1
            }
        }
        println!("{marked} with cues, {} backgrounds, {} jumps, {} assets, {decoded} images read, layout {:?}",count("bg"),count("jump"),indexed.files.len(),indexed.layout);
    }
    println!("Coverage {}", view.studio["coverage"]);
    let languages = view.studio["locales"].as_array().unwrap();
    if matches!(
        engine.as_str(),
        "renpy" | "cocos2dx" | "html5" | "gamemaker"
    ) {
        assert!(!languages.is_empty());
        for lang in languages {
            db.configure(
                id,
                serde_json::from_value(serde_json::json!({"locales":[lang]}))?,
            )?;
            let view = db.open_project(id)?;
            println!(
                "{lang}: {} aligned",
                view.studio["columns"][0]["rows"].as_object().unwrap().len()
            );
        }
    }
    if engine == "rpgmaker_mv" {
        let e = view
            .entries
            .iter()
            .find(|e| e.kind != "ui" && e.text.chars().all(|c| c.is_alphabetic() || c == ' '))
            .ok_or("Thiếu câu thử")?;
        let edit = serde_json::json!({"action":"save","edits":[{"id":e.id,"translation":"Đối chiếu bản thử","reviewed":true,"revision":e.revision}]});
        db.editor(id, serde_json::from_value(edit)?)?;
        let trial = db.build_trial(id, root, temp.path())?;
        let patched = localize_adapters::extract(&trial, engine, &args[3], target)?;
        assert!(patched
            .entries
            .iter()
            .any(|r| r.id == e.id && r.text == "Đối chiếu bản thử"));
        let patch = db.package(id, "test", "Local only", true, true)?;
        assert_eq!(patch.edits.len(), 1);
        let copy = temp.path().join("game");
        std::fs::create_dir_all(&copy)?;
        for dir in ["data", "js"] {
            std::fs::create_dir_all(copy.join(dir))?;
            for f in std::fs::read_dir(root.join(dir))? {
                let f = f?;
                if !f.file_type()?.is_file() {
                    return Err("Cần bản sao chỉ có dữ liệu mẫu.".into());
                }
                std::fs::copy(f.path(), copy.join(dir).join(f.file_name()))?;
            }
        }
        let before = std::fs::read(copy.join(&e.file))?;
        localize_patcher::install(&copy, &patch)?;
        assert_ne!(std::fs::read(copy.join(&e.file))?, before);
        localize_patcher::remove(&copy)?;
        assert_eq!(std::fs::read(copy.join(&e.file))?, before);
        println!("Trial, install, remove and byte comparisons passed");
    }
    Ok(())
}
