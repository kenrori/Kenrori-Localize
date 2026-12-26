//! Parse only the data array produced by MV/MZ. Never interpret a script.
use super::*;
pub const FILE: &str = "js/plugins.js";

pub fn label(key: &str, value: &Value) -> bool {
    let Some(text) = value.as_str() else {
        return false;
    };
    let k = key.to_ascii_lowercase().replace([' ', '_', '-'], "");
    (matches!(
        k.as_str(),
        "text"
            | "label"
            | "title"
            | "caption"
            | "help"
            | "description"
            | "message"
            | "helptext"
            | "buttontext"
            | "displayname"
            | "commandname"
    ) || k.starts_with("textsrpg")
        || k.ends_with("label")
        || k.ends_with("message")
        || matches!(
            key,
            "textFinishPrepare"
                | "textFormation"
                | "textPosition"
                | "textPrepareEvent"
                | "textExchange"
                | "textStatus"
                | "textRemove"
                | "textTurn"
                | "textBattlerNumber"
        ))
        && key
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, ' ' | '_' | '-'))
        && text.chars().any(char::is_alphabetic)
        && !matches!(text, "true" | "false" | "null" | "undefined")
        && !text.trim_start().starts_with(['{', '[', '"'])
        && !["=>", "function(", ".png", ".ogg", ".js", "$game", "http:"]
            .iter()
            .any(|s| text.contains(s))
}

pub(super) fn data(input: &str) -> Option<(&str, &str, &str)> {
    let (prefix, tail) = input.split_once("var $plugins")?;
    if !prefix
        .trim_start_matches('\u{feff}')
        .lines()
        .all(|s| s.trim().is_empty() || s.trim_start().starts_with("//"))
    {
        return None;
    }
    let array = tail.trim_start().strip_prefix('=')?.trim_start();
    let body = array.trim_end().trim_end_matches(';').trim_end();
    if !body.starts_with('[') || !body.ends_with(']') {
        return None;
    }
    let start = input.len() - array.len();
    Some((&input[..start], body, &input[start + body.len()..]))
}
/// Settings of the plugins that are switched on, with their place in the list.
pub fn enabled(input: &str) -> Vec<(usize, Value)> {
    let items = data(input).and_then(|(_, raw, _)| serde_json::from_str::<Vec<Value>>(raw).ok());
    let items = items.unwrap_or_default().into_iter().enumerate();
    items
        .filter(|(_, p)| p["status"] == true)
        .map(|(i, mut p)| (i, p["parameters"].take()))
        .collect()
}
pub fn collect(input: &str) -> Result<Vec<Entry>> {
    let (_, raw, _) = data(input).ok_or("Cấu hình plugin không phải mảng JSON.")?;
    let items: Vec<Value> = serde_json::from_str(raw)?;
    let mut out = vec![];
    for (i, p) in items.iter().enumerate() {
        if p["status"] != true {
            continue;
        }
        if let Some(params) = p["parameters"].as_object() {
            for (key, v) in params {
                if !label(key, v) {
                    continue;
                }
                let path = format!("/{i}/parameters/{key}");
                out.push(Entry {
                    id: format!("{FILE}:{path}"),
                    file: FILE.into(),
                    text: v.as_str().unwrap().into(),
                    translation: String::new(),
                    speaker: String::new(),
                    kind: "plugin".into(),
                    loc: json!([path]),
                    skip: false,
                    reviewed: false,
                    needs_review: false,
                    revision: 0,
                    extra: BTreeMap::from([("context".into(), json!([p["name"], key]))]),
                })
            }
        }
    }
    Ok(out)
}
pub fn patch(input: &str, rows: &[&Entry]) -> Result<String> {
    let (pre, body, post) = data(input).ok_or("Sai dạng plugins.js")?;
    if rows.iter().any(|e| {
        !label(
            e.loc[0]
                .as_str()
                .unwrap_or("")
                .rsplit('/')
                .next()
                .unwrap_or(""),
            &json!(e.translation),
        ) || e.translation.contains(['\u{2028}', '\u{2029}'])
    }) {
        return Err("Nhãn plugin cần là văn bản thuần.".into());
    }
    let json = splice::patch(body, rows)?;
    Ok(format!("{pre}{json}{post}"))
}
