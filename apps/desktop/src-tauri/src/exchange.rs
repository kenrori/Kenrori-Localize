//! Offline exchange in a constrained round-trip profile. The store rechecks each key, revision and source.
use crate::Library;
use localize_store::{Bundle, Result, Row};
use roxmltree::{Document, Node};
use std::io::{Cursor, Read, Write};
use uuid::Uuid;
use zip::{write::SimpleFileOptions, ZipArchive, ZipWriter};

const HEAD: [&str; 7] = [
    "project_id",
    "source_lang",
    "target_lang",
    "segment",
    "revision",
    "source",
    "translation",
];
const BAD: &str = "Không đúng mẫu xuất Kenrori, có công thức hoặc thiếu thông tin nhận dạng.";
const LIMIT: usize = 96 * 1024 * 1024;
fn esc(s: &str) -> Result<String> {
    if s.chars()
        .any(|c| c < ' ' && !matches!(c, '\t' | '\r' | '\n'))
    {
        return Err("Ký tự không tương thích XML. Hãy dùng JSON.".into());
    }
    Ok(s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\r', "&#13;")
        .replace('\n', "&#10;")
        .replace('\t', "&#9;"))
}
fn field(s: &str) -> String {
    if s.starts_with(['\'', '\r', '\t', '\n'])
        || s.trim_start()
            .starts_with(['=', '+', '-', '@', '＝', '＋', '－', '＠'])
    {
        format!("'{s}")
    } else {
        s.into()
    }
}
fn records(b: &Bundle) -> impl Iterator<Item = [String; 7]> + '_ {
    std::iter::once(HEAD.map(String::from)).chain(b.rows.iter().map(|r| {
        [
            b.project_id.to_string(),
            b.source.clone(),
            b.target.clone(),
            r.id.clone(),
            r.revision.to_string(),
            r.text.clone(),
            r.translation.clone(),
        ]
    }))
}
fn csv_out(b: &Bundle) -> Result<Vec<u8>> {
    let mut w = csv::Writer::from_writer(vec![239, 187, 191]);
    for record in records(b) {
        w.write_record(record.iter().map(|s| field(s)))?;
    }
    Ok(w.into_inner()?)
}
fn excel(b: &Bundle) -> Result<Vec<u8>> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let mut put = |name: &str, data: &str| -> Result<()> {
        zip.start_file(name, SimpleFileOptions::default())?;
        zip.write_all(data.as_bytes())?;
        Ok(())
    };
    put(
        "[Content_Types].xml",
        r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/></Types>"#,
    )?;
    put(
        "_rels/.rels",
        r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#,
    )?;
    put(
        "xl/workbook.xml",
        r#"<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Kenrori" sheetId="1" r:id="rId1"/></sheets></workbook>"#,
    )?;
    put(
        "xl/_rels/workbook.xml.rels",
        r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/></Relationships>"#,
    )?;
    let mut sheet = String::from(
        r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetViews><sheetView workbookViewId="0"><pane ySplit="1" topLeftCell="A2" state="frozen"/></sheetView></sheetViews><cols><col min="1" max="5" width="14" hidden="1" customWidth="1"/><col min="6" max="7" width="60" customWidth="1"/></cols><sheetData>"#,
    );
    for (i, row) in records(b).enumerate() {
        sheet += &format!("<row r=\"{}\">", i + 1);
        for (letter, s) in ('A'..='G').zip(row) {
            if s.encode_utf16().count() > 32767 {
                return Err("Ô Excel quá dài, hãy dùng JSON.".into());
            }
            sheet += &format!(
                r#"<c r="{letter}{}" t="inlineStr"><is><t xml:space="preserve">{}</t></is></c>"#,
                i + 1,
                esc(&s)?
            );
        }
        sheet += "</row>";
        if sheet.len() > LIMIT - 100 {
            return Err("Bảng lớn hơn 96 MiB, hãy dùng JSON hoặc CSV.".into());
        }
    }
    sheet += "</sheetData></worksheet>";
    put("xl/worksheets/sheet1.xml", &sheet)?;
    Ok(zip.finish()?.into_inner())
}
fn catalog(b: &Bundle, xlf: bool) -> Result<Vec<u8>> {
    let (src, tgt, id) = (esc(&b.source)?, esc(&b.target)?, b.project_id);
    let mut out = if xlf {
        format!(
            r#"<xliff version="1.2" xmlns="urn:oasis:names:tc:xliff:document:1.2"><file original="{id}" datatype="plaintext" source-language="{src}" target-language="{tgt}"><body>"#
        )
    } else {
        format!(
            r#"<tmx version="1.4"><header creationtool="Kenrori" creationtoolversion="0.4" segtype="sentence" o-tmf="Kenrori" adminlang="vi" srclang="{src}" datatype="PlainText"><prop type="x-project">{id}</prop><prop type="x-target">{tgt}</prop></header><body>"#
        )
    };
    for r in &b.rows {
        let (k, n, s, t) = (esc(&r.id)?, r.revision, esc(&r.text)?, esc(&r.translation)?);
        if xlf {
            out += &format!(
                r#"<trans-unit id="{k}" resname="{n}" xml:space="preserve"><source>{s}</source><target>{t}</target></trans-unit>"#
            )
        } else {
            out += &format!(
                r#"<tu tuid="{k}"><prop type="x-revision">{n}</prop><tuv xml:lang="{src}"><seg>{s}</seg></tuv><tuv xml:lang="{tgt}"><seg>{t}</seg></tuv></tu>"#
            )
        }
    }
    out += if xlf {
        "</body></file></xliff>"
    } else {
        "</body></tmx>"
    };
    Ok(out.into_bytes())
}
fn xml(s: &str) -> Result<Document<'_>> {
    Ok(Document::parse_with_options(
        s,
        roxmltree::ParsingOptions {
            nodes_limit: 4_000_000,
            ..Default::default()
        },
    )?)
}
fn child<'a, 'b>(n: Node<'a, 'b>, k: &str) -> Result<Node<'a, 'b>> {
    let mut children = n.children().filter(|c| c.has_tag_name(k));
    let node = children.next().ok_or(BAD)?;
    if children.next().is_some() {
        return Err(BAD.into());
    }
    Ok(node)
}
fn val(n: Node) -> Result<String> {
    if n.children().any(|c| !c.is_text()) {
        return Err(BAD.into());
    }
    Ok(n.text().unwrap_or_default().into())
}
fn prop(n: Node, key: &str) -> Result<String> {
    val(n
        .children()
        .find(|c| c.has_tag_name("prop") && c.attribute("type") == Some(key))
        .ok_or(BAD)?)
}
fn read_catalog(raw: &[u8], xlf: bool) -> Result<Bundle> {
    let doc = xml(std::str::from_utf8(raw)?)?;
    let root = doc.root_element();
    let (id, source, target, body) = if xlf {
        let f = child(root, "file")?;
        (
            f.attribute("original").ok_or(BAD)?.to_string(),
            f.attribute("source-language").ok_or(BAD)?.to_string(),
            f.attribute("target-language").ok_or(BAD)?.to_string(),
            child(f, "body")?,
        )
    } else {
        let h = child(root, "header")?;
        (
            prop(h, "x-project")?,
            h.attribute("srclang").ok_or(BAD)?.into(),
            prop(h, "x-target")?,
            child(root, "body")?,
        )
    };
    let mut rows = vec![];
    for r in body.children().filter(Node::is_element) {
        let row = if xlf && r.has_tag_name("trans-unit") {
            Row {
                id: r.attribute("id").ok_or(BAD)?.into(),
                revision: r.attribute("resname").ok_or(BAD)?.parse()?,
                text: val(child(r, "source")?)?,
                translation: val(child(r, "target")?)?,
            }
        } else if !xlf && r.has_tag_name("tu") {
            let seg = |lang: &str| -> Result<String> {
                let mut nodes = r.children().filter(|c| {
                    c.has_tag_name("tuv")
                        && c.attribute(("http://www.w3.org/XML/1998/namespace", "lang"))
                            == Some(lang)
                });
                let node = nodes.next().ok_or(BAD)?;
                if nodes.next().is_some() {
                    return Err(BAD.into());
                }
                val(child(node, "seg")?)
            };
            Row {
                id: r.attribute("tuid").ok_or(BAD)?.into(),
                revision: prop(r, "x-revision")?.parse()?,
                text: seg(&source)?,
                translation: seg(&target)?,
            }
        } else {
            return Err(BAD.into());
        };
        rows.push(row)
    }
    Ok(Bundle {
        schema: 1,
        project_id: id.parse()?,
        source,
        target,
        rows,
    })
}
fn read_sheet(raw: &[u8]) -> Result<Vec<Vec<String>>> {
    let mut zip = ZipArchive::new(Cursor::new(raw))?;
    let has_shared = zip.index_for_name("xl/sharedStrings.xml").is_some();
    let mut part = |name: &str| -> Result<String> {
        let mut s = String::new();
        zip.by_name(name)?
            .take(LIMIT as u64 + 1)
            .read_to_string(&mut s)?;
        if s.len() > LIMIT {
            return Err(BAD.into());
        }
        Ok(s)
    };
    let mut strings = Vec::new();
    if has_shared {
        let shared = part("xl/sharedStrings.xml")?;
        for n in xml(&shared)?
            .root_element()
            .children()
            .filter(|c| c.has_tag_name("si"))
        {
            strings.push(val(child(n, "t")?)?)
        }
    }
    let sheet = part("xl/worksheets/sheet1.xml")?;
    let doc = xml(&sheet)?;
    let mut lines = vec![];
    let mut budget = LIMIT;
    for row in child(doc.root_element(), "sheetData")?
        .children()
        .filter(|c| c.has_tag_name("row"))
    {
        let mut line = vec![];
        for c in row.children().filter(Node::is_element) {
            if !c.has_tag_name("c")
                || c.children().any(|n| n.has_tag_name("f"))
                || c.attribute("r").and_then(|v| v.chars().next()) != ('A'..='G').nth(line.len())
            {
                return Err(BAD.into());
            }
            let text = match c.attribute("t") {
                _ if line.len() == 6 && !c.children().any(|n| n.is_element()) => String::new(),
                Some("inlineStr") => val(child(child(c, "is")?, "t")?)?,
                Some("s") => strings
                    .get(val(child(c, "v")?)?.parse::<usize>()?)
                    .ok_or(BAD)?
                    .clone(),
                Some("str" | "n") | None => val(child(c, "v")?)?,
                _ => return Err(BAD.into()),
            };
            budget = budget.checked_sub(text.len()).ok_or(BAD)?;
            line.push(text);
        }
        if line.len() == 6 {
            line.push(String::new())
        }
        lines.push(line)
    }
    Ok(lines)
}
fn table(rows: Vec<Vec<String>>) -> Result<Bundle> {
    if rows.len() < 2 || rows[0] != HEAD {
        return Err(BAD.into());
    }
    let [id, source, target, ..] = rows[1].as_slice() else {
        return Err(BAD.into());
    };
    let mut b = Bundle {
        schema: 1,
        project_id: id.parse()?,
        source: source.clone(),
        target: target.clone(),
        rows: vec![],
    };
    for r in rows {
        if r == HEAD && b.rows.is_empty() {
            continue;
        }
        let [id, src, tgt, key, revision, text, translation] = r.as_slice() else {
            return Err(BAD.into());
        };
        if id != &b.project_id.to_string() || src != &b.source || tgt != &b.target {
            return Err(BAD.into());
        }
        b.rows.push(Row {
            id: key.clone(),
            revision: revision.parse()?,
            text: text.clone(),
            translation: translation.clone(),
        })
    }
    Ok(b)
}
impl Library {
    pub fn export_format(&self, id: Uuid, ext: &str) -> Result<Vec<u8>> {
        let b = self.0.export(id)?;
        match ext {
            "csv" => csv_out(&b),
            "xlsx" => excel(&b),
            "xliff" | "xlf" => catalog(&b, true),
            "tmx" => catalog(&b, false),
            "json" => self.export_rows(id),
            _ => Err(BAD.into()),
        }
    }
    pub fn import_format(&mut self, id: Uuid, ext: &str, raw: &[u8]) -> Result<serde_json::Value> {
        let b = match ext {
            "csv" => {
                let mut reader = csv::ReaderBuilder::new()
                    .has_headers(false)
                    .from_reader(raw);
                let rows = reader
                    .records()
                    .map(|r| {
                        Ok(r?
                            .iter()
                            .map(|s| match s.strip_prefix('\'') {
                                Some(t) if field(t) == s => t.into(),
                                _ => s.into(),
                            })
                            .collect())
                    })
                    .collect::<Result<Vec<_>>>()?;
                table(rows)?
            }
            "xlsx" => table(read_sheet(raw)?)?,
            "xliff" | "xlf" => read_catalog(raw, true)?,
            "tmx" => read_catalog(raw, false)?,
            "json" => return self.exchange_preview(id, raw),
            _ => return Err(BAD.into()),
        };
        if b.rows.iter().any(|r| r.translation.trim().is_empty()) {
            let current = self.0.export(id)?;
            let by_id: std::collections::HashMap<_, _> =
                current.rows.iter().map(|r| (&r.id, r)).collect();
            if b.rows.iter().any(|r| {
                r.translation.trim().is_empty()
                    && by_id
                        .get(&r.id)
                        .is_some_and(|old| !old.translation.is_empty())
            }) {
                return Err("Tệp nhập làm mất bản dịch. Hãy xóa câu trong trình biên tập.".into());
            }
        }
        self.exchange_preview(id, &serde_json::to_vec(&b)?)
    }
}
