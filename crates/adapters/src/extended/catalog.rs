use super::*;
use encoding_rs::SHIFT_JIS;
fn csv(line: &str) -> Result<Vec<(String, Range<usize>)>> {
    let mut result = vec![];
    let mut start = 0;
    let mut quoted = false;
    for (i, ch) in line
        .char_indices()
        .chain(std::iter::once((line.len(), ',')))
    {
        if ch == '"' {
            quoted = !quoted
        }
        if ch == ',' && !quoted {
            let part = &line[start..i];
            let value = if let Some(s) = part.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
                s.replace("\"\"", "\"")
            } else if part.contains('"') {
                return Err("CSV không hợp lệ".into());
            } else {
                part.to_string()
            };
            result.push((value, start..i));
            start = i + 1;
        }
    }
    if quoted {
        return Err("Chưa hỗ trợ dòng CSV nhiều đoạn".into());
    }
    Ok(result)
}
pub(super) fn decode(raw: &[u8]) -> Result<(String, usize)> {
    if let Some(bytes) = raw.strip_prefix(&[255, 254]) {
        if bytes.len() % 2 != 0 {
            return Err("Thiếu byte UTF-16".into());
        }
        Ok((
            String::from_utf16(
                &bytes
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|s| u16::from_le_bytes([s[0], s[1]]))
                    .collect::<Vec<_>>(),
            )?,
            2,
        ))
    } else if let Ok(s) = std::str::from_utf8(raw) {
        Ok((s.trim_start_matches('\u{feff}').to_string(), 0))
    } else {
        let s = SHIFT_JIS
            .decode_without_bom_handling_and_without_replacement(raw)
            .ok_or("Mã hóa không hỗ trợ")?;
        if SHIFT_JIS.encode(&s).0 != raw {
            return Err("CP932 không thể ghi lại an toàn".into());
        }
        Ok((s.into_owned(), 1))
    }
}
pub(super) fn encoded(value: &str, mode: usize) -> Result<Vec<u8>> {
    match mode {
        2 => Ok(value.encode_utf16().flat_map(u16::to_le_bytes).collect()),
        1 => {
            let (bytes, _, error) = SHIFT_JIS.encode(value);
            if error {
                return Err("Ký tự ngoài CP932".into());
            }
            Ok(bytes.into_owned())
        }
        _ => Ok(value.as_bytes().to_vec()),
    }
}
pub fn encode(file: &str, value: &str, mode: usize) -> Result<Vec<u8>> {
    if file.ends_with(".po") {
        return Ok(serde_json::to_vec(value)?);
    }
    if file.ends_with(".csv") {
        return Ok(format!("\"{}\"", value.replace('"', "\"\"")).into_bytes());
    }
    if value.contains(['[', ']', '\n', '\r'])
        || value.trim_start().starts_with(['@', ';', '*', '#', '%'])
    {
        return Err("Bản dịch có cú pháp KAG".into());
    }
    encoded(value, mode)
}
pub fn parse(file: &str, raw: &[u8], src: &str, tgt: &str) -> Result<Vec<Span>> {
    let (s, mode) = decode(raw)?;
    let mut pos = raw.len() - encoded(&s, mode)?.len();
    let mut out = vec![];
    let mut script = false;
    let mut header = None;
    let mut languages: Vec<(usize, String)> = vec![];

    if mode != 0 && !file.ends_with(".ks") {
        return Err("Cần tài nguyên UTF-8".into());
    }
    if file.ends_with(".po") {
        return po(&s, pos);
    }
    for (n, full) in s.split_inclusive('\n').enumerate() {
        let line = full.trim_end_matches(['\r', '\n']);
        let start = pos;
        pos += encoded(full, mode)?.len();
        if file.ends_with(".ks") {
            let t = line.trim();
            let lower = t.to_lowercase();
            if lower.contains("[iscript") || lower.contains("[macro ") || lower.contains("[ignore")
            {
                script = !(lower.contains("[endscript]")
                    || lower.contains("[endmacro]")
                    || lower.contains("[endignore]"));
                continue;
            }
            if lower.starts_with(['@', '['])
                && ["iscript", "macro", "ignore"]
                    .iter()
                    .any(|p| lower[1..].starts_with(p))
            {
                script = true
            }
            if script {
                if lower.starts_with(['@', '['])
                    && ["endscript", "endmacro", "endignore"]
                        .iter()
                        .any(|p| lower[1..].starts_with(p))
                {
                    script = false
                }
                continue;
            }
            if t.is_empty() || t.starts_with([';', '@', '*', '#', '%']) || lower.contains("iscript")
            {
                continue;
            }
            let mut tags = false;
            let mut cursor = 0;
            for (i, ch) in line
                .char_indices()
                .chain(std::iter::once((line.len(), '[')))
            {
                if ch == '[' && !tags {
                    let text = &line[cursor..i];
                    if !text.trim().is_empty() {
                        let a = start + encoded(&line[..cursor], mode)?.len();
                        let z = a + encoded(text, mode)?.len();
                        out.push(Span::new(
                            &format!("{n}/{}", out.len()),
                            text,
                            a..z,
                            "dialogue",
                        ))
                    }
                    tags = true;
                } else if ch == ']' {
                    cursor = i + 1;
                    tags = false
                }
            }
        } else {
            if line.is_empty() {
                continue;
            }
            let mut fields = csv(line)?;
            if header.is_none() && file == "datafiles/locale.csv" {
                // GMLocale labels a language column as "Français [fr]".
                for (name, _) in fields.iter_mut().skip(1) {
                    if let Some((_, tag)) = name.strip_suffix(']').and_then(|x| x.rsplit_once('['))
                    {
                        *name = tag.to_owned();
                    }
                }
            }
            if let Some((a, b)) = header {
                let old: &(String, Range<usize>) = fields.get(a).ok_or("Thiếu cột nguồn")?;
                let dest: &(String, Range<usize>) = fields.get(b).ok_or("Thiếu cột đích")?;
                if !old.0.trim().is_empty() && !fields[0].0.is_empty() {
                    let mut span = Span::new(
                        &fields[0].0,
                        &old.0,
                        start + dest.1.start..start + dest.1.end,
                        "ui",
                    );
                    for (idx, lang) in &languages {
                        if let Some((value, _)) = fields.get(*idx) {
                            if !value.is_empty() && qa("godot", &span.text, value).errors.is_empty()
                            {
                                span.parallel.insert(lang.clone(), value.clone());
                            }
                        }
                    }
                    out.push(span)
                }
            } else {
                let col = |key: &str| {
                    let mut cols = fields
                        .iter()
                        .enumerate()
                        .filter(|(_, f)| f.0.replace('_', "-").eq_ignore_ascii_case(key));
                    let index = cols.next()?.0;
                    cols.next().is_none().then_some(index)
                };
                let Some(b) = col(tgt).or_else(|| (src == "und" && fields.len() > 2).then_some(2))
                else {
                    return Ok(vec![]);
                };
                let a = if src == "und" {
                    (1..fields.len()).find(|i| i != &b)
                } else {
                    col(src)
                };
                let Some(a) = a else { return Ok(vec![]) };
                if a == 0 || b == 0 || a == b {
                    return Ok(vec![]);
                }
                languages = fields
                    .iter()
                    .enumerate()
                    .skip(1)
                    .filter(|(i, f)| {
                        (src == "und" || *i != a && *i != b)
                            && f.0.len() <= 16
                            && f.0
                                .bytes()
                                .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b))
                    })
                    .take(20)
                    .map(|(i, f)| (i, f.0.clone()))
                    .collect();
                header = Some((a, b))
            }
        }
    }
    Ok(out)
}

pub fn archive(raw: &[u8]) -> Result<Vec<Span>> {
    let input = std::str::from_utf8(raw)?.trim_start_matches('\u{feff}');
    let root: Value = serde_json::from_str(input)?;
    if root["FormatVersion"] != 2 {
        return Err("Cần Unreal Archive phiên bản 2".into());
    }
    let mut tokens = BTreeMap::new();
    splice::locate(serde_json::from_str(input)?, "", &mut tokens)?;
    let mut out = vec![];
    for (path, token) in tokens {
        let Some(base) = path.strip_suffix("/Translation/Text") else {
            continue;
        };
        if !base.contains("/Children/") {
            continue;
        }
        let Some(entry) = root.pointer(base) else {
            continue;
        };
        if let (Some(text), Some(key)) = (entry["Source"]["Text"].as_str(), entry["Key"].as_str()) {
            if text.trim().is_empty() || key.is_empty() {
                continue;
            }
            let a = token.as_ptr() as usize - raw.as_ptr() as usize;
            out.push(Span::new(
                &format!("{base}/{key}"),
                text,
                a..a + token.len(),
                "ui",
            ))
        }
    }
    out.sort_by_key(|s| s.range.start);
    Ok(out)
}
pub fn wolf_events(raw: &[u8]) -> Result<Vec<Span>> {
    let input = std::str::from_utf8(raw)?;
    if !input
        .trim_start_matches('\u{feff}')
        .starts_with("EVENT_ID=")
    {
        return Ok(vec![]);
    }
    let mut out = vec![];
    let mut page = "";
    for (n, line) in input.lines().enumerate() {
        if let Some(key) = line.strip_prefix("EVENT_PAGE=") {
            page = key;
            continue;
        }
        let kind = if line.starts_with("[101][") {
            "dialogue"
        } else if line.starts_with("[102][") {
            "choice"
        } else {
            continue;
        };
        let Some((_, values)) = line.split_once(")(\"") else {
            continue;
        };
        let Some(values) = values.strip_suffix("\")") else {
            continue;
        };
        for (i, text) in values.split("\",\"").enumerate() {
            if text.contains('"') || text.trim().is_empty() {
                continue;
            }
            let a = text.as_ptr() as usize - input.as_ptr() as usize;
            out.push(Span::new(
                &format!("{page}/{n}/{i}"),
                text,
                a..a + text.len(),
                kind,
            ));
        }
    }
    Ok(out)
}

// GNU gettext singular units. A physical continuation belongs to the preceding field.
fn po(s: &str, mut pos: usize) -> Result<Vec<Span>> {
    let mut out = vec![];
    let mut lines = s.split_inclusive('\n').peekable();
    let (mut context, mut source) = (String::new(), String::new());
    let mut plural = false;
    while let Some(full) = lines.next() {
        let line = full.trim_end_matches(['\n', '\r']);
        let start = pos;
        pos += full.len();
        if line.trim().is_empty() {
            context.clear();
            source.clear();
            plural = false;
            continue;
        }
        if line.starts_with("msgid_plural") {
            plural = true;
            continue;
        }
        let Some((field, raw)) = line.split_once(' ') else {
            continue;
        };
        if !matches!(field, "msgid" | "msgstr" | "msgctxt") {
            continue;
        }
        let mut value: String = serde_json::from_str(raw)?;
        let mut end = start + line.len();
        while let Some(part) = lines.next_if(|l| l.starts_with('"')) {
            let t = part.trim_end_matches(['\n', '\r']);
            value.push_str(&serde_json::from_str::<String>(t)?);
            end = pos + t.len();
            pos += part.len();
        }
        match field {
            "msgctxt" => context = value,
            "msgid" => {
                source = value;
                plural = false
            }
            "msgstr" if !plural && !source.trim().is_empty() => {
                let key = if context.is_empty() {
                    &source
                } else {
                    &context
                };
                out.push(Span::new(key, &source, start + field.len() + 1..end, "ui"));
                context.clear();
                source.clear();
            }
            _ => (),
        }
    }
    Ok(out)
}
