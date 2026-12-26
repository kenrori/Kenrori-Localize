//! Borrow raw JSON tokens to preserve whitespace, escapes, BOM, CRLF and key order.
use super::Result;
use localize_core::Entry;
use serde_json::{value::RawValue, Value};
use std::collections::BTreeMap;

pub(super) fn locate<'a>(
    node: &'a RawValue,
    path: &str,
    spans: &mut BTreeMap<String, &'a str>,
) -> Result<()> {
    let raw = node.get();
    match raw.as_bytes().first() {
        Some(b'{') => {
            let children: BTreeMap<String, &RawValue> = serde_json::from_str(raw)?;
            for (key, value) in children {
                let escaped = key.replace('~', "~0").replace('/', "~1");
                locate(value, &format!("{path}/{escaped}"), spans)?;
            }
        }
        Some(b'[') => {
            let children: Vec<&RawValue> = serde_json::from_str(raw)?;
            for (index, value) in children.into_iter().enumerate() {
                locate(value, &format!("{path}/{index}"), spans)?;
            }
        }
        Some(b'"') => {
            spans.insert(path.into(), raw);
        }
        _ => {}
    }
    Ok(())
}

pub fn patch(input: &str, rows: &[&Entry]) -> Result<String> {
    let raw = input.trim_start_matches('\u{feff}');
    let mut expected: Value = serde_json::from_str(raw)?;
    let mut spans = BTreeMap::new();
    locate(serde_json::from_str(raw)?, "", &mut spans)?;
    let mut replacements = Vec::new();
    for e in rows {
        for target in e.loc.as_array().ok_or("Vị trí câu không hợp lệ")? {
            let path = target.as_str().ok_or("Thiếu đường dẫn JSON")?;
            let token = spans.remove(path).ok_or("Vị trí trùng hoặc sai")?;
            let cell = expected.pointer_mut(path).ok_or("Thiếu câu")?;
            let replaced =
                super::script::rewritten(e, cell.as_str().ok_or("Thiếu chuỗi")?, &e.translation)?;
            *cell = Value::String(replaced.clone());
            let start = token.as_ptr() as usize - input.as_ptr() as usize;
            replacements.push((
                start,
                start + token.len(),
                serde_json::to_string(&replaced)?,
            ));
        }
    }
    let out = apply(input, replacements);
    if serde_json::from_str::<Value>(out.trim_start_matches('\u{feff}'))? != expected {
        return Err("Cấu trúc JSON thay đổi ngoài phạm vi bản dịch.".into());
    }
    Ok(out)
}
/// Put new text in place of parts that do not overlap.
pub(super) fn apply(input: &str, mut parts: Vec<(usize, usize, String)>) -> String {
    parts.sort_by_key(|x| x.0);
    let mut out = String::with_capacity(input.len());
    let mut cursor = 0;
    for (start, end, value) in parts {
        out.push_str(&input[cursor..start]);
        out.push_str(&value);
        cursor = end;
    }
    out.push_str(&input[cursor..]);
    out
}
/// The commands of every event list, by the path of the list.
fn commands<'a>(
    node: &'a RawValue,
    path: &str,
    lists: &mut BTreeMap<String, Vec<&'a str>>,
) -> Result<()> {
    let raw = node.get();
    match raw.as_bytes().first() {
        Some(b'{') => {
            let children: BTreeMap<String, &RawValue> = serde_json::from_str(raw)?;
            for (key, value) in children {
                if matches!(key.as_str(), "events" | "pages" | "list") {
                    commands(value, &format!("{path}/{key}"), lists)?;
                }
            }
        }
        Some(b'[') => {
            let children: Vec<&RawValue> = serde_json::from_str(raw)?;
            if path.ends_with("/list") {
                lists.insert(path.into(), children.iter().map(|c| c.get()).collect());
                return Ok(());
            }
            for (index, value) in children.into_iter().enumerate() {
                commands(value, &format!("{path}/{index}"), lists)?;
            }
        }
        _ => {}
    }
    Ok(())
}
/// Commands `from..to` of an event list make room for others.
pub(super) struct Swap {
    pub list: String,
    pub from: usize,
    pub to: usize,
    pub with: Vec<Value>,
}
/// Set strings by their path and swap commands. All else keeps its bytes.
pub(super) fn rewrite(
    input: &str,
    texts: &BTreeMap<String, String>,
    swaps: &[Swap],
) -> Result<String> {
    let raw = input.trim_start_matches('\u{feff}');
    let mut expected: Value = serde_json::from_str(raw)?;
    let mut spans = BTreeMap::new();
    locate(serde_json::from_str(raw)?, "", &mut spans)?;
    let mut lists = BTreeMap::new();
    commands(serde_json::from_str(raw)?, "", &mut lists)?;
    let offset = |s: &str| s.as_ptr() as usize - input.as_ptr() as usize;
    let mut parts = vec![];
    for (path, text) in texts {
        let token = spans.get(path).ok_or("Vị trí câu không hợp lệ")?;
        *expected.pointer_mut(path).ok_or("Thiếu câu")? = Value::String(text.clone());
        let start = offset(token);
        parts.push((start, start + token.len(), serde_json::to_string(text)?));
    }
    // The last ones first, so that the numbers of the others stay right.
    let mut order: Vec<_> = swaps.iter().collect();
    order.sort_by_key(|s| std::cmp::Reverse(s.from));
    for s in order {
        let list = lists.get(&s.list).ok_or("Thiếu sự kiện")?;
        let all = expected.pointer_mut(&s.list).and_then(Value::as_array_mut);
        let all = all.ok_or("Thiếu sự kiện")?;
        if s.from >= s.to || s.to > list.len() || s.with.is_empty() {
            return Err("Sai vị trí lệnh sự kiện".into());
        }
        all.splice(s.from..s.to, s.with.iter().cloned());
        let last = list[s.to - 1];
        let with: Vec<_> = s.with.iter().map(Value::to_string).collect();
        parts.push((
            offset(list[s.from]),
            offset(last) + last.len(),
            with.join(","),
        ));
    }
    let out = apply(input, parts);
    if serde_json::from_str::<Value>(out.trim_start_matches('\u{feff}'))? != expected {
        return Err("Cấu trúc JSON thay đổi ngoài phạm vi bản dịch.".into());
    }
    Ok(out)
}
