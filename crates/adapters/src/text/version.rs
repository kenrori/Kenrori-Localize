//! The translations that a Ren'Py game ships with, from source and compiled
//! scripts. The engine finds dialogue by name and everything else by text.
use super::*;
use std::collections::{BTreeSet, HashMap};

struct Note {
    who: String,
    text: String,
    lines: Vec<String>,
}
#[derive(Default)]
pub(crate) struct Version {
    /// None marks a text with two different translations.
    strings: HashMap<String, Option<String>>,
    blocks: HashMap<String, Vec<String>>,
    /// Blocks by the place in the main script that a comment gives. This helps
    /// when the main script changed after it was translated.
    notes: HashMap<String, BTreeMap<usize, Option<Note>>>,
}
/// Text of the main script, also when the entry shows a translation.
pub(crate) fn original(e: &Entry) -> &str {
    let kept = e.extra.get("original").and_then(Value::as_str);
    kept.unwrap_or(&e.text)
}
/// Which line of its block an entry is. More than 0 for lines that only a
/// translation has.
fn line(e: &Entry) -> usize {
    let index = e.extra.get("renpy_id").and_then(|id| id[1].as_u64());
    index.unwrap_or(0) as usize
}
impl Version {
    fn string(&mut self, old: String, new: String) {
        self.strings
            .entry(old)
            .and_modify(|v| {
                if v.as_ref() != Some(&new) {
                    *v = None
                }
            })
            .or_insert(Some(new.clone()));
    }
    fn len(&self) -> usize {
        self.strings.len() + self.blocks.len()
    }
    /// What the player reads in place of each entry. None where this version has
    /// nothing, so the engine keeps the main script.
    pub fn lines<'a>(&'a self, entries: &[Entry]) -> Vec<Option<&'a [String]>> {
        let mut out: Vec<Option<&[String]>> = entries
            .iter()
            .map(|e| {
                let first = e.extra.get("renpy_id").and_then(|id| id[0].as_str());
                let more = e.extra.get("renpy_ids").and_then(Value::as_array);
                let more = more.into_iter().flatten().filter_map(Value::as_str);
                let named = first
                    .into_iter()
                    .chain(more)
                    .find_map(|id| self.blocks.get(id));
                if named.is_some() || first.is_some() && e.kind == "dialogue" {
                    return named.map(|l| l.get(line(e)..).unwrap_or(&[]));
                }
                let string = self.strings.get(original(e))?.as_ref()?;
                Some(std::slice::from_ref(string))
            })
            .collect();
        self.noted(entries, &mut out);
        out
    }
    /// Some games have a line inserted or removed at the top of a file. Require
    /// independent anchors and a dominant single offset in this file.
    fn noted<'a>(&'a self, entries: &[Entry], out: &mut [Option<&'a [String]>]) {
        let mut files = HashMap::<&str, Vec<usize>>::new();
        for (i, e) in entries.iter().enumerate() {
            if e.kind == "dialogue" && line(e) == 0 && self.notes.contains_key(&e.file) {
                files.entry(&e.file).or_default().push(i);
            }
        }
        for (file, rows) in files {
            let notes = &self.notes[file];
            let find = |e: &Entry, delta: i64| {
                let n = usize::try_from(e.loc[0].as_i64()? + delta).ok()?;
                let note = notes.get(&n)?.as_ref()?;
                (note.who == e.speaker && note.text == original(e)).then_some(note)
            };
            let mut votes = BTreeMap::<i64, usize>::new();
            let mut anchors = BTreeSet::new();
            for e in rows.iter().map(|i| &entries[*i]) {
                if original(e).chars().count() < 12 || !anchors.insert(original(e)) {
                    continue;
                }
                let mut hits = (-3..=3).filter(|delta| find(e, *delta).is_some());
                if let (Some(delta), None) = (hits.next(), hits.next()) {
                    *votes.entry(delta).or_default() += 1;
                }
            }
            let all: usize = votes.values().sum();
            let delta = votes
                .iter()
                .find(|(_, v)| **v >= 3 && **v * 100 >= all * 85)
                .map_or(0, |(k, _)| *k);
            for i in rows {
                if out[i].is_none() {
                    out[i] = find(&entries[i], delta).map(|n| &n.lines[..]);
                }
            }
        }
    }
}

/// Folders and "translate" statements name a language in many ways. Where two
/// names mean one language, the fuller version counts.
pub(crate) fn versions(root: &Path) -> BTreeMap<String, Version> {
    let mut out = BTreeMap::<String, Version>::new();
    for (name, version) in all(root) {
        let Some(code) = crate::parallel::folder_language(&name) else {
            continue;
        };
        if out.get(&code).is_none_or(|v| v.len() < version.len()) {
            out.insert(code, version);
        }
    }
    out
}
fn all(root: &Path) -> BTreeMap<String, Version> {
    let mut all = BTreeMap::<String, Version>::new();
    let mut budget = 64u64 << 20;
    for path in sources(root) {
        let len = path.metadata().map_or(u64::MAX, |m| m.len());
        if len > budget.min(8 << 20) {
            continue;
        }
        budget -= len;
        let Ok(data) = fs::read_to_string(path) else {
            continue;
        };
        let found = source::translated(&data);
        for (language, old, new) in found.strings {
            all.entry(language).or_default().string(old, new);
        }
        for block in found.blocks {
            let version = all.entry(block.language).or_default();
            if let (Some((file, n)), Some((who, text))) = (block.place, block.old) {
                let lines = block.lines.clone();
                version
                    .notes
                    .entry(file)
                    .or_default()
                    .entry(n)
                    .and_modify(|v| *v = None)
                    .or_insert(Some(Note { who, text, lines }));
            }
            version.blocks.insert(block.name, block.lines);
        }
    }
    let mut budget = 64u64 << 20;
    for script in compiled::list(root).unwrap_or_default().scripts {
        if script.language().is_none_or(|l| l == "None") {
            continue;
        }
        let Ok(raw) = script.read() else { continue };
        let Some(left) = budget.checked_sub(raw.len() as u64) else {
            break;
        };
        budget = left;
        let Ok(text) = compiled::parse(&script.name, &raw) else {
            continue;
        };
        for (language, old, new) in text.strings {
            all.entry(language).or_default().string(old, new);
        }
        for (language, id, lines) in text.blocks {
            all.entry(language).or_default().blocks.insert(id, lines);
        }
    }
    all
}
/// Source files under game/tl, in a fixed order.
fn sources(root: &Path) -> Vec<PathBuf> {
    let mut out = vec![];
    let mut dirs: Vec<_> = crate::parallel::translations(root).into_values().collect();
    let mut seen = 0;
    while let Some(dir) = dirs.pop() {
        let Ok(items) = fs::read_dir(dir) else {
            continue;
        };
        for path in items.flatten().map(|i| i.path()) {
            seen += 1;
            if seen > 100_000 || path.canonicalize().ok().as_ref() != Some(&path) {
                continue;
            }
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|e| e == "rpy") {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}
/// The names under which the engine knows a language.
pub fn names(root: &Path, lang: &str) -> Vec<String> {
    let mut out: Vec<_> = all(root).into_keys().collect();
    out.retain(|name| crate::parallel::folder_language(name).as_deref() == Some(lang));
    out
}
/// Files that the version in `lang` comes from: sources, then compiled scripts.
pub(crate) fn files(root: &Path, lang: &str) -> Result<(Vec<PathBuf>, Vec<compiled::Script>)> {
    let mine = |name: &str| crate::parallel::folder_language(name).as_deref() == Some(lang);
    let base = root.join("game/tl");
    let mut loose = vec![];
    for path in sources(root) {
        let folder = path.strip_prefix(&base)?.components().next();
        if folder.is_some_and(|f| mine(&f.as_os_str().to_string_lossy())) {
            loose.push(path.strip_prefix(root)?.to_owned());
        }
    }
    let mut packed = compiled::list(root)?.scripts;
    packed.retain(|s| s.language().is_some_and(mine));
    Ok((loose, packed))
}
/// Lines that share one place in the script: what happens before it stays with
/// the first, what follows goes with the last.
fn close(rows: &mut [Entry], more: usize) {
    if more == 0 {
        return;
    }
    let start = rows.len() - more - 1;
    let count = rows[start..].len();
    for (n, e) in rows[start..].iter_mut().enumerate() {
        let Some(scene) = e.extra.get_mut("scene").and_then(Value::as_object_mut) else {
            continue;
        };
        if n > 0 {
            scene.remove("stage");
            scene.remove("voice");
        }
        if n + 1 < count {
            scene.remove("jump");
            scene.remove("exit");
        }
    }
}
/// Show what the player reads in `lang` as the text to translate. Lines that
/// the version leaves out keep the text of the main script, as in the game.
pub(crate) fn adopt(root: &Path, lang: &str, entries: &mut Vec<Entry>) -> Result<()> {
    let all = versions(root);
    let version = all.get(lang).ok_or(NOT_SHIPPED)?;
    let lines = version.lines(entries);
    if lines.iter().all(Option::is_none) {
        return Err(NOT_SHIPPED.into());
    }
    let mut out = Vec::with_capacity(entries.len());
    for (mut e, lines) in entries.iter().cloned().zip(lines) {
        let mut lines = lines
            .unwrap_or(&[])
            .iter()
            .enumerate()
            .filter(|(_, l)| readable(l));
        let Some((_, first)) = lines.next() else {
            e.extra.insert("unshipped".into(), json!(true));
            out.push(e);
            continue;
        };
        let count = lines.clone().count();
        let more: Vec<_> = lines
            .map(|(n, text)| {
                let mut more = e.clone();
                more.id = format!("{}:+{n}", e.id);
                more.text.clone_from(text);
                more.extra.remove("renpy_ids");
                if let Some(id) = more.extra.get_mut("renpy_id") {
                    id[1] = json!(n);
                }
                more
            })
            .collect();
        if *first != e.text {
            let text = std::mem::replace(&mut e.text, first.clone());
            e.extra.insert("original".into(), json!(text));
        }
        out.push(e);
        out.extend(more);
        close(&mut out, count);
    }
    *entries = out;
    Ok(())
}
pub(crate) const NOT_SHIPPED: &str =
    "Không đọc được bản dịch này trong game. Hãy quét lại hoặc dịch từ kịch bản chính.";
