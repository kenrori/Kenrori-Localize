//! Pixel Game Maker MV exported project data, without plugin or script evaluation.
use super::*;
const FILE: &str = "data/project.json";
pub(super) fn detect(root: &Path) -> bool {
    let p = root.join(FILE);
    p.is_file()
        && p.metadata().is_ok_and(|m| m.len() <= 64 * 1024 * 1024)
        && fs::read(p)
            .ok()
            .and_then(|raw| serde_json::from_slice::<Value>(&raw).ok())
            .is_some_and(|obj| {
                obj["gameInformation"]["language"].is_array()
                    && obj["textList"].is_array()
                    && obj["sceneList"].is_array()
                    && obj["objectList"].is_array()
            })
}
pub(super) fn parse(raw: &[u8], src: &str) -> Result<Vec<Span>> {
    let text = std::str::from_utf8(raw)?;
    let root: Value = serde_json::from_str(text)?;
    let languages = root["gameInformation"]["language"]
        .as_array()
        .ok_or("Thiếu ngôn ngữ Pixel Game Maker.")?;
    let language = |key: &str| languages.iter().any(|s| s == key);
    let mut strings = BTreeMap::new();
    splice::locate(serde_json::from_str(text)?, "", &mut strings)?;
    let mut rows = vec![];
    for (path, token) in strings {
        let mut refs = BTreeMap::new();
        let mut key = path.clone();
        if let Some((base, lang)) = path
            .rsplit_once("/text/")
            .filter(|(base, _)| base.starts_with("/textList/"))
        {
            let Some(item) = root.pointer(base) else {
                continue;
            };
            let Some(id) = item["id"].as_u64() else {
                continue;
            };
            if item["folder"] != false
                || !language(lang)
                || (src != "und" && !lang.replace('_', "-").eq_ignore_ascii_case(src))
            {
                continue;
            }
            key = format!("text/{id}/{lang}");
            if let Some(table) = item["text"].as_object() {
                for (k, v) in table {
                    if k != lang && language(k) && k.len() <= 16 {
                        if let Some(s) = v.as_str().filter(|v| !v.trim().is_empty()) {
                            refs.insert(k.replace('_', "-"), s.to_owned());
                        }
                    }
                }
            }
        } else if !matches!(
            path.as_str(),
            "/gameInformation/title" | "/gameInformation/description" | "/gameInformation/genre"
        ) {
            continue;
        }
        let value: String = serde_json::from_str(token)?;
        if value.trim().is_empty() {
            continue;
        }
        let start = token.as_ptr() as usize - raw.as_ptr() as usize;
        let mut row = Span::new(&key, &value, start..start + token.len(), "ui");
        row.parallel = refs;
        rows.push(row)
    }
    rows.sort_by_key(|s| s.range.start);
    Ok(rows)
}
