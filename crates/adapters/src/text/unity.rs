//! Read game data and XUnity dictionaries separately. Runtime captures never identify a build.
use super::*;
use regex::Regex;
use std::{io::Read, sync::LazyLock};
mod bundle;

pub fn data_dir(root: &Path) -> Result<PathBuf> {
    let mut dirs = unity_data(root)?;
    if dirs.len() != 1 {
        return Err("Hãy chọn đúng một bản cài Unity.".into());
    }
    Ok(dirs.remove(0))
}
pub fn valid_lang(s: &str) -> bool {
    (1..=24).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
}
pub fn pair(line: &str) -> Option<(String, String)> {
    if !safe_key(line) {
        return None;
    }
    let mut key = None;
    let mut buf = String::new();
    let mut it = line.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '/' if it.peek() == Some(&'/') => break,
            '=' if key.is_none() => key = Some(std::mem::take(&mut buf)),
            '\\' => match it.next()? {
                'n' => buf.push('\n'),
                'r' => buf.push('\r'),
                't' => buf.push('\t'),
                'u' => {
                    let code = it.by_ref().take(4).collect::<String>();
                    if code.len() != 4 {
                        return None;
                    }
                    buf.push(char::from_u32(u32::from_str_radix(&code, 16).ok()?)?)
                }
                ch @ ('=' | '\\' | '/') => buf.push(ch),
                ch => {
                    buf.push('\\');
                    buf.push(ch)
                }
            },
            '%' if it.clone().take(2).eq("3D".chars()) => {
                it.next();
                it.next();
                buf.push('=')
            }
            _ => buf.push(c),
        }
    }
    key.filter(|k| safe_key(k)).map(|k| (k, buf))
}
pub fn safe_key(key: &str) -> bool {
    let s = key.trim_start();
    !s.is_empty()
        && !s.contains('\0')
        && !["//", "#", "r:", "sr:", "t:"]
            .iter()
            .any(|p| s.starts_with(p))
}
pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('=', "\\=")
        .replace('\r', "\\r")
        .replace('\n', "\\n")
        .replace("//", "\\u002F\\u002F")
        .replace("%3D", "\\u00253D")
}
pub fn live_entry(text: &str) -> Entry {
    let mut e = row("(khi chơi)", 0, text, kind(text), "", "XUnity");
    e.id = format!("u{:x}", Sha256::digest(text.as_bytes()));
    e
}
fn kind(s: &str) -> &'static str {
    if s.chars().count() >= 15
        || s.contains(['。', '！', '？', '!', '?', '、', '…', '「', '」', '♪'])
    {
        "dialogue"
    } else {
        "ui"
    }
}
struct Reader<'a> {
    src: &'a str,
    entries: Vec<Entry>,
    index: BTreeMap<String, usize>,
}
impl Reader<'_> {
    fn add(&mut self, file: &str, speaker: &str, s: &str, tr: &str) {
        if !safe_key(s) || s.len() > 16384 || self.entries.len() >= 500_000 {
            return;
        }
        let i = *self.index.entry(s.into()).or_insert_with(|| {
            let mut e = live_entry(s);
            e.speaker = speaker.into();
            e.file = file.into();
            e.loc = json!([self.entries.len()]);
            e.extra.insert("context".into(), json!([file, speaker]));
            self.entries.push(e);
            self.entries.len() - 1
        });
        let e = &mut self.entries[i];
        if !tr.is_empty() && tr != s {
            if !e.translation.is_empty() && e.translation != tr {
                e.needs_review = true
            } else if e.translation.is_empty() {
                e.translation = tr.into()
            }
        }
        if !speaker.is_empty() && e.speaker != speaker {
            e.needs_review = true
        }
    }
    fn candidate(&mut self, file: &str, input: &str, binary: bool) {
        static SPEAKER: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^([\p{L}_][\w.]{0,23})[:：]\s*(.+)$").unwrap());
        static FILE: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"(?i)\.(png|jpe?g|gif|ogg|wav|mp3|mat|prefab|ttf|unity|dll|asset|anim|tga|psd|controller|shader|cs)$|^Assets/").unwrap()
        });
        let cell = input.trim().trim_matches('"').trim();
        if cell.is_empty()
            || cell.len() > 8000
            || cell.starts_with(['@', '#', ';'])
            || cell.starts_with("<!--")
            || FILE.is_match(cell)
        {
            return;
        }
        let caps = SPEAKER.captures(cell);
        let (speaker, s) = caps.as_ref().map_or(("", cell), |m| (&m[1], m[2].trim()));
        let matches=match self.src {
            "ja"=>s.chars().any(|c|matches!(c,'\u{3040}'..='\u{30ff}'|'\u{3400}'..='\u{9fff}'|'\u{ff66}'..='\u{ff9f}')),
            "zh"=>s.chars().any(|c|matches!(c,'\u{3400}'..='\u{9fff}')),
            "ko"=>s.chars().any(|c|matches!(c,'\u{ac00}'..='\u{d7af}'|'\u{3130}'..='\u{318f}')),
            _=>s.chars().any(char::is_alphabetic)&&(!binary || (!s.contains(['/', '\\','_']) && !s.as_bytes().windows(2).any(|w|w[0].is_ascii_lowercase() && w[1].is_ascii_uppercase())))
        };
        if matches
            && s.chars().count() <= 2000
            && (s.len() < 900 || s.contains([' ', '。', '！', '？']))
        {
            self.add(file, speaker, s, "");
        }
    }
    fn json(&mut self, file: &str, v: &Value) {
        match v {
            Value::String(s) => self.candidate(file, s, false),
            Value::Array(a) => {
                for x in a {
                    self.json(file, x)
                }
            }
            Value::Object(m) => {
                for x in m.values() {
                    self.json(file, x)
                }
            }
            _ => (),
        }
    }
    fn script(&mut self, file: &str, input: &str, binary: bool) {
        let data = input.trim_start_matches('\u{feff}').trim();
        if data.starts_with(['[', '{']) {
            if let Ok(v) = serde_json::from_str::<Value>(data) {
                self.json(file, &v);
                return;
            }
        }
        for line in data.lines() {
            let line = line.trim();
            if line.starts_with(['@', '#', ';']) || line.starts_with("//") {
                continue;
            }
            if line.contains('\t') {
                for cell in line.split('\t') {
                    self.candidate(file, cell, false)
                }
            } else if file.ends_with(".csv")
                || line.matches(',').count() >= 2 && !line.contains(' ')
            {
                let mut quoted = false;
                let mut cell = String::new();
                for c in line.chars().chain([',']) {
                    match c {
                        '"' => quoted = !quoted,
                        ',' if !quoted => {
                            self.candidate(file, &cell, false);
                            cell.clear()
                        }
                        _ => cell.push(c),
                    }
                }
            } else {
                self.candidate(file, line, binary)
            }
        }
    }
    fn scan(&mut self, file: &str, bytes: &[u8]) {
        let mut i = 0;
        while i + 4 <= bytes.len() {
            let n = u32::from_le_bytes(bytes[i..i + 4].try_into().unwrap()) as usize;
            i += 4;
            if !(2..=1 << 20).contains(&n) || n > bytes.len() - i {
                continue;
            }
            let raw = &bytes[i..i + n];
            if raw.iter().any(|&b| b < 32 && !matches!(b, 9 | 10 | 13)) {
                continue;
            }
            if let Ok(text) = std::str::from_utf8(raw) {
                self.script(file, text, true);
                i += n.next_multiple_of(4)
            }
        }
    }
}
enum Input {
    Text,
    Binary,
    Marker,
}
fn sources(base: &Path, dir: &Path, files: &mut BTreeMap<PathBuf, Input>) -> Result<()> {
    if dir.canonicalize()? != dir || dir.components().count() > base.components().count() + 48 {
        return Err("Thư mục Unity không hợp lệ.".into());
    }
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let p = entry.path();
        let name = entry.file_name().to_string_lossy().to_lowercase();
        if matches!(name.as_str(), "save" | "saves" | "savedata") || name.starts_with('.') {
            continue;
        }
        if entry.file_type()?.is_symlink() || p.canonicalize()? != p {
            return Err("Liên kết trong dữ liệu Unity.".into());
        }
        if p.is_dir() {
            sources(base, &p, files)?;
            continue;
        }
        if !p.is_file() {
            continue;
        }
        let ext = p
            .extension()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase();
        let rel = p.strip_prefix(base)?.to_owned();
        let kind = if matches!(
            name.as_str(),
            "globalgamemanagers" | "assembly-csharp.dll" | "global-metadata.dat" | "app.info"
        ) {
            Input::Marker
        } else if matches!(ext.as_str(), "assets" | "bundle" | "unity3d" | "ab")
            || name.starts_with("level")
        {
            Input::Binary
        } else if rel
            .components()
            .nth(1)
            .is_some_and(|x| x.as_os_str() == "StreamingAssets")
            && matches!(
                ext.as_str(),
                "txt"
                    | "csv"
                    | "tsv"
                    | "json"
                    | "nani"
                    | "xml"
                    | "yaml"
                    | "yml"
                    | "lua"
                    | "ks"
                    | "ini"
            )
        {
            Input::Text
        } else {
            if matches!(ext.as_str(), "ress" | "resource" | "dll" | "bank" | "mp4") {
                continue;
            }
            let mut head = [0; 8];
            if fs::File::open(&p)?.read(&mut head)? != 8 || !head.starts_with(b"Unity") {
                continue;
            }
            Input::Binary
        };
        files.insert(rel, kind);
    }
    Ok(())
}
pub(super) fn extract(root: &Path, src: &str, tgt: &str) -> Result<Project> {
    if !valid_lang(src) || !valid_lang(tgt) {
        return Err("Mã ngôn ngữ không hợp lệ.".into());
    }
    let data = data_dir(root)?;
    let mut inputs = BTreeMap::new();
    sources(root, &data, &mut inputs)?;
    if inputs.is_empty() {
        return Err("Thiếu dữ liệu nhận diện Unity.".into());
    }
    let files: Vec<_> = inputs.keys().cloned().collect();
    let hashes = fingerprint(root, &files)?;
    let mut reader = Reader {
        src: src.split(['-', '_']).next().unwrap(),
        entries: vec![],
        index: BTreeMap::new(),
    };
    for (rel, kind) in inputs {
        let file = rel.to_string_lossy().replace('\\', "/");
        let path = root.join(&rel);
        if matches!(kind, Input::Marker) {
            continue;
        }
        let limit = if matches!(kind, Input::Text) {
            50 << 20
        } else {
            512 << 20
        };
        if path.metadata()?.len() > limit {
            return Err(format!("Tệp vượt giới hạn đọc an toàn · {file}").into());
        }
        let raw = fs::read(&path)?;
        if matches!(kind, Input::Text) {
            reader.script(&file, &String::from_utf8_lossy(&raw), false)
        } else if let Some(decoded) = bundle::unpack(&raw)? {
            reader.scan(&file, &decoded)
        } else {
            reader.scan(&file, &raw)
        }
    }
    let mut captures = vec![];
    for dir in UNITY_DIRS {
        let path = root.join(dir).join(tgt).join("Text");
        if path.is_dir() {
            gather(root, &path, "txt", &mut captures)?
        }
    }
    captures.sort();
    for rel in captures {
        if rel.ends_with("KenroriLocalize.txt") {
            continue;
        }
        let path = root.join(&rel);
        if path.metadata()?.len() > 50 << 20 {
            return Err("Từ điển XUnity quá lớn.".into());
        }
        let data = fs::read_to_string(&path)?;
        for line in data.trim_start_matches('\u{feff}').lines() {
            if let Some((s, tr)) = pair(line) {
                reader.add(&rel.to_string_lossy().replace('\\', "/"), "", &s, &tr)
            }
        }
    }
    if fingerprint(root, &files)? != hashes {
        return Err("Bản Unity thay đổi trong khi đọc.".into());
    }
    Ok(Project {
        project_id: Some(Uuid::new_v4()),
        root: root.to_string_lossy().into(),
        engine: "unity".into(),
        source_lang: src.into(),
        target_lang: tgt.into(),
        entries: reader.entries,
        extra: BTreeMap::from([
            (
                "build_id".into(),
                json!(format!(
                    "{:x}",
                    Sha256::digest(serde_json::to_vec(&hashes)?)
                )),
            ),
            ("source_hashes".into(), hashes),
            ("adapter".into(), json!("unity-v2")),
        ]),
    })
}
