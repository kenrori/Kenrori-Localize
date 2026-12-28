//! Pair the lines of two language versions of one MV/MZ data file. A translation
//! renames speakers, rewords choices and adds or drops lines, so the position of
//! a command says little. The commands around the text stay the same, and they
//! tell which message is which.
use crate::script;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};

/// A line of the other version. `loose` marks a message that is split up in
/// another way there, or that was paired by its length because the version has
/// more or fewer messages. Good to read beside the source, not to rely on. An
/// empty text means that the lines above hold it all.
pub(super) struct Line {
    pub text: String,
    pub loose: bool,
    /// Its place in the other version, unless it was put together from more.
    pub at: Option<String>,
}
#[derive(Clone)]
pub(super) struct Message {
    pub head: usize,
    face: (String, u64),
    /// Commands with text, and the length of that text.
    pub lines: Vec<(usize, usize)>,
}
/// Commands of both versions that do the same.
pub(super) enum Match {
    Talk(Vec<Message>, Vec<Message>),
    Other(usize, usize),
}
enum Unit {
    /// Messages with nothing between them.
    Talk(Vec<Message>),
    Other(usize),
}
/// Lines to compare in a run of commands. Above this the middle stays unpaired.
const CELLS: usize = 4_000_000;
/// Characters by which the length of a message may be off without meaning much.
const SHORT: f64 = 16.;

pub(super) fn list(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], Vec::as_slice)
}
fn units(commands: &[Value]) -> Vec<(String, Unit)> {
    let mut out: Vec<(String, Unit)> = vec![];
    let mut open = false;
    for (i, c) in commands.iter().enumerate() {
        let code = c["code"].as_u64().unwrap_or(0);
        let p = &c["parameters"];
        let spot = format!("{code}/{}", c["indent"]);
        match code {
            101 | 105 => {
                let message = Message {
                    head: i,
                    face: (
                        p[0].as_str().unwrap_or_default().into(),
                        p[1].as_u64().unwrap_or(0),
                    ),
                    lines: vec![],
                };
                match out.last_mut() {
                    Some((key, Unit::Talk(all))) if code == 101 && *key == spot => {
                        all.push(message)
                    }
                    _ => out.push((spot, Unit::Talk(vec![message]))),
                }
                open = true;
                continue;
            }
            401 | 405 => {
                let text = p[0].as_str().unwrap_or_default().trim();
                if let Some((_, Unit::Talk(all))) = out.last_mut().filter(|_| open) {
                    if let Some(message) = all.last_mut().filter(|_| !text.is_empty()) {
                        message.lines.push((i, text.chars().count()))
                    }
                }
                continue;
            }
            // More lines of a comment, a script or a plugin command.
            408 | 655 | 657 => continue,
            _ => {}
        }
        open = false;
        let detail = match code {
            108 | 355 => String::new(),
            356 => p[0]
                .as_str()
                .and_then(|s| s.split_whitespace().next())
                .unwrap_or_default()
                .into(),
            357 => format!("{}/{}", p[0], p[1]),
            102 => list(&p[0]).len().to_string(),
            // The branch, actor or picture. What follows may be translated.
            402 | 231 | 320 | 324 | 325 => p[0].to_string(),
            _ => p.to_string(),
        };
        out.push((format!("{spot}/{detail}"), Unit::Other(i)));
    }
    out
}
/// Positions of the longest common subsequence.
fn common(a: &[&str], b: &[&str]) -> Vec<(usize, usize)> {
    let head = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let (x, y) = (&a[head..], &b[head..]);
    let tail = x
        .iter()
        .rev()
        .zip(y.iter().rev())
        .take_while(|(x, y)| x == y)
        .count();
    let (x, y) = (&x[..x.len() - tail], &y[..y.len() - tail]);
    let mut out: Vec<_> = (0..head).map(|i| (i, i)).collect();
    let width = y.len() + 1;
    if !x.is_empty() && !y.is_empty() && x.len() * y.len() <= CELLS {
        let mut best = vec![0u32; (x.len() + 1) * width];
        for i in (0..x.len()).rev() {
            for j in (0..y.len()).rev() {
                best[i * width + j] = if x[i] == y[j] {
                    best[(i + 1) * width + j + 1] + 1
                } else {
                    best[(i + 1) * width + j].max(best[i * width + j + 1])
                };
            }
        }
        let (mut i, mut j) = (0, 0);
        while i < x.len() && j < y.len() {
            if x[i] == y[j] {
                out.push((head + i, head + j));
                i += 1;
                j += 1;
            } else if best[(i + 1) * width + j] >= best[i * width + j + 1] {
                i += 1
            } else {
                j += 1
            }
        }
    }
    out.extend((0..tail).rev().map(|i| (a.len() - 1 - i, b.len() - 1 - i)));
    out
}
/// Pair messages of a run that has more or fewer of them in the other version.
/// A message may become two, or two become one. Length and face decide.
pub(super) fn regroup<'a>(
    a: &'a [Message],
    b: &'a [Message],
) -> Vec<(&'a [Message], &'a [Message])> {
    if a.len() == b.len() {
        return a.chunks(1).zip(b.chunks(1)).collect();
    }
    if a.len() * b.len() > 40_000 {
        return vec![];
    }
    let size = |m: &[Message]| m.iter().flat_map(|m| &m.lines).map(|l| l.1).sum::<usize>() as f64;
    let ratio = size(b).max(1.) / size(a).max(1.);
    let cost = |x: &[Message], y: &[Message]| {
        let same = x.iter().chain(y).all(|m| m.face == x[0].face);
        let (x, y) = (size(x) * ratio, size(y));
        (x - y).abs() / (x.max(y) + SHORT) + if same { 0. } else { 2. }
    };
    let width = b.len() + 1;
    let mut best = vec![(f64::MAX, (0, 0)); (a.len() + 1) * width];
    best[0].0 = 0.;
    for i in 0..=a.len() {
        for j in 0..=b.len() {
            let here = best[i * width + j].0;
            for (n, m, extra) in [
                (1, 1, 0.),
                (1, 2, 0.3),
                (2, 1, 0.3),
                (1, 0, 0.6),
                (0, 1, 0.6),
            ] {
                if i + n > a.len() || j + m > b.len() {
                    continue;
                }
                let step = if n * m > 0 {
                    cost(&a[i..i + n], &b[j..j + m])
                } else {
                    0.
                };
                let to = &mut best[(i + n) * width + j + m];
                if here + step + extra < to.0 {
                    *to = (here + step + extra, (n, m));
                }
            }
        }
    }
    let (mut i, mut j) = (a.len(), b.len());
    let mut out = vec![];
    while i + j > 0 {
        let (n, m) = best[i * width + j].1;
        if n * m > 0 {
            out.push((&a[i - n..i], &b[j - m..j]));
        }
        i -= n;
        j -= m;
    }
    out.reverse();
    out
}
/// None if the two lists are not the same event.
pub(super) fn matches(a: &[Value], b: &[Value]) -> Option<Vec<Match>> {
    let (x, y) = (units(a), units(b));
    let left: Vec<_> = x.iter().map(|u| u.0.as_str()).collect();
    let right: Vec<_> = y.iter().map(|u| u.0.as_str()).collect();
    let pairs = common(&left, &right);
    // Two unrelated events also share a few commands.
    if pairs.len() * 2 < x.len().max(y.len()) {
        return None;
    }
    let both = |(i, j): (usize, usize)| match (&x[i].1, &y[j].1) {
        (Unit::Talk(p), Unit::Talk(q)) => Some(Match::Talk(p.clone(), q.clone())),
        (Unit::Other(i), Unit::Other(j)) => Some(Match::Other(*i, *j)),
        _ => None,
    };
    Some(pairs.into_iter().filter_map(both).collect())
}
/// Paths of the event lists of `a` that may have the same event in `b`.
pub(super) fn lists(a: &Value, b: &Value) -> Vec<String> {
    let alike = |path: &str| {
        let at = format!("{path}/id");
        a.pointer(&at) == b.pointer(&at)
    };
    let count = |path: String| list(a.pointer(&path).unwrap_or(&Value::Null)).len();
    let mut out = vec![];
    if a.is_object() {
        for i in (0..count("/events".into())).filter(|i| alike(&format!("/events/{i}"))) {
            for j in 0..count(format!("/events/{i}/pages")) {
                out.push(format!("/events/{i}/pages/{j}/list"));
            }
        }
    } else {
        for i in (0..list(a).len()).filter(|i| alike(&format!("/{i}"))) {
            out.push(format!("/{i}/list"));
            for j in 0..count(format!("/{i}/pages")) {
                out.push(format!("/{i}/pages/{j}/list"));
            }
        }
    }
    out
}
struct Pairs<'a> {
    file: String,
    other: HashMap<String, String>,
    out: HashMap<String, Line>,
    a: &'a Value,
    b: &'a Value,
}
impl Pairs<'_> {
    fn put(&mut self, from: String, to: &str) {
        self.place(from, to, false)
    }
    fn place(&mut self, from: String, to: &str, loose: bool) {
        if let Some(text) = self.other.get(&format!("{}:{to}", self.file)) {
            let line = Line {
                text: text.clone(),
                loose,
                at: Some(to.into()),
            };
            self.out.insert(format!("{}:{from}", self.file), line);
        }
    }
    fn commands(&mut self, base: &str) {
        let (Some(a), Some(b)) = (self.a.pointer(base), self.b.pointer(base)) else {
            return;
        };
        let (a, b) = (list(a), list(b));
        for found in matches(a, b).unwrap_or_default() {
            match found {
                Match::Talk(p, q) => {
                    let loose = p.len() != q.len();
                    for (p, q) in regroup(&p, &q) {
                        self.message(base, p, q, loose);
                    }
                }
                Match::Other(i, j) => {
                    let at = |n: usize, rest: &str| format!("{base}/{n}/parameters/{rest}");
                    let p = &a[i]["parameters"];
                    match a[i]["code"].as_u64() {
                        Some(102) => {
                            for n in 0..list(&p[0]).len() {
                                let rest = format!("0/{n}");
                                self.put(at(i, &rest), &at(j, &rest));
                            }
                        }
                        Some(320 | 324 | 325) => self.put(at(i, "1"), &at(j, "1")),
                        Some(355) => self.put(at(i, "0"), &at(j, "0")),
                        Some(357) => {
                            for key in p[3].as_object().into_iter().flat_map(|m| m.keys()) {
                                let rest = format!("3/{key}");
                                self.put(at(i, &rest), &at(j, &rest));
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    fn message(&mut self, base: &str, a: &[Message], b: &[Message], loose: bool) {
        let at = |n: usize, rest: &str| format!("{base}/{n}/parameters/{rest}");
        for (i, m) in a.iter().enumerate() {
            let n = &b[i.min(b.len() - 1)];
            self.place(at(m.head, "4"), &at(n.head, "4"), loose);
        }
        let lines = |m: &[Message]| {
            let all = m.iter().flat_map(|m| &m.lines);
            all.map(|l| at(l.0, "0")).collect::<Vec<_>>()
        };
        let (from, to) = (lines(a), lines(b));
        if from.len() == to.len() && a.len() == b.len() {
            for (from, to) in from.into_iter().zip(to) {
                self.place(from, &to, loose);
            }
            return;
        }
        let texts: Vec<_> = to
            .iter()
            .filter_map(|to| self.other.get(&format!("{}:{to}", self.file)).cloned())
            .collect();
        if texts.is_empty() {
            return;
        }
        let last = from.len().saturating_sub(1);
        for (n, from) in from.into_iter().enumerate() {
            let text = if n == last && texts.len() > n {
                texts[n..].join("\n")
            } else {
                texts.get(n).cloned().unwrap_or_default()
            };
            let line = Line {
                text,
                loose: true,
                at: None,
            };
            self.out.insert(format!("{}:{from}", self.file), line);
        }
    }
}
/// Lines of `b` by the key that the same line has in `a`.
pub(super) fn pair(name: &str, a: &Value, b: &Value) -> HashMap<String, Line> {
    let index = |v| -> BTreeMap<String, _> {
        let rows = script::reference(name, v).into_iter();
        rows.map(|e| (e.id.clone(), e)).collect()
    };
    let (mine, other) = (index(a), index(b));
    let mut all = Pairs {
        file: format!("data/{name}"),
        out: HashMap::new(),
        a,
        b,
        other: HashMap::new(),
    };
    for (id, e) in &mine {
        // Names, descriptions and terms keep their place in the file.
        let same = other.get(id).filter(|o| {
            !id.contains("/list/") && o.extra.get("object_id") == e.extra.get("object_id")
        });
        if let Some(o) = same {
            let line = Line {
                text: o.text.clone(),
                loose: false,
                at: id.split_once(':').map(|v| v.1.into()),
            };
            all.out.insert(id.clone(), line);
        }
    }
    all.other = other.into_iter().map(|(id, e)| (id, e.text)).collect();
    for base in lists(a, b) {
        all.commands(&base);
    }
    all.out
}
