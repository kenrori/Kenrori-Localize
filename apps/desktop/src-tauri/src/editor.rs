use super::{areas, Library};
use localize_core::{qa, Entry, Qa};
use localize_store::{Bundle, Dictionary, Edit, Result};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use uuid::Uuid;

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum Command {
    Page {
        from: usize,
        query: String,
        todo: bool,
        area: Option<String>,
    },
    /// Counts for the whole project, for an editor that holds one page of it.
    Overview,
    /// Translates every line that repeats an already translated one.
    FillRepeats,
    QuickDraft {
        write: Option<(String, u64, String)>,
        discard: Option<bool>,
    },
    BackupLibrary,
    PrepareTranslation,
    Testing {
        proof: Option<(String, [bool; 4])>,
    },
    OcrDraft {
        digest: String,
        text: Option<String>,
    },
    Layers {
        digest: String,
        data: Option<Value>,
    },
    Save {
        edits: Vec<Edit>,
    },
    SegmentHistory {
        segment: String,
    },
    Mark {
        segment: String,
        star: bool,
        later: bool,
    },
    Activity,
    Checkpoint {
        auto: Option<bool>,
    },
    Revert {
        snapshot: Uuid,
    },
    Search {
        query: String,
        replacement: String,
        regex: bool,
        sensitive: bool,
        offset: usize,
    },
    Undo {
        /// Answer with the number of lines only, not with every line.
        brief: Option<bool>,
    },
    Dictionary {
        dictionary: Dictionary,
    },
    FindReviewed {
        query: String,
    },
    Memory {
        segment: String,
    },
}

pub fn redact(engine: &str, entries: &mut [Entry]) -> BTreeMap<String, Qa> {
    let mut notices = BTreeMap::new();
    for e in entries {
        crate::studio::annotate(e);
        if e.skip {
            continue;
        }
        let mut check = qa(engine, &e.text, &e.translation);
        if e.needs_review {
            check.warnings.push("Cần xem lại bản dịch cũ.".into())
        }
        if !check.errors.is_empty() || !check.warnings.is_empty() {
            notices.insert(e.id.clone(), check);
        }
    }
    notices
}
impl Library {
    pub fn editor(&mut self, id: Uuid, command: Command) -> Result<Value> {
        let rows = match command {
            Command::Page {
                from,
                query,
                todo,
                area,
            } => {
                let (mut entries, next) = self.0.page(id, from, &query, |e| {
                    (!todo || e.todo()) && area.as_ref().is_none_or(|a| areas::brief(e) == a)
                })?;
                let locales = self.0.studio(id)?.locales;
                let engine = self.0.engine(id)?;
                // The languages switched on for this project, beside each line.
                let others: BTreeMap<_, Vec<_>> = entries
                    .iter()
                    .map(|e| {
                        let row = locales.iter().filter_map(|lang| {
                            use crate::studio::{local, Local};
                            match local(&engine, e, lang)? {
                                Local::Line(s) => Some(json!([lang, s, ""])),
                                Local::Loose(s) => Some(json!([lang, s, "≈ "])),
                                Local::Differs(s) => Some(json!([lang, s, "⚠ "])),
                                Local::Untranslated(_) | Local::Above => None,
                            }
                        });
                        (e.id.clone(), row.collect())
                    })
                    .collect();
                let notices = redact(&engine, &mut entries);
                return Ok(
                    json!({"entries":entries,"notices":notices,"next":next,"others":others}),
                );
            }
            Command::Overview => {
                let mut areas = BTreeMap::from(
                    [areas::STORY, areas::INTERFACE, areas::OUTSIDE].map(|a| (a, [0, 0])),
                );
                self.0.each(id, |e| {
                    let n = areas.entry(areas::brief(e)).or_default();
                    n[0] += 1;
                    n[1] += usize::from(e.todo());
                })?;
                return Ok(json!({"areas":areas,"repeats":self.0.repeats(id)?.len()}));
            }
            Command::FillRepeats => {
                let edits = self.0.repeats(id)?;
                return Ok(json!(self.0.edit(id, &edits)?.len()));
            }
            Command::QuickDraft { write, discard } => {
                return self.0.quick_draft(id, write, discard.unwrap_or(false))
            }
            Command::BackupLibrary => {
                self.0.engine(id)?;
                return Ok(json!(self.0.backup_library()?));
            }
            Command::PrepareTranslation => return self.prepare_translation(id),
            Command::Testing { proof } => return self.testing(id, proof),
            Command::OcrDraft { digest, text } => {
                if digest.len() != 64
                    || !digest.bytes().all(|v| v.is_ascii_hexdigit())
                    || text.as_ref().is_some_and(|s| s.len() > 65536)
                {
                    return Err("Kiểm tra lại ảnh và độ dài văn bản OCR.".into());
                }
                return self.0.note(
                    id,
                    &format!("ocr/{digest}"),
                    text.map(Value::String).as_ref(),
                );
            }
            Command::Layers { digest, data } => {
                if digest.len() != 64
                    || !digest.bytes().all(|v| v.is_ascii_hexdigit())
                    || data.as_ref().is_some_and(|v| {
                        !v.is_array() || v.as_array().is_some_and(|a| a.len() > 250)
                    })
                {
                    return Err("Kiểm tra lại ảnh và số lớp.".into());
                }
                return self.0.note(id, &format!("layers/{digest}"), data.as_ref());
            }
            Command::FindReviewed { query } => {
                return Ok(json!(self.0.find_reviewed(id, &query)?))
            }
            Command::Memory { segment } => return Ok(json!(self.0.memory(id, &segment)?)),
            Command::Dictionary { dictionary } => {
                self.0.set_dictionary(id, &dictionary)?;
                return Ok(json!(dictionary));
            }
            Command::SegmentHistory { segment } => {
                return Ok(json!(self.0.segment_history(id, &segment)?))
            }
            Command::Mark {
                segment,
                star,
                later,
            } => {
                self.0.mark(id, &segment, star, later)?;
                return Ok(Value::Null);
            }
            Command::Activity => return self.0.activity(id),
            Command::Checkpoint { auto } => return self.0.checkpoint(id, auto),
            Command::Revert { snapshot } => {
                self.0.restore(id, snapshot)?;
                return Ok(Value::Null);
            }
            Command::Search {
                query,
                replacement,
                regex,
                sensitive,
                offset,
            } => return self.search(id, &query, &replacement, regex, sensitive, offset),
            Command::Undo { brief } => {
                let rows = self.0.undo(id)?;
                if brief == Some(true) {
                    return Ok(json!(rows.len()));
                }
                rows
            }
            Command::Save { edits } => self.0.edit(id, &edits)?,
        };
        self.changes(id, rows)
    }
    pub fn export_rows(&self, id: Uuid) -> Result<Vec<u8>> {
        Ok(serde_json::to_vec_pretty(&self.0.export(id)?)?)
    }
    pub fn exchange_preview(&mut self, id: Uuid, bytes: &[u8]) -> Result<Value> {
        if let Ok(incoming) = serde_json::from_slice::<Bundle>(bytes) {
            if incoming.project_id == id && incoming.schema == 1 {
                let current = self.0.export(id)?;
                if current.source != incoming.source || current.target != incoming.target {
                    return Err("Sai cặp ngôn ngữ.".into());
                }
                let map: BTreeMap<_, _> = current.rows.iter().map(|r| (&r.id, r)).collect();
                let mut conflicts = Vec::new();
                for row in &incoming.rows {
                    if let Some(pc) = map.get(&row.id) {
                        if pc.revision != row.revision || pc.text != row.text {
                            conflicts.push(json!({"id":row.id,"original":pc.text,"external":row.text,"pc":pc.translation,"incoming":row.translation,"revision":pc.revision,"old":row.revision}));
                        }
                    }
                }
                if !conflicts.is_empty() {
                    return Ok(json!({"conflicts":conflicts}));
                }
            }
        }
        self.import_rows(id, bytes)
    }
    pub fn import_rows(&mut self, id: Uuid, bytes: &[u8]) -> Result<Value> {
        if bytes.iter().find(|b| !b.is_ascii_whitespace()) != Some(&b'{') {
            return Err("Tệp cũ hoặc CSV thiếu bằng chứng UUID, nguyên văn và revision. Hãy dùng JSON đã xuất từ dự án.".into());
        }
        let bundle: Bundle = serde_json::from_slice(bytes)?;
        let rows = self.0.exchange(id, &bundle)?;
        self.changes(id, rows)
    }
    pub(crate) fn changes(&self, id: Uuid, mut rows: Vec<Entry>) -> Result<Value> {
        let notices = redact(&self.0.engine(id)?, &mut rows);
        Ok(json!({"rows":rows,"notices":notices}))
    }
}
impl Library {
    fn search(
        &self,
        id: Uuid,
        query: &str,
        replacement: &str,
        regex: bool,
        sensitive: bool,
        offset: usize,
    ) -> Result<Value> {
        if query.is_empty() || query.len() > 512 || replacement.len() > 2048 {
            return Err("Kiểm tra độ dài từ khóa và bản thay thế.".into());
        }
        let pattern = if regex {
            query.to_owned()
        } else {
            regex::escape(query)
        };
        let re = regex::RegexBuilder::new(&pattern)
            .size_limit(1024 * 1024)
            .case_insensitive(!sensitive)
            .build()?;
        if re.is_match("") {
            return Err("Biểu thức không được khớp chuỗi trống.".into());
        }
        let p = self.0.project(id)?;
        let mut found = 0;
        let mut matches = Vec::new();
        let mut edits = Vec::new();
        let mut volume = 0;
        let mut too_many = false;
        for e in p.entries {
            if e.skip {
                continue;
            }
            let hit = re.is_match(&e.translation);
            if !hit && !re.is_match(&e.text) && !re.is_match(&e.speaker) {
                continue;
            }
            let mut reason = if e.reviewed {
                "Đã duyệt"
            } else if !hit {
                "Khớp nguyên văn hoặc người nói"
            } else {
                ""
            };
            let mut after = String::new();
            if reason.is_empty() {
                let mut pos = 0;
                for cap in re.captures_iter(&e.translation) {
                    let m = cap.get(0).unwrap();
                    after.push_str(&e.translation[pos..m.start()]);
                    if regex {
                        cap.expand(replacement, &mut after)
                    } else {
                        after.push_str(replacement)
                    }
                    pos = m.end();
                    if after.len() > 64 * 1024 || m.is_empty() {
                        reason = "Chuỗi quá dài hoặc khớp rỗng";
                        break;
                    }
                }
                after.push_str(&e.translation[pos..]);
                if e.translation == after {
                    reason = "Giữ nguyên"
                } else if after.trim().is_empty()
                    || !qa(&p.engine, &e.text, &after).errors.is_empty()
                {
                    reason = "Trống hoặc lỗi QA"
                }
            }
            if found >= offset && matches.len() < 60 {
                matches.push(json!({"id":e.id,"file":e.file,"source":e.text,"old":e.translation,"after":after,"reason":reason}));
            }
            found += 1;
            if reason.is_empty() {
                volume += after.len() + e.id.len();
                if volume > 16 * 1024 * 1024 {
                    too_many = true;
                    continue;
                }
                edits.push(Edit {
                    id: e.id,
                    revision: e.revision,
                    translation: after,
                    reviewed: false,
                });
            }
        }
        if too_many {
            return Err("Kết quả quá lớn. Hãy thu hẹp tìm kiếm.".into());
        }
        Ok(json!({"found":found,"matches":matches,"edits":edits}))
    }
}
