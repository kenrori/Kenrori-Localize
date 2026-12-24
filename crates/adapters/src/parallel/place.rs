//! Write a translation into the data that a game loads for another language. The
//! file keeps its own logic. Only the text that stands for a translated line
//! changes, and a message takes the lines of the source when it is split up in
//! another way.
use super::events::{list, lists, matches, regroup, Match, Message};
use crate::{plugins, render, script, splice, Result};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap};

pub struct Placed {
    pub bytes: Vec<u8>,
    /// Translated lines that have no counterpart in this version.
    pub missing: Vec<String>,
}
struct Writer<'a> {
    file: &'a str,
    edits: &'a BTreeMap<String, String>,
    /// The source with the translation in it.
    done: &'a Value,
    b: &'a Value,
    texts: BTreeMap<String, String>,
    swaps: Vec<splice::Swap>,
    left: BTreeSet<&'a str>,
}
/// The first command after the lines of a message.
fn end(all: &[Value], head: usize) -> usize {
    let text = |c: &&Value| matches!(c["code"].as_u64(), Some(401 | 405));
    head + 1 + all[head + 1..].iter().take_while(text).count()
}
fn at(base: &str, n: usize, rest: &str) -> String {
    format!("{base}/{n}/parameters/{rest}")
}
impl<'a> Writer<'a> {
    fn text(&self, path: &str) -> Option<&'a str> {
        let id = format!("{}:{path}", self.file);
        self.edits.get(&id).map(String::as_str)
    }
    fn placed(&mut self, path: &str) {
        self.left.remove(format!("{}:{path}", self.file).as_str());
    }
    /// Use the text of a line of the source for a string of the other version.
    fn set(&mut self, from: &str, to: String) {
        let Some(text) = self.text(from) else {
            return;
        };
        if self.b.pointer(&to).is_some_and(Value::is_string) {
            self.texts.insert(to, text.into());
            self.placed(from);
        }
    }
    fn list(&mut self, base: &str, a: &Value) {
        let (Some(a), Some(b)) = (a.pointer(base), self.b.pointer(base)) else {
            return;
        };
        let (a, b) = (list(a), list(b));
        for found in matches(a, b).unwrap_or_default() {
            match found {
                Match::Talk(p, q) => self.talk(base, a, b, &p, &q),
                Match::Other(i, j) => self.other(base, a, b, i, j),
            }
        }
    }
    fn other(&mut self, base: &str, a: &[Value], b: &[Value], i: usize, j: usize) {
        let p = &a[i]["parameters"];
        match a[i]["code"].as_u64() {
            Some(102) => {
                for n in 0..list(&p[0]).len() {
                    let from = at(base, i, &format!("0/{n}"));
                    self.set(&from, at(base, j, &format!("0/{n}")));
                    let Some(text) = self.text(&from) else {
                        continue;
                    };
                    // The branch of this choice repeats its text.
                    let same = |c: &Value| c["indent"] == b[j]["indent"];
                    for (k, c) in b.iter().enumerate().skip(j + 1) {
                        match c["code"].as_u64() {
                            Some(404) if same(c) => break,
                            Some(402)
                                if same(c)
                                    && c["parameters"][0] == json!(n)
                                    && c["parameters"][1].is_string() =>
                            {
                                self.texts.insert(at(base, k, "1"), text.into());
                            }
                            _ => {}
                        }
                    }
                }
            }
            Some(320 | 324 | 325) => self.set(&at(base, i, "1"), at(base, j, "1")),
            Some(355) if b.get(j + 1).is_none_or(|c| c["code"] != 655) => {
                let from = at(base, i, "0");
                let line = b[j]["parameters"][0].as_str().unwrap_or_default();
                let text = self.text(&from).map(|s| script::literal(line, s));
                if let Some(Ok(line)) = text {
                    self.texts.insert(at(base, j, "0"), line);
                    self.placed(&from);
                }
            }
            Some(357) => {
                let other = &b[j]["parameters"][3];
                for key in p[3].as_object().into_iter().flat_map(|m| m.keys()) {
                    if plugins::label(key, &other[key]) {
                        let rest = format!("3/{key}");
                        self.set(&at(base, i, &rest), at(base, j, &rest));
                    }
                }
            }
            _ => {}
        }
    }
    fn talk(&mut self, base: &str, a: &[Value], b: &[Value], p: &[Message], q: &[Message]) {
        let groups = regroup(p, q);
        let lines: Vec<_> = p.iter().flat_map(|m| &m.lines).collect();
        let done = |l: &&(usize, usize)| self.text(&at(base, l.0, "0")).is_some();
        let whole = !lines.is_empty() && lines.iter().all(done);
        if p.len() != q.len() && whole {
            // The speaker as this version writes it, where no name is translated.
            let mut names = HashMap::new();
            for (p, q) in groups {
                for (n, m) in p.iter().enumerate() {
                    names.insert(m.head, q[n.min(q.len() - 1)].head);
                }
            }
            return self.swap(base, a, b, (p, q), |head| names.get(&head).copied());
        }
        for (p, q) in groups {
            let count = |m: &[Message]| m.iter().map(|m| m.lines.len()).sum::<usize>();
            let edited = |m: &Message| {
                let mut lines = m.lines.iter();
                lines.any(|l| self.text(&at(base, l.0, "0")).is_some())
            };
            if p.iter().any(edited) && (p.len() != q.len() || count(p) != count(q)) {
                let near = |head: usize| {
                    let n = p.iter().position(|m| m.head == head)?;
                    Some(q[n.min(q.len() - 1)].head)
                };
                self.swap(base, a, b, (p, q), near);
                continue;
            }
            for (n, m) in q.iter().enumerate() {
                let from = p[n.min(p.len() - 1)].head;
                self.set(&at(base, from, "4"), at(base, m.head, "4"));
            }
            for (m, o) in p.iter().zip(q) {
                for (from, to) in m.lines.iter().zip(&o.lines) {
                    self.set(&at(base, from.0, "0"), at(base, to.0, "0"));
                }
            }
        }
    }
    /// Take the messages of the translated source instead of those in `q`.
    fn swap(
        &mut self,
        base: &str,
        a: &[Value],
        b: &[Value],
        (p, q): (&[Message], &[Message]),
        near: impl Fn(usize) -> Option<usize>,
    ) {
        let done = list(self.done.pointer(base).unwrap_or(&Value::Null));
        let reach = |all: &[Value], m: &[Message]| {
            let to = end(all, m[m.len() - 1].head);
            // Nothing but messages may stand in between.
            let mut between = all[m[0].head..to].iter();
            let talk = |c: &Value| matches!(c["code"].as_u64(), Some(101 | 105 | 401 | 405));
            between.all(talk).then_some(to)
        };
        let (Some(stop), Some(to)) = (reach(a, p), reach(b, q)) else {
            return;
        };
        let mut with = done[p[0].head..stop].to_vec();
        for m in p {
            let path = at(base, m.head, "4");
            if self.text(&path).is_some() {
                self.placed(&path);
            } else if let Some(name) = near(m.head).map(|n| &b[n]["parameters"][4]) {
                let head = &mut with[m.head - p[0].head]["parameters"];
                if name.is_string() && head[4].is_string() {
                    head[4] = name.clone();
                }
            }
            for l in &m.lines {
                self.placed(&at(base, l.0, "0"));
            }
        }
        self.swaps.push(splice::Swap {
            list: base.into(),
            from: q[0].head,
            to,
            with,
        });
    }
}
/// Put `edits` for `file`, which are known by their place in the source, into
/// `other`, the same file of another language.
pub fn place(
    engine: &str,
    file: &str,
    source: &[u8],
    other: &[u8],
    edits: &BTreeMap<String, String>,
) -> Result<Placed> {
    let parse = |raw: &[u8]| -> Result<Value> {
        let raw = std::str::from_utf8(raw)?;
        Ok(serde_json::from_str(raw.trim_start_matches('\u{feff}'))?)
    };
    // This also checks each line against the source.
    let done = parse(&render(engine, file, source, edits)?)?;
    let (a, b) = (parse(source)?, parse(other)?);
    let mut w = Writer {
        file,
        edits,
        done: &done,
        b: &b,
        texts: BTreeMap::new(),
        swaps: vec![],
        left: edits.keys().map(String::as_str).collect(),
    };
    for id in edits.keys() {
        let path = id.split_once(':').ok_or("Sai mã câu")?.1;
        if path.contains("/list/") {
            continue;
        }
        // Rows of the database are the same thing only with the same number.
        let row = path.split('/').nth(1).filter(|_| a.is_array());
        let same = |n: &str| a.pointer(&format!("/{n}/id")) == b.pointer(&format!("/{n}/id"));
        if row.is_none_or(same) {
            w.set(path, path.into());
        }
    }
    for base in lists(&a, &b) {
        w.list(&base, &a);
    }
    let missing = w.left.iter().map(|s| s.to_string()).collect();
    let (texts, swaps) = (w.texts, w.swaps);
    let bytes = if texts.is_empty() && swaps.is_empty() {
        other.to_vec()
    } else {
        splice::rewrite(std::str::from_utf8(other)?, &texts, &swaps)?.into_bytes()
    };
    Ok(Placed { bytes, missing })
}
