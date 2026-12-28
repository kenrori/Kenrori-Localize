//! Text of other languages that an MV/MZ game keeps outside its language
//! folders: in data files named after a language, in the notes of the database
//! and in tables that a plugin reads. No plugin is known here by its name. Both
//! texts stand in the same place, and only the mark of the language differs.
use super::cells::{self, Format, Table, Writes, INNER};
use super::*;
use std::collections::HashSet;

const FILES: usize = 4096;
const LARGEST: u64 = 16 << 20;
const TOTAL: u64 = 96 << 20;
/// JSON inside a text, as in the settings of a plugin.
const NESTED: usize = 6;
/// Characters of one text. More is not a line of the game.
const LONGEST: usize = 4000;
/// Folders without tables, and what players write themselves.
const OTHER: &str =
    " node_modules img audio movies effects fonts icon save saves libs swiftshader ";
/// Names of a column with the text of the game itself.
const ORIGINAL: &str = " original orig source src text string message value default 原文 テキスト ";
/// Files that supplied a language.
pub type Sources = BTreeMap<String, BTreeSet<String>>;
/// What a game has for other languages outside its language folders.
#[derive(Default)]
pub struct Found {
    pub files: Sources,
    pub writes: Writes,
}

fn tokens(name: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut low = false;
    for c in name.trim().chars() {
        let mark = matches!(
            c,
            '_' | '-' | '.' | ' ' | '(' | ')' | '[' | ']' | '/' | '　'
        );
        // nameEn and nameEN are two words.
        if mark || low && c.is_ascii_uppercase() {
            out.push(String::new());
        }
        if !mark {
            out.last_mut().unwrap().extend(c.to_lowercase());
        }
        low = c.is_ascii_lowercase() || c.is_ascii_digit();
    }
    out.retain(|t| !t.is_empty());
    out
}
fn language(words: &[String]) -> Option<String> {
    match words {
        // Far more often a number than Indonesian.
        [one] if one == "id" => None,
        [one] => folder_language(one).or_else(|| text::unity::language(one)),
        [first, area] => {
            const AREAS: &str = " cn tw hk sg us gb uk au ca br pt es mx ar fr de it ru jp kr vn th id tr pl nl ua hans hant ";
            let named = text::unity::language(&format!("{first} {area}"))
                .or_else(|| folder_language(&format!("{first}_{area}")));
            // "en_name" is no area of English.
            named.filter(|_| {
                AREAS.contains(&format!(" {area} ")) || first.len() > 3 && area.len() > 3
            })
        }
        _ => None,
    }
}
fn plain(words: &[String]) -> String {
    if words.is_empty() {
        "*".into()
    } else {
        words.join("_")
    }
}
/// The name without the mark of its language, and that language.
pub(super) fn split(name: &str) -> Option<(String, String)> {
    if name.len() > 80 {
        return None;
    }
    let words = tokens(name);
    for size in [2, 1] {
        let Some(last) = words.len().checked_sub(size) else {
            continue;
        };
        for at in [last, 0] {
            if let Some(lang) = language(&words[at..at + size]) {
                let rest = [&words[..at], &words[at + size..]].concat();
                return Some((plain(&rest), lang));
            }
        }
    }
    None
}
fn part(name: &str) -> (String, Option<String>) {
    match split(name) {
        Some((rest, lang)) => (rest, Some(lang)),
        None => (plain(&tokens(name)), None),
    }
}
/// Whether the text is of the language that is translated from.
fn alike(a: &str, b: &str) -> bool {
    let base = |s: &str| {
        s.split(['-', '_'])
            .next()
            .unwrap_or_default()
            .to_lowercase()
    };
    a.eq_ignore_ascii_case(b) || base(a) == base(b) && (!a.contains('-') || !b.contains('-'))
}
fn tidy(text: &str) -> String {
    text.replace("\r\n", "\n").trim().to_owned()
}
/// A picture or a sound that belongs to a name is not its translation.
fn asset(text: &str) -> bool {
    !text.contains(' ')
        && text.rsplit_once('.').is_some_and(|(_, end)| {
            (2..=4).contains(&end.len()) && end.bytes().all(|b| b.is_ascii_alphanumeric())
        })
        && text.is_ascii()
}
/// A name that the game looks things up by. It reads no translation from there.
fn identifier(text: &str) -> bool {
    text.is_ascii() && text.contains('_') && !text.contains(' ')
}

struct Cell {
    lang: Option<String>,
    text: String,
    file: usize,
    at: String,
}
/// Texts of the source by the place of their translation, by file and language.
#[derive(Default)]
struct Marks {
    /// Languages with a folder. A translation can take the place of these.
    slots: BTreeSet<String>,
    /// SHA-256 of the files that can be written.
    builds: Vec<Option<String>>,
    cells: BTreeMap<String, BTreeMap<usize, BTreeMap<String, String>>>,
    /// Languages with a text that is not the one of the source.
    seen: BTreeSet<String>,
}
impl Marks {
    fn put(&mut self, lang: &str, file: usize, at: &str, from: &str, text: &str) {
        let known = self.builds.get(file).is_some_and(Option::is_some);
        if known && self.slots.contains(lang) && !asset(text) && !identifier(text) {
            if text != from {
                self.seen.insert(lang.to_owned());
            }
            let files = self.cells.entry(lang.to_owned()).or_default();
            let cells = files.entry(file).or_default();
            cells
                .entry(at.to_owned())
                .or_insert_with(|| from.to_owned());
        }
    }
}
/// Text by language, or None where two tables do not agree.
type Known = HashMap<String, BTreeMap<String, Option<(String, usize)>>>;
struct Tables<'a> {
    source: &'a str,
    /// Lines and whole messages of the game.
    wanted: &'a HashSet<String>,
    /// Texts of one place in all languages, by that place.
    places: HashMap<String, Vec<Cell>>,
    known: Known,
    marks: Marks,
}
/// A key as a part of a JSON pointer.
fn escaped(key: &str) -> String {
    key.replace('~', "~0").replace('/', "~1")
}
/// Where a text stands in a table.
#[derive(Clone, Default)]
struct Spot {
    /// The same for all languages.
    place: String,
    /// The place in the file.
    at: String,
    key: String,
    lang: Option<String>,
    file: usize,
}
impl Spot {
    fn inside(&self, name: &str) -> Self {
        Self {
            place: format!("{}\u{1f}{name}", self.place),
            ..self.clone()
        }
    }
    fn step(&self, name: &str, key: &str) -> Self {
        let mut next = self.inside(name);
        next.at.push('/');
        next.at.push_str(&escaped(key));
        next
    }
}
impl Tables<'_> {
    fn add(&mut self, from: &str, lang: &str, text: &str, file: usize) {
        if alike(lang, self.source)
            || asset(text)
            || shipped("", lang, from, text) == Shipped::Untranslated
        {
            return;
        }
        let row = self.known.entry(from.to_owned()).or_default();
        row.entry(lang.to_owned())
            .and_modify(|v| {
                if v.as_ref().is_some_and(|(t, _)| t != text) {
                    *v = None
                }
            })
            .or_insert_with(|| Some((text.to_owned(), file)));
    }
    fn text(&mut self, spot: &Spot, text: &str) {
        let text = tidy(text);
        if text.is_empty() || text.len() > LONGEST * 4 {
            return;
        }
        if let Some(lang) = &spot.lang {
            let key = tidy(&spot.key);
            if self.wanted.contains(&key) {
                self.add(&key, lang, &text, spot.file);
                self.marks.put(lang, spot.file, &spot.at, &key, &text);
            }
        } else if !self.wanted.contains(&text) {
            return;
        }
        self.places
            .entry(spot.place.clone())
            .or_default()
            .push(Cell {
                lang: spot.lang.clone(),
                text,
                file: spot.file,
                at: spot.at.clone(),
            });
    }
    fn json(&mut self, spot: &Spot, v: &Value, nested: usize) {
        match v {
            Value::String(s) => {
                let inner = s.trim_start().starts_with(['{', '[', '"']) && nested > 0;
                match inner.then(|| serde_json::from_str::<Value>(s)) {
                    Some(Ok(v)) => {
                        let mut next = spot.clone();
                        next.at.push(INNER);
                        self.json(&next, &v, nested - 1)
                    }
                    _ => self.text(spot, s),
                }
            }
            Value::Array(items) => {
                for (i, item) in items.iter().enumerate() {
                    let place = match item["id"].as_u64() {
                        Some(id) => format!("#{id}"),
                        None => i.to_string(),
                    };
                    self.json(&spot.step(&place, &i.to_string()), item, nested);
                }
            }
            Value::Object(items) => {
                for (key, item) in items {
                    let mut next;
                    // The text of the game can be the key of its translation.
                    let marked = split(key).filter(|_| !self.wanted.contains(&tidy(key)));
                    if let Some((rest, lang)) = marked {
                        next = spot.step(&rest, key);
                        next.lang = Some(lang);
                        if rest != "*" {
                            next.key.clone_from(key);
                        }
                    } else {
                        next = spot.step(&plain(&tokens(key)), key);
                        next.key.clone_from(key);
                    }
                    self.json(&next, item, nested);
                }
            }
            _ => {}
        }
    }
    fn rows(&mut self, spot: &Spot, text: &str, comma: u8) {
        let all: Vec<Vec<String>> = cells::rows(text, comma)
            .into_iter()
            .map(|r| r.into_iter().map(|c| cells::unquote(&text[c])).collect())
            .collect();
        let Some(head) = all.first() else { return };
        let mut columns: Vec<(String, Option<String>)> = vec![];
        for name in head {
            let indonesian = name.trim().eq_ignore_ascii_case("id")
                && columns.last().is_some_and(|c| c.1.is_some());
            let (mut place, lang) = match indonesian {
                true => ("*".into(), Some("id".into())),
                false => part(name),
            };
            if ORIGINAL.contains(&format!(" {place} ")) {
                place = "*".into()
            }
            columns.push((place, lang));
        }
        if columns.iter().all(|c| c.1.is_none()) {
            // Without names for the columns the file itself has the language.
            if spot.lang.is_some() {
                for (n, row) in all.iter().enumerate() {
                    if let [key, text, ..] = &row[..] {
                        let mut next = spot.inside(key);
                        next.at = format!("{n},1");
                        next.key.clone_from(key);
                        self.text(&next, text);
                    }
                }
            }
            return;
        }
        let own = columns
            .iter()
            .any(|(p, l)| p == "*" && l.as_ref().is_none_or(|l| alike(l, self.source)));
        for (n, row) in all.iter().enumerate().skip(1) {
            let line = spot.inside(&n.to_string());
            for (i, (text, (place, lang))) in row.iter().zip(&columns).enumerate() {
                // The first column is the text of the game if no other is.
                let first = i == 0 && lang.is_none() && !own;
                let mut next = line.inside(if first { "*" } else { place });
                next.lang.clone_from(lang);
                next.at = format!("{n},{i}");
                self.text(&next, text);
            }
        }
    }
    fn lines(&mut self, spot: &Spot, text: &str) {
        for (n, line) in text.lines().enumerate() {
            if let Some((key, text)) = cells::pair(line) {
                let mut next = spot.inside(key);
                next.at = n.to_string();
                next.key = key.into();
                self.text(&next, text);
            }
        }
    }
    fn finish(mut self) -> (Known, Marks) {
        for cells in std::mem::take(&mut self.places).into_values() {
            for from in &cells {
                // Before a project exists every language can be the source.
                let own = from
                    .lang
                    .as_ref()
                    .is_none_or(|l| self.source == "und" || alike(l, self.source));
                if !own || !self.wanted.contains(&from.text) {
                    continue;
                }
                for to in &cells {
                    if let Some(lang) = to.lang.as_ref().filter(|_| to.lang != from.lang) {
                        self.add(&from.text, lang, &to.text, to.file);
                        self.marks.put(lang, to.file, &to.at, &from.text, &to.text);
                    }
                }
            }
        }
        (self.known, self.marks)
    }
}

/// Files that can hold a table, as paths below the root.
fn files(root: &Path, folders: &[(String, PathBuf)]) -> Vec<PathBuf> {
    let mut out = vec![];
    let mut dirs = vec![root.to_path_buf()];
    let mut seen = 0;
    while let Some(dir) = dirs.pop() {
        let data = dir == root.join("data") || folders.iter().any(|(_, f)| *f == dir);
        let mut items: Vec<_> = fs::read_dir(&dir).into_iter().flatten().flatten().collect();
        items.sort_by_key(|i| i.file_name());
        for item in items {
            seen += 1;
            let path = item.path();
            let name = item.file_name().to_string_lossy().into_owned();
            let Ok(kind) = item.file_type() else { continue };
            if seen > FILES * 8 || name.starts_with('.') || kind.is_symlink() {
                continue;
            }
            if kind.is_dir() {
                let deep = path
                    .strip_prefix(root)
                    .map_or(9, |p| p.components().count());
                if deep <= 5 && !OTHER.contains(&format!(" {} ", name.to_lowercase())) {
                    dirs.push(path);
                }
                continue;
            }
            let ending = path.extension().map(|e| e.to_string_lossy().to_lowercase());
            let table = matches!(ending.as_deref(), Some("json" | "csv" | "tsv" | "txt"));
            // Already read as a part of the game, or without any text.
            let read = data
                && (script::supported(&name)
                    || matches!(
                        name.as_str(),
                        "Animations.json" | "Tilesets.json" | "MapInfos.json"
                    ));
            if table && !read && !name.starts_with("package") && out.len() < FILES {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}
/// The field of the database that the rest of a tag stands for.
fn field(name: &str, rest: &str) -> Option<&'static str> {
    let rest = rest.replace('_', "");
    let rest = match rest.as_str() {
        "desc" | "help" | "info" | "explanation" => "description",
        "*" => "name",
        other => other,
    };
    script::fields(name).iter().copied().find(|f| *f == rest)
}

pub(super) struct Reader<'a> {
    pub root: &'a Path,
    pub source: &'a str,
    pub folders: &'a [(String, PathBuf)],
    pub load: &'a mut dyn FnMut(PathBuf) -> Option<Value>,
}
struct Plan<'a> {
    entries: &'a [Entry],
    source: &'a str,
    /// Text for a line in a language, whether it is loose, and its file.
    cells: BTreeMap<(usize, String), (String, bool, usize)>,
}
impl Plan<'_> {
    /// Whether the folder of the language has no text for this line.
    fn open(&self, i: usize, lang: &str) -> bool {
        if self.cells.contains_key(&(i, lang.to_owned())) {
            return false;
        }
        let e = &self.entries[i];
        ["parallel_loose", "parallel", "parallel_warning"]
            .iter()
            .find_map(|k| e.extra.get(*k)?.get(lang)?.as_str())
            .is_none_or(|t| {
                !t.is_empty()
                    && (t.trim() == e.text.trim()
                        || shipped("", lang, &e.text, t) == Shipped::Untranslated)
            })
    }
    fn put(&mut self, i: usize, lang: &str, text: &str, loose: bool, file: usize) {
        let text = text.trim_end();
        let from = &self.entries[i].text;
        if (text.trim().is_empty() && !loose)
            || alike(lang, self.source)
            || !text.is_empty() && shipped("", lang, from, text) == Shipped::Untranslated
            || !self.open(i, lang)
        {
            return;
        }
        self.cells
            .insert((i, lang.to_owned()), (text.to_owned(), loose, file));
    }
}
/// Lines that the game shows in one box.
fn boxes(entries: &[Entry]) -> Vec<Vec<usize>> {
    let place = |e: &Entry| -> Option<(String, usize)> {
        let (list, n) = e.id.strip_suffix("/parameters/0")?.rsplit_once('/')?;
        (e.kind == "dialogue").then_some((list.to_owned(), n.parse().ok()?))
    };
    let mut out: Vec<Vec<usize>> = vec![];
    let mut last = None;
    for (i, e) in entries.iter().enumerate() {
        let here = place(e);
        let next = |(list, n): &(String, usize)| (list.clone(), n + 1);
        if here.is_some() && last.as_ref().map(next) == here {
            out.last_mut().unwrap().push(i);
        } else {
            out.push(vec![i]);
        }
        last = here;
    }
    out.retain(|b| b.len() > 1);
    out
}
impl Reader<'_> {
    pub fn attach(self, entries: &mut [Entry]) -> Found {
        let ids: HashMap<&str, usize> = entries
            .iter()
            .enumerate()
            .map(|(i, e)| (e.id.as_str(), i))
            .collect();
        let whole: Vec<(String, Vec<usize>)> = boxes(entries)
            .into_iter()
            .map(|b| {
                let lines: Vec<_> = b.iter().map(|i| entries[*i].text.as_str()).collect();
                (tidy(&lines.join("\n")), b)
            })
            .collect();
        let wanted: HashSet<String> = entries
            .iter()
            .filter(|e| !e.skip && !e.text.trim().is_empty())
            .map(|e| tidy(&e.text))
            .chain(whole.iter().map(|b| b.0.clone()))
            .collect();
        let mut plan = Plan {
            entries,
            source: self.source,
            cells: BTreeMap::new(),
        };
        let own: BTreeMap<String, String> = entries
            .iter()
            .filter_map(|e| e.file.strip_prefix("data/"))
            .filter(|n| script::supported(n))
            .map(|n| (part(n.trim_end_matches(".json")).0, n.to_owned()))
            .collect();
        let mut names: Vec<String> = vec![];
        let mut tables = Tables {
            source: self.source,
            wanted: &wanted,
            places: HashMap::new(),
            known: HashMap::new(),
            marks: Marks {
                slots: self
                    .folders
                    .iter()
                    .map(|(lang, _)| lang.clone())
                    .filter(|lang| !alike(lang, self.source))
                    .collect(),
                ..Marks::default()
            },
        };
        let build = |raw: &[u8]| {
            let digest = || format!("{:x}", Sha256::digest(raw));
            cells::writable(raw).then(digest)
        };
        let mut copies: BTreeMap<(String, usize), String> = BTreeMap::new();
        let mut budget = TOTAL;
        for path in files(self.root, self.folders) {
            let Ok(rel) = path.strip_prefix(self.root) else {
                continue;
            };
            let size = path.metadata().map_or(u64::MAX, |m| m.len());
            if size > budget.min(LARGEST) || path.canonicalize().ok().as_ref() != Some(&path) {
                continue;
            }
            budget -= size;
            let Ok(raw) = fs::read(&path) else { continue };
            let Some(text) = cells::decode(&raw) else {
                continue;
            };
            let file = names.len();
            names.push(rel.to_string_lossy().replace('\\', "/"));
            tables.marks.builds.push(build(&raw));
            let mut spot = Spot {
                file,
                ..Spot::default()
            };
            let mut base = String::new();
            let folder = rel.parent().into_iter().flat_map(|p| p.components());
            let parts = folder
                .map(|c| c.as_os_str())
                .chain(path.file_stem())
                .map(|c| part(&c.to_string_lossy()));
            for (name, lang) in parts {
                spot = Spot {
                    lang: lang.or(spot.lang.take()),
                    ..spot.inside(&name)
                };
                base = name;
            }
            match cells::format(&names[file], &text) {
                Some(Format::Json) => {
                    let Ok(other) = serde_json::from_str::<Value>(&text) else {
                        continue;
                    };
                    // A copy of a data file in one language, wherever it is.
                    let copy = own.get(&base).zip(spot.lang.as_ref());
                    if let Some((name, lang)) = copy {
                        if let Some(data) = (self.load)(self.root.join("data").join(name)) {
                            let lines = events::pair(name, &data, &other);
                            if !lines.is_empty() && std::str::from_utf8(&raw).is_ok() {
                                copies.insert((lang.clone(), file), format!("data/{name}"));
                            }
                            for (id, line) in lines {
                                if let Some(i) = ids.get(id.as_str()) {
                                    plan.put(*i, lang, &line.text, line.loose, file);
                                }
                            }
                        }
                    }
                    tables.json(&spot, &other, NESTED);
                }
                Some(Format::Rows(comma)) => tables.rows(&spot, &text, comma),
                Some(Format::Lines) if spot.lang.is_some() => tables.lines(&spot, &text),
                _ => {}
            }
        }
        let settings = self.root.join(plugins::FILE);
        if settings.metadata().is_ok_and(|m| m.len() <= LARGEST) {
            let raw = fs::read_to_string(settings).unwrap_or_default();
            tables.marks.builds.push(build(raw.as_bytes()));
            let spot = Spot {
                place: "plugins".into(),
                file: names.len(),
                ..Spot::default()
            };
            names.push(plugins::FILE.into());
            for (i, p) in &plugins::enabled(&raw) {
                let mut spot = spot.inside(&i.to_string());
                spot.at = format!("/{i}/parameters");
                tables.json(&spot, p, NESTED);
            }
        }
        for name in own.values().filter(|n| !script::fields(n).is_empty()) {
            let Some(data) = (self.load)(self.root.join("data").join(name)) else {
                continue;
            };
            let file = names.len();
            names.push(format!("data/{name}"));
            let raw = fs::read(self.root.join("data").join(name)).unwrap_or_default();
            tables.marks.builds.push(build(&raw));
            for (n, item) in events::list(&data).iter().enumerate() {
                let mut put = |label: &str, text: &str, sure: bool, at: String| {
                    let Some((rest, lang)) = split(label) else {
                        return;
                    };
                    let place = field(name, &rest).filter(|_| sure || rest != "*");
                    let id = place.map(|f| format!("data/{name}:/{n}/{f}"));
                    if let Some(i) = id.and_then(|id| ids.get(id.as_str())) {
                        plan.put(*i, &lang, text, rest == "*", file);
                        // `<en:5>` may well be something else.
                        if rest != "*" {
                            let from = tidy(&entries[*i].text);
                            tables.marks.put(&lang, file, &at, &from, text);
                        }
                    }
                };
                for (label, value) in item.as_object().into_iter().flatten() {
                    if let Some(text) = value.as_str() {
                        put(label, text, false, format!("/{n}/{}", escaped(label)));
                    }
                }
                let note = item["note"].as_str().unwrap_or_default();
                for (tag, (label, span)) in cells::tags(note).into_iter().enumerate() {
                    let at = format!("/{n}/note{INNER}<{tag}");
                    put(label, note[span].trim(), true, at);
                }
            }
        }
        let (known, marks) = tables.finish();
        let found = |text: &str| known.get(&tidy(text)).into_iter().flatten();
        for (text, lines) in &whole {
            for (lang, cell) in found(text) {
                let Some((text, file)) = cell else { continue };
                if !lines.iter().all(|i| plan.open(*i, lang)) {
                    continue;
                }
                let parts: Vec<_> = text.split('\n').collect();
                let loose = parts.len() != lines.len();
                for (n, i) in lines.iter().enumerate() {
                    let text = if n + 1 == lines.len() && parts.len() > n {
                        parts[n..].join("\n")
                    } else {
                        parts.get(n).copied().unwrap_or_default().to_owned()
                    };
                    plan.put(*i, lang, &text, loose, *file);
                }
            }
        }
        for (i, e) in entries.iter().enumerate().filter(|(_, e)| !e.skip) {
            for (lang, cell) in found(&e.text) {
                if let Some((text, file)) = cell {
                    plan.put(i, lang, text, false, *file);
                }
            }
        }
        let cells = plan.cells;
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        for (_, lang) in cells.keys() {
            *counts.entry(lang.clone()).or_default() += 1;
        }
        let mut sources = Sources::new();
        for ((i, lang), (text, loose, file)) in cells {
            // One text alone is more likely chance than a language of the game.
            if counts[&lang] < 2 && !self.folders.iter().any(|(l, _)| *l == lang) {
                continue;
            }
            set(&mut entries[i], &lang, &text, loose);
            sources.entry(lang).or_default().insert(names[file].clone());
        }
        let mut writes = Writes::new();
        for ((lang, file), name) in &copies {
            let Some(build) = &marks.builds[*file] else {
                continue;
            };
            let table = Table {
                build: build.clone(),
                copy: Some(name.clone()),
                cells: BTreeMap::new(),
            };
            let files = writes.entry(lang.clone()).or_default();
            files.insert(names[*file].clone(), table);
        }
        writes.retain(|lang, _| marks.slots.contains(lang));
        for (lang, files) in marks.cells {
            let files: Vec<_> = files
                .into_iter()
                .filter(|(file, _)| !copies.contains_key(&(lang.clone(), *file)))
                .collect();
            // One text of the source alone may be there by chance.
            let count: usize = files.iter().map(|(_, cells)| cells.len()).sum();
            if count < 2 && !marks.seen.contains(&lang) {
                continue;
            }
            for (file, cells) in files {
                let table = Table {
                    build: marks.builds[file].clone().unwrap_or_default(),
                    copy: None,
                    cells,
                };
                let files = writes.entry(lang.clone()).or_default();
                files.insert(names[file].clone(), table);
            }
        }
        Found {
            files: sources,
            writes,
        }
    }
}
