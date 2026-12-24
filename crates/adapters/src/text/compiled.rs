//! Compiled Ren'Py scripts (.rpyc), loose or inside the engine's own .rpa archives.
//! A script is a pickle. It is read here as plain data: classes are only names,
//! nothing is imported, constructed or run, and the game files are never changed.
use super::*;
use flate2::read::ZlibDecoder;
use regex::Regex;
use std::{
    collections::{BTreeSet, HashMap},
    io::{Read, Seek, SeekFrom},
    sync::LazyLock,
};
mod expr;
mod pickle;
mod sprite;
pub mod stage;
use pickle::{Data, Ref};
pub use sprite::{Layer, Place, Sprite};

const SCRIPT_LIMIT: u64 = 32 << 20;
const INDEX_LIMIT: u64 = 64 << 20;

enum Part {
    Bytes(Vec<u8>),
    Span(u64, u64),
}
/// One compiled script. `name` is where its source would be, so entry IDs match
/// those of the same game shipped with .rpy files. `origin` is the real file.
pub(crate) struct Script {
    pub name: String,
    pub origin: String,
    path: PathBuf,
    parts: Vec<Part>,
}
impl Script {
    pub fn read(&self) -> Result<Vec<u8>> {
        read_parts(&self.path, &self.parts)
    }
    /// The folder under game/tl, or None for the main script.
    pub fn language(&self) -> Option<&str> {
        self.name.strip_prefix("game/tl/")?.split('/').next()
    }
}
fn read_parts(path: &Path, parts: &[Part]) -> Result<Vec<u8>> {
    let mut file = fs::File::open(path)?;
    let mut out = vec![];
    for part in parts {
        match part {
            Part::Bytes(b) => out.extend(b),
            Part::Span(at, len) => {
                file.seek(SeekFrom::Start(*at))?;
                if (&mut file).take(*len).read_to_end(&mut out)? as u64 != *len {
                    return Err("Gói .rpa bị cắt ngắn.".into());
                }
            }
        }
    }
    Ok(out)
}
#[derive(Default)]
pub(crate) struct Found {
    pub scripts: Vec<Script>,
    /// Archives in a format that Ren'Py itself does not define.
    pub locked: Vec<String>,
}

fn inflate(raw: &[u8], limit: u64) -> Result<Vec<u8>> {
    let mut out = vec![];
    ZlibDecoder::new(raw)
        .take(limit + 1)
        .read_to_end(&mut out)?;
    if out.len() as u64 > limit {
        return Err("Dữ liệu nén quá lớn.".into());
    }
    Ok(out)
}
fn ignored(part: &str) -> bool {
    part.is_empty()
        || part.starts_with('.')
        || part.contains([':', '\\'])
        || part.starts_with("zz_kenrori_localize.")
        || part.starts_with("zz_kenrorigt_")
        || matches!(
            part.to_lowercase().as_str(),
            "save" | "saves" | "renpy" | "cache"
        )
}
fn source_name(relative: &str) -> Option<String> {
    let stem = relative.strip_suffix(".rpyc")?;
    (!relative.split('/').any(ignored)).then(|| format!("game/{stem}.rpy"))
}

type Index = Vec<(String, Vec<Part>)>;
/// Files up to `limit` bytes whose name is wanted. None when the header is not
/// one that Ren'Py defines.
fn index(path: &Path, limit: u64, wanted: &dyn Fn(&str) -> bool) -> Result<Option<Index>> {
    let mut file = fs::File::open(path)?;
    let size = file.metadata()?.len();
    let mut key = 0;
    let mut data = path.to_path_buf();
    let mut raw = vec![];
    if path.extension().is_some_and(|e| e == "rpi") {
        (&mut file).take(INDEX_LIMIT).read_to_end(&mut raw)?;
        data.set_extension("rpa");
    } else {
        let mut head = vec![];
        (&mut file).take(64).read_to_end(&mut head)?;
        let line = String::from_utf8_lossy(head.split(|b| *b == b'\n').next().unwrap_or(&[]));
        let mut words = line.split_whitespace();
        let version = words.next();
        let mut numbers = words.map(|w| u64::from_str_radix(w, 16));
        let (Some("RPA-3.0" | "RPA-2.0"), Some(Ok(at))) = (version, numbers.next()) else {
            return Ok(None);
        };
        if version == Some("RPA-3.0") {
            let Some(Ok(k)) = numbers.next() else {
                return Ok(None);
            };
            key = k;
        }
        file.seek(SeekFrom::Start(at))?;
        file.take(INDEX_LIMIT).read_to_end(&mut raw)?;
    }
    let size = if data == path {
        size
    } else {
        data.metadata()?.len()
    };
    let tree = Data::read(&inflate(&raw, INDEX_LIMIT)?)?;
    let mut out = vec![];
    for (name, spans) in tree.pairs(tree.root) {
        let Some(name) = tree.text(name).filter(|n| wanted(n)) else {
            continue;
        };
        let mut parts = vec![];
        let mut total = 0u64;
        for span in tree.items(spans) {
            let row = tree.items(*span);
            let number = |i: usize| {
                row.get(i)
                    .and_then(|r| tree.int(*r))
                    .map(|v| v as u64 ^ key)
            };
            let (Some(at), Some(len)) = (number(0), number(1)) else {
                return Err("Mục lục .rpa không hợp lệ.".into());
            };
            if at.checked_add(len).is_none_or(|end| end > size) {
                return Err("Mục lục .rpa trỏ ra ngoài tệp.".into());
            }
            total = total.saturating_add(len);
            if let Some(start) = row.get(2).and_then(|r| tree.bytes(*r)) {
                parts.push(Part::Bytes(start));
            }
            parts.push(Part::Span(at, len));
        }
        if total <= limit {
            out.push((name.replace('\\', "/"), parts));
        }
    }
    Ok(Some(out))
}

fn relative(path: &Path, base: &Path) -> String {
    path.strip_prefix(base)
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .unwrap_or_default()
}
struct Files {
    game: PathBuf,
    /// Names of .rpy files, from the game root.
    sources: BTreeSet<String>,
    /// Loose .rpyc files.
    loose: Vec<PathBuf>,
    /// Archives or their old index files. The first one with a file wins.
    archives: Vec<PathBuf>,
}
fn files(root: &Path) -> Result<Option<Files>> {
    let game = root.join("game");
    if game.canonicalize().ok().as_ref() != Some(&game) {
        return Ok(None);
    }
    let (mut sources, mut loose, mut archives) = (BTreeSet::new(), vec![], vec![]);
    let mut dirs = vec![(game.clone(), 0)];
    let mut seen = 0;
    while let Some((dir, depth)) = dirs.pop() {
        for item in fs::read_dir(dir)? {
            let item = item?;
            seen += 1;
            if seen > 100000 {
                return Err("Thư mục game quá lớn.".into());
            }
            let path = item.path();
            let kind = item.file_type()?;
            if kind.is_symlink() || item.file_name().to_str().is_none_or(ignored) {
                continue;
            }
            if kind.is_dir() {
                if depth < 12 {
                    dirs.push((path, depth + 1));
                }
                continue;
            }
            match path.extension().and_then(|e| e.to_str()) {
                Some("rpy") => {
                    sources.insert(format!("game/{}", relative(&path, &game)));
                }
                Some("rpyc") => loose.push(path),
                Some("rpa" | "rpi") => archives.push(path),
                _ => {}
            }
        }
    }
    loose.sort();
    archives.sort();
    let old: BTreeSet<_> = archives
        .iter()
        .filter(|p| p.extension().is_some_and(|e| e == "rpi"))
        .map(|p| p.with_extension("rpa"))
        .collect();
    archives.retain(|p| !old.contains(p));
    archives.reverse();
    Ok(Some(Files {
        game,
        sources,
        loose,
        archives,
    }))
}

/// Same order as the engine: a source file wins over its compiled copy, a loose
/// file wins over an archive, and later archive names win over earlier ones.
pub(crate) fn list(root: &Path) -> Result<Found> {
    let mut found = Found::default();
    let Some(Files {
        game,
        mut sources,
        loose,
        archives,
    }) = files(root)?
    else {
        return Ok(found);
    };
    for path in loose {
        let len = path.metadata()?.len();
        let Some(name) = source_name(&relative(&path, &game)) else {
            continue;
        };
        if len <= SCRIPT_LIMIT && sources.insert(name.clone()) {
            found.scripts.push(Script {
                name,
                origin: relative(&path, root),
                path,
                parts: vec![Part::Span(0, len)],
            });
        }
    }
    for file in &archives {
        let scripts = |n: &str| n.ends_with(".rpyc");
        let Ok(Some(entries)) = index(file, SCRIPT_LIMIT, &scripts) else {
            found.locked.push(relative(file, root));
            continue;
        };
        let path = file.with_extension("rpa");
        for (file, parts) in entries {
            let Some(name) = source_name(&file) else {
                continue;
            };
            if sources.insert(name.clone()) {
                found.scripts.push(Script {
                    name,
                    origin: relative(&path, root),
                    path: path.clone(),
                    parts,
                });
            }
        }
    }
    found.scripts.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(found)
}

/// Text of one compiled script, with the translations it carries.
#[derive(Default)]
pub(crate) struct Text {
    pub entries: Vec<Entry>,
    /// (language, old, new) from "translate <language> strings".
    pub strings: Vec<(String, String, String)>,
    /// (language, identifier, lines) from "translate <language> <identifier>".
    pub blocks: Vec<(String, String, Vec<String>)>,
    /// Pictures, transforms and settings.
    pub facts: sprite::Facts,
    /// Settings of gui.rpy as source lines.
    pub gui: String,
}

pub(crate) fn parse(file: &str, raw: &[u8]) -> Result<Text> {
    const HEAD: &[u8] = b"RENPY RPC2";
    let word = |at: usize| {
        raw.get(at..at + 4)
            .map(|b| u32::from_le_bytes(b.try_into().unwrap()) as usize)
    };
    // Slot 2 also holds the identifiers that translations refer to.
    let mut slots = [None, None];
    if raw.starts_with(HEAD) {
        for at in (HEAD.len()..).step_by(12).take(16) {
            let (Some(slot), Some(start), Some(len)) = (word(at), word(at + 4), word(at + 8))
            else {
                break;
            };
            match slot {
                0 => break,
                1 | 2 => {
                    slots[2 - slot] = start.checked_add(len).and_then(|end| raw.get(start..end))
                }
                _ => {}
            }
        }
    } else {
        slots[1] = Some(raw);
    }
    let mut last = "Kịch bản .rpyc không hợp lệ.".into();
    for slot in slots.into_iter().flatten() {
        match inflate(slot, SCRIPT_LIMIT).and_then(|b| Data::read(&b)) {
            Ok(tree) => {
                let mut walk = Walk::new(file, &tree);
                let Some(body) = tree.items(tree.root).get(1) else {
                    continue;
                };
                walk.block(*body, 0)?;
                return Ok(walk.finish());
            }
            Err(e) => last = e,
        }
    }
    Err(last)
}

struct Walk<'a> {
    file: &'a str,
    tree: &'a Data,
    out: Text,
    ids: BTreeSet<String>,
    /// Interface text by line. A custom statement can hold one block twice.
    marks: BTreeSet<(usize, String)>,
    label: String,
    /// Stage directions by line, in the shape that `scenes` reads.
    stage: BTreeMap<usize, String>,
    line: usize,
    called: usize,
    identifier: Option<(String, usize)>,
    /// Depth of "init" blocks around a statement.
    init: usize,
    budget: usize,
}
static CALL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"\b_\(\s*("(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*')\s*\)"#).unwrap());
static LITERAL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?s)^(?:"((?:[^"\\]|\\.)*)"|'((?:[^'\\]|\\.)*)')$"#).unwrap());

/// True when words remain without [variables] and {tags}.
fn spoken(text: &str) -> bool {
    let mut depth = 0;
    text.chars().any(|c| {
        match c {
            '[' | '{' => depth += 1,
            ']' | '}' => depth -= 1,
            _ => {}
        }
        depth <= 0 && c.is_alphabetic()
    })
}

impl<'a> Walk<'a> {
    fn new(file: &'a str, tree: &'a Data) -> Self {
        Walk {
            file,
            tree,
            out: Text::default(),
            ids: BTreeSet::new(),
            marks: BTreeSet::new(),
            label: String::new(),
            stage: BTreeMap::new(),
            line: 0,
            called: 0,
            identifier: None,
            init: 0,
            budget: 4_000_000,
        }
    }
    fn finish(mut self) -> Text {
        let lines = self.stage.keys().last().copied().unwrap_or(0);
        let mut script = String::new();
        for n in 1..=lines.min(1_000_000) {
            script.push_str(self.stage.get(&n).map_or("", String::as_str));
            script.push('\n');
        }
        crate::scenes::attach("renpy", &script, &mut self.out.entries);
        self.out
    }
    fn get(&self, node: Ref, key: &str) -> Option<Ref> {
        self.tree.attr(node, key)
    }
    fn string(&self, node: Ref, key: &str) -> Option<&'a str> {
        self.tree.text(self.get(node, key)?)
    }
    fn at(&self, node: Ref) -> usize {
        let line = self.get(node, "linenumber").or_else(|| {
            let location = self.get(node, "location")?;
            self.tree.items(location).get(1).copied()
        });
        line.and_then(|r| self.tree.int(r))
            .and_then(|n| usize::try_from(n).ok())
            .filter(|n| (1..1_000_000).contains(n))
            .unwrap_or(self.line.max(1))
    }
    fn direct(&mut self, line: usize, text: String) {
        // One line can hold a statement and its "with" clause. The first one counts.
        self.stage.entry(line).or_insert(text);
    }
    fn push(&mut self, line: usize, column: Option<usize>, text: &str, kind: &str, who: &str) {
        if !readable(text) || kind == "ui" && !self.marks.insert((line, text.into())) {
            return;
        }
        let mut e = row(self.file, line, text, kind, who, &self.label);
        if let Some(column) = column {
            e.id.push_str(&format!(":ui:{column}"));
        }
        let base = e.id.clone();
        let mut n = 1;
        while !self.ids.insert(e.id.clone()) {
            n += 1;
            e.id = format!("{base}:{n}");
        }
        if let Some((identifier, index)) = self.identifier.as_mut().filter(|_| kind == "dialogue") {
            e.extra
                .insert("renpy_id".into(), json!([identifier, index]));
        }
        self.stage.entry(line).or_insert_with(|| "\"\"".into());
        self.out.entries.push(e);
    }
    /// Strings marked with _() in an expression or a block of code.
    fn marked(&mut self, line: usize, code: &str) {
        let mut done = 0;
        let mut row = line;
        for m in CALL.captures_iter(code) {
            let lit = m.get(1).unwrap();
            row += code[done..lit.start()].matches('\n').count();
            done = lit.start();
            let column = code[..done].rfind('\n').map_or(done, |n| done - n - 1);
            let text = python(&code[lit.start() + 1..lit.end() - 1]);
            self.push(row, Some(column), &text, "ui", "");
        }
    }
    fn expression(&mut self, node: Ref) {
        let Some(code) = self.tree.text(node) else {
            return;
        };
        let line = self.tree.expression_line(node).unwrap_or(self.line);
        self.marked(line, code);
    }
    /// Values passed to a call, and default values of parameters.
    fn arguments(&mut self, node: Ref, key: &str) {
        let tree = self.tree;
        let Some(info) = self.get(node, key) else {
            return;
        };
        for list in ["arguments", "parameters"] {
            let Some(list) = self.get(info, list) else {
                continue;
            };
            for pair in tree.items(list) {
                if let Some(value) = tree.items(*pair).get(1) {
                    self.expression(*value);
                }
            }
            for (_, parameter) in tree.pairs(list) {
                if let Some(value) = self.get(parameter, "default") {
                    self.expression(value);
                }
            }
        }
    }
    /// Text of a PyCode object.
    fn python(&self, node: Ref, key: &str) -> Option<&'a str> {
        let state = self.tree.state(self.get(node, key)?)?;
        self.tree.text(*self.tree.items(state).get(1)?)
    }
    /// Words of an image name.
    fn words(&self, name: Ref) -> String {
        let words = self.tree.items(name).iter();
        let words: Vec<_> = words.filter_map(|p| self.tree.text(*p)).collect();
        words.join(" ")
    }
    fn image(&mut self, node: Ref) {
        let look = match self.python(node, "code") {
            Some(code) => expr::read(code).map(sprite::Look::Plain),
            None => self
                .get(node, "atl")
                .map(|atl| sprite::Look::Moving(sprite::Shelf(self.tree).steps(atl, 0))),
        };
        if let (Some(name), Some(look)) = (self.get(node, "imgname"), look) {
            self.out.facts.looks.push((self.words(name), look));
        }
    }
    /// A "scene", "show" or "hide" statement as one line of script.
    fn shown(&mut self, node: Ref, line: usize, verb: &str) {
        let tree = self.tree;
        let mut text = format!("{verb} ");
        let spec = self.get(node, "imspec").map_or(&[][..], |i| tree.items(i));
        let part = |i: usize| spec.get(i).filter(|_| spec.len() >= 6);
        let words = |list: Option<&Ref>| {
            let list = list.map_or(&[][..], |l| tree.items(*l)).iter();
            let list: Vec<_> = list.filter_map(|r| tree.text(*r)).collect();
            list.join(", ")
        };
        if let Some(name) = spec.first() {
            text.push_str(&self.words(*name));
        }
        if let Some(code) = part(1).and_then(|r| tree.text(*r)) {
            text = format!("{verb} expression ({code})");
        }
        let at = words(part(3).or(spec.get(1).filter(|_| spec.len() < 6)));
        for (word, value) in [
            (
                "as",
                part(2).and_then(|r| tree.text(*r)).unwrap_or("").into(),
            ),
            ("at", at),
            (
                "onlayer",
                part(4).and_then(|r| tree.text(*r)).unwrap_or("").into(),
            ),
            (
                "zorder",
                part(5).and_then(|r| tree.text(*r)).unwrap_or("").into(),
            ),
            ("behind", words(part(6))),
        ] {
            if !value.is_empty() {
                text.push_str(&format!(" {word} {}", value.replace('\n', " ")));
            }
        }
        let motion = self.get(node, "atl").filter(|a| !tree.is_none(*a));
        if motion.is_some() {
            text.push(':');
        }
        if let Some(shown) = crate::scenes::direction(self.file, line, &text) {
            if let Some(key) = shown.at {
                let steps = motion.map_or(vec![], |a| sprite::Shelf(tree).steps(a, 0));
                self.out.facts.shows.push((key, shown.list, steps));
            }
        }
        self.direct(line, text);
    }
    fn code(&mut self, node: Ref) {
        // PyCode state: (1, source, (file, line, ...), mode, ...)
        let state = self
            .tree
            .state(node)
            .map_or(&[][..], |s| self.tree.items(s));
        let Some(code) = state.get(1).and_then(|r| self.tree.text(*r)) else {
            return;
        };
        let line = state
            .get(2)
            .and_then(|r| self.tree.items(*r).get(1))
            .and_then(|r| self.tree.int(*r))
            .map_or(self.line, |n| n.max(1) as usize);
        self.marked(line, code);
    }
    /// A pickle can point at one part many times, so visits are counted.
    fn spend(&mut self) -> Result<()> {
        let left = self.budget.checked_sub(1);
        self.budget = left.ok_or("Kịch bản có quá nhiều lệnh.")?;
        Ok(())
    }
    fn block(&mut self, list: Ref, depth: usize) -> Result<()> {
        if depth > 200 {
            return Err("Kịch bản lồng nhau quá sâu.".into());
        }
        for &node in self.tree.items(list) {
            self.spend()?;
            self.statement(node, depth)?;
        }
        Ok(())
    }
    fn child(&mut self, node: Ref, key: &str, depth: usize) -> Result<()> {
        match self.get(node, key) {
            Some(list) => self.block(list, depth + 1),
            None => Ok(()),
        }
    }
    fn statement(&mut self, node: Ref, depth: usize) -> Result<()> {
        let tree = self.tree;
        let line = self.at(node);
        self.line = line;
        self.arguments(node, "arguments");
        self.arguments(node, "parameters");
        match tree.class(node) {
            "Label" => {
                let name = self.string(node, "name").or(self.string(node, "_name"));
                // "call x from y" adds label y on the same line. It is not a scene.
                if let Some(name) = name.filter(|_| self.called != line) {
                    self.label = format!("label {name}:");
                    self.direct(line, self.label.clone());
                }
                self.child(node, "block", depth)?;
            }
            "Say" | "TranslateSay" => self.say(node, line),
            "Translate" => {
                let id = self.string(node, "identifier").unwrap_or("").to_string();
                if let Some(language) = self.string(node, "language") {
                    let lines = self
                        .get(node, "block")
                        .map_or(&[][..], |b| tree.items(b))
                        .iter()
                        .filter(|n| tree.class(**n) == "Say")
                        .filter_map(|n| self.string(*n, "what").map(Into::into))
                        .collect();
                    self.out.blocks.push((language.into(), id, lines));
                } else {
                    self.identifier = Some((id, 0));
                    self.child(node, "block", depth)?;
                    self.identifier = None;
                }
            }
            "TranslateString" => {
                if let (Some(l), Some(old), Some(new)) = (
                    self.string(node, "language"),
                    self.string(node, "old"),
                    self.string(node, "new"),
                ) {
                    self.out.strings.push((l.into(), old.into(), new.into()));
                }
            }
            "Menu" => self.menu(node, line, depth)?,
            "If" => {
                for entry in self.get(node, "entries").map_or(&[][..], |e| tree.items(e)) {
                    if let Some(body) = tree.items(*entry).get(1) {
                        self.block(*body, depth + 1)?;
                    }
                }
            }
            "While" => self.child(node, "block", depth)?,
            "Init" => {
                self.init += 1;
                let done = self.child(node, "block", depth);
                self.init -= 1;
                done?
            }
            "Jump" | "Call" => {
                let key = if tree.class(node) == "Jump" {
                    "target"
                } else {
                    self.called = line;
                    "label"
                };
                let computed = self.get(node, "expression").is_some_and(|e| tree.truth(e));
                if let Some(target) = self.string(node, key).filter(|_| !computed) {
                    self.direct(line, format!("jump {target}"));
                }
            }
            kind @ ("Scene" | "Show" | "Hide") => {
                self.shown(node, line, &kind.to_lowercase());
            }
            "Transform" => {
                if let (Some(name), Some(atl)) =
                    (self.string(node, "varname"), self.get(node, "atl"))
                {
                    let shelf = sprite::Shelf(tree);
                    let motion = sprite::Motion {
                        names: shelf.names(node),
                        steps: shelf.steps(atl, 0),
                    };
                    self.out.facts.motions.push((name.into(), motion));
                }
            }
            "UserStatement" => {
                // (name, object made by the statement's own parser)
                let parsed = self.get(node, "parsed").map_or(&[][..], |p| tree.items(p));
                if let Some(image) = parsed.get(1) {
                    if tree.class(*image) == "RawLayeredImage" {
                        let part = sprite::Shelf(tree).part(*image, 0);
                        let look = sprite::Look::Layered(part.clone().into());
                        self.out.facts.looks.push((part.name, look));
                    }
                }
                if let Some(text) = self.string(node, "line") {
                    if text.starts_with("voice ") {
                        self.direct(line, text.into());
                    }
                    self.marked(line, text);
                }
                self.raw(node, "block", depth);
                self.child(node, "code_block", depth)?;
                for sub in self
                    .get(node, "subparses")
                    .map_or(&[][..], |s| tree.items(s))
                {
                    self.child(*sub, "block", depth)?;
                }
            }
            "Image" => self.image(node),
            kind @ ("Python" | "EarlyPython" | "Define" | "Default") => {
                let code = self.python(node, "code").unwrap_or("");
                if let Some(name) = self.string(node, "varname") {
                    if let Some(value) = expr::read(code) {
                        let store = self.string(node, "store").unwrap_or("");
                        let store = store.strip_prefix("store").unwrap_or(store);
                        let name = format!("{store}.{name}");
                        let name = name.trim_start_matches('.').to_string();
                        self.out.facts.vars.push((name, value));
                    }
                } else if self.init > 0 {
                    sprite::assigned(code, &mut self.out.facts);
                }
                if self.file.ends_with("/gui.rpy") {
                    if let Some(code) = self.python(node, "code") {
                        let store = self.string(node, "store").unwrap_or("");
                        let store = store.strip_prefix("store").unwrap_or(store);
                        let name = self.string(node, "varname").unwrap_or("");
                        let name = format!("{store}.{name}");
                        if kind == "Define" {
                            let name = name.trim_start_matches('.');
                            self.out.gui.push_str(&format!("define {name} = "));
                        }
                        self.out.gui.push_str(code.trim());
                        self.out.gui.push('\n');
                    }
                }
                if let Some(code) = self.get(node, "code") {
                    self.code(code);
                }
            }
            "Screen" => {
                if let Some(screen) = self.get(node, "screen") {
                    self.direct(
                        line,
                        format!("screen {}:", self.string(screen, "name").unwrap_or("")),
                    );
                    self.screen(screen, depth)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
    /// Lines of a custom statement: (file, line, text, block). Newer engines add
    /// the indent before the text.
    fn raw(&mut self, node: Ref, key: &str, depth: usize) {
        let mut todo: Vec<_> = self
            .get(node, key)
            .map(|b| (b, depth))
            .into_iter()
            .collect();
        while let Some((list, depth)) = todo.pop() {
            for item in self.tree.items(list) {
                self.budget = self.budget.saturating_sub(1);
                let cells = self.tree.fields(*item);
                let [_, line, .., text, block] = cells else {
                    continue;
                };
                if depth > 200 || self.budget == 0 {
                    return;
                }
                if let (Some(line), Some(text)) = (self.tree.int(*line), self.tree.text(*text)) {
                    self.marked(line.max(1) as usize, text);
                }
                todo.push((*block, depth + 1));
            }
        }
    }
    fn say(&mut self, node: Ref, line: usize) {
        let Some(what) = self.string(node, "what") else {
            return;
        };
        let who = self.string(node, "who").unwrap_or("").trim();
        let who = LITERAL.captures(who).map_or(who.to_string(), |m| {
            python(m.get(1).or(m.get(2)).unwrap().as_str())
        });
        let words = |key: &str| self.get(node, key).map_or(String::new(), |a| self.words(a));
        let (look, now) = (words("attributes"), words("temporary_attributes"));
        let own = self.string(node, "language").is_none();
        if own && !(look.is_empty() && now.is_empty()) {
            let now = if now.is_empty() {
                now
            } else {
                format!("@ {now} ")
            };
            self.direct(line, format!("{who} {look} {now}\"\""));
        }
        if self.tree.class(node) == "TranslateSay" {
            let id = self.string(node, "identifier").unwrap_or("").to_string();
            if let Some(language) = self.string(node, "language") {
                self.out
                    .blocks
                    .push((language.into(), id, vec![what.into()]));
                return;
            }
            self.identifier = Some((id, 0));
            self.push(line, None, what, "dialogue", &who);
            self.identifier = None;
            return;
        }
        self.push(line, None, what, "dialogue", &who);
        if let Some((_, index)) = &mut self.identifier {
            *index += 1;
        }
    }
    fn menu(&mut self, node: Ref, line: usize, depth: usize) -> Result<()> {
        let tree = self.tree;
        let mut last = line;
        for item in self.get(node, "items").map_or(&[][..], |i| tree.items(i)) {
            self.spend()?;
            let cells = tree.items(*item);
            let (Some(text), Some(body)) = (cells.first(), cells.get(2)) else {
                continue;
            };
            let first = tree.items(*body).first().copied();
            // Choices carry no line number. They sit just above their first statement.
            let guess = first.map_or(last + 1, |n| self.at(n).saturating_sub(1));
            last = guess.max(last + 1);
            while self.stage.contains_key(&last) {
                last += 1;
            }
            if let Some(text) = tree.text(*text) {
                let kind = if tree.is_none(*body) {
                    "dialogue"
                } else {
                    "choice"
                };
                self.push(last, None, text, kind, "");
            }
            self.block(*body, depth + 1)?;
            last = last.max(self.line);
        }
        Ok(())
    }
    fn screen(&mut self, node: Ref, depth: usize) -> Result<()> {
        let tree = self.tree;
        self.spend()?;
        if depth > 200 {
            return Err("Màn hình lồng nhau quá sâu.".into());
        }
        let line = self.at(node);
        self.line = line;
        let class = tree.class(node);
        let shown = class == "SLDisplayable"
            && self
                .get(node, "displayable")
                .is_some_and(|d| matches!(tree.class(d), "Text" | "_textbutton" | "_label"));
        for expr in self
            .get(node, "positional")
            .map_or(&[][..], |p| tree.items(p))
        {
            let plain = tree
                .text(*expr)
                .filter(|_| shown)
                .and_then(|s| LITERAL.captures(s.trim()));
            if let Some(m) = plain {
                let text = python(m.get(1).or(m.get(2)).unwrap().as_str());
                if spoken(&text) {
                    self.push(line, None, &text, "ui", "");
                }
            } else {
                self.expression(*expr);
            }
        }
        for pair in self.get(node, "keyword").map_or(&[][..], |k| tree.items(k)) {
            if let Some(expr) = tree.items(*pair).get(1) {
                self.expression(*expr);
            }
        }
        for key in ["expression", "id"] {
            if let Some(expr) = self.get(node, key) {
                self.expression(expr);
            }
        }
        if let Some(code) = self.get(node, "code") {
            self.code(code);
        }
        self.arguments(node, "args");
        self.arguments(node, "parameters");
        for entry in self.get(node, "entries").map_or(&[][..], |e| tree.items(e)) {
            if let Some(body) = tree.items(*entry).get(1) {
                self.screen(*body, depth + 1)?;
            }
        }
        if let Some(body) = self.get(node, "block").filter(|b| !tree.is_none(*b)) {
            self.screen(body, depth + 1)?;
        }
        for child in self
            .get(node, "children")
            .map_or(&[][..], |c| tree.items(c))
        {
            self.screen(*child, depth + 1)?;
        }
        Ok(())
    }
}

/// Value of a Python string literal without its quotes.
pub(super) fn python(body: &str) -> String {
    let mut out = String::new();
    let mut rest = body.chars();
    while let Some(c) = rest.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match rest.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some('\n') => {}
            Some(c @ ('\\' | '"' | '\'')) => out.push(c),
            Some(c @ ('x' | 'u' | 'U')) => {
                let size = match c {
                    'x' => 2,
                    'u' => 4,
                    _ => 8,
                };
                let digits: String = rest.clone().take(size).collect();
                let value = u32::from_str_radix(&digits, 16).ok();
                match value.and_then(char::from_u32) {
                    Some(value) if digits.len() == size => {
                        out.push(value);
                        rest.nth(size - 1);
                    }
                    _ => out.extend(['\\', c]),
                }
            }
            Some(c) => out.extend(['\\', c]),
            None => out.push('\\'),
        }
    }
    out
}

/// Every language shipped as compiled scripts: its strings and its dialogue blocks.
#[derive(Default)]
pub(crate) struct Language {
    /// None marks a string with two different translations.
    pub strings: HashMap<String, Option<String>>,
    pub blocks: HashMap<String, Vec<String>>,
}
pub(crate) fn languages(root: &Path) -> BTreeMap<String, Language> {
    let mut out = BTreeMap::<String, Language>::new();
    let mut budget = 64u64 << 20;
    for script in list(root).unwrap_or_default().scripts {
        if script.language().is_none_or(|l| l == "None") {
            continue;
        }
        let Ok(raw) = script.read() else { continue };
        let Some(left) = budget.checked_sub(raw.len() as u64) else {
            break;
        };
        budget = left;
        let Ok(text) = parse(&script.name, &raw) else {
            continue;
        };
        for (language, old, new) in text.strings {
            out.entry(language)
                .or_default()
                .strings
                .entry(old)
                .and_modify(|v| {
                    if v.as_ref() != Some(&new) {
                        *v = None
                    }
                })
                .or_insert(Some(new.clone()));
        }
        for (language, id, lines) in text.blocks {
            out.entry(language).or_default().blocks.insert(id, lines);
        }
    }
    out
}
