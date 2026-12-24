//! Loose sources and a data-only extension point. Never interpret a command.
use super::*;
use std::io::Read;

pub const SDK: &[&str] = &["artemis", "siglus", "yuris", "bgi", "community"];
pub const UNITE: &str = "Assets/RPGMaker/Storage";
const SRPG: &str = "Script/constants/constants-stringtable.js";
pub fn folder(engine: &str) -> Option<&'static str> {
    match engine {
        "naninovel" => Some("Assets"),
        "nscripter" => Some(""),
        "srpgstudio" => Some("Script/constants"),
        "rpgmaker_unite" => Some(UNITE),
        e if SDK.contains(&e) => Some("KenroriStrings"),
        _ => None,
    }
}
pub fn allowed(engine: &str, file: &str) -> bool {
    match engine {
        "naninovel" => file.starts_with("Assets/") && file.ends_with(".nani"),
        "nscripter" => file
            .strip_suffix(".txt")
            .is_some_and(|s| (1..=2).contains(&s.len()) && s.bytes().all(|v| v.is_ascii_digit())),
        "srpgstudio" => file == SRPG,
        "rpgmaker_unite" => file
            .strip_prefix("Assets/RPGMaker/Storage/")
            .and_then(|rel| rel.split_once("/JSON/"))
            .is_some_and(|(area, name)| {
                name.ends_with(".json")
                    && match area {
                        "Event" => name.starts_with("Event/"),
                        "Character" | "Initializations" | "Item" | "Word" => !name.contains('/'),
                        _ => false,
                    }
            }),
        e if SDK.contains(&e) => {
            if file.starts_with("KenroriDialogue/") || file.starts_with("KenroriScenes/") {
                return file.ends_with(".json") && file.matches('/').count() == 1;
            }
            file.rsplit_once('/')
                .is_some_and(|(dir, _)| dir == "KenroriStrings")
                && locale_json::tag(file).is_some()
        }
        _ => false,
    }
}
fn small(root: &Path, rel: &str) -> Option<String> {
    let p = root.join(rel);
    if !p.is_file() || p.is_symlink() || p.canonicalize().ok()? != p {
        return None;
    }
    let mut b = vec![];
    fs::File::open(p)
        .ok()?
        .take(8192)
        .read_to_end(&mut b)
        .ok()?;
    Some(String::from_utf8_lossy(&b).into_owned())
}
pub fn detect(root: &Path, out: &mut Vec<(&'static str, String, bool)>) {
    let valid = |rel: &str| {
        let p = root.join(rel);
        !p.is_symlink() && p.canonicalize().is_ok_and(|c| c == p)
    };
    if valid(UNITE) {
        out.push(("rpgmaker_unite", UNITE.into(), true))
    }
    if small(root, SRPG).is_some_and(|s| s.contains("StringTable")) {
        out.push(("srpgstudio", SRPG.into(), true))
    }
    if small(root, "0.txt")
        .is_some_and(|s| s.lines().any(|l| l.trim().eq_ignore_ascii_case("*define")))
    {
        out.push(("nscripter", "0.txt · *define".into(), true))
    }
    if valid("Assets") && root.join("Assets").is_dir() {
        let mut stack = vec![root.join("Assets")];
        let mut seen = 0;
        'dirs: while let Some(dir) = stack.pop() {
            let Ok(list) = fs::read_dir(dir) else {
                continue;
            };
            for item in list.flatten() {
                seen += 1;
                if seen > 30000 {
                    break 'dirs;
                }
                let Ok(t) = item.file_type() else { continue };
                let p = item.path();
                if t.is_dir() && p.canonicalize().is_ok_and(|c| c == p) {
                    stack.push(p)
                } else if t.is_file() && p.extension().is_some_and(|s| s == "nani") {
                    out.push(("naninovel", "Assets/**/*.nani".into(), true));
                    break 'dirs;
                }
            }
        }
    }
    if valid("KenroriStrings") || valid("KenroriDialogue") || valid("KenroriScenes") {
        if let Some(v) =
            small(root, "kenrori-reader.json").and_then(|s| serde_json::from_str::<Value>(&s).ok())
        {
            let folder = match v["format"].as_str() {
                Some("locales/v1") => "KenroriStrings",
                Some("dialogue/v1") => "KenroriDialogue",
                Some("dialogue/v2") => "KenroriScenes",
                _ => return,
            };
            if valid(folder)
                && root.join(folder).is_dir()
                && v.as_object().is_some_and(|o| o.len() == 2)
            {
                if let Some(engine) = SDK.iter().find(|&&s| v["engine"] == s) {
                    out.push((engine, format!("SDK · {folder}/*.json"), true))
                }
            }
        }
    }
}
// Only the original message or text token is writable. References never become targets.
fn dialogue(raw: &[u8], multi: bool) -> Result<Vec<Span>> {
    use serde_json::value::RawValue;
    let rows: Vec<&RawValue> =
        serde_json::from_str(std::str::from_utf8(raw)?.trim_start_matches('\u{feff}'))?;
    if rows.len() > 200000 {
        return Err("Quá nhiều lời thoại trong một tệp.".into());
    }
    let mut out = vec![];
    for (i, row) in rows.iter().enumerate() {
        let fields: BTreeMap<String, &RawValue> = serde_json::from_str(row.get())?;
        if multi {
            let id: String = serde_json::from_str(fields.get("id").ok_or("Thiếu mã câu.")?.get())?;
            if id.is_empty()
                || id.len() > 128
                || !id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_-.".contains(&b))
            {
                return Err("Mã câu phải có 1 đến 128 ký tự ASCII, chữ, số, gạch dưới, gạch ngang hoặc dấu chấm.".into());
            }
            let v = fields.get("text").ok_or("Thiếu nguyên văn.")?;
            let text: String = serde_json::from_str(v.get())?;
            if text.trim().is_empty() {
                return Err("Nguyên văn trống.".into());
            }
            let start = v.get().as_ptr() as usize - raw.as_ptr() as usize;
            let mut span = Span::new(
                &format!("/{id}/text"),
                &text,
                start..start + v.get().len(),
                "dialogue",
            );
            if let Some(actor) = fields.get("speaker").filter(|s| s.get() != "null") {
                span.speaker = serde_json::from_str(actor.get())?;
            }
            if let Some(refs) = fields.get("references") {
                let map: BTreeMap<String, String> = serde_json::from_str(refs.get())?;
                let mut seen = BTreeSet::new();
                if map.len() > 32 {
                    return Err("Tối đa 32 ngôn ngữ tham khảo.".into());
                }
                for (lang, value) in map {
                    let key = lang.replace('_', "-");
                    if lang.contains('/')
                        || locale_json::tag(&format!("{key}.json")).is_none()
                        || !seen.insert(key.to_ascii_lowercase())
                    {
                        return Err("Mã ngôn ngữ tham khảo không hợp lệ hoặc bị trùng.".into());
                    }
                    if !value.trim().is_empty() {
                        span.parallel.insert(key, value);
                    }
                }
            }
            out.push(span);
            continue;
        }
        let Some(v) = fields.get("message") else {
            continue;
        };
        let text: String = serde_json::from_str(v.get())?;
        if text.trim().is_empty() {
            continue;
        }
        let start = v.get().as_ptr() as usize - raw.as_ptr() as usize;
        let mut span = Span::new(
            &format!("/{i}/message"),
            &text,
            start..start + v.get().len(),
            "dialogue",
        );
        if let Some(actor) = fields.get("name").filter(|v| v.get() != "null") {
            span.speaker = serde_json::from_str(actor.get())?
        } else if let Some(actors) = fields.get("names").filter(|v| v.get() != "null") {
            span.speaker = serde_json::from_str::<Vec<String>>(actors.get())?.join(" / ")
        }
        out.push(span)
    }
    Ok(out)
}
fn unite(file: &str, raw: &[u8]) -> Result<Vec<Span>> {
    let input = std::str::from_utf8(raw)?.trim_start_matches('\u{feff}');
    // Validate nesting before recursively locating the original JSON tokens.
    let doc: Value = serde_json::from_str(input)?;
    let mut fields = BTreeMap::new();
    splice::locate(serde_json::from_str(input)?, "", &mut fields)?;
    let mut out = vec![];
    if file.contains("/Event/JSON/Event/") {
        // Only the first parameter of Show Text continuation is dialogue.
        // Other commands include resource names, scripts and engine switches.
        if let Some(commands) = doc["eventCommands"].as_array() {
            for (i, command) in commands.iter().enumerate() {
                if command["code"].as_u64() != Some(401) {
                    continue;
                }
                let Some(text) = command["parameters"][0]
                    .as_str()
                    .filter(|s| !s.trim().is_empty())
                else {
                    continue;
                };
                let key = format!("/eventCommands/{i}/parameters/0");
                let token = fields.get(&key).ok_or("Thiếu nội dung lệnh 401.")?;
                let start = token.as_ptr() as usize - raw.as_ptr() as usize;
                out.push(Span::new(
                    &key,
                    text,
                    start..start + token.len(),
                    "dialogue",
                ));
            }
        }
        return Ok(out);
    }
    for (k, v) in fields {
        let kind = match k.rsplit('/').next().unwrap_or_default() {
            "name" | "displayName" | "nickname" | "gameTitle" => "name",
            "description" | "profile" | "message1" | "message2" | "message3" | "message4" => {
                "description"
            }
            _ => continue,
        };
        let text: String = serde_json::from_str(v)?;
        if text.trim().is_empty() {
            continue;
        }
        let start = v.as_ptr() as usize - raw.as_ptr() as usize;
        out.push(Span::new(&k, &text, start..start + v.len(), kind))
    }
    out.sort_by_key(|s| s.range.start);
    Ok(out)
}
fn ns_line(t: &str) -> Option<&str> {
    let t = t.strip_suffix(['@', '\\']).unwrap_or(t);
    let plain = t
        .strip_prefix(char::from(96))
        .or_else(|| (!t.starts_with(|c: char| c.is_ascii())).then_some(t))?;
    (!plain.contains([
        '@',
        '\\',
        '%',
        '$',
        '!',
        '#',
        '/',
        '[',
        ']',
        '{',
        '}',
        char::from(96),
    ]))
    .then_some(plain)
}
pub fn parse(engine: &str, file: &str, raw: &[u8]) -> Result<Vec<Span>> {
    if SDK.contains(&engine) {
        if file.starts_with("KenroriDialogue/") {
            return dialogue(raw, false);
        }
        if file.starts_with("KenroriScenes/") {
            return dialogue(raw, true);
        }
        return locale_json::parse(engine, file, raw);
    }
    if engine == "rpgmaker_unite" {
        return unite(file, raw);
    }
    let (s, mode) = catalog::decode(raw)?;
    let mut pos = raw.len() - catalog::encoded(&s, mode)?.len();
    let mut out = vec![];
    let mut started = file != "0.txt" && engine != "srpgstudio";
    let declaration = regex::Regex::new(r"^(?:(?:var|let|const)\s+)?StringTable\s*=\s*\{$")?;
    let js = regex::Regex::new(
        r#"^\s*([a-zA-Z_][a-zA-Z0-9_]*)\s*:\s*(?:"([^"\\]+)"|'([^'\\]+)')\s*,?\s*$"#,
    )?;
    for (i, full) in s.split_inclusive('\n').enumerate() {
        let line = full.trim();
        let base = pos;
        pos += catalog::encoded(full, mode)?.len();
        if !started {
            started = if engine == "srpgstudio" {
                declaration.is_match(line)
            } else {
                line.eq_ignore_ascii_case("*start")
            };
            continue;
        }
        let mut key = i.to_string();
        let mut speaker = "";
        let (body, kind) = match engine {
            "naninovel" => {
                if line.starts_with(['@', ';', '#', '>', '[', '!'])
                    || line.contains(['[', ']', '{', '}'])
                {
                    continue;
                }
                let text = if let Some((actor, text)) = line
                    .split_once(": ")
                    .filter(|(a, _)| a.chars().all(|c| c.is_alphanumeric() || "_.-".contains(c)))
                {
                    speaker = actor;
                    text
                } else {
                    line
                };
                (text.trim(), "dialogue")
            }
            "nscripter" => {
                let Some(t) = ns_line(line) else { continue };
                (t, "dialogue")
            }
            "srpgstudio" => {
                if line.starts_with('}') {
                    break;
                }
                let Some(m) = js.captures(line) else { continue };
                key = m[1].into();
                (m.get(2).or_else(|| m.get(3)).unwrap().as_str(), "ui")
            }
            _ => return Err("Định dạng chưa hỗ trợ.".into()),
        };
        if !body.chars().any(char::is_alphabetic) {
            continue;
        }
        let prefix = body.as_ptr() as usize - full.as_ptr() as usize;
        let a = base + catalog::encoded(&full[..prefix], mode)?.len();
        let mut span = Span::new(&key, body, a..a + catalog::encoded(body, mode)?.len(), kind);
        span.speaker = speaker.into();
        out.push(span);
    }
    Ok(out)
}
pub fn encode(engine: &str, value: &str, mode: usize) -> Result<Vec<u8>> {
    if SDK.contains(&engine) || engine == "rpgmaker_unite" {
        return Ok(serde_json::to_vec(value)?);
    }
    if value.chars().any(char::is_control)
        || value.contains(['\u{2028}', '\u{2029}'])
        || match engine {
            "srpgstudio" => value.contains(['"', '\'', '\\']),
            "naninovel" => {
                value.trim_start().starts_with(['@', ';', '#', '>', '!'])
                    || value.contains(['[', ']', '{', '}'])
            }
            "nscripter" => value.contains([
                '@',
                '\\',
                '%',
                '$',
                '!',
                '#',
                '/',
                '[',
                ']',
                '{',
                '}',
                char::from(96),
            ]),
            _ => true,
        }
    {
        return Err("Bản dịch chứa cú pháp lệnh hoặc xuống dòng.".into());
    }
    catalog::encoded(value, mode)
}
