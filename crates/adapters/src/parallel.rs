//! Optional MV/MZ locale directories. Match structural keys in the same read-only scan.
use super::*;
use localize_core::{shipped, Shipped};
use std::collections::{BTreeSet, HashMap};
mod cells;
mod edition;
mod events;
mod novel;
mod place;
mod tables;
pub use cells::{filled, write, Table, Writes};
pub use edition::{edition, fits};
pub use novel::novel;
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
/// Adds the languages of the game to a project of its main data, and what tells
/// where they were found and where a translation can take their place.
pub fn languages(root: &Path, p: &mut Project) {
    let found = attach(root, &mut p.entries, &p.source_lang);
    p.extra.insert("language_tables".into(), json!(found.files));
    p.extra
        .insert("language_writes".into(), json!(found.writes));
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
pub(crate) fn folder_language(name: &str) -> Option<String> {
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
