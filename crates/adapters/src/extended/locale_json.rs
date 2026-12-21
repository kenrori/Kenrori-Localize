//! Locale files are language slots. Patch only the chosen source slot.
//! Other languages serve as references by matching exact JSON pointers.
use super::*;
pub const COCOS: &str = "Resources/res/ui/strings";
pub fn tag(file: &str) -> Option<&str> {
    let lang = file.rsplit('/').next()?.strip_suffix(".json")?;
    let mut parts = lang.split(['-', '_']);
    let base = parts.next()?;
    (lang.len() <= 16
        && (2..=3).contains(&base.len())
        && base.bytes().all(|b| b.is_ascii_alphabetic())
        && parts.all(|part| {
            (2..=8).contains(&part.len()) && part.bytes().all(|b| b.is_ascii_alphanumeric())
        }))
    .then_some(lang)
}
pub fn allowed(engine: &str, file: &str) -> bool {
    let dir = if engine == "cocos2dx" {
        COCOS
    } else {
        "locales"
    };
    file.rsplit_once('/').is_some_and(|(base, _)| base == dir) && tag(file).is_some()
}
pub(super) fn parse(engine: &str, file: &str, raw: &[u8]) -> Result<Vec<Span>> {
    let input = std::str::from_utf8(raw)?.trim_start_matches('\u{feff}');
    let obj: Value = serde_json::from_str(input)?;
    if !obj.is_object() {
        return Err("Cần bảng JSON theo khóa.".into());
    }
    let lang = tag(file).ok_or("Tên tệp ngôn ngữ không hợp lệ.")?;
    let prefix = if engine == "cocos2dx" && obj[lang].is_object() {
        format!("/{lang}")
    } else {
        String::new()
    };
    let mut tokens = BTreeMap::new();
    splice::locate(serde_json::from_str(input)?, "", &mut tokens)?;
    let mut rows = vec![];
    for (path, raw_value) in tokens {
        let Some(key) = path.strip_prefix(&prefix).filter(|s| s.starts_with('/')) else {
            continue;
        };
        let text: String = serde_json::from_str(raw_value)?;
        if text.trim().is_empty() || key.starts_with("/__") {
            continue;
        }
        let start = raw_value.as_ptr() as usize - raw.as_ptr() as usize;
        rows.push(Span::new(key, &text, start..start + raw_value.len(), "ui"))
    }
    rows.sort_by_key(|s| s.range.start);
    Ok(rows)
}
pub(super) fn group(entries: &mut Vec<Entry>, src: &str) -> Result<()> {
    if src == "und" {
        return Ok(());
    }
    let mut keys = BTreeMap::<String, BTreeMap<String, String>>::new();
    let mut langs = BTreeMap::new();
    for e in entries.iter() {
        let lang = tag(&e.file)
            .ok_or("Mã ngôn ngữ")?
            .replace('_', "-")
            .to_lowercase();
        if langs
            .insert(lang.clone(), &e.file)
            .is_some_and(|s| s != &e.file)
            || langs.len() > 32
        {
            return Err("Bảng ngôn ngữ trùng hoặc quá nhiều tệp.".into());
        }
        if lang != src.to_lowercase() {
            keys.entry(e.loc[0].as_str().unwrap_or("").to_owned())
                .or_default()
                .insert(lang, e.text.clone());
        }
    }
    let source = langs
        .get(&src.to_lowercase())
        .ok_or("Chọn ngôn ngữ có tệp JSON trong game.")?
        .to_string();
    entries.retain_mut(|e| {
        if e.file != source {
            return false;
        }
        if let Some(values) = keys.remove(e.loc[0].as_str().unwrap_or("")) {
            e.extra.insert("parallel".into(), json!(values));
        }
        true
    });
    Ok(())
}
