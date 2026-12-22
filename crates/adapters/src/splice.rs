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
    replacements.sort_by_key(|x| x.0);
    let mut out = String::with_capacity(input.len());
    let mut cursor = 0;
    for (start, end, value) in replacements {
        out.push_str(&input[cursor..start]);
        out.push_str(&value);
        cursor = end;
    }
    out.push_str(&input[cursor..]);
    if serde_json::from_str::<Value>(out.trim_start_matches('\u{feff}'))? != expected {
        return Err("Cấu trúc JSON thay đổi ngoài phạm vi bản dịch.".into());
    }
    Ok(out)
}
