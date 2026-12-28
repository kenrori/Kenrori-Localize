//! Languages of Ren'Py and TyranoScript games, beside the text to translate.
use super::*;
use crate::text::{kag, version, Edition};
use regex::Regex;
use std::sync::LazyLock;

fn add(engine: &str, e: &mut Entry, lang: &str, other: &str) {
    let key = if qa(engine, &e.text, other).errors.is_empty() {
        "parallel"
    } else {
        "parallel_warning"
    };
    e.extra.entry(key.into()).or_insert_with(|| json!({}))[lang] = json!(other);
}
/// The main script, for a project that starts from a translation. Lines that
/// the translation lacks show it in both columns.
fn main(engine: &str, rows: &mut [Entry], edition: Option<&Edition>) {
    let Some(edition) = edition else { return };
    for e in rows {
        if !e.skip
            && ["original", "unshipped"]
                .iter()
                .any(|k| e.extra.contains_key(*k))
        {
            let text = version::original(e).to_string();
            add(engine, e, &edition.main, &text);
        }
    }
}
/// Languages other than the one to translate from.
fn wanted(lang: &str, source: &str, edition: Option<&Edition>) -> bool {
    !lang.eq_ignore_ascii_case(source)
        && edition.is_none_or(|e| e.lang != lang && !e.main.eq_ignore_ascii_case(lang))
}

/// Adds every other language of the game to the entries of a novel.
pub fn novel(root: &Path, p: &mut Project) {
    let edition = Edition::of(p);
    let source = p.source_lang.clone();
    match p.engine.as_str() {
        "renpy" => renpy(root, &mut p.entries, &source, edition.as_ref()),
        "tyrano" => tyrano(root, &mut p.entries, &source, edition.as_ref()),
        _ => {}
    }
}

fn renpy(root: &Path, entries: &mut [Entry], source: &str, edition: Option<&Edition>) {
    main("renpy", entries, edition);
    // The next entry can be a further line of the same block.
    let id = |e: &Entry| Some(e.extra.get("renpy_id")?[0].as_str()?.to_string());
    let more: Vec<_> = entries
        .iter()
        .zip(entries.iter().skip(1))
        .map(|(a, b)| b.id.contains(":+") && id(a) == id(b))
        .chain([false])
        .collect();
    for (lang, version) in version::versions(root) {
        if !wanted(&lang, source, edition) {
            continue;
        }
        let lines = version.lines(entries);
        for ((e, lines), more) in entries.iter_mut().zip(lines).zip(&more) {
            let lines = lines.unwrap_or(&[]);
            let text = if *more {
                lines.first().cloned().unwrap_or_default()
            } else {
                lines.join("\n")
            };
            if !text.trim().is_empty() {
                add("renpy", e, &lang, &text);
            }
        }
    }
}

/// Offsets within a file vary with the length of the text before them, so rows
/// are compared by ID. A translated name of a speaker is still the same speaker.
fn tyrano(root: &Path, rows: &mut [Entry], source: &str, edition: Option<&Edition>) {
    main("tyrano", rows, edition);
    let mut budget = 96 * 1024 * 1024u64;
    let mut groups = BTreeMap::<PathBuf, BTreeMap<String, Vec<usize>>>::new();
    for (index, row) in rows.iter().enumerate() {
        let (Some(name), Some((dir, _))) =
            (kag::scene(&row.file), row.file.split_once("/scenario/"))
        else {
            continue;
        };
        let files = groups.entry(root.join(dir)).or_default();
        files.entry(name.into()).or_default().push(index);
    }
    for (dir, files) in groups {
        if dir.canonicalize().ok().as_ref() != Some(&dir) {
            continue;
        }
        let data = dir.with_file_name("data");
        let mut places = kag::places(&data);
        if let Some(edition) = edition.filter(|_| dir != data) {
            // Tables speak about the main scenarios, which this project is not.
            places.retain(|_, p| matches!(p, kag::Place::Folder(_)));
            places.remove(&edition.lang);
            let folder = kag::Place::Folder(data.join("scenario"));
            places.insert(edition.main.clone(), folder);
        } else {
            places.retain(|lang, _| wanted(lang, source, edition));
        }
        for (lang, place) in places.into_iter().take(24) {
            let folder = match place {
                kag::Place::Folder(folder) => folder,
                kag::Place::Table(path) => {
                    let Ok(table) = kag::Table::read(&path) else {
                        continue;
                    };
                    for (name, indices) in &files {
                        for &i in indices {
                            if let Some(text) = table.text(name, &rows[i]) {
                                add("tyrano", &mut rows[i], &lang, &text);
                            }
                        }
                    }
                    continue;
                }
            };
            for (name, indices) in &files {
                let path = folder.join(name);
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
                let mut others = vec![];
                text::tyrano(&rows[indices[0]].file, data, &mut others);
                crate::scenes::attach("tyrano", data, &mut others);
                let by_id: HashMap<_, _> = others.iter().map(|e| (&e.id, e)).collect();
                let pairs: Vec<_> = indices
                    .iter()
                    .filter_map(|&i| Some((i, *by_id.get(&rows[i].id)?)))
                    .filter(|(i, other)| same_place(&rows[*i], other))
                    .collect();
                let renamed = renamed(pairs.iter().map(|(i, b)| (&*rows[*i].speaker, &*b.speaker)));
                let texts: Vec<_> = pairs
                    .into_iter()
                    .filter(|(i, b)| {
                        let a = &rows[*i].speaker;
                        *a == b.speaker || renamed.get(a.as_str()) == Some(&b.speaker)
                    })
                    .map(|(i, b)| (i, b.text.clone()))
                    .collect();
                for (i, text) in texts {
                    add("tyrano", &mut rows[i], &lang, &text);
                }
            }
        }
    }
}
fn same_place(a: &Entry, b: &Entry) -> bool {
    static TEXT: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"\btext\s*=\s*(?:"[^"]*"|'[^']*')"#).unwrap());
    // The label or the command just above. A label can have a title for the
    // player after a bar, and a button has words of its own.
    fn label(e: &Entry) -> Option<std::borrow::Cow<'_, str>> {
        let context = e.extra.get("context")?.as_str()?;
        Some(match context.split_once('|') {
            Some((name, _)) if context.starts_with('*') => name.trim().into(),
            _ => TEXT.replace_all(context, ""),
        })
    }
    a.kind == b.kind
        && label(a) == label(b)
        && a.extra.get("scene") == b.extra.get("scene")
        && a.loc[1] == b.loc[1]
}
/// Speakers whose name one file translates, each always to the same new name.
fn renamed<'a>(pairs: impl Iterator<Item = (&'a str, &'a str)>) -> HashMap<String, String> {
    let mut seen = HashMap::<&str, HashMap<&str, usize>>::new();
    let mut back = HashMap::<&str, BTreeSet<&str>>::new();
    for (a, b) in pairs {
        *seen.entry(a).or_default().entry(b).or_default() += 1;
        back.entry(b).or_default().insert(a);
    }
    let eastern = |s: &str| {
        s.chars().any(|c| {
            crate::language::is_han(c)
                || crate::language::is_kana(c)
                || crate::language::is_hangul(c)
        })
    };
    let mut out = HashMap::new();
    for (a, names) in seen {
        let mut names = names.into_iter();
        let (Some((b, count)), None) = (names.next(), names.next()) else {
            continue;
        };
        if !a.is_empty()
            && !b.is_empty()
            && back[b].len() == 1
            && (count >= 3 || eastern(a) != eastern(b))
        {
            out.insert(a.to_string(), b.to_string());
        }
    }
    out
}
