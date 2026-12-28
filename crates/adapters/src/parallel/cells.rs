//! Write a translation into the tables that `tables` reads. A text keeps its
//! place in the file, and everything around it keeps its bytes. The reader and
//! the writer find the parts of a file with the same functions.
use super::*;
use std::ops::Range;

/// Between the place of a JSON text and a place in the JSON inside that text.
pub(super) const INNER: char = '\u{1f}';

/// What a file outside the language folders needs to show the translation.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Table {
    /// SHA-256 of the file as the game ships it.
    pub build: String,
    /// The data file that this file repeats in another language.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy: Option<String>,
    /// Texts by their place. In a project they are the texts of the source, in
    /// a package the translations.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub cells: BTreeMap<String, String>,
}
/// Files that can be written for each language that has a folder.
pub type Writes = BTreeMap<String, BTreeMap<String, Table>>;

pub(super) enum Format {
    Json,
    Settings,
    Rows(u8),
    Lines,
}
pub(super) fn format(file: &str, text: &str) -> Option<Format> {
    if file == plugins::FILE {
        return Some(Format::Settings);
    }
    let head = text.lines().next().unwrap_or_default();
    match file.rsplit_once('.')?.1.to_lowercase().as_str() {
        "json" => Some(Format::Json),
        "txt" if head.split('\t').filter_map(tables::split).count() > 1 => {
            Some(Format::Rows(b'\t'))
        }
        "txt" => Some(Format::Lines),
        "csv" | "tsv" => {
            let count = |c: &u8| head.bytes().filter(|b| b == c).count();
            let comma = (*b",;\t").into_iter().max_by_key(count);
            Some(Format::Rows(comma.unwrap_or(b',')))
        }
        _ => None,
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Coding {
    Utf8,
    Utf8Mark,
    Utf16Le,
    Utf16Be,
    /// Has no letters for most translations, so it is only read.
    Japanese,
}
fn coding(raw: &[u8]) -> Coding {
    match raw {
        [0xff, 0xfe, ..] => Coding::Utf16Le,
        [0xfe, 0xff, ..] => Coding::Utf16Be,
        [0xef, 0xbb, 0xbf, ..] => Coding::Utf8Mark,
        _ if std::str::from_utf8(raw).is_ok() => Coding::Utf8,
        _ => Coding::Japanese,
    }
}
pub(super) fn writable(raw: &[u8]) -> bool {
    coding(raw) != Coding::Japanese
}
pub(super) fn decode(raw: &[u8]) -> Option<String> {
    let text = match coding(raw) {
        Coding::Utf16Le | Coding::Utf16Be => {
            let (text, _, bad) = encoding_rs::UTF_16LE.decode(raw);
            (!bad).then(|| text.into_owned())
        }
        _ => text::decode_ks(raw).ok(),
    }?;
    Some(text.strip_prefix('\u{feff}').unwrap_or(&text).to_owned())
}
fn encode(text: &str, coding: Coding) -> Result<Vec<u8>> {
    let units = || std::iter::once(0xfeff).chain(text.encode_utf16());
    Ok(match coding {
        Coding::Utf8 => text.into(),
        Coding::Utf8Mark => [b"\xef\xbb\xbf", text.as_bytes()].concat(),
        Coding::Utf16Le => units().flat_map(u16::to_le_bytes).collect(),
        Coding::Utf16Be => units().flat_map(u16::to_be_bytes).collect(),
        Coding::Japanese => return Err("Tệp dùng mã Shift-JIS, không ghi được chữ Việt.".into()),
    })
}

/// The fields of a table as they stand in the file, by row. Blank lines are no
/// rows. A field in quotes can hold commas and lines.
pub(super) fn rows(text: &str, comma: u8) -> Vec<Vec<Range<usize>>> {
    let bytes = text.as_bytes();
    let mut out = vec![];
    let mut row = vec![];
    let mut start = 0;
    let mut quoted = false;
    let mut i = 0;
    while i <= bytes.len() {
        let c = bytes.get(i).copied();
        if quoted && c.is_some() {
            if c == Some(b'"') {
                if bytes.get(i + 1) == Some(&b'"') {
                    i += 1
                } else {
                    quoted = false
                }
            }
        } else if c == Some(b'"') && i == start {
            quoted = true
        } else if c == Some(comma) {
            row.push(start..i);
            start = i + 1;
        } else if matches!(c, None | Some(b'\n' | b'\r')) {
            if !row.is_empty() || i > start {
                row.push(start..i);
                out.push(std::mem::take(&mut row));
            }
            start = i + 1;
        }
        i += 1;
    }
    out
}
pub(super) fn unquote(raw: &str) -> String {
    let Some(rest) = raw.strip_prefix('"') else {
        return raw.into();
    };
    let mut out = String::new();
    let mut letters = rest.chars().peekable();
    while let Some(c) = letters.next() {
        if c != '"' {
            out.push(c)
        } else if letters.next_if_eq(&'"').is_some() {
            out.push('"')
        } else {
            out.extend(letters.by_ref())
        }
    }
    out
}
fn quote(raw: &str, text: &str, comma: u8) -> String {
    let special = |c| matches!(c, '"' | '\n' | '\r') || c == comma as char;
    if raw.starts_with('"') || text.contains(special) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.into()
    }
}
/// Place of the text after the first tab or "=" of a line.
pub(super) fn pair(line: &str) -> Option<(&str, &str)> {
    line.split_once('\t').or_else(|| line.split_once('='))
}
/// Tags such as `<name_en: Beans>` and `<Name EN>Beans</Name EN>`, with the
/// place of their text.
pub(super) fn tags(note: &str) -> Vec<(&str, Range<usize>)> {
    let mut out = vec![];
    let mut at = 0;
    while let Some(open) = note[at..].find('<').map(|i| at + i + 1) {
        let Some(end) = note[open..].find('>').map(|i| open + i) else {
            break;
        };
        let tag = &note[open..end];
        if let Some((name, _)) = tag.split_once(':') {
            out.push((name.trim(), open + name.len() + 1..end));
        } else if let Some(close) = note[end + 1..].find(&format!("</{tag}>")) {
            out.push((tag.trim(), end + 1..end + 1 + close));
        }
        at = end + 1;
    }
    out
}

/// The new text with the spaces and the kind of line breaks of the old one.
fn fitted(old: &str, new: &str) -> String {
    let body = old.trim();
    if body.is_empty() {
        return new.into();
    }
    let start = old.find(body).unwrap_or(0);
    let new = if old.contains("\r\n") {
        new.replace("\r\n", "\n").replace('\n', "\r\n")
    } else {
        new.into()
    };
    format!("{}{new}{}", &old[..start], &old[start + body.len()..])
}
const PLACE: &str = "Không thấy chỗ cần ghi trong bảng chữ của game.";
type Cells = BTreeMap<String, String>;

/// Sets texts of a JSON document, also inside the JSON and the tags of a text.
fn json(input: &str, cells: &Cells) -> Result<String> {
    let doc: Value = serde_json::from_str(input)?;
    let mut inner: BTreeMap<&str, Cells> = BTreeMap::new();
    let mut texts = Cells::new();
    for (place, text) in cells {
        if let Some((path, rest)) = place.split_once(INNER) {
            let part = inner.entry(path).or_default();
            part.insert(rest.into(), text.clone());
        } else {
            let old = doc.pointer(place).and_then(Value::as_str).ok_or(PLACE)?;
            texts.insert(place.clone(), fitted(old, text));
        }
    }
    for (path, cells) in inner {
        let old = doc.pointer(path).and_then(Value::as_str).ok_or(PLACE)?;
        let tag = |p: &String| p.starts_with('<');
        let new = if cells.keys().all(tag) {
            note(old, &cells)?
        } else {
            json(old, &cells)?
        };
        texts.insert(path.into(), new);
    }
    splice::rewrite(input, &texts, &[])
}
/// Tags are counted, `<0` is the first one.
fn note(input: &str, cells: &Cells) -> Result<String> {
    let all = tags(input);
    let mut parts = vec![];
    for (place, text) in cells {
        let n: usize = place.strip_prefix('<').ok_or(PLACE)?.parse()?;
        let (_, span) = all.get(n).ok_or(PLACE)?;
        let old = &input[span.clone()];
        // A tag ends at the first of these.
        if text.contains(['<', '>']) {
            return Err("Bản dịch trong thẻ ghi chú không được có dấu < hoặc >.".into());
        }
        parts.push((span.start, span.end, fitted(old, text)));
    }
    Ok(splice::apply(input, parts))
}
fn table(input: &str, cells: &Cells, comma: u8) -> Result<String> {
    let all = rows(input, comma);
    let mut parts = vec![];
    let mut expected: Vec<Vec<String>> = all
        .iter()
        .map(|r| r.iter().map(|c| unquote(&input[c.clone()])).collect())
        .collect();
    for (place, text) in cells {
        let (row, column) = place.split_once(',').ok_or(PLACE)?;
        let (row, column): (usize, usize) = (row.parse()?, column.parse()?);
        let span = all.get(row).and_then(|r| r.get(column)).ok_or(PLACE)?;
        let cell = &mut expected[row][column];
        *cell = fitted(cell, text);
        let raw = quote(&input[span.clone()], cell, comma);
        parts.push((span.start, span.end, raw));
    }
    let out = splice::apply(input, parts);
    let read: Vec<Vec<String>> = rows(&out, comma)
        .iter()
        .map(|r| r.iter().map(|c| unquote(&out[c.clone()])).collect())
        .collect();
    if read != expected {
        return Err("Bảng chữ thay đổi ngoài phạm vi bản dịch.".into());
    }
    Ok(out)
}
fn lines(input: &str, cells: &Cells) -> Result<String> {
    let mut out = String::new();
    let mut left = cells.len();
    for (n, line) in input.split_inclusive('\n').enumerate() {
        let Some(text) = cells.get(&n.to_string()) else {
            out.push_str(line);
            continue;
        };
        let (_, old) = pair(line).ok_or(PLACE)?;
        out.push_str(&line[..line.len() - old.len()]);
        // One line holds one text, and a tab would end it.
        out.push_str(&fitted(old, &text.replace(['\r', '\n', '\t'], " ")));
        left -= 1;
    }
    if left > 0 {
        return Err(PLACE.into());
    }
    Ok(out)
}
/// The bytes of a table with these texts at their places.
pub fn write(file: &str, raw: &[u8], cells: &BTreeMap<String, String>) -> Result<Vec<u8>> {
    let text = decode(raw).ok_or("Không đọc được bảng chữ của game.")?;
    let out = match format(file, &text).ok_or(PLACE)? {
        Format::Json => json(&text, cells)?,
        Format::Settings => {
            let inside = |p: &String| {
                let mut parts = p.split('/').skip(1);
                parts.next().is_some_and(|n| n.parse::<usize>().is_ok())
                    && parts.next() == Some("parameters")
            };
            // A script ends its line at these, also inside a text.
            if !cells.keys().all(inside)
                || cells.values().any(|t| t.contains(['\u{2028}', '\u{2029}']))
            {
                return Err("Chỗ ghi trong cấu hình plugin không hợp lệ.".into());
            }
            let (pre, body, post) = plugins::data(&text).ok_or("Sai dạng plugins.js")?;
            format!("{pre}{}{post}", json(body, cells)?)
        }
        Format::Rows(comma) => table(&text, cells, comma)?,
        Format::Lines => lines(&text, cells)?,
    };
    encode(&out, coding(raw))
}
/// The tables of a language with the translations of a project in them. Texts
/// that have no translation stay as they are in the game. The cells know the
/// text of the main data, whichever language was translated.
pub fn filled(project: &Project, lang: &str) -> Result<BTreeMap<String, Table>> {
    let Some(files) = project.extra.get("language_writes").map(|v| &v[lang]) else {
        return Ok(BTreeMap::new());
    };
    if files.is_null() {
        return Ok(BTreeMap::new());
    }
    let mut files: BTreeMap<String, Table> = serde_json::from_value(files.clone())?;
    let tidy = |s: &str| s.replace("\r\n", "\n").trim().to_owned();
    let main = text::Edition::of(project).map(|e| e.main);
    // The same text can be translated in more than one way. A table has room
    // for one, so take the one that is used most, then the first.
    let mut ways: HashMap<String, Vec<(&str, usize)>> = HashMap::new();
    let mut done = BTreeSet::new();
    for e in project.entries.iter().filter(|e| !e.skip) {
        if e.translation.trim().is_empty() || e.translation == e.text {
            continue;
        }
        done.insert(e.file.as_str());
        let text = main.as_ref().and_then(|m| edition::exact(e, m));
        let all = ways.entry(tidy(text.unwrap_or(&e.text))).or_default();
        match all.iter_mut().find(|w| w.0 == e.translation) {
            Some(way) => way.1 += 1,
            None => all.push((&e.translation, 1)),
        }
    }
    let one = |text: &str| {
        let all = ways.get(&tidy(text))?;
        let most = all.iter().map(|w| w.1).max()?;
        all.iter().find(|w| w.1 == most).map(|w| w.0.to_owned())
    };
    let find = |text: &str| {
        one(text).or_else(|| {
            // A whole message, whose lines are translated one by one.
            let lines: Option<Vec<_>> = text
                .split('\n')
                .map(|s| {
                    if s.trim().is_empty() {
                        Some(String::new())
                    } else {
                        one(s)
                    }
                })
                .collect();
            lines.map(|l| l.join("\n"))
        })
    };
    // Labels of plugins are lines of the project and have their own translation.
    let labels: BTreeSet<&str> = project
        .entries
        .iter()
        .filter(|e| e.file == plugins::FILE)
        .filter_map(|e| e.loc[0].as_str())
        .collect();
    for (file, table) in &mut files {
        let settings = file == plugins::FILE;
        let all = std::mem::take(&mut table.cells).into_iter();
        table.cells = all
            .filter_map(|(place, text)| Some((find(&text)?, place)))
            .filter(|(text, place)| {
                let tag = place.contains(&format!("{INNER}<"));
                !(tag && text.contains(['<', '>'])
                    || settings
                        && (labels.contains(place.as_str())
                            || text.contains(['\u{2028}', '\u{2029}'])))
            })
            .map(|(text, place)| (place, text))
            .collect();
    }
    files.retain(|_, t| match &t.copy {
        Some(file) => done.contains(file.as_str()),
        None => !t.cells.is_empty(),
    });
    Ok(files)
}
