//! Pictures made of several others: "layeredimage", Composite() and transforms.
//! Definitions become plain lists of files with a place and a rule for when they
//! show. What needs running code is left out or marked `rough`.
use super::expr::{read, Expr, Reader};
use super::*;
use serde::Serialize;
use serde_json::json;
use Expr::*;

/// A distance: a share of the space, and pixels.
type Length = [f64; 2];
fn blank<T: Default + PartialEq>(v: &T) -> bool {
    *v == T::default()
}
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Place {
    #[serde(skip_serializing_if = "blank")]
    pub x: Option<Length>,
    #[serde(skip_serializing_if = "blank")]
    pub y: Option<Length>,
    /// The point of the picture that lands on x and y.
    #[serde(skip_serializing_if = "blank")]
    pub ax: Option<Length>,
    #[serde(skip_serializing_if = "blank")]
    pub ay: Option<Length>,
    #[serde(skip_serializing_if = "blank")]
    pub ox: Option<f64>,
    #[serde(skip_serializing_if = "blank")]
    pub oy: Option<f64>,
    #[serde(skip_serializing_if = "blank")]
    pub zoom: Option<f64>,
    #[serde(skip_serializing_if = "blank")]
    pub zx: Option<f64>,
    #[serde(skip_serializing_if = "blank")]
    pub zy: Option<f64>,
    /// The size before zooming, and how a picture fits in it.
    #[serde(skip_serializing_if = "blank")]
    pub w: Option<Length>,
    #[serde(skip_serializing_if = "blank")]
    pub h: Option<Length>,
    #[serde(skip_serializing_if = "blank")]
    pub fit: String,
    /// Forget what earlier transforms did.
    #[serde(skip_serializing_if = "blank")]
    pub reset: bool,
    /// Part of it needs running code.
    #[serde(skip_serializing_if = "blank")]
    pub rough: bool,
}
/// When a layer shows: an attribute name, or ["and" | "or" | "not", …].
type When = Value;
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Layer {
    /// An image name or a file.
    #[serde(skip_serializing_if = "blank")]
    pub image: String,
    #[serde(skip_serializing_if = "blank")]
    pub attribute: String,
    #[serde(skip_serializing_if = "blank")]
    pub group: String,
    #[serde(skip_serializing_if = "blank")]
    pub default: bool,
    #[serde(skip_serializing_if = "blank")]
    pub when: Option<When>,
    #[serde(skip_serializing_if = "blank")]
    pub place: Place,
    /// Every image whose name starts with this, apart from the listed ones.
    #[serde(skip)]
    auto: Option<(String, Vec<String>)>,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Sprite {
    /// From back to front.
    pub layers: Vec<Layer>,
    #[serde(skip_serializing_if = "blank")]
    pub place: Place,
    /// The canvas of a Composite, in pixels.
    #[serde(skip_serializing_if = "blank")]
    pub size: Option<[f64; 2]>,
    /// Chosen by attributes, as "layeredimage" does.
    #[serde(skip_serializing_if = "blank")]
    pub dressed: bool,
}

/// One line of an animation block.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    Set(String, Expr),
    Use(Expr),
    Block(Vec<Step>),
    On(Vec<String>, Vec<Step>),
    Inside(Vec<Step>),
}
#[derive(Clone, Default)]
pub struct Motion {
    pub names: Vec<(String, Option<Expr>)>,
    pub steps: Vec<Step>,
}
#[derive(Clone, Copy, Default, PartialEq)]
pub enum Kind {
    #[default]
    Always,
    Attribute,
    Group,
    /// Its parts are branches, and one of them shows.
    If,
}
/// A statement inside "layeredimage", or the whole of it.
#[derive(Clone, Default)]
pub struct Part {
    pub kind: Kind,
    pub name: String,
    pub test: Option<Expr>,
    pub image: Option<Expr>,
    pub props: Vec<(String, Expr)>,
    pub when: Option<When>,
    pub at: Vec<Step>,
    pub parts: Vec<Part>,
}
#[derive(Clone)]
pub enum Look {
    Plain(Expr),
    Moving(Vec<Step>),
    Layered(Box<Part>),
}
/// What a script says about its pictures.
#[derive(Clone, Default)]
pub struct Facts {
    pub looks: Vec<(String, Look)>,
    pub motions: Vec<(String, Motion)>,
    pub vars: Vec<(String, Expr)>,
    /// Where a "show" statement puts its picture, by the key that `scenes` gives it.
    pub shows: Vec<(String, String, Vec<Step>)>,
}

const MOTION: &str = "pos xpos ypos anchor xanchor yanchor align xalign yalign offset xoffset yoffset xycenter xcenter ycenter around xaround yaround radius angle anchorangle anchorradius anchoraround xanchoraround yanchoraround alignaround rotate rotate_pad transform_anchor point_to orientation xrotate yrotate zrotate matrixanchor poi perspective zpos zzoom matrixtransform matrixcolor blur alpha additive zoom xzoom yzoom nearest mipmap crop crop_relative corner1 corner2 xysize size xsize ysize fit maxsize subpixel delay events fps xpan ypan xtile ytile debug blend show_cancels_hide mesh mesh_pad shader xmargin";
const LAYER: &str = "if_all if_any if_not at variant prefix image_format format_function attribute_function offer_screen area xmaximum ymaximum xminimum yminimum xfill yfill xfit yfit minimum maximum spacing first_spacing box_reverse box_align box_layout box_wrap box_justify box_wrap_spacing order_reverse";
fn one(list: &str, word: &str) -> bool {
    list.split(' ').any(|w| w == word)
}
fn moves(word: &str) -> bool {
    one(MOTION, word) || word.starts_with("u_") || word.starts_with("gl_")
}

/// A line of a script with its continuation lines, without comments.
pub struct Row {
    pub line: usize,
    indent: usize,
    pub text: String,
}
pub fn rows(raw: &str) -> Vec<Row> {
    let mut out: Vec<Row> = vec![];
    let mut open = 0i32;
    let mut quote = None::<&str>;
    for (n, line) in raw.trim_start_matches('\u{feff}').lines().enumerate() {
        let inside = open > 0 || quote.is_some_and(|q| q.len() == 3);
        if !inside {
            open = 0;
            quote = None;
        }
        let mut end = line.len();
        let mut at = 0;
        while let Some(c) = line[at..].chars().next() {
            let rest = &line[at..];
            let mut step = c.len_utf8();
            if let Some(q) = quote {
                if c == '\\' {
                    step += rest[step..].chars().next().map_or(0, char::len_utf8);
                } else if rest.starts_with(q) {
                    step = q.len();
                    quote = None;
                }
            } else {
                match c {
                    '#' => {
                        end = at;
                        break;
                    }
                    '"' | '\'' => {
                        let signs = ["\"\"\"", "'''", "\"", "'"];
                        quote = signs.into_iter().find(|q| rest.starts_with(*q));
                        step = quote.map_or(1, str::len);
                    }
                    '(' | '[' | '{' => open += 1,
                    ')' | ']' | '}' => open -= 1,
                    _ => {}
                }
            }
            at += step;
        }
        let text = line[..end].trim();
        if inside {
            // A sign that never closes must not swallow the rest of the file.
            if let Some(row) = out.last_mut().filter(|r| n - r.line < 400) {
                row.text.push('\n');
                row.text.push_str(text);
                continue;
            }
            open = 0;
            quote = None;
        }
        if !text.is_empty() {
            out.push(Row {
                line: n + 1,
                indent: line.len() - line.trim_start().len(),
                text: text.into(),
            });
        }
    }
    out
}
/// The lines under the first one, and the rest.
fn split(rows: &[Row]) -> (&[Row], &[Row]) {
    let Some(first) = rows.first() else {
        return (rows, rows);
    };
    let inner = rows[1..]
        .iter()
        .take_while(|r| r.indent > first.indent)
        .count();
    rows[1..].split_at(inner)
}

pub fn steps(mut rows: &[Row], depth: usize) -> Vec<Step> {
    let mut out = vec![];
    while let Some(row) = rows.first().filter(|_| depth < 40) {
        let (inner, rest) = split(rows);
        rows = rest;
        let mut r = Reader::new(&row.text);
        let block = || steps(inner, depth + 1);
        match r.peek() {
            "repeat" | "time" | "function" | "event" | "pass" | "animation" | "pause" => {}
            "block" | "parallel" => out.push(Step::Block(block())),
            "choice" => {
                // One of them runs, so the first stands for all.
                let again = matches!(out.last(), Some(Step::On(names, _)) if names.is_empty());
                if !again {
                    out.push(Step::On(vec![], block()));
                }
            }
            "contains" => {
                r.word();
                let inside = match r.simple() {
                    Some(e) => vec![Step::Use(e)],
                    None => block(),
                };
                out.push(Step::Inside(inside));
            }
            "on" => {
                r.word();
                let names = r.rest().trim_end_matches(':').split(',');
                let names = names.map(|n| n.trim().to_string()).collect();
                out.push(Step::On(names, block()));
            }
            word => {
                if one("linear ease easein easeout instant", word) || word.starts_with("ease") {
                    r.word();
                    r.simple();
                } else if word == "warp" {
                    r.word();
                    r.simple();
                    r.simple();
                }
                line(&mut r, &mut out);
                if r.eat(":") {
                    out.push(Step::Block(block()));
                }
            }
        }
    }
    out
}
fn line(r: &mut Reader, out: &mut Vec<Step>) {
    while !r.end() {
        let word = r.peek();
        if one("pass clockwise counterclockwise", word) {
            r.word();
        } else if one("circles knot with", word) {
            r.word();
            if r.simple().is_none() {
                return;
            }
        } else if moves(word) {
            r.word();
            let Some(value) = r.simple() else { return };
            out.push(Step::Set(word.into(), value));
        } else {
            let Some(value) = r.simple() else { return };
            out.push(Step::Use(value));
        }
    }
}

fn when(r: &mut Reader, depth: usize) -> Option<When> {
    fn chain(r: &mut Reader, depth: usize, word: &str) -> Option<When> {
        let mut parts = vec![];
        loop {
            parts.push(if word == "or" {
                chain(r, depth, "and")?
            } else if r.eat("not") {
                json!(["not", chain(r, depth + 1, "not")?])
            } else if r.eat("(") {
                let inner = when(r, depth + 1)?;
                r.eat(")").then_some(inner)?
            } else {
                json!(r.component()?)
            });
            if word == "not" || !r.eat(word) {
                break;
            }
        }
        Some(join(word, parts))
    }
    (depth < 40).then(|| chain(r, depth, "or"))?
}
fn join(word: &str, mut parts: Vec<When>) -> When {
    if parts.len() == 1 {
        return parts.remove(0);
    }
    parts.insert(0, json!(word));
    Value::Array(parts)
}
fn both(a: Option<When>, b: Option<When>) -> Option<When> {
    match (a, b) {
        (Some(a), Some(b)) => Some(join("and", vec![a, b])),
        (a, b) => a.or(b),
    }
}

/// The body of "layeredimage", or of a group in it.
fn parts(mut rows: &[Row], into: &mut Part, depth: usize) {
    while let Some(row) = rows.first().filter(|_| depth < 40) {
        let (inner, rest) = split(rows);
        rows = rest;
        let mut r = Reader::new(&row.text);
        let mut part = Part::default();
        match r.peek() {
            "attribute" => {
                r.word();
                part.kind = Kind::Attribute;
                part.name = r.component().unwrap_or("").into();
            }
            "group" => {
                r.word();
                part.kind = Kind::Group;
                if r.eat("multiple") {
                    part.props.push(("multiple".into(), Name("True".into())));
                } else {
                    part.name = r.component().unwrap_or("").into();
                }
            }
            "always" => {
                r.word();
            }
            word @ ("if" | "elif" | "else") => {
                r.word();
                let test = if word == "else" {
                    Some(Name("True".into()))
                } else {
                    // A condition that cannot be read is one that is not known.
                    Some(r.simple().unwrap_or(Other))
                };
                part.test = test;
                parts(inner, &mut part, depth + 1);
                match into
                    .parts
                    .last_mut()
                    .filter(|p| p.kind == Kind::If && word != "if")
                {
                    Some(chain) => chain.parts.push(part),
                    None => into.parts.push(Part {
                        kind: Kind::If,
                        parts: vec![part],
                        ..Part::default()
                    }),
                }
                continue;
            }
            _ => {
                properties(&mut r, into, inner);
                continue;
            }
        }
        properties(&mut r, &mut part, inner);
        if r.eat(":") {
            parts(inner, &mut part, depth + 1);
        }
        into.parts.push(part);
    }
}
fn properties(r: &mut Reader, part: &mut Part, inner: &[Row]) {
    while !r.end() && !r.rest().starts_with(':') {
        let word = r.peek();
        if one("auto default multiple", word) {
            r.word();
            part.props.push((word.into(), Name("True".into())));
        } else if word == "when" {
            r.word();
            part.when = when(r, 0);
        } else if word == "null" {
            r.word();
            part.image = Some(Call("Null".into(), vec![], vec![]));
        } else if word == "image" {
            // A picture drawn by an animation. Its first picture stands for it.
            r.word();
            if r.eat(":") {
                part.image = first(&steps(inner, 0)).cloned();
            }
            return;
        } else if word == "at" {
            r.word();
            if r.eat("transform") {
                part.at = steps(inner, 0);
                r.eat(":");
                return;
            }
            let Some(list) = r.many() else { return };
            part.props.push(("at".into(), List(list)));
        } else if moves(word) || one(LAYER, word) {
            r.word();
            let value = match word {
                "variant" | "prefix" if !r.rest().starts_with(['"', '\'']) => {
                    r.component().map(|w| Text(w.into()))
                }
                _ => r.simple(),
            };
            let Some(value) = value else { return };
            part.props.push((word.into(), value));
        } else {
            let Some(value) = r.simple() else { return };
            part.image = Some(value);
        }
    }
}
/// The first picture of an animation.
fn first(steps: &[Step]) -> Option<&Expr> {
    steps.iter().find_map(|s| match s {
        Step::Use(e @ (Text(_) | Call(..))) => Some(e),
        Step::Block(b) | Step::Inside(b) | Step::On(_, b) => first(b),
        _ => None,
    })
}

/// Values set by the code of an "init python" block.
pub fn assigned(code: &str, facts: &mut Facts) {
    static SET: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?s)^([A-Za-z_][\w.]*)\s*=\s*([^=].*)$").unwrap());
    let rows = rows(code);
    let level = rows.first().map_or(0, |r| r.indent);
    for row in rows.iter().filter(|r| r.indent == level) {
        if let Some(m) = SET.captures(&row.text) {
            if let Some(value) = read(&m[2]) {
                facts.vars.push((m[1].into(), value));
            }
        }
    }
}
/// Statements of a source file.
pub fn facts(file: &str, raw: &str) -> Facts {
    static NAMED: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"(?s)^(image|layeredimage|transform|define|default)\s+(?:-?\d+\s+)?(\w[^=:#"'(]*?)\s*(?:\((.*)\))?\s*(?:=\s*(.+)|:)$"#).unwrap()
    });
    static PYTHON: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(init\b.*\s)?python\b.*:$").unwrap());
    static INIT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^init(\s+-?\d+)?\s*:$").unwrap());
    let mut out = Facts::default();
    let all = rows(raw);
    let mut rows = &all[..];
    let mut init = None::<usize>;
    while let Some(row) = rows.first() {
        let (inner, rest) = split(rows);
        let text = row.text.as_str();
        rows = &rows[1..];
        init = init.filter(|i| row.indent > *i);
        if INIT.is_match(text) {
            init = Some(row.indent);
            continue;
        }
        if let Some(code) = text.strip_prefix('$').filter(|_| init.is_some()) {
            assigned(code.trim(), &mut out);
            continue;
        }
        if text.starts_with("show ") || text.starts_with("scene ") {
            let Some(shown) = crate::scenes::direction(file, row.line, text) else {
                continue;
            };
            if shown.block {
                rows = rest;
            }
            if let Some(key) = shown.at {
                let motion = if shown.block { steps(inner, 0) } else { vec![] };
                out.shows.push((key, shown.list, motion));
            }
            continue;
        }
        if let Some(m) = PYTHON.captures(text) {
            rows = rest;
            // Python at the time of a line runs later than the start of the game.
            if m.get(1).is_some() || init.is_some() || row.indent == 0 {
                let code: Vec<_> = inner
                    .iter()
                    .map(|r| format!("{}{}", " ".repeat(r.indent), r.text))
                    .collect();
                assigned(&code.join("\n"), &mut out);
            }
            continue;
        }
        let Some(m) = NAMED.captures(text) else {
            continue;
        };
        let name = m[2].to_string();
        let value = m.get(4).map(|c| read(c.as_str()));
        match (&m[1], value) {
            ("image", Some(Some(value))) => out.looks.push((name, Look::Plain(value))),
            ("image", None) => out.looks.push((name, Look::Moving(steps(inner, 0)))),
            ("layeredimage", None) => {
                let mut part = Part::default();
                parts(inner, &mut part, 0);
                out.looks.push((name, Look::Layered(part.into())));
            }
            ("transform", None) => {
                let mut names = vec![];
                if let Some(Call(_, args, named)) =
                    m.get(3).and_then(|p| read(&format!("f({})", p.as_str())))
                {
                    for arg in args {
                        if let Name(n) = arg {
                            names.push((n, None));
                        }
                    }
                    names.extend(named.into_iter().map(|(k, v)| (k, Some(v))));
                }
                let steps = steps(inner, 0);
                out.motions.push((name, Motion { names, steps }));
            }
            ("define" | "default", Some(Some(value))) => out.vars.push((name, value)),
            _ => continue,
        }
        rows = rest;
    }
    out
}

/// The same facts from a compiled script.
pub struct Shelf<'a>(pub &'a Data);
impl Shelf<'_> {
    fn code(&self, r: Ref) -> Option<Expr> {
        read(self.0.text(r)?)
    }
    fn list(&self, node: Ref, key: &str) -> &[Ref] {
        self.0.attr(node, key).map_or(&[], |r| self.0.items(r))
    }
    fn string(&self, node: Ref, key: &str) -> Option<&str> {
        self.0.text(self.0.attr(node, key)?)
    }
    pub fn steps(&self, node: Ref, depth: usize) -> Vec<Step> {
        let mut out = vec![];
        if depth > 40 {
            return out;
        }
        let tree = self.0;
        for &s in self.list(node, "statements") {
            match tree.class(s) {
                "RawBlock" => out.push(Step::Block(self.steps(s, depth + 1))),
                "RawMultipurpose" => {
                    for e in self.list(s, "expressions") {
                        let value = tree.items(*e).first().and_then(|e| self.code(*e));
                        out.extend(value.map(Step::Use));
                    }
                    for p in self.list(s, "properties") {
                        if let [name, value, ..] = tree.items(*p) {
                            if let (Some(name), Some(value)) = (tree.text(*name), self.code(*value))
                            {
                                out.push(Step::Set(name.into(), value));
                            }
                        }
                    }
                    for p in self.list(s, "splines") {
                        if let [name, values, ..] = tree.items(*p) {
                            let last = tree.items(*values).last();
                            if let (Some(name), Some(value)) =
                                (tree.text(*name), last.and_then(|v| self.code(*v)))
                            {
                                out.push(Step::Set(name.into(), value));
                            }
                        }
                    }
                }
                "RawParallel" => {
                    for b in self.list(s, "blocks") {
                        out.push(Step::Block(self.steps(*b, depth + 1)));
                    }
                }
                "RawChoice" => {
                    if let Some(c) = self.list(s, "choices").first() {
                        if let Some(b) = tree.items(*c).get(1) {
                            out.push(Step::On(vec![], self.steps(*b, depth + 1)));
                        }
                    }
                }
                "RawOn" => {
                    let handlers = tree.attr(s, "handlers");
                    for (name, block) in handlers.into_iter().flat_map(|h| tree.pairs(h)) {
                        let name = tree.text(name).unwrap_or("").to_string();
                        out.push(Step::On(vec![name], self.steps(block, depth + 1)));
                    }
                }
                "RawChild" => {
                    if let Some(b) = self.list(s, "children").first() {
                        out.push(Step::Inside(self.steps(*b, depth + 1)));
                    }
                }
                "RawContainsExpr" => {
                    let value = tree.attr(s, "expression").and_then(|e| self.code(e));
                    out.push(Step::Inside(value.map(Step::Use).into_iter().collect()));
                }
                _ => {}
            }
        }
        out
    }
    /// Parameters with their default values.
    pub fn names(&self, node: Ref) -> Vec<(String, Option<Expr>)> {
        let tree = self.0;
        let mut out = vec![];
        let Some(list) = tree
            .attr(node, "parameters")
            .and_then(|p| tree.attr(p, "parameters"))
        else {
            return out;
        };
        for pair in tree.items(list) {
            if let [name, value, ..] = tree.items(*pair) {
                let name = tree.text(*name).unwrap_or("").to_string();
                out.push((name, self.code(*value)));
            }
        }
        for (name, parameter) in tree.pairs(list) {
            let value = tree.attr(parameter, "default").and_then(|v| self.code(v));
            out.push((tree.text(name).unwrap_or("").into(), value));
        }
        out
    }
    fn when(&self, node: Ref, depth: usize) -> Option<When> {
        let side = |key| self.when(self.0.attr(node, key)?, depth.checked_sub(1)?);
        Some(match self.0.class(node) {
            "WhenAttribute" => json!(self.string(node, "attribute")?),
            "WhenNot" => json!(["not", side("when")?]),
            "WhenAnd" => json!(["and", side("left")?, side("right")?]),
            "WhenOr" => json!(["or", side("left")?, side("right")?]),
            _ => return None,
        })
    }
    /// A picture is an expression or an animation.
    fn image(&self, node: Ref) -> Option<Expr> {
        let image = self.0.attr(node, "image")?;
        self.code(image)
            .or_else(|| first(&self.steps(image, 0)).cloned())
    }
    /// An object made by the parser of "layeredimage".
    pub fn part(&self, node: Ref, depth: usize) -> Part {
        let tree = self.0;
        let mut part = Part::default();
        let mut list = "children";
        match tree.class(node) {
            "RawAttribute" => part.kind = Kind::Attribute,
            "RawAttributeGroup" => part.kind = Kind::Group,
            "RawConditionGroup" => {
                part.kind = Kind::If;
                list = "conditions";
            }
            "RawCondition" => {
                let test = tree.attr(node, "condition").and_then(|c| tree.text(c));
                // "else" has no condition.
                part.test = Some(test.map_or(Name("True".into()), |t| read(t).unwrap_or(Other)));
            }
            _ => {}
        }
        for key in ["name", "group", "group_name"] {
            if let Some(name) = self.string(node, key) {
                part.name = name.into();
            }
        }
        part.image = self.image(node);
        for key in ["properties", "expr_properties", "final_properties"] {
            let Some(props) = tree.attr(node, key) else {
                continue;
            };
            for (name, value) in tree.pairs(props) {
                let name = tree.text(name).unwrap_or("");
                if name == "when" {
                    part.when = self.when(value, 40);
                } else if tree.class(value) == "RawBlock" {
                    part.at = self.steps(value, 0);
                } else if tree.truth(value) {
                    part.props.push((name.into(), Name("True".into())));
                } else if key == "final_properties" {
                    let value = tree.text(value).unwrap_or("");
                    part.props.push((name.into(), Text(value.into())));
                } else if let Some(mut value) = self.code(value) {
                    if name == "at" {
                        value = List(value.list());
                    }
                    part.props.push((name.into(), value));
                }
            }
        }
        if depth < 40 {
            for child in self.list(node, list) {
                part.parts.push(self.part(*child, depth + 1));
            }
            if let Some(inner) = tree.attr(node, "nested").filter(|n| !tree.is_none(*n)) {
                part.parts.push(self.part(inner, depth + 1));
            }
        }
        part
    }
}

fn length(v: &Expr) -> Option<Length> {
    match v {
        Num(v, true) => Some([0.0, *v]),
        Num(v, false) => Some([*v, 0.0]),
        Call(n, args, _) => match (n.rsplit('.').next()?, &args[..]) {
            ("absolute", [Num(v, _)]) => Some([0.0, *v]),
            ("position", [Num(px, _), Num(share, _)]) => Some([*share, *px]),
            _ => None,
        },
        _ => None,
    }
}
fn number(v: &Expr) -> Option<f64> {
    match v {
        Num(v, _) => Some(*v),
        _ => None,
    }
}
impl Place {
    fn set(&mut self, name: &str, value: &Expr) {
        let none = matches!(value, Name(n) if n == "None");
        let pair = || match value {
            List(l) if l.len() == 2 => Some((&l[0], &l[1])),
            _ => None,
        };
        let half = Some([0.5, 0.0]);
        let mut known = true;
        // A value that cannot be read leaves the old one and marks the place.
        macro_rules! put {
            ($field:expr, $value:expr) => {
                match $value {
                    Some(v) => $field = Some(v),
                    None => known = none,
                }
            };
        }
        match name {
            "xpos" => put!(self.x, length(value)),
            "ypos" => put!(self.y, length(value)),
            "xanchor" => put!(self.ax, length(value)),
            "yanchor" => put!(self.ay, length(value)),
            "pos" | "anchor" | "align" | "xycenter" => {
                let Some((a, b)) = pair() else {
                    self.rough |= !none;
                    return;
                };
                let names = match name {
                    "pos" => ["xpos", "ypos"],
                    "anchor" => ["xanchor", "yanchor"],
                    "align" => ["xalign", "yalign"],
                    _ => ["xcenter", "ycenter"],
                };
                self.set(names[0], a);
                self.set(names[1], b);
            }
            "xalign" => {
                put!(self.x, length(value));
                put!(self.ax, length(value));
            }
            "yalign" => {
                put!(self.y, length(value));
                put!(self.ay, length(value));
            }
            "xcenter" => {
                put!(self.x, length(value));
                self.ax = half;
            }
            "ycenter" => {
                put!(self.y, length(value));
                self.ay = half;
            }
            "xoffset" => put!(self.ox, number(value)),
            "yoffset" => put!(self.oy, number(value)),
            "offset" => {
                put!(self.ox, pair().and_then(|p| number(p.0)));
                put!(self.oy, pair().and_then(|p| number(p.1)));
            }
            "zoom" => put!(self.zoom, number(value)),
            "xzoom" => put!(self.zx, number(value)),
            "yzoom" => put!(self.zy, number(value)),
            "xsize" => put!(self.w, length(value)),
            "ysize" => put!(self.h, length(value)),
            "size" | "xysize" => {
                put!(self.w, pair().and_then(|p| length(p.0)));
                put!(self.h, pair().and_then(|p| length(p.1)));
            }
            "fit" => match value.text() {
                Some(how) => self.fit = how.into(),
                None => known = none,
            },
            "crop" | "corner1" | "corner2" | "maxsize" | "around" | "angle" | "radius"
            | "perspective" | "zpos" => known = none,
            _ => {}
        }
        self.rough |= !known;
    }
    /// This picture inside a transform.
    fn within(&self, outer: &Place) -> Place {
        let add = |a: Option<f64>, b: Option<f64>| match (a, b) {
            (Some(a), Some(b)) => Some(a + b),
            (a, b) => a.or(b),
        };
        let times = |a: Option<f64>, b: Option<f64>| match (a, b) {
            (Some(a), Some(b)) => Some(a * b),
            (a, b) => a.or(b),
        };
        // A picture stretched to a size loses the one it had.
        let own = if outer.w.is_some() && outer.h.is_some() && outer.fit.is_empty() {
            &Place::default()
        } else {
            self
        };
        Place {
            x: outer.x.or(self.x),
            y: outer.y.or(self.y),
            ax: outer.ax.or(self.ax),
            ay: outer.ay.or(self.ay),
            ox: add(self.ox, outer.ox),
            oy: add(self.oy, outer.oy),
            zoom: times(own.zoom, outer.zoom),
            zx: times(own.zx, outer.zx),
            zy: times(own.zy, outer.zy),
            w: outer.w.or(self.w),
            h: outer.h.or(self.h),
            fit: [&outer.fit, &self.fit][usize::from(outer.fit.is_empty())].clone(),
            reset: false,
            rough: self.rough || outer.rough,
        }
    }
}

/// Everything the scripts of a game say, ready to look things up.
#[derive(Default)]
pub struct Book {
    vars: BTreeMap<String, Expr>,
    motions: BTreeMap<String, Motion>,
    looks: BTreeMap<String, Look>,
    shows: BTreeMap<String, (String, Vec<Step>)>,
}
impl Book {
    pub fn new() -> Self {
        let mut book = Book::default();
        // From the engine's own definitions.
        for (name, x, y) in [
            ("left", 0.0, 1.0),
            ("right", 1.0, 1.0),
            ("center", 0.5, 1.0),
            ("truecenter", 0.5, 0.5),
            ("topleft", 0.0, 0.0),
            ("topright", 1.0, 0.0),
            ("top", 0.5, 0.0),
        ] {
            let steps = vec![
                Step::Set("xalign".into(), Num(x, false)),
                Step::Set("yalign".into(), Num(y, false)),
            ];
            let names = vec![];
            book.motions.insert(name.into(), Motion { names, steps });
        }
        for (name, x, anchor) in [("offscreenleft", 0.0, 1.0), ("offscreenright", 1.0, 0.0)] {
            let steps = vec![
                Step::Set("xpos".into(), Num(x, false)),
                Step::Set("xanchor".into(), Num(anchor, false)),
                Step::Set("yalign".into(), Num(1.0, false)),
            ];
            let names = vec![];
            book.motions.insert(name.into(), Motion { names, steps });
        }
        book
    }
    pub fn add(&mut self, facts: Facts) {
        for (name, look) in facts.looks {
            self.looks.insert(stage::key(&name), look);
        }
        self.motions.extend(facts.motions);
        for (key, list, steps) in facts.shows {
            self.shows.insert(key, (list, steps));
        }
        self.vars.extend(facts.vars);
    }
    /// The tag of the picture behind each speaker: Character("Eve", image="eve").
    pub fn actors(&self) -> BTreeMap<String, String> {
        let tags = self.vars.iter().filter_map(|(name, value)| {
            let Call(_, _, named) = value else {
                return None;
            };
            let (_, tag) = named.iter().find(|(k, _)| k == "image")?;
            let tag = tag.text()?.split(' ').next()?;
            Some((name.clone(), tag.to_string()))
        });
        tags.filter(|(_, tag)| !tag.is_empty()).collect()
    }
    /// Screen size from "config.screen_width" and "config.screen_height".
    pub fn screen(&self) -> Option<(u32, u32)> {
        let side = |key: &str| {
            let value = self.vars.get(key)?.fold(&self.vars, &[], 32);
            number(&value)
                .filter(|n| (100.0..=8192.0).contains(n))
                .map(|n| n as u32)
        };
        Some((side("config.screen_width")?, side("config.screen_height")?))
    }
    fn fold(&self, e: &Expr) -> Expr {
        e.fold(&self.vars, &[], 32)
    }
    fn motion(&self, steps: &[Step], locals: &[(String, Expr)], place: &mut Place, depth: usize) {
        // On a first show the engine runs one of these blocks.
        let entry = ["show", "start", "appear", "default", "replace"]
            .into_iter()
            .find(|n| {
                steps
                    .iter()
                    .any(|s| matches!(s, Step::On(names, _) if names.iter().any(|k| k == n)))
            });
        for step in steps {
            match step {
                Step::Set(name, value) => {
                    place.set(name, &value.fold(&self.vars, locals, 32));
                }
                Step::Use(e) => {
                    let e = e.fold(&self.vars, locals, 32);
                    if !matches!(e, Text(_)) && self.moving(&e).is_some() {
                        self.at(&e, place, depth + 1);
                    }
                }
                Step::Block(b) if depth < 40 => self.motion(b, locals, place, depth + 1),
                Step::On(names, b)
                    if depth < 40
                        && (names.is_empty()
                            || entry.is_some_and(|n| names.iter().any(|k| k == n))) =>
                {
                    self.motion(b, locals, place, depth + 1)
                }
                _ => {}
            }
        }
    }
    fn moving(&self, e: &Expr) -> Option<&Motion> {
        match e {
            Name(n) | Call(n, ..) => self.motions.get(n),
            _ => None,
        }
    }
    /// Apply a transform, or a list of them.
    fn at(&self, e: &Expr, place: &mut Place, depth: usize) {
        if depth > 40 {
            place.rough = true;
            return;
        }
        if let Some(motion) = self.moving(e) {
            let (args, named) = match e {
                Call(_, args, named) => (&args[..], &named[..]),
                _ => (&[][..], &[][..]),
            };
            let mut locals = vec![];
            for (i, (name, value)) in motion.names.iter().enumerate() {
                let given = named.iter().find(|(k, _)| k == name).map(|(_, v)| v);
                if let Some(v) = args.get(i).or(given) {
                    locals.push((name.clone(), v.clone()));
                } else if let Some(v) = value {
                    locals.push((name.clone(), self.fold(v)));
                }
            }
            self.motion(&motion.steps, &locals, place, depth + 1);
            return;
        }
        match e {
            List(l) => {
                for e in l {
                    self.at(e, place, depth + 1);
                }
            }
            Call(n, _, named) if one("Transform Position Motion", n) => {
                for (name, value) in named {
                    place.set(name, value);
                }
            }
            Name(n) if n == "reset" => {
                *place = Place {
                    reset: true,
                    ..Place::default()
                }
            }
            Name(n) if n == "None" => {}
            _ => place.rough = true,
        }
    }
    /// Where each "show" statement puts its picture: one place for every
    /// transform, from the outer one to the one around the picture.
    pub fn places(&self) -> BTreeMap<String, Vec<Place>> {
        let mut out = BTreeMap::new();
        for (key, (list, steps)) in &self.shows {
            let mut places = vec![];
            let list = match read(list).map_or(Other, |e| self.fold(&e)) {
                _ if list.is_empty() => vec![],
                List(l) => l,
                e => vec![e],
            };
            for e in &list {
                let mut place = Place::default();
                self.at(e, &mut place, 0);
                places.insert(0, place);
            }
            if !steps.is_empty() {
                let mut place = Place::default();
                self.motion(steps, &[], &mut place, 0);
                places.insert(0, place);
            }
            out.insert(key.clone(), places);
        }
        out
    }
    pub fn looks(&self) -> impl Iterator<Item = (&String, Sprite)> {
        self.looks.iter().filter_map(|(name, look)| {
            let sprite = match look {
                Look::Plain(e) => self.draw(&self.fold(e), 0)?,
                Look::Moving(steps) => {
                    let mut sprite = self.draw(&self.fold(first(steps)?), 0)?;
                    let mut place = Place::default();
                    self.motion(steps, &[], &mut place, 0);
                    sprite.place = sprite.place.within(&place);
                    sprite
                }
                Look::Layered(part) => self.dress(name, part),
            };
            Some((name, sprite))
        })
    }
    /// The pictures that an expression draws.
    fn draw(&self, e: &Expr, depth: usize) -> Option<Sprite> {
        if depth > 40 {
            return None;
        }
        let layer = |image: &str, place: Place| Layer {
            image: image.into(),
            place,
            ..Layer::default()
        };
        let (name, args, named) = match e {
            Text(s) => {
                let s = s.trim();
                return stage::plain(s).then(|| Sprite {
                    layers: vec![layer(s, Place::default())],
                    ..Sprite::default()
                });
            }
            Call(name, args, named) => (name.as_str(), &args[..], &named[..]),
            _ => return None,
        };
        let short = name.rsplit('.').next().unwrap_or("");
        match short {
            "Null" => Some(Sprite::default()),
            "Solid" => match args {
                [Text(s), ..] if s.starts_with('#') => self.draw(&args[0], depth + 1),
                _ => None,
            },
            "Composite" | "LiveComposite" => {
                let mut out = Sprite::default();
                if let List(l) = args.first()? {
                    out.size = match &l[..] {
                        [Num(w, _), Num(h, _)] => Some([*w, *h]),
                        _ => None,
                    }
                }
                for pair in args.get(1..)?.chunks(2) {
                    let [at, image] = pair else { return None };
                    let mut place = Place::default();
                    place.set("pos", at);
                    // A part that needs code leaves the others in place.
                    if let Some(inner) = self.draw(image, depth + 1) {
                        out.join(inner, &place);
                    }
                }
                Some(out)
            }
            "Fixed" => {
                let mut out = Sprite::default();
                for image in args {
                    if let Some(inner) = self.draw(image, depth + 1) {
                        out.join(inner, &Place::default());
                    }
                }
                Some(out)
            }
            "ConditionSwitch" => {
                let tests: Vec<_> = args.chunks(2).collect();
                let branch = choose(&tests, |t| {
                    let test = match &t[0] {
                        Text(code) => read(code).map_or(Other, |e| self.fold(&e)),
                        other => other.clone(),
                    };
                    test.truth()
                })?;
                self.draw(branch.get(1)?, depth + 1)
            }
            _ => {
                let child = args
                    .first()
                    .or(named.iter().find(|(k, _)| k == "child").map(|(_, v)| v));
                let mut place = Place::default();
                match short {
                    "Image" | "ImageReference" => {}
                    "Transform" | "Position" => {
                        for (k, v) in named {
                            place.set(k, v);
                        }
                    }
                    "At" => {
                        for e in &args[1..] {
                            self.at(e, &mut place, depth);
                        }
                    }
                    _ if name.starts_with("im.") => {
                        let on = |key: &str| {
                            named
                                .iter()
                                .any(|(k, v)| k == key && v.truth() == Some(true))
                        };
                        match short {
                            "Flip" => {
                                place.zx = on("horizontal").then_some(-1.0);
                                place.zy = on("vertical").then_some(-1.0);
                            }
                            "FactorScale" => {
                                place.zx = args.get(1).and_then(number);
                                place.zy = args.get(2).and_then(number).or(place.zx);
                            }
                            "Scale" => {
                                let size = args.get(1..3).unwrap_or(&[]);
                                place.set("size", &List(size.to_vec()));
                            }
                            "Crop" => place.rough = true,
                            _ => {}
                        }
                    }
                    // A transform of the game around a picture.
                    _ if self.motions.contains_key(name) => {
                        self.at(
                            &Call(name.into(), vec![], named.to_vec()),
                            &mut place,
                            depth,
                        );
                    }
                    _ => return None,
                }
                let mut sprite = self.draw(child?, depth + 1)?;
                sprite.place = sprite.place.within(&place);
                Some(sprite)
            }
        }
    }
    fn dress(&self, name: &str, root: &Part) -> Sprite {
        let mut out = Sprite {
            dressed: true,
            ..Sprite::default()
        };
        let form = root.find("image_format").map(|f| self.fold(f));
        let form = form.as_ref().and_then(Expr::text).unwrap_or("{image}");
        let base = name.replace(' ', "_");
        for part in &root.parts {
            self.layers(part, &base, form, None, &mut out, 0);
        }
        self.arrange(root, &mut out.place, true);
        // Here a size is the space for the layers. It stretches nothing.
        (out.place.w, out.place.h) = (None, None);
        out
    }
    /// Place a layer the way its own properties say.
    fn arrange(&self, part: &Part, place: &mut Place, at: bool) {
        if let Some(at) = part.find("at").filter(|_| at) {
            self.at(&self.fold(at), place, 0);
        }
        self.motion(&part.at, &[], place, 0);
        for (name, value) in &part.props {
            if moves(name) {
                place.set(name, &self.fold(value));
            }
        }
    }
    fn layers(
        &self,
        part: &Part,
        base: &str,
        form: &str,
        group: Option<&Part>,
        out: &mut Sprite,
        depth: usize,
    ) {
        if depth > 40 {
            return;
        }
        let word = |p: &Part, key: &str| {
            let value = p.find(key).map(|v| self.fold(v))?;
            value.text().filter(|t| !t.is_empty()).map(str::to_string)
        };
        let own = |key: &str| word(part, key).or_else(|| word(group?, key));
        let named = |group: &str, variant: Option<String>, last: &str| {
            let mut words = vec![base.to_string()];
            words.extend((!group.is_empty()).then(|| group.into()));
            words.extend(variant);
            words.push(last.into());
            words.join("_").to_lowercase()
        };
        let mut layer = Layer {
            when: self.rule(part, group),
            ..Layer::default()
        };
        if let Some(group) = group {
            self.arrange(group, &mut layer.place, part.find("at").is_none());
        }
        self.arrange(part, &mut layer.place, true);
        let multiple = |p: &Part| p.find("multiple").is_some();
        match part.kind {
            Kind::If => {
                let tests: Vec<_> = part.parts.iter().collect();
                let truth = |p: &&Part| self.fold(p.test.as_ref()?).truth();
                if let Some(branch) = choose(&tests, truth) {
                    self.layers(branch, base, form, None, out, depth + 1);
                }
            }
            Kind::Group => {
                for child in &part.parts {
                    self.layers(child, base, form, Some(part), out, depth + 1);
                }
                if part.find("auto").is_some() {
                    let start = named(&part.name, word(part, "variant"), "");
                    let listed = part.parts.iter().map(|p| p.name.to_lowercase());
                    if !multiple(part) {
                        layer.group.clone_from(&part.name);
                    }
                    layer.attribute = own("prefix").map_or(String::new(), |p| p + "_");
                    layer.auto = Some((start, listed.collect()));
                    out.layers.push(layer);
                }
            }
            Kind::Always | Kind::Attribute => {
                if part.kind == Kind::Attribute {
                    let prefix = own("prefix").map_or(String::new(), |p| p + "_");
                    layer.attribute = prefix + &part.name;
                    layer.default = part.find("default").is_some();
                    let group = group.filter(|g| !multiple(g));
                    layer.group = group.map_or(String::new(), |g| g.name.clone());
                }
                let drawn = match &part.image {
                    Some(e) => self.draw(&self.fold(e), depth),
                    None if part.kind == Kind::Attribute => {
                        layer.image = named(&layer.group, own("variant"), &part.name);
                        None
                    }
                    None => None,
                };
                if let Some(inner) = drawn {
                    let mut inner = Sprite {
                        layers: inner.layers,
                        place: inner.place.within(&layer.place),
                        ..Sprite::default()
                    };
                    // Attributes count even when they draw nothing.
                    if inner.layers.is_empty() {
                        inner.layers.push(Layer::default());
                    }
                    let mut flat = Sprite::default();
                    let place = std::mem::take(&mut inner.place);
                    flat.join(inner, &place);
                    for mut one in flat.layers {
                        one.attribute.clone_from(&layer.attribute);
                        one.group.clone_from(&layer.group);
                        one.default = layer.default;
                        one.when.clone_from(&layer.when);
                        one.format(form, base);
                        out.layers.push(one);
                    }
                } else {
                    layer.format(form, base);
                    if !layer.image.is_empty() || !layer.attribute.is_empty() {
                        out.layers.push(layer);
                    }
                }
                // An "if" inside a branch.
                for child in &part.parts {
                    self.layers(child, base, form, None, out, depth + 1);
                }
            }
        }
    }
    fn rule(&self, part: &Part, group: Option<&Part>) -> Option<When> {
        let own = |key: &str| {
            let found = part.find(key).or_else(|| group?.find(key))?;
            let names = self.fold(found).list();
            let names: Vec<_> = names
                .iter()
                .filter_map(|n| Some(json!(n.text()?)))
                .collect();
            (!names.is_empty()).then_some(names)
        };
        let all = own("if_all").map(|l| join("and", l));
        let any = own("if_any").map(|l| join("or", l));
        let not = own("if_not").map(|l| json!(["not", join("or", l)]));
        let mut rule = both(both(all, any), not);
        for p in group.into_iter().chain([part]) {
            rule = both(rule, p.when.clone());
        }
        rule
    }
}
impl Part {
    fn find(&self, key: &str) -> Option<&Expr> {
        self.props
            .iter()
            .rev()
            .find(|(k, _)| k == key)
            .map(|p| &p.1)
    }
}
impl Layer {
    fn format(&mut self, form: &str, base: &str) {
        if form != "{image}" && !self.image.is_empty() {
            self.image = form.replace("{image}", &self.image).replace("{name}", base);
        }
    }
}
impl Sprite {
    /// Add the layers of another picture, put as a whole at a place.
    fn join(&mut self, other: Sprite, place: &Place) {
        let place = other.place.within(place);
        let many = other.layers.len() > 1;
        for mut layer in other.layers {
            if many {
                // Corners add up in pixels. Anything else is only close.
                let own = std::mem::take(&mut layer.place);
                let scale = place.zoom.unwrap_or(1.0);
                let px = |v: Option<Length>| v.unwrap_or_default()[1] * scale;
                let side = |outer: Option<Length>, v| {
                    let outer = outer.unwrap_or_default();
                    Some([outer[0], outer[1] + px(v)])
                };
                let plain = [place.ax, place.ay, own.ax, own.ay] == [None; 4]
                    && [own.x, own.y].iter().flatten().all(|v| v[0] == 0.0);
                layer.place = own.within(&place);
                layer.place.x = side(place.x, own.x).filter(|v| *v != [0.0; 2]);
                layer.place.y = side(place.y, own.y).filter(|v| *v != [0.0; 2]);
                layer.place.rough |= !plain;
            } else {
                layer.place = layer.place.within(&place);
            }
            self.layers.push(layer);
        }
    }
}
/// The branch that shows at the start of the game. When that is not known, take
/// the last word of the script ("else"), or the first of several branches.
fn choose<T>(branches: &[T], truth: impl Fn(&T) -> Option<bool>) -> Option<&T> {
    let mut unknown = None;
    for branch in branches {
        match truth(branch) {
            Some(true) => return Some(branch),
            Some(false) => {}
            None => unknown = unknown.or(Some(branch)),
        }
    }
    unknown.filter(|_| branches.len() > 1)
}

/// Fill in groups that take every image with a fitting name.
pub fn expand(sprite: &mut Sprite, names: &BTreeSet<&str>) {
    let mut out = vec![];
    for mut layer in std::mem::take(&mut sprite.layers) {
        let Some((start, listed)) = layer.auto.take() else {
            out.push(layer);
            continue;
        };
        for name in names.range(&*start..).take_while(|n| n.starts_with(&start)) {
            let last = &name[start.len()..];
            if last.is_empty() || last.contains(' ') || listed.iter().any(|l| l == last) {
                continue;
            }
            let mut one = layer.clone();
            one.image = name.to_string();
            one.attribute.push_str(last);
            out.push(one);
        }
    }
    sprite.layers = out;
}
