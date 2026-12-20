use kenrori_localize::{scan, Bridge, Library};
use localize_store::Result;
use std::{
    fs,
    io::{Read, Write},
    net::TcpStream,
    sync::{Arc, Mutex},
};
#[test]
fn capture_only_token_scope_repeat_manual_edit_and_shutdown() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    fs::create_dir(root.join("Tiny_Data"))?;
    fs::write(root.join("Tiny_Data/globalgamemanagers"), "game")?;
    fs::write(root.join("Tiny_Data/only.bundle"), b"UnityFS\0bad")?;
    let db = root.join("library.db");
    let mut app = Library::open(&db)?;
    let id = app.extract_game(&scan(tmp.path())?[0], "ja", "vi")?;
    assert!(app.open_project(id)?.entries.is_empty());
    let app = Arc::new(Mutex::new(app));
    let mut bridge = Bridge::start(app.clone(), &root, id, None)?;
    let cfg = root.join("BepInEx/config/AutoTranslatorConfig.ini");
    let config = fs::read_to_string(&cfg)?;
    let url = config
        .lines()
        .find_map(|l| l.strip_prefix("Url=http://"))
        .unwrap();
    let (host, path) = url.split_once('/').unwrap();
    let ask = |route: &str| -> Result<String> {
        let mut stream = TcpStream::connect(host)?;
        write!(
            stream,
            "GET /{route}?from=ja&to=vi&text=New%20line HTTP/1.1\r\nHost: {host}\r\n\r\n"
        )?;
        let mut output = String::new();
        stream.read_to_string(&mut output)?;
        Ok(output)
    };
    assert!(ask("xunity/wrong")?.starts_with("HTTP/1.1 404"));
    assert!(ask(path)?.starts_with("HTTP/1.1 204"));
    let mut rows: localize_store::Bundle =
        serde_json::from_slice(&app.lock().unwrap().export_rows(id)?)?;
    assert_eq!(rows.rows.len(), 1);
    assert_eq!(rows.rows[0].text, "New line");
    rows.rows[0].translation = "Câu mới".into();
    app.lock()
        .unwrap()
        .import_rows(id, &serde_json::to_vec(&rows)?)?;
    assert!(ask(path)?.ends_with("Câu mới"));
    assert_eq!(bridge.count(), 1);
    bridge.stop()?;
    assert!(!cfg.exists());
    assert!(TcpStream::connect(host).is_err());
    let reopened = Library::open(&db)?;
    let projects = reopened.list()?;
    let report = projects[0].unity_scan.as_ref().unwrap();
    assert_eq!(report.skipped, 1);
    assert_eq!(report.details[0].file, "Tiny_Data/only.bundle");
    assert_eq!(reopened.open_project(id)?.entries[0].translation, "Câu mới");
    Ok(())
}
