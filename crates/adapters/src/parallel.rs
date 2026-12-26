//! Optional MV/MZ locale directories. Match structural keys in the same read-only scan.
use super::*;
use localize_core::{shipped, Shipped};
use std::collections::{BTreeSet, HashMap};
mod cells;
mod events;
mod place;
mod tables;
pub use cells::{filled, write, Table, Writes};
pub use place::{place, Placed};
pub use tables::{Found, Sources};
pub(crate) fn locale(s: &str) -> Option<String> {
    let normalized = s.replace('_', "-");
    let mut parts = normalized.split('-');
    let language = parts.next()?.to_ascii_lowercase();
    if !matches!(
        language.as_str(),
        "ja" | "zh"
            | "ko"
            | "vi"
            | "es"
            | "en"
            | "de"
            | "fr"
            | "ru"
            | "it"
            | "pt"
            | "pl"
            | "id"
            | "th"
            | "tr"
            | "uk"
            | "nl"
            | "ar"
    ) {
        return None;
    }
    if let Some(area) = parts.next() {
        if parts.next().is_some()
            || !(2..=4).contains(&area.len())
            || !area.bytes().all(|c| c.is_ascii_alphabetic())
        {
            return None;
        }
        return Some(format!("{language}-{}", area.to_ascii_uppercase()));
    }
    Some(language)
}
pub fn folders(root: &Path) -> BTreeMap<String, PathBuf> {
    let mut out = BTreeMap::new();
    let mut ambiguous = BTreeSet::new();
    for dir in ["", "data", "locale", "locales", "lang", "languages", "i18n"] {
        let folder = root.join(dir);
        if !folder.canonicalize().is_ok_and(|r| r == folder) {
            continue;
        }
        let Ok(ls) = fs::read_dir(&folder) else {
            continue;
        };
        for item in ls.take(4096).flatten() {
            let name = item.file_name().to_string_lossy().into_owned();
            // data_en, data-en, dataEN, en_data or just en.
            let name = name.to_ascii_lowercase();
            let marks = ['_', '-', ' ', '.'];
            let code = name
                .strip_prefix("data")
                .or_else(|| name.strip_suffix("data"))
                .unwrap_or(&name)
                .trim_matches(marks);
            let Some(lang) = folder_language(code) else {
                continue;
            };
            let mut path = item.path();
            if !item.file_type().is_ok_and(|t| t.is_dir())
                || !path.canonicalize().is_ok_and(|p| p == path)
            {
                continue;
            }
            if path.join("data").is_dir() {
                path = path.join("data")
            }
            if !path.canonicalize().is_ok_and(|p| p == path)
                || ![
                    "System.json",
                    "Actors.json",
                    "Map001.json",
                    "Items.json",
                    "CommonEvents.json",
                ]
                .iter()
                .any(|f| path.join(f).is_file())
            {
                continue;
            }
            if out.insert(lang.clone(), path).is_some() {
                ambiguous.insert(lang);
            }
        }
    }
    out.retain(|lang, _| !ambiguous.contains(lang));
    out.into_iter().take(16).collect()
}
/// A folder that the game loads instead of `data` when it runs in one language.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Slot {
    pub folder: String,
    /// SHA-256 over the names, sizes and contents of the files in it.
    pub build: String,
}
/// Size and SHA-256 by file name.
pub type Listing = BTreeMap<String, (u64, String)>;
impl Slot {
    pub fn digest(files: &Listing) -> Result<String> {
        Ok(format!("{:x}", Sha256::digest(serde_json::to_vec(files)?)))
    }
}
/// The language folders of an MV/MZ game, with the data files in each.
pub fn slots(root: &Path) -> Result<BTreeMap<String, (Slot, Listing)>> {
    let mut out = BTreeMap::new();
    for (lang, path) in folders(root) {
        let folder = path
            .strip_prefix(root)?
            .to_str()
            .map(|s| s.replace('\\', "/"));
        let mut files = Listing::new();
        for item in fs::read_dir(&path)? {
            let item = item?;
            let Some(name) = item.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            let file = item.path();
            if !name.ends_with(".json")
                || !item.file_type()?.is_file()
                || file.canonicalize()? != file
            {
                continue;
            }
            let mut h = Sha256::new();
            let size = io::copy(&mut fs::File::open(file)?, &mut h)?;
            files.insert(name, (size, format!("{:x}", h.finalize())));
        }
        if let Some(folder) = folder {
            let build = Slot::digest(&files)?;
            out.insert(lang, (Slot { folder, build }, files));
        }
    }
    Ok(out)
}
/// What all languages of a game may take together.
const TOTAL: u64 = 1 << 30;
fn set(e: &mut Entry, lang: &str, text: &str, loose: bool) {
    let field = if loose {
        "parallel_loose"
    } else if shipped("", lang, &e.text, text) == Shipped::Differs {
        "parallel_warning"
    } else {
        "parallel"
    };
    for key in ["parallel", "parallel_loose", "parallel_warning"] {
        if let Some(all) = e.extra.get_mut(key).and_then(Value::as_object_mut) {
            all.remove(lang);
            if all.is_empty() {
                e.extra.remove(key);
            }
        }
    }
    e.extra.entry(field.into()).or_insert_with(|| json!({}))[lang] = json!(text);
}
/// Adds the languages that come with the game to its lines. Returns the files
/// outside the language folders that had text for them.
pub fn attach(root: &Path, entries: &mut [Entry], source: &str) -> Found {
    let mut files: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, e) in entries.iter().enumerate() {
        files.entry(e.file.clone()).or_default().push(i);
    }
    let folders: Vec<_> = folders(root)
        .into_iter()
        .filter(|(lang, _)| !lang.eq_ignore_ascii_case(source))
        .collect();
    let mut budget = TOTAL;
    let mut load = |file: PathBuf| -> Option<Value> {
        if file.canonicalize().ok()? != file {
            return None;
        }
        let meta = file.metadata().ok()?;
        if !meta.is_file() || meta.len() > budget.min(32 << 20) {
            return None;
        }
        budget -= meta.len();
        let raw = fs::read_to_string(file).ok()?;
        serde_json::from_str(raw.trim_start_matches('\u{feff}')).ok()
    };
    for (file, indices) in &files {
        let Some(name) = file.strip_prefix("data/") else {
            continue;
        };
        if folders.is_empty() || !script::supported(name) || name.contains(['/', ':', '\\']) {
            continue;
        }
        let Some(own) = load(root.join("data").join(name)) else {
            continue;
        };
        for (lang, path) in &folders {
            let Some(other) = load(path.join(name)) else {
                continue;
            };
            let mut lines = events::pair(name, &own, &other);
            for i in indices {
                let e = &mut entries[*i];
                let Some(line) = lines.remove(&e.id) else {
                    continue;
                };
                set(e, lang, &line.text, line.loose);
            }
        }
    }
    tables::Reader {
        root,
        source,
        folders: &folders,
        load: &mut load,
    }
    .attach(entries)
}

/// Code of a folder or of a language name used by "translate <language>". Many
/// games name the folder after a country or a script instead of a language.
fn folder_language(name: &str) -> Option<String> {
    let name = name.to_ascii_lowercase();
    let code = match name.as_str() {
        "schinese" | "simplified_chinese" | "cn" | "sc" | "chs" | "gb" | "zh_hans" | "zh-hans" => {
            "zh-CN"
        }
        "tchinese"
        | "traditional_chinese"
        | "tc"
        | "tw"
        | "cht"
        | "big5"
        | "zh_hant"
        | "zh-hant" => "zh-TW",
        "chinese" | "zho" | "chi" => "zh",
        "japanese" | "jp" | "jpn" => "ja",
        "english" | "eng" => "en",
        "french" => "fr",
        "vietnamese" => "vi",
        "korean" | "kr" | "kor" => "ko",
        "spanish" => "es",
        "russian" => "ru",
        "czech" => "cs",
        "danish" => "da",
        "german" => "de",
        "italian" => "it",
        "ukrainian" => "uk",
        "malay" => "ms",
        "portuguese" => "pt",
        _ => return locale(&name),
    };
    Some(code.into())
}
pub fn translations(root: &Path) -> BTreeMap<String, PathBuf> {
    let folder = root.join("game/tl");
    let mut out = BTreeMap::new();
    if folder.canonicalize().ok().as_ref() != Some(&folder) {
        return out;
    }
    let Ok(ls) = fs::read_dir(folder) else {
        return out;
    };
    for path in ls.take(256).flatten().map(|f| f.path()) {
        if path.canonicalize().ok().as_ref() != Some(&path) || !path.is_dir() {
            continue;
        }
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if let Some(lang) = folder_language(&name) {
            out.insert(lang, path);
        }
    }
    out
}
/// Languages of a Ren'Py game, from source folders and compiled scripts.
pub fn renpy_languages(root: &Path) -> BTreeSet<String> {
    let packed = text::compiled::list(root).unwrap_or_default().scripts;
    translations(root)
        .into_keys()
        .chain(packed.iter().filter_map(|s| folder_language(s.language()?)))
        .collect()
}
/// Menus, choices and names from "translate <language> strings" blocks. Ren'Py
/// looks these up by text, so one pair serves every place. None marks a clash.
fn renpy_strings(dir: &Path, budget: &mut u64) -> BTreeMap<String, Option<String>> {
    let literal = |s: &str| {
        let mut found = vec![];
        text::renpy("", s, &mut found);
        (found.len() == 1 && found[0].speaker.is_empty()).then(|| found.remove(0).text)
    };
    let mut out = BTreeMap::new();
    let mut dirs = vec![dir.to_path_buf()];
    let mut seen = 0;
    while let Some(dir) = dirs.pop() {
        let Ok(items) = fs::read_dir(dir) else {
            continue;
        };
        for path in items.flatten().map(|i| i.path()) {
            seen += 1;
            if seen > 4096 || path.canonicalize().ok().as_ref() != Some(&path) {
                continue;
            }
            if path.is_dir() {
                dirs.push(path);
                continue;
            }
            let Ok(meta) = path.metadata() else { continue };
            if path.extension().is_none_or(|e| e != "rpy") || meta.len() > (*budget).min(8 << 20) {
                continue;
            }
            *budget -= meta.len();
            let Ok(raw) = fs::read_to_string(path) else {
                continue;
            };
            let mut block = false;
            let mut old = None;
            for line in raw.trim_start_matches('\u{feff}').lines() {
                let s = line.trim();
                if s.is_empty() || s.starts_with('#') {
                    continue;
                }
                if !line.starts_with([' ', '\t']) {
                    let mut words = s.trim_end_matches(':').split_whitespace();
                    block = words.next() == Some("translate") && words.nth(1) == Some("strings");
                    old = None;
                } else if let Some(s) = s.strip_prefix("old ").filter(|_| block) {
                    old = literal(s.trim());
                } else if let Some(s) = s.strip_prefix("new ").filter(|_| block) {
                    if let (Some(old), Some(new)) = (old.take(), literal(s.trim())) {
                        out.entry(old)
                            .and_modify(|v: &mut Option<String>| {
                                if v.as_ref() != Some(&new) {
                                    *v = None
                                }
                            })
                            .or_insert(Some(new.clone()));
                    }
                }
            }
        }
    }
    out
}
fn compare(e: &mut Entry, lang: &str, other: &str) {
    let key = if qa("renpy", &e.text, other).errors.is_empty() {
        "parallel"
    } else {
        "parallel_warning"
    };
    e.extra.entry(key.into()).or_insert_with(|| json!({}))[lang] = json!(other);
}
pub fn renpy(root: &Path, entries: &mut [Entry], source: &str) {
    for (name, packed) in text::compiled::languages(root) {
        let Some(lang) = folder_language(&name).filter(|l| !source.eq_ignore_ascii_case(l)) else {
            continue;
        };
        for e in entries.iter_mut() {
            let line = e.extra.get("renpy_id").and_then(|id| {
                let lines = packed.blocks.get(id[0].as_str()?)?;
                lines.get(id[1].as_u64()? as usize)
            });
            // Ren'Py translates dialogue by identifier and everything else by text.
            let other = line.or_else(|| {
                (e.kind != "dialogue")
                    .then(|| packed.strings.get(&e.text)?.as_ref())
                    .flatten()
            });
            if let Some(other) = other {
                compare(e, &lang, other);
            }
        }
    }
    let mut files = BTreeMap::<String, Vec<usize>>::new();
    for (i, e) in entries.iter().enumerate() {
        files.entry(e.file.clone()).or_default().push(i)
    }
    let mut budget = 64 * 1024 * 1024u64;
    for (lang, dir) in translations(root).into_iter().take(24) {
        if source.eq_ignore_ascii_case(&lang) {
            continue;
        }
        let strings = renpy_strings(&dir, &mut budget);
        for e in entries.iter_mut().filter(|e| e.kind != "dialogue") {
            let Some(Some(other)) = strings.get(&e.text) else {
                continue;
            };
            compare(e, &lang, other);
        }
        for (file, idx) in &files {
            let Some(relative) = file.strip_prefix("game/") else {
                continue;
            };
            if relative
                .split('/')
                .any(|x| x.starts_with('.') || x.contains(['\\', ':']))
            {
                continue;
            }
            let path = dir.join(relative);
            if path.canonicalize().ok().as_ref() != Some(&path) || !path.is_file() {
                continue;
            }
            let Ok(meta) = path.metadata() else { continue };
            if meta.len() > budget || meta.len() > 8 * 1024 * 1024 {
                continue;
            }
            budget -= meta.len();
            let Ok(raw) = fs::read_to_string(path) else {
                continue;
            };
            let mut old = None;
            let mut lineno = None;
            let mut block = false;
            let mut map = BTreeMap::<usize, Option<(Entry, Entry)>>::new();
            for line in raw.trim_start_matches('\u{feff}').lines().map(str::trim) {
                if line.is_empty() {
                    continue;
                }
                if let Some((name, n)) = line
                    .strip_prefix("# ")
                    .and_then(|s| s.rsplit_once(':'))
                    .filter(|(_, n)| n.parse::<usize>().is_ok())
                {
                    old = None;
                    lineno = if name == file || name == relative {
                        n.parse().ok()
                    } else {
                        None
                    };
                    block = false;
                    continue;
                }
                if line.starts_with("translate ") {
                    block = line.ends_with(':');
                    old = None;
                    continue;
                }
                if !block {
                    continue;
                }
                if let Some(s) = line.strip_prefix("# ") {
                    old = Some(s);
                    continue;
                }
                if let (Some(n), Some(s)) = (lineno.take(), old.take()) {
                    let mut a = vec![];
                    let mut b = vec![];
                    text::renpy(file, s, &mut a);
                    text::renpy(file, line, &mut b);
                    if a.len() == 1 && b.len() == 1 && a[0].speaker == b[0].speaker {
                        map.entry(n)
                            .and_modify(|r| *r = None)
                            .or_insert(Some((a.remove(0), b.remove(0))));
                    }
                }
            }
            // Some approved localizations have a header line inserted or removed.
            // Require independent anchors and a dominant single offset in this file.
            let mut votes = BTreeMap::<i64, usize>::new();
            let mut anchors = BTreeSet::new();
            for i in idx {
                let e = &entries[*i];
                if e.text.chars().count() < 12 || !anchors.insert(&e.text) {
                    continue;
                }
                let Some(n) = e.loc[0].as_i64() else { continue };
                let matching: Vec<_> = (-3..=3)
                    .filter(|delta| {
                        map.get(&((n + delta) as usize))
                            .and_then(Option::as_ref)
                            .is_some_and(|(a, _)| {
                                a.text == e.text && a.speaker == e.speaker && a.kind == e.kind
                            })
                    })
                    .collect();
                if matching.len() == 1 {
                    *votes.entry(matching[0]).or_default() += 1
                }
            }
            let delta = votes
                .iter()
                .find(|(_, v)| **v >= 3 && **v * 100 >= votes.values().sum::<usize>() * 85)
                .map_or(0, |(k, _)| *k);
            for i in idx {
                let e = &mut entries[*i];
                let Some(n) = e.loc[0].as_u64() else { continue };
                let Some(Some((a, b))) = map.get(&((n as i64 + delta) as usize)) else {
                    continue;
                };
                if e.speaker != a.speaker || e.text != a.text || e.kind != a.kind {
                    continue;
                }
                compare(e, &lang, &b.text);
            }
        }
    }
}

/// Read only sibling data_<locale>/scenario trees. Paths come from freshly
/// extracted .ks files. Offsets within a file vary with encoded text length.
pub fn tyrano(root: &Path, rows: &mut [Entry], source: &str) {
    let mut budget = 96 * 1024 * 1024u64;
    for prefix in text::TYRANO_ROOTS {
        let folder = root.join(prefix);
        if folder.canonicalize().ok().as_deref() != Some(&folder) {
            continue;
        }
        let mut groups = BTreeMap::<String, Vec<usize>>::new();
        let base = format!("{prefix}data/scenario/");
        for (index, row) in rows.iter().enumerate() {
            if let Some(rel) = row.file.strip_prefix(&base).filter(|s| {
                s.ends_with(".ks")
                    && !s.contains(['\\', ':'])
                    && !s.split('/').any(|p| p == ".." || p.is_empty())
            }) {
                groups.entry(rel.into()).or_default().push(index);
            }
        }
        if groups.is_empty() {
            continue;
        }
        let Ok(items) = fs::read_dir(&folder) else {
            continue;
        };
        let mut choices = BTreeMap::<String, Vec<PathBuf>>::new();
        for item in items.take(4096).flatten() {
            let name = item.file_name().to_string_lossy().into_owned();
            let Some(code) = name
                .strip_prefix("data_")
                .or_else(|| name.strip_prefix("data-"))
                .and_then(folder_language)
            else {
                continue;
            };
            if !code.eq_ignore_ascii_case(source) && item.file_type().is_ok_and(|t| t.is_dir()) {
                choices
                    .entry(code)
                    .or_default()
                    .push(item.path().join("scenario"));
            }
        }
        for (code, dirs) in choices.into_iter().take(16) {
            let [dir] = dirs.as_slice() else { continue };
            if dir.canonicalize().as_ref().ok() != Some(dir) {
                continue;
            }
            for (rel, indices) in &groups {
                let path = dir.join(rel);
                if path.canonicalize().as_ref().ok() != Some(&path) {
                    continue;
                }
                let Ok(meta) = path.metadata() else { continue };
                if !meta.is_file() || meta.len() > budget.min(8 * 1024 * 1024) {
                    continue;
                }
                budget -= meta.len();
                let Ok(raw) = fs::read(&path) else { continue };
                let Ok(decoded) = text::decode_ks(&raw) else {
                    continue;
                };
                let data = decoded.trim_start_matches('\u{feff}');
                let mut secondary = vec![];
                text::tyrano(&rows[indices[0]].file, data, &mut secondary);
                crate::scenes::attach("tyrano", data, &mut secondary);
                let by_id: HashMap<_, _> = secondary.iter().map(|e| (&e.id, e)).collect();
                for &index in indices {
                    let row = &mut rows[index];
                    let Some(other) = by_id.get(&row.id) else {
                        continue;
                    };
                    if row.kind != other.kind
                        || row.speaker != other.speaker
                        || row.extra.get("context") != other.extra.get("context")
                        || row.extra.get("scene") != other.extra.get("scene")
                        || row.loc[1] != other.loc[1]
                    {
                        continue;
                    }
                    let field = if qa("tyrano", &row.text, &other.text).errors.is_empty() {
                        "parallel"
                    } else {
                        "parallel_warning"
                    };
                    row.extra.entry(field.into()).or_insert_with(|| json!({}))[&code] =
                        json!(other.text);
                }
            }
        }
    }
}
