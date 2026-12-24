//! A small part of Python: enough to read numbers, names and calls that place
//! a picture. Values are folded from literals. Nothing is looked up or run.
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    /// The flag marks a whole number: the engine counts those in pixels.
    Num(f64, bool),
    Text(String),
    Name(String),
    List(Vec<Expr>),
    Call(String, Vec<Expr>, Vec<(String, Expr)>),
    Op(&'static str, Vec<Expr>),
    Other,
}
use Expr::*;

pub struct Reader<'a> {
    text: &'a str,
    depth: usize,
}
const BINARY: [(&str, u8); 23] = [
    ("or", 1),
    ("and", 2),
    ("not in", 4),
    ("in", 4),
    ("is not", 4),
    ("is", 4),
    ("==", 4),
    ("!=", 4),
    ("<=", 4),
    (">=", 4),
    ("<<", 5),
    (">>", 5),
    ("<", 4),
    (">", 4),
    ("|", 5),
    ("^", 5),
    ("&", 5),
    ("**", 9),
    ("//", 7),
    ("+", 6),
    ("-", 6),
    ("*", 7),
    ("/", 7),
];
fn part(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

impl<'a> Reader<'a> {
    pub fn new(text: &'a str) -> Self {
        Reader {
            text: text.trim(),
            depth: 0,
        }
    }
    pub fn rest(&self) -> &'a str {
        self.text
    }
    pub fn end(&self) -> bool {
        self.text.is_empty()
    }
    fn skip(&mut self, n: usize) {
        self.text = self.text[n..].trim_start();
    }
    /// Take a sign or a whole word.
    pub fn eat(&mut self, token: &str) -> bool {
        let whole = !token.ends_with(part)
            || !self
                .text
                .get(token.len()..)
                .is_some_and(|r| r.starts_with(part));
        let found = whole && self.text.starts_with(token);
        if found {
            self.skip(token.len());
        }
        found
    }
    pub fn peek(&self) -> &'a str {
        let end = self.text.find(|c| !part(c)).unwrap_or(self.text.len());
        if self.text.starts_with(|c: char| c.is_ascii_digit()) {
            return "";
        }
        &self.text[..end]
    }
    pub fn word(&mut self) -> Option<&'a str> {
        let word = self.peek();
        self.skip(word.len());
        (!word.is_empty()).then_some(word)
    }
    /// One part of an image name. It may start with a digit.
    pub fn component(&mut self) -> Option<&'a str> {
        let end = self
            .text
            .find(|c| !part(c) && c != '-')
            .unwrap_or(self.text.len());
        let word = &self.text[..end];
        self.skip(end);
        (!word.is_empty()).then_some(word)
    }
    /// An expression up to a comma, a colon or the next bare value.
    pub fn simple(&mut self) -> Option<Expr> {
        self.level(1)
    }
    /// Expressions with commas between them.
    pub fn many(&mut self) -> Option<Vec<Expr>> {
        let mut out = vec![self.simple()?];
        while self.eat(",") {
            if self.end() || self.text.starts_with([':', ')']) {
                break;
            }
            out.push(self.simple()?);
        }
        Some(out)
    }
    fn level(&mut self, min: u8) -> Option<Expr> {
        self.depth += 1;
        let out = if self.depth > 60 {
            None
        } else {
            self.climb(min)
        };
        self.depth -= 1;
        out
    }
    fn climb(&mut self, min: u8) -> Option<Expr> {
        let mut left = if self.eat("not") {
            Op("not", vec![self.level(3)?])
        } else if self.eat("-") {
            Op("neg", vec![self.level(8)?])
        } else if self.eat("+") {
            self.level(8)?
        } else {
            self.atom()?
        };
        'next: loop {
            // "%" is left out of the table: after a string it formats text.
            if min <= 7 && self.eat("%") {
                self.level(8)?;
                left = Other;
                continue;
            }
            for (op, rank) in BINARY {
                let words: Vec<_> = op.split(' ').collect();
                if rank < min || self.text.starts_with("**") && op == "*" {
                    continue;
                }
                let before = self.text;
                if words.iter().all(|w| self.eat(w)) {
                    let right = self.level(rank + 1)?;
                    left = Op(op, vec![left, right]);
                    continue 'next;
                }
                self.text = before;
            }
            return Some(left);
        }
    }
    fn atom(&mut self) -> Option<Expr> {
        let mut found = if self.text.starts_with(['"', '\'']) {
            self.string(false)?
        } else if self.eat("(") {
            let items = self.items(")")?;
            match items {
                (mut one, false) if one.len() == 1 => one.remove(0),
                (many, _) => List(many),
            }
        } else if self.eat("[") {
            List(self.items("]")?.0)
        } else if self
            .text
            .starts_with(|c: char| c.is_ascii_digit() || c == '.')
        {
            self.number()?
        } else {
            let word = self.word()?;
            if matches!(word, "lambda" | "if" | "else" | "for" | "and" | "or" | "in") {
                return None;
            }
            if self.text.starts_with(['"', '\''])
                && matches!(word.to_lowercase().as_str(), "u" | "r" | "b" | "f")
            {
                let raw = !word.eq_ignore_ascii_case("u");
                self.string(raw)?
            } else {
                Name(word.into())
            }
        };
        loop {
            if self.text.starts_with('.') {
                self.skip(1);
                let field = self.word()?;
                found = match found {
                    Name(n) => Name(format!("{n}.{field}")),
                    _ => Other,
                };
            } else if self.eat("(") {
                let (args, named) = self.arguments()?;
                found = match found {
                    Name(n) => Call(n, args, named),
                    _ => Other,
                };
            } else if self.eat("[") {
                self.items("]")?;
                found = Other;
            } else {
                return Some(found);
            }
        }
    }
    /// Items up to the closing sign, and whether a comma was seen.
    fn items(&mut self, close: &str) -> Option<(Vec<Expr>, bool)> {
        let mut out = vec![];
        let mut comma = false;
        while !self.eat(close) {
            out.push(self.choice()?);
            if self.eat(",") {
                comma = true;
            } else if !self.text.starts_with(close) {
                return None;
            }
        }
        Some((out, comma))
    }
    /// "a if b else c"
    fn choice(&mut self) -> Option<Expr> {
        let first = self.simple()?;
        if !self.eat("if") {
            return Some(first);
        }
        let test = self.simple()?;
        if !self.eat("else") {
            return None;
        }
        Some(Op("if", vec![test, first, self.choice()?]))
    }
    #[allow(clippy::type_complexity)]
    fn arguments(&mut self) -> Option<(Vec<Expr>, Vec<(String, Expr)>)> {
        let (mut args, mut named) = (vec![], vec![]);
        while !self.eat(")") {
            let before = self.text;
            let word = self
                .word()
                .filter(|_| self.text.starts_with('=') && !self.text.starts_with("=="));
            if let Some(word) = word {
                self.skip(1);
                named.push((word.to_string(), self.choice()?));
            } else {
                self.text = before;
                args.push(self.choice()?);
            }
            if !self.eat(",") && !self.text.starts_with(')') {
                return None;
            }
        }
        Some((args, named))
    }
    fn number(&mut self) -> Option<Expr> {
        let end = self
            .text
            .find(|c: char| !c.is_ascii_digit() && c != '.' && c != '_')
            .unwrap_or(self.text.len());
        let digits = self.text[..end].replace('_', "");
        let value = digits.parse().ok()?;
        // "1a" is a name and "1e5" is not worth reading.
        if self.text[end..].starts_with(part) {
            return None;
        }
        self.skip(end);
        Some(Num(value, !digits.contains('.')))
    }
    fn string(&mut self, raw: bool) -> Option<Expr> {
        let mut out = String::new();
        while let Some(sign) = self.text.chars().next().filter(|c| matches!(c, '"' | '\'')) {
            let triple = sign.to_string().repeat(3);
            let close = if self.text.starts_with(&triple) {
                &triple[..]
            } else {
                &triple[..1]
            };
            let body = &self.text[close.len()..];
            let mut at = 0;
            while !body.get(at..)?.starts_with(close) {
                let c = body[at..].chars().next()?;
                at += c.len_utf8();
                if c == '\\' {
                    at += body[at..].chars().next()?.len_utf8();
                }
            }
            out.push_str(&super::python(&body[..at]));
            self.skip(2 * close.len() + at);
        }
        Some(if raw { Other } else { Text(out) })
    }
}
/// A whole expression. Values with commas between them make a list.
pub fn read(text: &str) -> Option<Expr> {
    let mut r = Reader::new(text);
    let mut all = vec![r.choice()?];
    while r.eat(",") && !r.end() {
        all.push(r.choice()?);
    }
    if !r.end() {
        return None;
    }
    Some(if all.len() == 1 {
        all.remove(0)
    } else {
        List(all)
    })
}

fn flag(v: bool) -> Expr {
    Name(if v { "True" } else { "False" }.into())
}
impl Expr {
    /// None when the value is not known.
    pub fn truth(&self) -> Option<bool> {
        match self {
            Num(v, _) => Some(*v != 0.0),
            Text(s) => Some(!s.is_empty()),
            List(l) => Some(!l.is_empty()),
            Name(n) => match n.as_str() {
                "True" => Some(true),
                "False" | "None" => Some(false),
                _ => None,
            },
            _ => None,
        }
    }
    fn known(&self) -> bool {
        self.truth().is_some()
    }
    pub fn text(&self) -> Option<&str> {
        match self {
            Text(s) => Some(s),
            _ => None,
        }
    }
    pub fn list(self) -> Vec<Expr> {
        match self {
            List(l) => l,
            one => vec![one],
        }
    }
    /// The same expression with known names and sums worked out.
    pub fn fold(
        &self,
        vars: &BTreeMap<String, Expr>,
        locals: &[(String, Expr)],
        depth: u8,
    ) -> Expr {
        let Some(depth) = depth.checked_sub(1) else {
            return Other;
        };
        let all = |l: &[Expr]| l.iter().map(|e| e.fold(vars, locals, depth)).collect();
        match self {
            Name(n) => {
                if let Some((_, v)) = locals.iter().find(|(k, _)| k == n) {
                    return v.clone();
                }
                match vars.get(n) {
                    Some(v) if v != self => v.fold(vars, &[], depth),
                    // Set by the player during a game, so not set at its start.
                    None if n.starts_with("persistent.") => Name("None".into()),
                    _ => self.clone(),
                }
            }
            List(l) => List(all(l)),
            Call(n, args, named) => {
                let named = named
                    .iter()
                    .map(|(k, v)| (k.clone(), v.fold(vars, locals, depth)));
                Call(n.clone(), all(args), named.collect())
            }
            Op(op, args) => solve(op, all(args)),
            _ => self.clone(),
        }
    }
}
fn solve(op: &str, args: Vec<Expr>) -> Expr {
    match (op, &args[..]) {
        ("neg", [Num(v, whole)]) => Num(-v, *whole),
        ("not", [v]) => v.truth().map_or(Other, |v| flag(!v)),
        ("and", [a, b]) => match (a.truth(), b.truth()) {
            (Some(false), _) => a.clone(),
            (_, Some(false)) => flag(false),
            (Some(true), _) => b.clone(),
            _ => Other,
        },
        ("or", [a, b]) => match (a.truth(), b.truth()) {
            (Some(true), _) => a.clone(),
            (_, Some(true)) => flag(true),
            (Some(false), _) => b.clone(),
            _ => Other,
        },
        ("if", [test, yes, no]) => match test.truth() {
            Some(true) => yes.clone(),
            Some(false) => no.clone(),
            None => Other,
        },
        ("==" | "is", [a, b]) if a.known() && b.known() => flag(same(a, b)),
        ("!=" | "is not", [a, b]) if a.known() && b.known() => flag(!same(a, b)),
        ("in", [a, List(l)]) if a.known() => flag(l.iter().any(|b| same(a, b))),
        ("not in", [a, List(l)]) if a.known() => flag(!l.iter().any(|b| same(a, b))),
        ("+", [Text(a), Text(b)]) => Text(format!("{a}{b}")),
        (_, [Num(a, x), Num(b, y)]) => {
            let whole = *x && *y;
            match op {
                "+" => Num(a + b, whole),
                "-" => Num(a - b, whole),
                "*" => Num(a * b, whole),
                "/" if *b != 0.0 => Num(a / b, false),
                "//" if *b != 0.0 => Num((a / b).floor(), whole),
                "<" => flag(a < b),
                ">" => flag(a > b),
                "<=" => flag(a <= b),
                ">=" => flag(a >= b),
                _ => Other,
            }
        }
        _ => Other,
    }
}
fn same(a: &Expr, b: &Expr) -> bool {
    match (a, b) {
        (Num(a, _), Num(b, _)) => a == b,
        _ => a == b,
    }
}

#[test]
fn values_are_folded_from_literals_only() {
    let vars = BTreeMap::from([
        ("z".into(), Num(0.8, false)),
        ("outfit".into(), Text("school".into())),
        ("loop".into(), Name("pool".into())),
        ("pool".into(), Name("loop".into())),
    ]);
    let value =
        |code: &str| read(code).map(|e| e.fold(&vars, &[("x".into(), Num(320.0, true))], 32));
    for (code, found) in [
        ("x + 2 * 5", Num(330.0, true)),
        ("z*1.0", Num(0.8, false)),
        ("-(x - 1) / 2", Num(-159.5, false)),
        ("2 - 1 - 1", Num(0.0, true)),
        ("outfit == 'school' and not persistent.hat", flag(true)),
        ("outfit in (\"gym\", \"beach\")", flag(false)),
        ("mood == 1 and x < 3", flag(false)),
        ("mood > 1", Other),
        ("1 if outfit else 2", Num(1.0, true)),
        ("(1,\n 2)", List(vec![Num(1.0, true), Num(2.0, true)])),
        ("left, .5", List(vec![Name("left".into()), Num(0.5, false)])),
        (r#""a\"b" 'c' + "d""#, Text("a\"bcd".into())),
        ("u'''x'y'''", Text("x'y".into())),
        (r#"f"{x}""#, Other),
        (r#""a%s" % x"#, Other),
        ("items[0].name", Other),
    ] {
        assert_eq!(value(code), Some(found), "{code}");
    }
    let call = Call(
        "im.Flip".into(),
        vec![Text("a.png".into())],
        vec![("horizontal".into(), flag(true))],
    );
    assert_eq!(value("im.Flip(\"a.png\", horizontal=1 == 1)"), Some(call));
    // Names that point at each other end.
    assert_eq!(value("loop"), Some(Other));
    for broken in [
        "",
        "(",
        "a b",
        "f(",
        "\"a",
        "1a",
        "lambda: 0",
        "[x for x in y]",
        "a.",
        "{1: 2}",
    ] {
        assert_eq!(read(broken), None, "{broken}");
    }
    assert_eq!(read(&"(".repeat(5000)), None);
    let mut r = Reader::new("z * 2 xalign 0.5 at left, right:");
    assert!(r.simple().is_some() && r.word() == Some("xalign") && r.simple().is_some());
    assert!(r.eat("at") && r.many().is_some_and(|l| l.len() == 2) && r.rest() == ":");
}
