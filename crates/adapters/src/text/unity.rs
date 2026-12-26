//! Read game data and XUnity dictionaries separately. Runtime captures never identify a build.
use super::*;
use localize_core::UnityScan;
use regex::Regex;
use std::{io::Read, sync::LazyLock};
mod bundle;
mod objects;
mod prose;
mod tables;
use prose::{noise, readable, Origin};
pub(crate) use tables::code as language;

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
    locale: &'a str,
    probe: Option<&'a mut language::Probe>,
    entries: Vec<Entry>,
    index: BTreeMap<String, usize>,
    tables: tables::Store,
    /// Language tables without the chosen source, with what they do offer.
    unmatched: BTreeMap<String, std::collections::BTreeSet<String>>,
}
impl<'a> Reader<'a> {
    fn new(src: &'a str, locale: &'a str, probe: Option<&'a mut language::Probe>) -> Self {
        Self {
            src,
            locale,
            probe,
            entries: vec![],
            index: BTreeMap::new(),
            tables: Default::default(),
            unmatched: BTreeMap::new(),
        }
    }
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
    fn candidate(&mut self, file: &str, input: &str, origin: Origin) {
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
        let matches = match self.src {
            "" if s
                .chars()
                .any(|c| language::is_kana(c) || language::is_han(c) || language::is_hangul(c)) =>
            {
                true
            }
            "ja" => s
                .chars()
                .any(|c| language::is_kana(c) || language::is_han(c)),
            "zh" => s.chars().any(language::is_han),
            "ko" => s.chars().any(language::is_hangul),
            _ => readable(s, origin),
        };
        if matches
            && s.chars().count() <= 2000
            && (s.len() < 900 || s.contains([' ', '。', '！', '？']))
        {
            if let Some(probe) = &mut self.probe {
                probe.classify(
                    file,
                    if !speaker.is_empty() || s.contains(['。', '？', '！', '?', '!']) {
                        "dialogue"
                    } else {
                        "ui"
                    },
                );
                probe.observe(s)
            } else {
                self.add(file, speaker, s, "");
            }
        }
    }
    fn script(&mut self, file: &str, input: &str, origin: Origin) {
        let data = input.trim_start_matches('\u{feff}').trim();
        if [".csv", ".tsv"]
            .iter()
            .any(|ext| file.to_ascii_lowercase().ends_with(ext))
            && self.table(file, data)
        {
            return;
        }
        if data.starts_with(['[', '{']) {
            if let Some(texts) = tables::json_texts(data) {
                for (_, s) in texts {
                    self.candidate(file, &s, Origin::File)
                }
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
                    self.candidate(file, cell, Origin::File)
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
                            self.candidate(file, &cell, Origin::File);
                            cell.clear()
                        }
                        _ => cell.push(c),
                    }
                }
            } else {
                self.candidate(file, line, origin)
            }
        }
    }
    fn scan(&mut self, file: &str, bytes: &[u8]) {
        let Some(table) = objects::table(bytes) else {
            let start = self.entries.len();
            for text in strings(bytes) {
                self.script(file, text, Origin::Raw)
            }
            // Without an object table, one or two short labels are almost
            // always names. Do not list the file only for those.
            let latin = !matches!(self.src, "" | "ja" | "zh" | "ko");
            let fresh = &self.entries[start..];
            if latin && fresh.len() < 3 && !fresh.iter().any(|e| prose::sentence(&e.text)) {
                for e in self.entries.drain(start..) {
                    self.index.remove(&e.text);
                }
            }
            return;
        };
        for (class, range) in table {
            if !matches!(
                class,
                objects::MONO_BEHAVIOUR | objects::TEXT_ASSET | objects::TEXT_MESH
            ) {
                continue;
            }
            let (name, body) = objects::split(class, &bytes[range]);
            if prose::stock(name) {
                continue;
            }
            if class == objects::TEXT_ASSET {
                if let Some(text) = tables::text_asset(body) {
                    if !self.table(file, text)
                        && !self.language_file(file, name, text, Origin::Object)
                    {
                        self.script(file, text, Origin::Object)
                    }
                    continue;
                }
            }
            if class == objects::MONO_BEHAVIOUR && self.object_table(file, name, body) {
                continue;
            }
            let found = strings(body);
            let skip = noise(&found);
            for text in found {
                if !skip.contains(&text) {
                    self.script(file, text, Origin::Object)
                }
            }
        }
    }
}
/// Length-prefixed UTF-8 strings on 4-byte boundaries.
fn strings(bytes: &[u8]) -> Vec<&str> {
    let mut found = vec![];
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
            found.push(text);
            i += n.next_multiple_of(4)
        }
    }
    found
}

enum Input {
    Text,
    Binary,
    Bundle,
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
        } else if matches!(ext.as_str(), "bundle" | "unity3d" | "ab") {
            Input::Bundle
        } else if ext == "assets" || name.starts_with("level") {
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

// Keep I/O errors fatal. Only a known size or format problem is recoverable.
fn read_limited(path: &Path, limit: u64) -> io::Result<Option<Vec<u8>>> {
    let file = fs::File::open(path)?;
    let len = file.metadata()?.len();
    if len > limit {
        return Ok(None);
    }
    let mut data = Vec::with_capacity(len as usize + 1);
    file.take(limit + 1).read_to_end(&mut data)?;
    Ok((data.len() as u64 <= limit).then_some(data))
}

pub(crate) fn inspect(root: &Path, probe: &mut language::Probe) -> Result<usize> {
    let root = root.canonicalize()?;
    let mut inputs = BTreeMap::new();
    sources(&root, &data_dir(&root)?, &mut inputs)?;
    let mut report = UnityScan::default();
    let mut reader = Reader::new("", "", Some(probe));
    read_sources(&root, inputs, &mut reader, &mut report)?;
    probe.details = report.details;
    Ok(report.skipped)
}

// Both passes use identical paths, format readers, decompression and safety limits.
// Only extraction reads the target dictionaries and computes the build fingerprint.
fn read_sources(
    root: &Path,
    inputs: BTreeMap<PathBuf, Input>,
    reader: &mut Reader<'_>,
    report: &mut UnityScan,
) -> Result<()> {
    for (rel, kind) in inputs {
        let file = rel.to_string_lossy().replace('\\', "/");
        let path = root.join(&rel);
        if matches!(kind, Input::Marker) {
            continue;
        }
        let (limit, reason) = match kind {
            Input::Text => (50 << 20, "Văn bản lớn hơn 50 MiB."),
            _ => (512 << 20, "Tệp dữ liệu lớn hơn 512 MiB."),
        };
        let Some(raw) = read_limited(&path, limit)? else {
            report.skip(file, reason);
            continue;
        };
        if matches!(kind, Input::Text) {
            if let Some((encoding, offset)) = encoding_rs::Encoding::for_bom(&raw) {
                if let Some(decoded) =
                    encoding.decode_without_bom_handling_and_without_replacement(&raw[offset..])
                {
                    if !reader.language_file(&file, &file, &decoded, Origin::File) {
                        reader.script(&file, &decoded, Origin::File);
                    }
                } else {
                    report.skip(file, "Văn bản Unicode bị lỗi.");
                }
            } else if let Ok(text) = std::str::from_utf8(&raw) {
                if !reader.language_file(&file, &file, text, Origin::File) {
                    reader.script(&file, text, Origin::File);
                }
            } else {
                report.skip(file, "Văn bản cần UTF-8 hoặc UTF-16 có BOM.");
            }
            continue;
        }
        match bundle::unpack(&raw) {
            Ok(Some((decoded, files))) if files.is_empty() => reader.scan(&file, &decoded),
            Ok(Some((decoded, files))) => {
                for part in files {
                    reader.scan(&file, &decoded[part])
                }
            }
            Ok(None) if matches!(kind, Input::Binary) => reader.scan(&file, &raw),
            Ok(None) => report.skip(file, "Không nhận diện được định dạng gói Unity."),
            Err(_) => report.skip(file, bundle::INVALID),
        }
    }
    reader.finish_tables(report);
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
    // Skipped files are still part of the exact build required by Patcher.
    let hashes = fingerprint(root, &files)?;
    let mut report = UnityScan::default();
    let base = src.split(['-', '_']).next().unwrap().to_ascii_lowercase();
    let mut reader = Reader::new(&base, src, None);
    read_sources(root, inputs, &mut reader, &mut report)?;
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
        let file = rel.to_string_lossy().replace('\\', "/");
        let Some(raw) = read_limited(&path, 50 << 20)? else {
            report.skip(file, "Từ điển XUnity lớn hơn 50 MiB.");
            continue;
        };
        let Ok(data) = std::str::from_utf8(&raw) else {
            report.skip(file, "Từ điển XUnity không dùng mã hóa UTF-8.");
            continue;
        };
        for line in data.trim_start_matches('\u{feff}').lines() {
            if let Some((s, tr)) = pair(line) {
                reader.add(&file, "", &s, &tr)
            }
        }
    }
    if fingerprint(root, &files)? != hashes {
        return Err("Bản Unity thay đổi trong khi đọc.".into());
    }
    let mut project = Project {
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
    };
    if report.skipped > 0 {
        project.extra.insert("unity_scan".into(), json!(report));
    }
    Ok(project)
}

// Unity Localization CSV exports carry "Key,Id,English(en),..." headers.
// Only feed the chosen locale to XUnity. Repeated keys with inconsistent
// translations are ambiguous because runtime matching uses the source string.
impl Reader<'_> {
    fn table(&mut self, file: &str, data: &str) -> bool {
        let Some(sep) = data
            .lines()
            .next()
            .and_then(|s| s.bytes().find(|b| matches!(b, b',' | b'\t' | b';')))
        else {
            return false;
        };
        let mut rows = csv::ReaderBuilder::new()
            .delimiter(sep)
            .from_reader(data.as_bytes());
        let Ok(head) = rows.headers() else {
            return false;
        };
        let i2 = head.get(0) == Some("Term")
            && head.get(1) == Some("Type")
            && head
                .get(2)
                .is_some_and(|s| matches!(s, "Desc" | "Description"));
        let offset = if i2 {
            3
        } else if head.get(0).is_some_and(|s| s.eq_ignore_ascii_case("key")) {
            if head.get(1).is_some_and(|s| s.eq_ignore_ascii_case("id")) {
                2
            } else {
                1
            }
        } else {
            return false;
        };
        let mut langs: Vec<_> = head
            .iter()
            .enumerate()
            .skip(offset)
            .filter_map(|(idx, label)| Some((idx, tables::column(label)?)))
            .collect();
        if langs.is_empty() {
            return false;
        }
        // Two columns of one language cannot be told apart.
        let all: Vec<_> = langs.iter().map(|(_, l)| l.clone()).collect();
        langs.retain(|(_, l)| all.iter().filter(|o| *o == l).count() == 1);
        let rows = rows
            .records()
            .take(500000)
            .flatten()
            .filter(|r| {
                let kind = r.get(1).unwrap_or_default();
                !i2 || kind.is_empty() || kind.eq_ignore_ascii_case("Text")
            })
            .map(|r| {
                let cell = |(i, l): &(usize, String)| Some((l.clone(), r.get(*i)?.to_owned()));
                langs.iter().filter_map(cell).collect()
            })
            .collect();
        self.language_rows(file, rows);
        true
    }
    /// Attach another language of the same key. Texts that disagree or lose
    /// control codes are kept apart and never sent to a translator.
    fn reference(&mut self, idx: usize, code: &str, other: &str) {
        let e = &mut self.entries[idx];
        let conflict = !localize_core::qa("unity", &e.text, other).errors.is_empty()
            || e.extra
                .get("parallel")
                .and_then(|m| m.get(code))
                .is_some_and(|v| v != other)
            || e.extra
                .get("parallel_warning")
                .and_then(|m| m.get(code))
                .is_some();
        if conflict {
            if let Some(m) = e.extra.get_mut("parallel").and_then(Value::as_object_mut) {
                m.remove(code);
            }
        }
        e.extra
            .entry(if conflict {
                "parallel_warning".into()
            } else {
                "parallel".into()
            })
            .or_insert_with(|| json!({}))[code] = json!(other);
    }
}

#[cfg(test)]
fn packed(texts: &[&str]) -> Vec<u8> {
    let mut raw = vec![];
    for s in texts {
        raw.extend((s.len() as u32).to_le_bytes());
        raw.extend(s.as_bytes());
        raw.resize(raw.len().next_multiple_of(4), 0);
    }
    raw
}
#[cfg(test)]
fn read(src: &str, file: &[u8]) -> Vec<String> {
    let mut r = Reader::new(src, src, None);
    r.scan("sharedassets21.assets", file);
    r.entries.into_iter().map(|e| e.text).collect()
}
#[test]
fn object_table_reads_only_objects_that_hold_text() {
    let mono = |texts: &[&str]| {
        let mut raw = vec![1; 28];
        raw.extend(packed(texts));
        (objects::MONO_BEHAVIOUR, raw)
    };
    let file = objects::sample(&[
        (1, packed(&["Main Camera", "The Old Knight"])),
        (48, packed(&["Outline Softness", "Stencil Write Mask"])),
        (74, packed(&["wizard fly forward copy"])),
        mono(&["Options Label", "Options"]),
        mono(&[
            "Dialogue",
            "What?",
            "You found {0} gold & 50% more!",
            "OnClick",
            "p=",
        ]),
        mono(&["", "Horizontal", "Vertical", "Submit", "Cancel"]),
        mono(&["", "Cancel"]),
        mono(&["Roboto SDF", "Roboto", "Regular"]),
        (
            objects::TEXT_ASSET,
            packed(&["Intro Script", "Mio: Hi!\nLet's go home."]),
        ),
        (objects::TEXT_MESH, packed(&["Game Over"])),
    ]);
    assert_eq!(
        read("en", &file),
        [
            "Options",
            "What?",
            "You found {0} gold & 50% more!",
            "Cancel",
            "Hi!",
            "Let's go home.",
            "Game Over"
        ]
    );
    let names = objects::sample(&[
        (1, packed(&["主人公"])),
        mono(&["会話データ", "こんにちは"]),
    ]);
    assert_eq!(read("ja", &names), ["こんにちは"]);
    // A file without player text yields nothing, so it is not listed.
    assert!(read("en", &objects::sample(&[(28, packed(&["p=", "Old Map"]))])).is_empty());
    assert!(objects::table(&file[..file.len() - 8]).is_none());
    for cut in 0..200 {
        let _ = objects::table(&file[..cut]);
    }
}
#[test]
fn raw_assets_keep_player_text_and_drop_names() {
    for junk in [
        "p=",
        "Main Camera",
        "Text (TMP)",
        "Button (1)",
        "LiberationSans SDF",
        "UnityEngine.UI",
        "m_Script",
        "Hidden/Internal-Colored",
        "Canvas",
        "OnClick",
        "{0} / {1}",
    ] {
        assert!(!readable(junk, Origin::Raw), "{junk}");
    }
    for text in [
        "New Game",
        "Return to title screen",
        "What?",
        "You got {0} coins.",
        "HP & MP restored",
        "<color=red>Watch out</color> behind you!",
        "เริ่มเกม",
        "Начать",
        "I bought an iPhone yesterday",
    ] {
        assert!(readable(text, Origin::Raw), "{text}");
    }
    assert!(read("en", &packed(&["p=", "Main Camera", "New Game"])).is_empty());
    assert_eq!(
        read("en", &packed(&["p=", "New Game", "Where am I?"])),
        ["New Game", "Where am I?"]
    );
    assert_eq!(read("th", &packed(&["เริ่มเกม", "ออก", "ตั้งค่า"])).len(), 3);
}

#[test]
fn parallel_tsv_and_i2_select_regions_and_reject_ambiguous_keys() {
    let mut r = Reader::new("zh", "zh", None);
    let data = "Key\tId\t简体中文\t繁體中文\tJapanese\tEnglish\na\t22\t开始\t開始\t開始する\tStart";
    assert!(r.table("a.tsv", data));
    assert!(r.entries.is_empty());
    r.locale = "zh-Hans";
    assert!(r.table("a.tsv", data));
    assert_eq!(r.entries[0].text, "开始");
    assert_eq!(r.entries[0].extra["parallel"]["ja"], "開始する");
    r.table("b.csv","Term;Type;Desc;Chinese (Simplified);English\nb;Text;;开始;Begin\nc;Sprite;;test.png;test.png");
    assert_eq!(r.entries.len(), 1);
    assert_eq!(r.entries[0].extra["parallel_warning"]["en"], "Begin");
    // Names, codes and native names give the same columns as an I2 asset.
    let mut r = Reader::new("en", "en", None);
    let head = "Key,English(en),French,Português,Chinese (Traditional),日本語,Swedish(sv),Notes";
    assert!(r.table("c.csv", &format!("{head}\nd,Go,Aller,Ir,走,行く,Gå,verb")));
    assert_eq!(
        r.entries[0].extra["parallel"],
        json!({"fr":"Aller","pt":"Ir","zh-TW":"走","ja":"行く","sv":"Gå"})
    );
    assert!(!r.table("d.csv", "Key,Value\na,b"));
}
