//! Bounded reader for Marshal 4.8. Record byte spans, never instantiate Ruby classes.
use super::*;
use std::collections::HashSet;
struct Reader<'a> {
    raw: &'a [u8],
    at: usize,
    nodes: usize,
    objects: usize,
    symbols: Vec<&'a str>,
    links: HashSet<usize>,
    rows: Vec<(usize, Span)>,
    xp: bool,
}
pub fn length(n: usize) -> Result<Vec<u8>> {
    let n = i32::try_from(n)?;
    if n == 0 {
        return Ok(vec![0]);
    }
    if n < 123 {
        return Ok(vec![n as u8 + 5]);
    }
    let bytes = n.to_le_bytes();
    let len = 4 - n.leading_zeros() as usize / 8;
    let mut output = vec![len as u8];
    output.extend_from_slice(&bytes[..len]);
    Ok(output)
}
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let bytes = self
            .raw
            .get(self.at..self.at.checked_add(n).ok_or("Quá dài")?)
            .ok_or("Thiếu dữ liệu Marshal")?;
        self.at += n;
        Ok(bytes)
    }
    fn byte(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }
    fn int(&mut self) -> Result<i32> {
        let i = self.byte()? as i8;
        Ok(match i {
            0 => 0,
            5.. => i as i32 - 5,
            ..=-5 => i as i32 + 5,
            _ => {
                let n = i.unsigned_abs() as usize;
                let mut b = [if i < 0 { 255 } else { 0 }; 4];
                b[..n].copy_from_slice(self.take(n)?);
                i32::from_le_bytes(b)
            }
        })
    }
    fn count(&mut self) -> Result<usize> {
        Ok(usize::try_from(self.int()?)?)
    }
    fn bytes(&mut self) -> Result<&'a [u8]> {
        let n = self.count()?;
        self.take(n)
    }
    fn symbol(&mut self, tag: u8) -> Result<&'a str> {
        match tag {
            b':' => {
                let s = std::str::from_utf8(self.bytes()?)?;
                self.symbols.push(s);
                Ok(s)
            }
            b';' => {
                let n = self.count()?;
                self.symbols
                    .get(n)
                    .copied()
                    .ok_or("Sai chỉ mục ký hiệu".into())
            }
            _ => Err("Cần ký hiệu Ruby".into()),
        }
    }
    fn key(&mut self) -> Result<&'a str> {
        let tag = self.byte()?;
        self.symbol(tag)
    }
    fn visit(&mut self, depth: usize, path: &str, role: &str) -> Result<Option<i32>> {
        self.nodes += 1;
        if depth > 80 || self.nodes > 2_000_000 || path.len() > 2048 || self.rows.len() > 150_000 {
            return Err("Vượt giới hạn Marshal".into());
        }
        let tag = self.byte()?;
        let d = depth + 1;
        let object = self.objects;
        if !b"0TFi:;@ICe".contains(&tag) {
            self.objects += 1
        }
        match tag {
            b'0' | b'T' | b'F' => (),
            b'i' => return Ok(Some(self.int()?)),
            b':' | b';' => {
                self.symbol(tag)?;
            }
            b'@' => {
                let n = self.count()?;
                if n >= self.objects {
                    return Err("Liên kết sai".into());
                }
                self.links.insert(n);
            }
            b'I' => {
                let result = self.visit(d, path, role)?;
                for _ in 0..self.count()? {
                    self.key()?;
                    self.visit(d, path, "")?;
                }
                return Ok(result);
            }
            b'[' => {
                for n in 0..self.count()? {
                    self.visit(d, &format!("{path}/{n}"), role)?;
                }
            }
            b'{' | b'}' => {
                for n in 0..self.count()? {
                    let key = self
                        .visit(d, path, "")?
                        .map_or_else(|| format!("key{n}"), |i| i.to_string());
                    self.visit(d, &format!("{path}/{key}"), role)?;
                }
                if tag == b'}' {
                    self.visit(d, path, "")?;
                }
            }
            b'o' => {
                let class = self.key()?;
                let start = self.rows.len();
                let mut code = None;
                for _ in 0..self.count()? {
                    let field = self.key()?;
                    let kind = match (class, field) {
                        (
                            "RPG::Actor" | "RPG::Enemy" | "RPG::Class" | "RPG::Item"
                            | "RPG::Weapon" | "RPG::Armor" | "RPG::Skill" | "RPG::State"
                            | "RPG::Troop",
                            "@name" | "@nickname",
                        ) => "name",
                        (
                            "RPG::Actor" | "RPG::Item" | "RPG::Weapon" | "RPG::Armor"
                            | "RPG::Skill" | "RPG::State",
                            "@description" | "@message1" | "@message2" | "@message3" | "@message4",
                        ) => "description",
                        (
                            "RPG::System",
                            "@game_title" | "@currency_unit" | "@elements" | "@skill_types"
                            | "@weapon_types" | "@armor_types" | "@equip_types" | "@battle_start"
                            | "@battle_end",
                        )
                        | ("RPG::System::Terms" | "RPG::System::Words", _)
                        | ("RPG::Map", "@display_name") => "ui",
                        ("RPG::EventCommand", "@parameters") => "dialogue",
                        _ => "",
                    };
                    let n = self.visit(d, &format!("{path}/{field}"), kind)?;
                    if field == "@code" {
                        code = n
                    }
                }
                if class == "RPG::EventCommand" {
                    let prefix = format!("{path}/@parameters/0");
                    let keep = match code {
                        Some(401 | 405) => Some(prefix),
                        Some(320 | 324 | 325) => Some(format!("{path}/@parameters/1")),
                        Some(101) if self.xp => Some(prefix),
                        Some(102) => Some(format!("{prefix}/")),
                        _ => None,
                    };
                    let mut i = start;
                    while i < self.rows.len() {
                        let k = &self.rows[i].1.key;
                        if keep.as_ref().is_some_and(|p| {
                            if code == Some(102) {
                                k.starts_with(p)
                            } else {
                                k == p
                            }
                        }) {
                            if code == Some(102) {
                                self.rows[i].1.kind = "choice";
                            }
                            i += 1
                        } else {
                            self.rows.remove(i);
                        }
                    }
                }
            }
            b'"' => {
                let start = self.at;
                let raw = self.bytes()?;
                if !role.is_empty() {
                    if let Ok(s) = std::str::from_utf8(raw) {
                        if !s.trim().is_empty() && !s.contains('\0') {
                            self.rows.push((
                                object,
                                Span::new(
                                    path,
                                    s,
                                    start..self.at,
                                    match role {
                                        "name" => "name",
                                        "dialogue" => "dialogue",
                                        "description" => "description",
                                        _ => "ui",
                                    },
                                ),
                            ))
                        }
                    }
                }
            }
            b'u' => {
                self.key()?;
                self.bytes()?;
            }
            b'f' | b'c' | b'm' => {
                self.bytes()?;
            }
            b'l' => {
                self.byte()?;
                let n = self.count()?;
                self.take(n * 2)?;
            }
            _ => return Err(format!("Chưa hỗ trợ loại Marshal {tag}").into()),
        }
        Ok(None)
    }
}
pub fn parse(raw: &[u8], xp: bool) -> Result<Vec<Span>> {
    if !raw.starts_with(&[4, 8]) {
        return Err("Cần Ruby Marshal 4.8".into());
    }
    let mut reader = Reader {
        raw,
        at: 2,
        nodes: 0,
        objects: 0,
        symbols: vec![],
        links: HashSet::new(),
        rows: vec![],
        xp,
    };
    reader.visit(0, "", "")?;
    if reader.at != raw.len() {
        return Err("Dữ liệu thừa sau Marshal".into());
    }
    Ok(reader
        .rows
        .into_iter()
        .filter(|(i, _)| !reader.links.contains(i))
        .map(|(_, s)| s)
        .collect())
}
