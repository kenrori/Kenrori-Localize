//! A pickle as a tree of plain values. Classes and calls are kept as names and
//! arguments. Opcodes that need outside data are refused.
use crate::Result;
use std::collections::HashMap;

pub type Ref = u32;
const NODES: usize = 12_000_000;

#[derive(Default)]
struct Object {
    class: Ref,
    args: Ref,
    state: Option<Ref>,
    list: Vec<Ref>,
    dict: Vec<(Ref, Ref)>,
}
enum Node {
    None,
    Bool(bool),
    Int(i64),
    Other,
    Text(Box<str>),
    Bytes(Box<[u8]>),
    List(Vec<Ref>),
    Dict(Vec<(Ref, Ref)>),
    /// Module and name.
    Class(Box<str>),
    Object(Box<Object>),
}
pub struct Data {
    nodes: Vec<Node>,
    pub root: Ref,
}

struct Reader<'a> {
    raw: &'a [u8],
    at: usize,
    nodes: Vec<Node>,
    stack: Vec<Ref>,
    marks: Vec<usize>,
    memo: HashMap<u32, Ref>,
}
const BROKEN: &str = "Dữ liệu kịch bản không hợp lệ.";
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let end = self.at.checked_add(n).ok_or(BROKEN)?;
        let part = self.raw.get(self.at..end).ok_or(BROKEN)?;
        self.at = end;
        Ok(part)
    }
    fn number(&mut self, n: usize) -> Result<u64> {
        Ok(self
            .take(n)?
            .iter()
            .rev()
            .fold(0, |v, b| v << 8 | *b as u64))
    }
    fn sized(&mut self, n: usize) -> Result<&'a [u8]> {
        let len = usize::try_from(self.number(n)?)?;
        self.take(len)
    }
    fn line(&mut self) -> Result<&'a str> {
        let rest = &self.raw[self.at..];
        let end = rest.iter().position(|b| *b == b'\n').ok_or(BROKEN)?;
        self.at += end + 1;
        Ok(std::str::from_utf8(&rest[..end])?)
    }
    fn push(&mut self, node: Node) -> Result<()> {
        if self.nodes.len() >= NODES {
            return Err("Kịch bản quá lớn.".into());
        }
        self.stack.push(self.nodes.len() as Ref);
        self.nodes.push(node);
        Ok(())
    }
    fn text(&mut self, raw: &[u8]) -> Result<()> {
        self.push(Node::Text(String::from_utf8_lossy(raw).into()))
    }
    /// Python 2 "str": text when it is UTF-8, else bytes.
    fn native(&mut self, raw: &[u8]) -> Result<()> {
        match std::str::from_utf8(raw) {
            Ok(s) => self.push(Node::Text(s.into())),
            Err(_) => self.push(Node::Bytes(raw.into())),
        }
    }
    fn pop(&mut self) -> Result<Ref> {
        if self.marks.last().is_some_and(|m| self.stack.len() <= *m) {
            return Err(BROKEN.into());
        }
        Ok(self.stack.pop().ok_or(BROKEN)?)
    }
    fn top(&self) -> Result<Ref> {
        Ok(*self.stack.last().ok_or(BROKEN)?)
    }
    fn marked(&mut self) -> Result<Vec<Ref>> {
        let at = self.marks.pop().ok_or(BROKEN)?;
        if at > self.stack.len() {
            return Err(BROKEN.into());
        }
        Ok(self.stack.split_off(at))
    }
    fn tuple(&mut self, n: usize) -> Result<()> {
        let mut items = vec![];
        for _ in 0..n {
            items.push(self.pop()?);
        }
        items.reverse();
        self.push(Node::List(items))
    }
    fn extend(&mut self, items: Vec<Ref>) -> Result<()> {
        let top = self.top()?;
        match &mut self.nodes[top as usize] {
            Node::List(l) => l.extend(items),
            Node::Object(o) => o.list.extend(items),
            _ => return Err(BROKEN.into()),
        }
        Ok(())
    }
    fn fill(&mut self, items: Vec<Ref>) -> Result<()> {
        if !items.len().is_multiple_of(2) {
            return Err(BROKEN.into());
        }
        let top = self.top()?;
        let pairs = items.chunks(2).map(|c| (c[0], c[1]));
        match &mut self.nodes[top as usize] {
            Node::Dict(d) => d.extend(pairs),
            Node::Object(o) => o.dict.extend(pairs),
            _ => return Err(BROKEN.into()),
        }
        Ok(())
    }
    fn object(&mut self, class: Ref, args: Ref) -> Result<()> {
        self.push(Node::Object(Box::new(Object {
            class,
            args,
            ..Object::default()
        })))
    }
    fn recall(&mut self, key: u32) -> Result<()> {
        self.stack.push(*self.memo.get(&key).ok_or(BROKEN)?);
        Ok(())
    }
    fn store(&mut self, key: u32) -> Result<()> {
        let top = self.top()?;
        self.memo.insert(key, top);
        Ok(())
    }
    fn long(&mut self, raw: &[u8]) -> Result<()> {
        if raw.len() > 9 || raw.len() == 9 && raw[8] != 0 {
            return self.push(Node::Other);
        }
        let mut v = raw.iter().rev().fold(0i128, |v, b| v << 8 | *b as i128);
        if raw.last().is_some_and(|b| b & 0x80 != 0) {
            v -= 1i128 << (raw.len() * 8);
        }
        self.push(Node::Int(v as i64))
    }
    fn run(&mut self) -> Result<Ref> {
        loop {
            match self.take(1)?[0] {
                b'.' => return self.pop(),
                0x80 => {
                    self.take(1)?;
                }
                0x95 => {
                    self.take(8)?;
                }
                b'(' => self.marks.push(self.stack.len()),
                b'0' => {
                    self.pop()?;
                }
                b'1' => {
                    self.marked()?;
                }
                b'2' => {
                    let top = self.top()?;
                    self.stack.push(top);
                }
                b'N' => self.push(Node::None)?,
                0x88 => self.push(Node::Bool(true))?,
                0x89 => self.push(Node::Bool(false))?,
                b'J' => {
                    let v = self.number(4)? as u32 as i32;
                    self.push(Node::Int(v.into()))?
                }
                b'K' => {
                    let v = self.number(1)?;
                    self.push(Node::Int(v as i64))?
                }
                b'M' => {
                    let v = self.number(2)?;
                    self.push(Node::Int(v as i64))?
                }
                b'I' | b'L' => {
                    let s = self.line()?;
                    let node = match s {
                        "00" => Node::Bool(false),
                        "01" => Node::Bool(true),
                        s => s
                            .trim_end_matches('L')
                            .parse()
                            .map_or(Node::Other, Node::Int),
                    };
                    self.push(node)?
                }
                0x8a => {
                    let raw = self.sized(1)?;
                    self.long(raw)?
                }
                0x8b => {
                    let raw = self.sized(4)?;
                    self.long(raw)?
                }
                b'F' => {
                    self.line()?;
                    self.push(Node::Other)?
                }
                b'G' => {
                    self.take(8)?;
                    self.push(Node::Other)?
                }
                b'X' => {
                    let raw = self.sized(4)?;
                    self.text(raw)?
                }
                0x8c => {
                    let raw = self.sized(1)?;
                    self.text(raw)?
                }
                0x8d => {
                    let raw = self.sized(8)?;
                    self.text(raw)?
                }
                b'V' => {
                    let raw = self.line()?.as_bytes();
                    self.text(raw)?
                }
                b'S' => {
                    let raw = self.line()?.trim_matches(['"', '\'']).as_bytes();
                    self.native(raw)?
                }
                b'U' => {
                    let raw = self.sized(1)?;
                    self.native(raw)?
                }
                b'T' => {
                    let raw = self.sized(4)?;
                    self.native(raw)?
                }
                op @ (b'C' | b'B' | 0x8e | 0x96) => {
                    let raw = self.sized(match op {
                        b'C' => 1,
                        b'B' => 4,
                        _ => 8,
                    })?;
                    self.push(Node::Bytes(raw.into()))?
                }
                b']' | b')' | 0x8f => self.push(Node::List(vec![]))?,
                b'}' => self.push(Node::Dict(vec![]))?,
                b'a' => {
                    let v = self.pop()?;
                    self.extend(vec![v])?
                }
                b'e' | 0x90 => {
                    let items = self.marked()?;
                    self.extend(items)?
                }
                b'l' | b't' | 0x91 => {
                    let items = self.marked()?;
                    self.push(Node::List(items))?
                }
                0x85 => self.tuple(1)?,
                0x86 => self.tuple(2)?,
                0x87 => self.tuple(3)?,
                b'd' => {
                    let items = self.marked()?;
                    self.push(Node::Dict(vec![]))?;
                    self.fill(items)?
                }
                b's' => {
                    let v = self.pop()?;
                    let k = self.pop()?;
                    self.fill(vec![k, v])?
                }
                b'u' => {
                    let items = self.marked()?;
                    self.fill(items)?
                }
                b'c' => {
                    let name = format!("{} {}", self.line()?, self.line()?);
                    self.push(Node::Class(name.into()))?
                }
                0x93 => {
                    let (name, module) = (self.pop()?, self.pop()?);
                    let name = match (&self.nodes[module as usize], &self.nodes[name as usize]) {
                        (Node::Text(m), Node::Text(n)) => format!("{m} {n}"),
                        _ => return Err(BROKEN.into()),
                    };
                    self.push(Node::Class(name.into()))?
                }
                b'R' | 0x81 => {
                    let args = self.pop()?;
                    let class = self.pop()?;
                    self.object(class, args)?
                }
                0x92 => {
                    self.pop()?;
                    let args = self.pop()?;
                    let class = self.pop()?;
                    self.object(class, args)?
                }
                b'b' => {
                    let state = self.pop()?;
                    let top = self.top()?;
                    if let Node::Object(o) = &mut self.nodes[top as usize] {
                        o.state = Some(state);
                    }
                }
                b'g' => {
                    let key = self.line()?.parse()?;
                    self.recall(key)?
                }
                b'h' => {
                    let key = self.number(1)? as u32;
                    self.recall(key)?
                }
                b'j' => {
                    let key = self.number(4)? as u32;
                    self.recall(key)?
                }
                b'p' => {
                    let key = self.line()?.parse()?;
                    self.store(key)?
                }
                b'q' => {
                    let key = self.number(1)? as u32;
                    self.store(key)?
                }
                b'r' => {
                    let key = self.number(4)? as u32;
                    self.store(key)?
                }
                0x94 => self.store(self.memo.len() as u32)?,
                _ => return Err(BROKEN.into()),
            }
        }
    }
}

impl Data {
    pub fn read(raw: &[u8]) -> Result<Data> {
        let mut r = Reader {
            raw,
            at: 0,
            nodes: vec![],
            stack: vec![],
            marks: vec![],
            memo: HashMap::new(),
        };
        let root = r.run()?;
        Ok(Data {
            nodes: r.nodes,
            root,
        })
    }
    fn node(&self, r: Ref) -> &Node {
        &self.nodes[r as usize]
    }
    pub fn is_none(&self, r: Ref) -> bool {
        matches!(self.node(r), Node::None)
    }
    pub fn truth(&self, r: Ref) -> bool {
        matches!(self.node(r), Node::Bool(true) | Node::Int(1..))
    }
    pub fn int(&self, r: Ref) -> Option<i64> {
        match self.node(r) {
            Node::Int(v) => Some(*v),
            _ => None,
        }
    }
    /// Text, also of a string subclass such as PyExpr.
    pub fn text(&self, r: Ref) -> Option<&str> {
        match self.node(r) {
            Node::Text(s) => Some(s),
            Node::Object(o) if self.class(r).ends_with("PyExpr") => {
                match self.node(*self.items(o.args).first()?) {
                    Node::Text(s) => Some(s),
                    _ => None,
                }
            }
            _ => None,
        }
    }
    /// PyExpr arguments: (text, file, line, ...).
    pub fn expression_line(&self, r: Ref) -> Option<usize> {
        let Node::Object(o) = self.node(r) else {
            return None;
        };
        usize::try_from(self.int(*self.items(o.args).get(2)?)?)
            .ok()
            .filter(|n| (1..1_000_000).contains(n))
    }
    /// Raw bytes. Text stands for Latin-1 bytes, as the archive writer stores them.
    pub fn bytes(&self, r: Ref) -> Option<Vec<u8>> {
        match self.node(r) {
            Node::Bytes(b) => Some(b.to_vec()),
            Node::Text(s) => s.chars().map(|c| u8::try_from(c as u32).ok()).collect(),
            _ => None,
        }
    }
    pub fn items(&self, r: Ref) -> &[Ref] {
        match self.node(r) {
            Node::List(l) => l,
            Node::Object(o) => &o.list,
            _ => &[],
        }
    }
    /// Values of a plain or a named tuple.
    pub fn fields(&self, r: Ref) -> &[Ref] {
        match self.node(r) {
            Node::Object(o) => self.items(o.args),
            _ => self.items(r),
        }
    }
    pub fn pairs(&self, r: Ref) -> impl Iterator<Item = (Ref, Ref)> + '_ {
        let pairs = match self.node(r) {
            Node::Dict(d) => &d[..],
            Node::Object(o) => &o.dict,
            _ => &[],
        };
        pairs.iter().copied()
    }
    /// Class name without its module, of a class or of an object.
    pub fn class(&self, r: Ref) -> &str {
        let class = match self.node(r) {
            Node::Object(o) => self.node(o.class),
            node => node,
        };
        match class {
            Node::Class(name) => name.rsplit([' ', '.']).next().unwrap_or(""),
            _ => "",
        }
    }
    pub fn state(&self, r: Ref) -> Option<Ref> {
        match self.node(r) {
            Node::Object(o) => o.state,
            _ => None,
        }
    }
    /// An attribute from a state of either form: a dict, or (dict, slots).
    pub fn attr(&self, r: Ref, key: &str) -> Option<Ref> {
        let state = self.state(r)?;
        let find = |d: Ref| {
            self.pairs(d)
                .find(|(k, _)| matches!(self.node(*k), Node::Text(s) if &**s == key))
                .map(|(_, v)| v)
        };
        find(state).or_else(|| self.items(state).iter().find_map(|d| find(*d)))
    }
}

#[test]
fn python_2_strings_objects_and_refusals() {
    // {'who': 'e', u'n': 3} with a memo, as protocol 2 writes it.
    let raw = b"\x80\x02}q\x00(U\x03whoq\x01U\x01eX\x01\x00\x00\x00nK\x03u.";
    let d = Data::read(raw).unwrap();
    let pairs: Vec<_> = d.pairs(d.root).collect();
    assert_eq!(d.text(pairs[0].0), Some("who"));
    assert_eq!(d.text(pairs[0].1), Some("e"));
    assert_eq!(d.int(pairs[1].1), Some(3));
    // A call stays a name with its arguments. Nothing runs.
    let d = Data::read(b"cos\nsystem\n(S'echo'\ntR.").unwrap();
    assert_eq!(d.class(d.root), "system");
    assert_eq!(d.text(d.fields(d.root)[0]), Some("echo"));
    assert_eq!(d.text(d.root), None);
    // Negative and large numbers.
    let d = Data::read(b"\x80\x02\x8a\x01\xff\x8a\x05\x00\x00\x00\x80\x00\x86.").unwrap();
    let v: Vec<_> = d.items(d.root).iter().map(|r| d.int(*r)).collect();
    assert_eq!(v, [Some(-1), Some(0x8000_0000)]);
    for bad in [
        &b"P1\n."[..],
        b"\x82\x01.",
        b"h\x05.",
        b"(.",
        b"",
        b"X\xff\xff\xff\xffa.",
    ] {
        assert!(Data::read(bad).is_err(), "{bad:?}");
    }
}
