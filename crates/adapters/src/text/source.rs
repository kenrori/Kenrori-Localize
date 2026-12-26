//! Ren'Py scripts as source text (.rpy), and the translations under game/tl.
//! Lines are only matched as text. Nothing is run.
use super::*;
use md5::Md5;
use regex::Regex;
use std::{collections::HashMap, sync::LazyLock};

const STRING: &str = r#"(?:"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*')"#;
/// Speaker, look, words, clauses, and the colon of a choice.
static SAY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r#"^(?:([^\W\d][\w.]*|{STRING})((?:\s+(?:@\s*)?[\w-]+)*)\s+)?({STRING})((?:\s+nointeract|\s+with\s+[\w.]+(?:\([^()]*\))?|\s+id\s+\w+|\s*\((?:[^()]|\([^()]*\))*\)|\s+if\s+[^:#]+)*)\s*(:)?\s*(?:#.*)?$"#
    ))
    .unwrap()
});
static CLAUSE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\s+(nointeract)|\s+with\s+([\w.]+(?:\([^()]*\))?)|\s+id\s+(\w+)|\s*(\((?:[^()]|\([^()]*\))*\))|\s+if\s+[^:#]+").unwrap()
});
static MARKED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"\b_\(\s*({STRING})\s*\)")).unwrap());
/// Quoted names inside these are pictures, not dialogue.
static ART: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"^(?:(?:image|layeredimage)\s+\w[^"'=]*|transform\s+\w+\s*(?:\(.*\))?\s*|(?:show|scene)\s+\w.*):$"#).unwrap()
});
/// Blocks where only "text" and its kind hold words for the player.
static LAYOUT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:init\s+(?:-?\d+\s+)?)?(?:screen|style|testcase|testsuite)\s+\w").unwrap()
});
static LABEL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:label|menu)\s+([\w.]+)\s*(?:\(.*\))?(\s+hide)?\s*:|^call\s.*\sfrom\s+([\w.]+)\s*(?:#.*)?$").unwrap()
});
const OTHER: &str="define default image show scene hide play queue stop jump call label screen style init transform return if elif else while translate old new voice add imagebutton idle hover insensitive selected_idle selected_hover background font use key action at python nvl window pause renpy sound music audio frame foreground ground xalign yalign style_prefix variant";

struct Say<'a> {
    who: &'a str,
    look: &'a str,
    text: &'a str,
    clauses: &'a str,
    choice: bool,
}
fn say(s: &str) -> Option<Say<'_>> {
    let m = SAY.captures(s)?;
    let part = |i: usize| m.get(i).map_or("", |v| v.as_str());
    let who = part(1);
    let first = who.split('.').next().unwrap_or("");
    (!OTHER.split_whitespace().any(|v| v == first)).then(|| Say {
        who,
        look: part(2),
        text: part(3),
        clauses: part(4),
        choice: m.get(5).is_some() && who.is_empty(),
    })
}
impl Say<'_> {
    /// Name of the variable, or the name itself when the line gives one.
    fn speaker(&self) -> String {
        if self.who.starts_with(['"', '\'']) {
            words(self.who)
        } else {
            self.who.into()
        }
    }
    /// The statement as the engine writes it before it takes a digest.
    fn code(&self, menu: bool) -> String {
        let mut out = String::new();
        if !self.who.is_empty() {
            out = format!("{} ", self.who);
        }
        for word in self.look.replace('@', " @ ").split_whitespace() {
            out.push_str(word);
            out.push(' ');
        }
        out.push('"');
        let mut last = ' ';
        for (i, c) in words(self.text).chars().enumerate() {
            match c {
                '\\' => out.push_str("\\\\"),
                '\n' => out.push_str("\\n"),
                '"' => out.push_str("\\\""),
                ' ' if i > 0 && last == ' ' => out.push_str("\\ "),
                _ => out.push(c),
            }
            last = c;
        }
        out.push('"');
        let (mut quiet, mut with, mut arguments) = (menu, "", "");
        for m in CLAUSE.captures_iter(self.clauses) {
            quiet |= m.get(1).is_some();
            with = m.get(2).map_or(with, |v| v.as_str());
            arguments = m.get(4).map_or(arguments, |v| v.as_str());
        }
        if quiet {
            out.push_str(" nointeract");
        }
        if !arguments.is_empty() {
            out.push_str(&format!(" {arguments}"));
        }
        if !with.is_empty() {
            out.push_str(&format!(" with {with}"));
        }
        out
    }
    fn id(&self) -> Option<&str> {
        CLAUSE
            .captures_iter(self.clauses)
            .find_map(|m| m.get(3))
            .map(|v| v.as_str())
    }
}
/// Text of a string in the script language. Runs of spaces count as one, and
/// characters that the engine gives a meaning are doubled when escaped.
fn words(literal: &str) -> String {
    let mut out = String::new();
    let mut space = false;
    let mut chars = literal[1..literal.len() - 1].chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some(c @ ('{' | '[' | '%')) => out.extend([c, c]),
                Some('u') => {
                    let digits: String = chars
                        .clone()
                        .take(4)
                        .take_while(char::is_ascii_hexdigit)
                        .collect();
                    let value = u32::from_str_radix(&digits, 16).ok();
                    match value.and_then(char::from_u32) {
                        Some(c) => {
                            out.push(c);
                            chars.nth(digits.len() - 1);
                        }
                        None => out.push('u'),
                    }
                }
                Some(c) => out.push(c),
                None => out.push('\\'),
            }
            space = false;
        } else if c != ' ' || !space {
            out.push(c);
            space = c == ' ';
        }
    }
    out
}
fn python(literal: &str) -> String {
    compiled::python(&literal[1..literal.len() - 1])
}

/// Follows a script to the names under which the engine looks up translations:
/// the label, then a digest of the statement.
#[derive(Default)]
struct Names {
    parent: String,
    label: String,
    /// Label with a leading underscore. Its name counts beside the one before.
    hidden: Option<String>,
    /// Voice statements just above. Older engines take them into the digest.
    voice: String,
    given: HashMap<String, usize>,
}
impl Names {
    fn label(&mut self, name: &str) {
        let name = if name.starts_with('.') {
            format!("{}{name}", self.parent)
        } else {
            self.parent = name.split('.').next().unwrap_or("").into();
            name.into()
        };
        let name = name.replace('.', "_");
        if name.starts_with('_') {
            self.hidden = Some(name);
        } else {
            self.label = name;
            self.hidden = None;
        }
    }
    /// Every name that some version of the engine gives, the likely one first.
    fn give(&mut self, say: &Say, menu: bool) -> Vec<String> {
        let code = say.code(menu) + "\r\n";
        let mut codes = vec![code.clone()];
        if !self.voice.is_empty() {
            codes.insert(0, std::mem::take(&mut self.voice) + &code);
        }
        let mut out: Vec<String> = say.id().map(Into::into).into_iter().collect();
        for label in [Some(&self.label), self.hidden.as_ref()]
            .into_iter()
            .flatten()
        {
            for code in &codes {
                let digest = format!("{:x}", Md5::digest(code.as_bytes()));
                let digest = &digest[..8];
                let base = if label.is_empty() {
                    digest.to_string()
                } else {
                    format!("{label}_{digest}")
                };
                let count = self.given.entry(base.clone()).or_default();
                out.push(match *count {
                    0 => base,
                    n => format!("{base}_{n}"),
                });
                *count += 1;
            }
        }
        out
    }
}

pub(crate) fn read(file: &str, data: &str, out: &mut Vec<Entry>) {
    let mut label = "";
    let mut block = None;
    let mut names = Names::default();
    let mut layout = None;
    // Indent of each open menu and of its items.
    let mut menus: Vec<(usize, Option<usize>)> = vec![];
    for (n, line) in data.lines().enumerate() {
        let s = line.trim();
        if s.is_empty() || s.starts_with('#') {
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        if block.is_some_and(|(level, _)| indent <= level) {
            block = None;
        }
        if layout.is_some_and(|level| indent <= level) {
            layout = None;
        }
        if block.is_none() && LAYOUT.is_match(s) {
            layout = Some(indent);
        }
        while menus.last().is_some_and(|(level, _)| indent <= *level) {
            menus.pop();
        }
        let item = menus.last_mut().is_some_and(|(_, items)| {
            let level = *items.get_or_insert(indent);
            level == indent
        });
        if block.is_none() {
            if let Some(m) = LABEL.captures(s) {
                if let Some(name) = m.get(1).or(m.get(3)).filter(|_| m.get(2).is_none()) {
                    names.label(name.as_str());
                }
            }
            if s.split(|c: char| !c.is_alphanumeric() && c != '_').next() == Some("menu") {
                menus.push((indent, None));
            }
        }
        if block.is_none() && s.starts_with("label ") {
            names.voice.clear();
            label = s;
            continue;
        }
        if block.is_none()
            && s.ends_with(':')
            && (s
                .split_whitespace()
                .any(|v| v.trim_end_matches(':') == "python")
                || s.starts_with("translate "))
        {
            names.voice.clear();
            block = Some((indent, s.starts_with("translate ")));
            continue;
        }
        if block.is_some_and(|(_, translate)| translate) {
            continue;
        }
        if block.is_none() && ART.is_match(s) {
            names.voice.clear();
            block = Some((indent, false));
            continue;
        }
        if block.is_none() && !s.starts_with('$') {
            if s.starts_with("voice ") || s == "nvl clear" {
                names.voice.push_str(s);
                names.voice.push_str("\r\n");
                continue;
            }
            let ui = |say: &Say| matches!(say.who, "text" | "textbutton" | "tooltip");
            if let Some(say) = say(s).filter(|say| layout.is_none() || ui(say)) {
                let ui = ui(&say);
                let caption = item && say.who.is_empty();
                // Names are given in order, so a line that is not shown counts too.
                let ids = if ui || say.choice || caption {
                    vec![]
                } else {
                    names.give(&say, item)
                };
                let text = if ui {
                    python(say.text)
                } else {
                    words(say.text)
                };
                if readable(&text) {
                    let kind = if say.choice {
                        "choice"
                    } else if ui {
                        "ui"
                    } else {
                        "dialogue"
                    };
                    let who = if kind == "dialogue" {
                        say.speaker()
                    } else {
                        String::new()
                    };
                    let mut e = row(file, n + 1, &text, kind, &who, label);
                    let mut ids = ids.into_iter();
                    if let Some(id) = ids.next() {
                        e.extra.insert("renpy_id".into(), json!([id, 0]));
                    }
                    if ids.len() > 0 {
                        let ids: Vec<_> = ids.collect();
                        e.extra.insert("renpy_ids".into(), json!(ids));
                    }
                    out.push(e);
                    continue;
                }
            }
        }
        names.voice.clear();
        for m in MARKED.captures_iter(s) {
            let text = python(&m[1]);
            if !readable(&text) {
                continue;
            }
            let mut e = row(file, n + 1, &text, "ui", "", label);
            e.id.push_str(&format!(":ui:{}", m.get(1).unwrap().start()));
            out.push(e);
        }
    }
}

/// What one "translate <language> <name>" block says.
pub(crate) struct Block {
    pub language: String,
    pub name: String,
    pub lines: Vec<String>,
    /// File and line of the main script when the block was made, with the
    /// speaker and the words found there.
    pub place: Option<(String, usize)>,
    pub old: Option<(String, String)>,
}
#[derive(Default)]
pub(crate) struct Translated {
    pub blocks: Vec<Block>,
    /// (language, old, new) from "translate <language> strings".
    pub strings: Vec<(String, String, String)>,
}
pub(crate) fn translated(data: &str) -> Translated {
    static WHOLE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(&format!(r"^({STRING})\s*(?:#.*)?$")).unwrap());
    let literal = |s: &str| WHOLE.captures(s.trim()).map(|m| python(&m[1]));
    let mut out = Translated::default();
    let mut place = None;
    // Language of a block of strings, and whether a dialogue block is open.
    let (mut strings, mut open) = (None, false);
    let mut old = None;
    for line in data.trim_start_matches('\u{feff}').lines() {
        let s = line.trim();
        if s.is_empty() {
            continue;
        }
        let top = !line.starts_with([' ', '\t']);
        if let Some(note) = s.strip_prefix('#') {
            let note = note.trim();
            if top {
                let at = note.rsplit_once(':');
                place = at.and_then(|(file, n)| {
                    let file = file.strip_prefix("game/").unwrap_or(file);
                    Some((format!("game/{file}"), n.parse().ok()?))
                });
            } else if let (true, Some(say)) = (open, say(note)) {
                let block = out.blocks.last_mut().unwrap();
                block.old = Some((say.speaker(), words(say.text)));
            }
            continue;
        }
        if top {
            (strings, open, old) = (None, false, None);
            let mut head = s.trim_end_matches(':').split_whitespace();
            if head.next() == Some("translate") {
                match (head.next(), head.next(), head.next()) {
                    (Some("None"), ..) => {}
                    (Some(language), Some("strings"), None) => strings = Some(language.to_string()),
                    // "python" is a block of code, a style has one more word.
                    (Some(language), Some(name), None) if name != "python" => {
                        open = true;
                        out.blocks.push(Block {
                            language: language.into(),
                            name: name.into(),
                            lines: vec![],
                            place: place.take(),
                            old: None,
                        });
                    }
                    _ => {}
                }
            }
            place = None;
        } else if open {
            if let Some(say) = say(s) {
                let lines = &mut out.blocks.last_mut().unwrap().lines;
                lines.push(words(say.text));
            }
        } else if let Some(language) = &strings {
            if let Some(s) = s.strip_prefix("old ") {
                old = literal(s);
            } else if let Some(new) = s.strip_prefix("new ").and_then(literal) {
                if let Some(old) = old.take() {
                    out.strings.push((language.clone(), old, new));
                }
            }
        }
    }
    out
}
