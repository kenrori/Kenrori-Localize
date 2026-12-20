use kenrori_localize::Library;
use serde_json::json;

#[test]
fn manual_default_and_secret_isolation() {
    let dir = tempfile::tempdir().unwrap();
    let mut lib = Library::open(&dir.path().join("test.db")).unwrap();
    let raw = json!({"engine":"tyrano","root":"private/path","source_lang":"en","target_lang":"vi","entries":[{"id":"one","text":"Heal 100 HP","file":"game.ks"},{"id":"two","text":"Private","file":"game.ks"}]});
    let id = lib
        .import(&serde_json::to_vec(&raw).unwrap(), "demo", false)
        .unwrap();
    for provider in ["", "off", "https://example.com"] {
        assert!(lib.ai_request(id, "one", 0, provider, "model").is_err());
    }
    assert!(lib.ai_request(id, "one", 1, "ollama", "model").is_err());
    let request = lib.ai_request(id, "one", 0, "ollama", "model").unwrap();
    let body = request.payload().to_string();
    assert!(
        body.contains("Heal 100 HP") && !body.contains("Private") && !body.contains("private/path")
    );
    assert!(request
        .suggestion(&json!({"message":{"content":"Hồi 150 HP"}}))
        .is_err());
    let err = request
        .suggestion(&json!({"error":"secret-test-string"}))
        .unwrap_err();
    assert!(!err.to_string().contains("secret-test-string"));
    let text = request
        .suggestion(&json!({"message":{"content":"Hồi 100 HP"}}))
        .unwrap();
    assert_eq!(text, "Hồi 100 HP");
    assert!(lib.open_project(id).unwrap().entries[0]
        .translation
        .is_empty());
}
