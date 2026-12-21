//! Optional MV/MZ locale directories. Match structural keys in the same read-only scan.
use super::*;
use std::collections::{BTreeSet, HashMap};
fn locale(s: &str) -> Option<String> {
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
            let Some(lang) = locale(
                name.strip_prefix("data_")
                    .or_else(|| name.strip_prefix("data-"))
                    .unwrap_or(&name),
            ) else {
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
pub fn attach(root: &Path, entries: &mut [Entry], source: &str) {
    let mut files: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, e) in entries.iter().enumerate() {
        files.entry(e.file.clone()).or_default().push(i);
    }
    let mut budget = 96 * 1024 * 1024u64;
    for (lang, path) in folders(root) {
        if lang.eq_ignore_ascii_case(source) {
            continue;
        }
        for (file, indices) in &files {
            let Some(name) = file.strip_prefix("data/") else {
                continue;
            };
            if !script::supported(name) || name.contains(['/', ':', '\\']) {
                continue;
            }
            let file = path.join(name);
            if !file.canonicalize().is_ok_and(|p| p == file) {
                continue;
            }
            let Ok(meta) = file.metadata() else { continue };
            if !meta.is_file() || meta.len() > budget.min(16 * 1024 * 1024) {
                continue;
            }
            budget -= meta.len();
            let Ok(raw) = fs::read_to_string(file) else {
                continue;
            };
            let Ok(value) = serde_json::from_str(raw.trim_start_matches('\u{feff}')) else {
                continue;
            };
            let mut others = vec![];
            if script::collect(name, &value, &mut others).is_err() {
                continue;
            }
            let by_id: HashMap<_, _> = others.iter().map(|e| (&e.id, e)).collect();
            for i in indices {
                let e = &mut entries[*i];
                let Some(b) = by_id.get(&e.id) else { continue };
                if b.kind != e.kind
                    || e.loc != b.loc
                    || e.speaker != b.speaker
                    || e.extra.get("object_id") != b.extra.get("object_id")
                    || e.extra.get("context") != b.extra.get("context")
                {
                    continue;
                }
                let field = if qa("", &e.text, &b.text).errors.is_empty() {
                    "parallel"
                } else {
                    "parallel_warning"
                };
                e.extra.entry(field.into()).or_insert_with(|| json!({}))[&lang] = json!(b.text);
            }
        }
    }
}
