//! RPG Maker 2000/2003 LcfDataBase. Preserve unknown fields, map references and event code.
use super::*;
use encoding_rs::SHIFT_JIS;

const HEADER: &[u8] = b"\x0bLcfDataBase";
const BAD: &str = "Cấu trúc cơ sở dữ liệu LCF không hợp lệ.";

struct Reader<'a> {
    raw: &'a [u8],
    pos: usize,
}
impl Reader<'_> {
    fn number(&mut self) -> Result<usize> {
        let mut n = 0u32;
        for _ in 0..5 {
            let b = *self.raw.get(self.pos).ok_or(BAD)?;
            self.pos += 1;
            n = n
                .checked_mul(128)
                .and_then(|x| x.checked_add(u32::from(b & 127)))
                .ok_or(BAD)?;
            if b < 128 {
                return Ok(n as usize);
            }
        }
        Err(BAD.into())
    }
    fn block(&mut self) -> Result<Range<usize>> {
        let len = self.number()?;
        let start = self.pos;
        self.pos = start
            .checked_add(len)
            .filter(|n| *n <= self.raw.len())
            .ok_or(BAD)?;
        Ok(start..self.pos)
    }
}
fn write_size(n: usize, out: &mut Vec<u8>) {
    if n >= 128 {
        write_size(n >> 7, out);
        *out.last_mut().unwrap() |= 128;
    }
    out.push((n & 127) as u8);
}
fn sections(raw: &[u8]) -> Result<Vec<(usize, usize, Range<usize>)>> {
    if !raw.starts_with(HEADER) {
        return Err(BAD.into());
    }
    let mut r = Reader {
        raw,
        pos: HEADER.len(),
    };
    let mut result = Vec::new();
    let mut seen = BTreeSet::new();
    while r.pos < raw.len() {
        let id = r.number()?;
        if id == 0 && r.pos == raw.len() {
            break;
        }
        if id == 0 || !seen.insert(id) || seen.len() > 256 {
            return Err(BAD.into());
        }
        result.push((id, r.pos, r.block()?));
    }
    Ok(result)
}
pub(super) fn parse(raw: &[u8]) -> Result<Vec<Span>> {
    let mut rows = Vec::new();
    for (table, _, range) in sections(raw)? {
        if !matches!(table, 11..=14 | 17 | 18 | 30) || range.is_empty() {
            continue;
        }
        let mut r = Reader {
            raw: &raw[..range.end],
            pos: range.start,
        };
        let n = r.number()?;
        if n > 100_000 {
            return Err(BAD.into());
        }
        let mut ids = BTreeSet::new();
        for _ in 0..n {
            let id = r.number()?;
            if !ids.insert(id) {
                return Err(BAD.into());
            }
            loop {
                let field = r.number()?;
                if field == 0 {
                    break;
                }
                let start = r.pos;
                let bytes = &raw[r.block()?];
                let kind = match (table, field) {
                    (_, 1) | (11, 2) => "name",
                    (12 | 13, 2) => "description",
                    _ => continue,
                };
                let Some(text) =
                    SHIFT_JIS.decode_without_bom_handling_and_without_replacement(bytes)
                else {
                    continue;
                };
                if text.trim().is_empty()
                    || text.chars().any(char::is_control)
                    || SHIFT_JIS.encode(&text).0 != bytes
                {
                    continue;
                }
                rows.push(Span::new(
                    &format!("{table}/{id}/{field}"),
                    &text,
                    start..r.pos,
                    kind,
                ));
            }
        }
        if r.pos != range.end {
            return Err(BAD.into());
        }
    }
    Ok(rows)
}
// Both the field and the containing table have a variable-width length prefix.
pub(super) fn render(
    raw: &[u8],
    spans: &[Span],
    edits: &BTreeMap<String, String>,
) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut offset = 0;
    let mut changed = 0;
    for (_, prefix, range) in sections(raw)? {
        let mut cursor = range.start;
        let mut block = Vec::new();
        for s in spans.iter().filter(|s| range.contains(&s.range.start)) {
            let key = format!("RPG_RT.ldb:{}", s.key);
            let Some(value) = edits.get(&key) else {
                continue;
            };
            let (bytes, _, invalid) = SHIFT_JIS.encode(value);
            if invalid
                || value.trim().is_empty()
                || value.chars().any(char::is_control)
                || !qa("rpgmaker_2k", &s.text, value).errors.is_empty()
                || bytes.len() > 4096
            {
                return Err("LCF yêu cầu câu một dòng hợp lệ trong CP932.".into());
            }
            block.extend_from_slice(&raw[cursor..s.range.start]);
            write_size(bytes.len(), &mut block);
            block.extend_from_slice(&bytes);
            cursor = s.range.end;
            changed += 1;
        }
        if cursor != range.start {
            out.extend_from_slice(&raw[offset..prefix]);
            block.extend_from_slice(&raw[cursor..range.end]);
            write_size(block.len(), &mut out);
            out.extend(block);
            offset = range.end;
        }
    }
    out.extend_from_slice(&raw[offset..]);
    let after = parse(&out)?;
    if changed != edits.len()
        || after.len() != spans.len()
        || after.iter().zip(spans).any(|(a, b)| {
            a.key != b.key
                || &a.text
                    != edits
                        .get(&format!("RPG_RT.ldb:{}", b.key))
                        .unwrap_or(&b.text)
        })
    {
        return Err(BAD.into());
    }
    Ok(out)
}
