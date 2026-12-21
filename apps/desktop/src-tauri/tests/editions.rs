use kenrori_localize::Library;
use localize_store::Result;
use serde_json::{json, Value};
#[test]
fn isolated_editions_fallback_and_qa() -> Result<()> {
    let root = tempfile::tempdir()?;
    let mut lib = Library::open(&root.path().join("db"))?;
    let id = lib.import(
        &serde_json::to_vec(
            &json!({"engine":"renpy","source_lang":"ja","target_lang":"vi","entries":[
            {"id":"one","text":"セーブ","translation":"Lưu","file":"a","parallel":{"en":"Save"}},
            {"id":"two","text":"冒険 3","file":"a","parallel":{"en":"Quest 4","fr":"Jeu 3"}},
            {"id":"three","text":"こんにちは","file":"a","parallel":{"en":"Hello","fr":"Bonjour"}}
            ]}),
        )?,
        "Cảnh",
        false,
    )?;
    lib.configure(
        id,
        serde_json::from_value(json!({"locales":["en","fr"],"fallback":["local-en","local-fr"]}))?,
    )?;
    let exported: Value = serde_json::from_slice(&lib.catalog(id, "json", false)?)?;
    assert_eq!(exported, json!({"one":"Lưu","two":"Jeu 3","three":"Hello"}));
    assert_eq!(lib.open_project(id)?.entries[1].translation, "");
    assert_eq!(
        lib.open_project(id)?.studio["coverage"]["en"],
        json!([2, 1])
    );
    assert_eq!(lib.resolve(id, true)?.entries[2].translation, "");
    let alt = lib.edition(id, "fr")?;
    assert!(lib.edition(id, "FR").is_err() && lib.edition(id, "ja").is_err());
    assert_eq!(lib.open_project(alt)?.entries[0].translation, "");
    assert_eq!(
        lib.open_project(id)?.studio["editions"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert!(String::from_utf8(lib.catalog(alt, "po", false)?)?.contains("Language: fr"));
    Ok(())
}
