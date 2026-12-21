//! Authoring projects only. Mirror the default text into the corresponding scene
//! string if the scene actually contains the same value under that localization ID.
use super::*;
pub fn allowed(file: &str) -> bool {
    file.strip_prefix("data/")
        .and_then(|v| v.strip_suffix(".json"))
        .is_some_and(uid)
}
fn uid(s: &str) -> bool {
    (16..=64).contains(&s.len()) && s.bytes().all(|v| v.is_ascii_alphanumeric() || v == b'-')
}
pub(super) fn parse(file: &str, raw: &[u8]) -> Result<Vec<Span>> {
    let input = std::str::from_utf8(raw)?.trim_start_matches('\u{feff}');
    let root: Value = serde_json::from_str(input)?;
    let scene = &root["items"];
    if scene["type"] != "vn.scene" {
        return Ok(Vec::new());
    }
    if root["uid"].as_str()
        != file
            .strip_prefix("data/")
            .and_then(|s| s.strip_suffix(".json"))
    {
        return Err("Sai mã cảnh Visual Novel Maker.".into());
    }
    let mut map = BTreeMap::new();
    splice::locate(serde_json::from_str(input)?, "", &mut map)?;
    let range = |path: &str| -> Result<Range<usize>> {
        let token = map.get(path).ok_or("Thiếu vị trí chuỗi trong cảnh.")?;
        let start = token.as_ptr() as usize - raw.as_ptr() as usize;
        Ok(start..start + token.len())
    };
    let mut result = vec![];
    let mut seen = BTreeSet::new();
    for (i, cmd) in scene["commands"]
        .as_array()
        .ok_or("Thiếu lệnh trong cảnh.")?
        .iter()
        .enumerate()
    {
        let (field, kind) = match cmd["id"].as_str() {
            Some("gs.ShowMessage") => ("message", "dialogue"),
            Some("gs.ShowText") => ("text", "ui"),
            _ => continue,
        };
        let Some(id) = cmd["uid"].as_str().filter(|s| uid(s)) else {
            continue;
        };
        let obj = &cmd["params"][field];
        let Some(text) = obj["defaultText"].as_str().filter(|s| !s.trim().is_empty()) else {
            continue;
        };
        let mut span = Span::new(
            id,
            text,
            range(&format!("/items/commands/{i}/params/{field}/defaultText"))?,
            kind,
        );
        if let Some(lc) = obj["lcId"].as_str().filter(|s| !s.is_empty()) {
            if !uid(lc) || !seen.insert(lc) {
                return Err("Mã bản địa hóa bị trùng hoặc không hợp lệ.".into());
            }
            if let Some(entry) = scene["localizableStrings"].get(lc) {
                if entry["t"] != text {
                    continue;
                }
                span.mirror = Some(range(&format!("/items/localizableStrings/{lc}/t"))?);
            }
        }
        result.push(span)
    }
    Ok(result)
}
