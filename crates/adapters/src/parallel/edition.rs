//! Translate an MV/MZ game from a language that it ships with. The lines are
//! those of the folder that the game loads for this language, so each of them
//! has its own place there. The main data becomes a language to read beside.
use super::*;
use crate::text::Edition;

const NOT_SHIPPED: &str =
    "Game không có thư mục riêng cho ngôn ngữ đã chọn. Quét lại hoặc chọn ngôn ngữ khác.";
type Line = (String, String, bool);

/// The lines of all languages that `e` has, with the loose ones last.
fn languages_of(e: &Entry) -> Vec<Line> {
    ["parallel", "parallel_warning", "parallel_loose"]
        .iter()
        .filter_map(|key| Some((key, e.extra.get(*key)?.as_object()?)))
        .flat_map(|(key, all)| {
            let loose = *key == "parallel_loose";
            all.iter()
                .filter_map(move |(lang, text)| Some((lang.clone(), text.as_str()?.into(), loose)))
        })
        .collect()
}
/// Text of `e` in another language, if it stands for this line alone.
pub(super) fn exact<'a>(e: &'a Entry, lang: &str) -> Option<&'a str> {
    ["parallel", "parallel_warning"]
        .iter()
        .find_map(|key| e.extra.get(*key)?.get(lang)?.as_str())
}
struct Version<'a> {
    edition: &'a Edition,
    /// Names that the game translates outside the folder.
    names: HashMap<String, String>,
}
impl Version<'_> {
    fn left(&self, main: &str, text: &str) -> bool {
        shipped("", &self.edition.lang, main, text) == Shipped::Untranslated
    }
    /// `twin` is the same line in the main data, `lines` are the other languages.
    fn adopt(&mut self, e: &mut Entry, twin: Option<&Entry>, lines: Vec<Line>) {
        let main = twin.map_or(&*e.text, |m| &*m.text);
        let left = self.left(main, &e.text);
        // Many games keep names in a table for all languages.
        let text = twin
            .filter(|_| left || main.trim() == e.text.trim())
            .and_then(|m| exact(m, &self.edition.lang))
            .filter(|t| !t.trim().is_empty() && *t != e.text && !self.left(main, t));
        if let Some(text) = text {
            let old = std::mem::replace(&mut e.text, text.into());
            if e.kind == "name" || e.kind == "db" {
                self.names.insert(old.clone(), e.text.clone());
            }
            e.extra.insert("original".into(), json!(old));
        } else if left {
            e.extra.insert("unshipped".into(), json!(true));
        }
        for key in ["parallel", "parallel_warning", "parallel_loose"] {
            e.extra.remove(key);
        }
        for (lang, text, loose) in lines {
            if lang != self.edition.lang {
                set(e, &lang, &text, loose);
            }
        }
    }
}
/// Take `edition` as the source of `main`, a project of the main data that has
/// its languages attached.
pub fn edition(root: &Path, mut main: Project, edition: &Edition) -> Result<Project> {
    let mut slots = slots(root)?;
    let (slot, listing) = slots.remove(&edition.lang).ok_or(NOT_SHIPPED)?;
    let folder = root.join(&slot.folder);
    let others: Vec<_> = std::iter::once((edition.main.clone(), root.join("data")))
        .chain(slots.into_iter().filter_map(|(lang, (slot, _))| {
            let same = lang.eq_ignore_ascii_case(&edition.main);
            (!same).then(|| (lang, root.join(slot.folder)))
        }))
        .collect();
    let twins: HashMap<&str, &Entry> = main.entries.iter().map(|e| (&*e.id, e)).collect();
    let mut version = Version {
        edition,
        names: HashMap::new(),
    };
    let parse = |path: PathBuf| -> Result<Value> {
        let raw = fs::read_to_string(path)?;
        Ok(serde_json::from_str(raw.trim_start_matches('\u{feff}'))?)
    };
    let mut entries = vec![];
    for name in listing.keys().filter(|n| script::supported(n)) {
        let start = entries.len();
        let own = parse(folder.join(name))
            .and_then(|own| {
                script::collect_in(&slot.folder, name, &own, &mut entries)?;
                Ok(own)
            })
            .map_err(|e| format!("Không đọc được {}/{name}: {e}", slot.folder))?;
        let mut lines: Vec<Vec<Line>> = vec![vec![]; entries.len() - start];
        let mut pairs: Vec<Option<&Entry>> = vec![None; lines.len()];
        for (n, (lang, path)) in others.iter().enumerate() {
            let Ok(other) = parse(path.join(name)) else {
                continue;
            };
            let mut found = events::pair(name, &own, &other);
            for (i, e) in entries[start..].iter().enumerate() {
                let place = &e.id[slot.folder.len()..];
                let Some(line) = found.remove(&format!("data{place}")) else {
                    continue;
                };
                if n == 0 && !line.loose {
                    let id = line.at.map(|at| format!("data/{name}:{at}"));
                    pairs[i] = id.and_then(|id| twins.get(&*id).copied());
                }
                lines[i].push((lang.clone(), line.text, line.loose));
            }
        }
        for ((e, mut lines), twin) in entries[start..].iter_mut().zip(lines).zip(pairs) {
            // Tables have more than the folders, and they were read for this line.
            let more = twin.into_iter().flat_map(languages_of);
            lines.extend(more.filter(|(lang, _, loose)| !loose && *lang != edition.main));
            version.adopt(e, twin, lines);
        }
    }
    // Files that all languages of the game share.
    for m in &main.entries {
        let name = m.file.strip_prefix("data/");
        if name.is_none_or(|n| !listing.contains_key(n)) {
            let mut e = m.clone();
            let mut lines = languages_of(m);
            lines.push((edition.main.clone(), m.text.clone(), false));
            version.adopt(&mut e, Some(m), lines);
            entries.push(e);
        }
    }
    for e in &mut entries {
        if let Some(name) = version.names.get(&e.speaker) {
            e.speaker.clone_from(name);
        }
    }
    let inside = |file: &str| {
        let name = file.strip_prefix("data/")?;
        (listing.contains_key(name)).then(|| format!("{}/{name}", slot.folder))
    };
    let writes = main.extra.get("language_writes").map(|v| &v[&edition.lang]);
    let mut writes: BTreeMap<String, Table> = match writes.filter(|v| !v.is_null()) {
        Some(files) => serde_json::from_value(files.clone())?,
        None => BTreeMap::new(),
    };
    for table in writes.values_mut() {
        if let Some(file) = table.copy.as_deref().and_then(inside) {
            table.copy = Some(file);
        }
    }
    drop(twins);
    main.entries = entries;
    main.source_lang.clone_from(&edition.lang);
    let writes = json!(BTreeMap::from([(&edition.lang, writes)]));
    main.extra.insert("language_writes".into(), writes);
    main.extra.insert(Edition::KEY.into(), json!(edition));
    Ok(main)
}
/// Whether the translation can stand in the place that the line was read from.
/// A name from a table goes back there, whatever the folder has instead.
pub fn fits(engine: &str, e: &Entry) -> bool {
    let old = e.extra.get("original").and_then(Value::as_str);
    old.is_none_or(|old| qa(engine, old, &e.translation).errors.is_empty())
}
