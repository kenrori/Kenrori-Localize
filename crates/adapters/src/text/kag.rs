//! Languages of a TyranoScript game: the file data/others/lang/<name>.json that
//! [lang_set] loads, or a folder data_<language> beside data.
use super::*;

/// Where a game keeps its scenarios for one language.
pub(crate) enum Place {
    /// Replaces pieces of the main scenarios while the game runs.
    Table(PathBuf),
    /// Has scenarios of its own.
    Folder(PathBuf),
}
/// Languages beside `data`, the folder with the main scenarios.
pub(crate) fn places(data: &Path) -> BTreeMap<String, Place> {
    let mut out = BTreeMap::new();
    let real = |p: &Path| p.canonicalize().is_ok_and(|c| c == p);
    let base = data.parent().unwrap_or(data);
    let mut twice = vec![];
    for item in fs::read_dir(base)
        .into_iter()
        .flatten()
        .take(4096)
        .flatten()
    {
        let name = item.file_name().to_string_lossy().into_owned();
        let code = name
            .strip_prefix("data_")
            .or_else(|| name.strip_prefix("data-"))
            .and_then(crate::parallel::folder_language);
        let Some(code) = code else { continue };
        let path = item.path().join("scenario");
        if path.is_dir() && real(&path) && out.insert(code.clone(), Place::Folder(path)).is_some() {
            twice.push(code);
        }
    }
    for code in twice {
        out.remove(&code);
    }
    let tables = fs::read_dir(data.join("others/lang"));
    let mut tables: Vec<_> = tables
        .into_iter()
        .flatten()
        .take(256)
        .flatten()
        .map(|i| i.path())
        .collect();
    tables.sort();
    for path in tables {
        let stem = path.file_stem().unwrap_or_default().to_string_lossy();
        let code = crate::parallel::folder_language(&stem);
        if let Some(code) = code.filter(|_| {
            path.extension().is_some_and(|e| e == "json") && path.is_file() && real(&path)
        }) {
            out.insert(code, Place::Table(path));
        }
    }
    out
}

/// The part of a language file that holds lines of the scenarios.
pub(crate) struct Table(Value);
impl Table {
    pub fn read(path: &Path) -> Result<Self> {
        if path.metadata()?.len() > 32 << 20 {
            return Err("Tệp ngôn ngữ quá lớn.".into());
        }
        let raw = fs::read_to_string(path)?;
        let mut all: Value = serde_json::from_str(raw.trim_start_matches('\u{feff}'))?;
        Ok(Self(all["scenes"].take()))
    }
    /// What the player reads for one entry of data/scenario/`scene`. The engine
    /// looks up each piece between tags, not the whole line.
    pub fn text(&self, scene: &str, e: &Entry) -> Option<String> {
        let scene = self.0.get(scene)?;
        let text = version::original(e);
        if e.kind == "choice" {
            let mut found = scene["tag"].as_object()?.values().filter_map(|tag| {
                let new = tag["text"].get(text)?.as_str()?;
                (!new.is_empty()).then_some(new)
            });
            let first = found.next()?;
            return found.all(|n| n == first).then(|| first.into());
        }
        let map = scene["scenario"].as_object()?;
        let mut out = String::new();
        let mut any = false;
        for part in parts(text) {
            match part {
                Part::Tag(raw) => out.push_str(raw),
                Part::Text(raw, value) => {
                    let new = map.get(&value).and_then(Value::as_str);
                    if let Some(new) = new.filter(|n| !n.is_empty()) {
                        any = true;
                        let mut new = new.replace('\\', "\\\\").replace('[', "\\[");
                        if raw.contains("\\]") {
                            new = new.replace(']', "\\]");
                        }
                        out.push_str(&new);
                    } else {
                        out.push_str(raw);
                    }
                }
            }
        }
        any.then_some(out)
    }
}
/// The inside of the tag at the start of a line, and what follows it. A bracket
/// between quotes does not end the tag.
pub(super) fn tag(line: &str) -> Option<(&str, &str)> {
    match parts(line).first()? {
        Part::Tag(raw) => Some((
            raw.strip_prefix('[')?.strip_suffix(']')?,
            &line[raw.len()..],
        )),
        Part::Text(..) => None,
    }
}
enum Part<'a> {
    Tag(&'a str),
    /// As written, and as the engine reads it.
    Text(&'a str, String),
}
/// Split one line the way kag.parser.js does.
fn parts(line: &str) -> Vec<Part<'_>> {
    let mut out = vec![];
    let (mut start, mut text) = (0, String::new());
    // An underscore at the start of a line only keeps the spaces after it.
    if line.starts_with('_') {
        out.push(Part::Tag(&line[..1]));
        start = 1;
    }
    let (mut depth, mut quote, mut escaped) = (0, None, false);
    for (i, c) in line.char_indices().skip(start) {
        if depth > 0 {
            match (c, quote) {
                ('"' | '\'' | '`', None) => quote = Some(c),
                (_, Some(q)) if q == c => quote = None,
                ('[', None) => depth += 1,
                (']', None) => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                out.push(Part::Tag(&line[start..=i]));
                start = i + 1;
            }
        } else if escaped {
            text.push(c);
            escaped = false;
        } else if c == '[' {
            if !text.is_empty() {
                out.push(Part::Text(&line[start..i], std::mem::take(&mut text)));
            }
            (start, depth) = (i, 1);
        } else if c == '\\' {
            escaped = true;
        } else {
            text.push(c);
        }
    }
    if depth > 0 {
        out.push(Part::Tag(&line[start..]));
    } else if !text.is_empty() {
        out.push(Part::Text(&line[start..], text));
    }
    out
}
/// Path of a scenario below its folder, which is also its name in the engine.
pub(crate) fn scene(file: &str) -> Option<&str> {
    let (_, name) = file.split_once("/scenario/")?;
    let clean = name.ends_with(".ks")
        && !name.contains(['\\', ':'])
        && !name.split('/').any(|p| p == ".." || p.is_empty());
    clean.then_some(name)
}
/// A scenario of the main folder, or of the folder of the language in `edition`.
pub fn allowed(file: &str, edition: Option<&str>) -> bool {
    let own = |dir: &str| {
        dir == "data"
            || edition.is_some_and(|lang| {
                let name = dir
                    .strip_prefix("data_")
                    .or_else(|| dir.strip_prefix("data-"));
                name.and_then(crate::parallel::folder_language).as_deref() == Some(lang)
            })
    };
    scene(file).is_some()
        && !file
            .split('/')
            .any(|v| v.eq_ignore_ascii_case("save") || v.eq_ignore_ascii_case("saves"))
        && TYRANO_ROOTS.iter().any(|prefix| {
            let dir = file
                .strip_prefix(prefix)
                .and_then(|p| p.split_once("/scenario/"));
            dir.is_some_and(|(dir, _)| own(dir))
        })
}
/// Show the text of a language file as the text to translate.
pub(crate) fn adopt(table: &Path, entries: &mut [Entry]) -> Result<()> {
    let table = Table::read(table)?;
    let mut any = false;
    for e in entries {
        let text = scene(&e.file).and_then(|s| table.text(s, e));
        let Some(text) = text.filter(|t| !t.trim().is_empty()) else {
            e.extra.insert("unshipped".into(), json!(true));
            continue;
        };
        any = true;
        if text != e.text {
            let old = std::mem::replace(&mut e.text, text);
            e.extra.insert("original".into(), json!(old));
        }
    }
    if !any {
        return Err(version::NOT_SHIPPED.into());
    }
    Ok(())
}
