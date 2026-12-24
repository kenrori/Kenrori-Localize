use super::*;
use localize_store::Studio;
use serde_json::{json, Value};

fn compatible(a: &Entry, b: &Entry) -> bool {
    !a.skip
        && !b.skip
        && a.id == b.id
        && a.file == b.file
        && a.kind == b.kind
        && a.speaker == b.speaker
        && a.loc == b.loc
        && !a.loc.is_null()
        && a.extra.get("context") == b.extra.get("context")
        && a.extra.get("object_id") == b.extra.get("object_id")
        && localize_core::qa("", &a.text, &b.text).errors.is_empty()
}
/// A line in a language that comes with the game.
pub(crate) enum Local<'a> {
    Line(&'a str),
    /// The message is split up in another way, so this may be the next line.
    Loose(&'a str),
    /// This version has fewer lines. The ones above hold the text.
    Above,
    Differs(&'a str),
    /// The file of this language still has text in the source language.
    Untranslated(&'a str),
}
/// Judged on reading, so projects from older versions gain from better rules.
pub(crate) fn local<'a>(engine: &str, e: &'a Entry, lang: &str) -> Option<Local<'a>> {
    use localize_core::{shipped, Shipped};
    let find = |key: &str| e.extra.get(key)?.get(lang)?.as_str();
    let loose = find("parallel_loose");
    let text = loose
        .or_else(|| find("parallel"))
        .or_else(|| find("parallel_warning"))?;
    if text.is_empty() {
        return loose.map(|_| Local::Above);
    }
    Some(match shipped(engine, lang, &e.text, text) {
        Shipped::Untranslated => Local::Untranslated(text),
        _ if loose.is_some() => Local::Loose(text),
        Shipped::Differs => Local::Differs(text),
        Shipped::Usable => Local::Line(text),
    })
}
/// Languages of the game that this line has text for.
pub(crate) fn local_languages(e: &Entry) -> impl Iterator<Item = &String> {
    ["parallel", "parallel_loose", "parallel_warning"]
        .into_iter()
        .filter_map(|key| e.extra.get(key)?.as_object())
        .flat_map(|m| m.keys())
}
fn category(e: &Entry) -> &'static str {
    let file = e.file.to_lowercase();
    if e.skip {
        return "Kỹ thuật";
    }
    if matches!(e.kind.as_str(), "dialogue" | "message_literal") {
        return "Hội thoại";
    }
    if e.kind == "choice" {
        return "Lựa chọn";
    }
    if e.kind == "description" || e.id.ends_with("/description") || e.id.ends_with("/profile") {
        return "Mô tả";
    }
    if file.contains("actors.") || e.kind == "name" {
        return "Nhân vật";
    }
    if file.contains("skill") {
        return "Kỹ năng";
    }
    if file.contains("quest") || file.contains("mission") {
        return "Nhiệm vụ";
    }
    if ["items.", "weapons.", "armors."]
        .iter()
        .any(|s| file.contains(s))
    {
        return "Vật phẩm";
    }
    "Giao diện"
}
pub fn annotate(e: &mut Entry) {
    let category = category(e);
    let area = crate::areas::area(e);
    let hint = crate::editions::menu(&e.text);
    let scene = e.extra.remove("scene");
    e.loc = Value::Null;
    e.extra.clear();
    if let Some(hint) = hint {
        e.extra.insert("menuHint".into(), json!(hint));
    }
    if let Some(info) = scene {
        e.extra.insert("scene".into(), info);
    }
    e.extra.insert("category".into(), json!(category));
    e.extra.insert("area".into(), json!(area));
}
impl Library {
    pub fn configure(&mut self, id: Uuid, config: Studio) -> Result<()> {
        let engine = self.0.engine(id)?;
        for r in &config.references {
            if self.0.engine(*r)? != engine {
                return Err("Cần bản tham khảo cùng engine.".into());
            }
        }
        if config.switchable && !matches!(engine.as_str(), "renpy" | "rpgmaker_mv" | "rpgmaker_mz")
        {
            return Err("Engine chưa hỗ trợ chuyển trong game.".into());
        }
        if !config.slot.is_empty()
            && (!matches!(engine.as_str(), "rpgmaker_mv" | "rpgmaker_mz")
                || !crate::valid_language(&config.slot))
        {
            return Err("Engine này không có thư mục ngôn ngữ để thay.".into());
        }
        self.0.set_studio(id, config)
    }
    pub fn studio(&self, id: Uuid, entries: &[Entry]) -> Result<Value> {
        let mut config = self.0.studio(id)?;
        config.references.retain(|r| self.0.engine(*r).is_ok());
        let mut refs = vec![];
        let engine = self.0.engine(id)?;
        let mut locales = std::collections::BTreeSet::new();
        for e in entries {
            for lang in local_languages(e) {
                if !locales.contains(lang) {
                    locales.insert(lang.clone());
                }
            }
        }
        for lang in &config.locales {
            let mut rows = BTreeMap::new();
            let mut conflicts = BTreeMap::new();
            // What to know about a cell, above all why it has no text.
            let mut notes = BTreeMap::new();
            // Text left in the source language, where it is not the same as the line.
            let mut kept = BTreeMap::new();
            for e in entries {
                match local(&engine, e, lang) {
                    Some(Local::Line(s)) => _ = rows.insert(&e.id, s),
                    Some(Local::Differs(s)) => _ = conflicts.insert(&e.id, s),
                    Some(Local::Loose(s)) => {
                        rows.insert(&e.id, s);
                        notes.insert(&e.id, "loose");
                    }
                    Some(Local::Untranslated(s)) => {
                        notes.insert(&e.id, "source");
                        if s.trim() != e.text.trim() {
                            kept.insert(&e.id, s);
                        }
                    }
                    Some(Local::Above) => _ = notes.insert(&e.id, "above"),
                    None => {}
                }
            }
            refs.push(json!({"language":lang,"id":format!("local-{lang}"),"rows":rows,"conflicts":conflicts,"notes":notes,"kept":kept,"match":"Cùng trường dữ liệu"}));
        }
        let family = self.0.editions(id)?;
        for other in &config.references {
            let sibling = family.iter().any(|(key, _)| *key == other.to_string());
            let Ok(p) = self.0.project(*other) else {
                continue;
            };
            if p.engine != self.0.engine(id)? {
                continue;
            }
            let by_id: BTreeMap<_, _> = p.entries.iter().map(|r| (&r.id, r)).collect();
            let mut rows = BTreeMap::new();
            for e in entries {
                if let Some(b) = by_id.get(&e.id).filter(|b| compatible(e, b)) {
                    if !sibling {
                        rows.insert(&e.id, &b.text);
                    } else if b.text == e.text
                        && b.reviewed
                        && !b.needs_review
                        && !b.translation.trim().is_empty()
                        && localize_core::qa(&p.engine, &e.text, &b.translation)
                            .errors
                            .is_empty()
                    {
                        rows.insert(&e.id, &b.translation);
                    }
                }
            }
            let mut conflicts = BTreeMap::new();
            for e in entries {
                if let Some(b) = by_id.get(&e.id) {
                    if !rows.contains_key(&e.id)
                        && (!sibling || !b.translation.is_empty())
                        && e.kind == b.kind
                        && e.file == b.file
                        && !b.skip
                    {
                        conflicts.insert(&e.id, if sibling { &b.translation } else { &b.text });
                    }
                }
            }
            refs.push(json!({"language":if sibling{p.target_lang}else{p.source_lang},"id":other,"rows":rows,"conflicts":conflicts,"match":"Khớp vị trí và ngữ cảnh"}));
        }
        for column in &mut refs {
            let matches = column["rows"].as_object().map_or(0, |m| m.len());
            let conflicts = column["conflicts"].as_object().map_or(0, |m| m.len());
            let total = entries
                .iter()
                .filter(|e| !e.skip && !e.text.trim().is_empty())
                .count();
            column["stats"] = json!([
                matches,
                conflicts,
                total.saturating_sub(matches + conflicts)
            ]);
        }
        refs.sort_by_key(|c| {
            config
                .priority
                .iter()
                .position(|x| c["id"] == *x)
                .unwrap_or(usize::MAX)
        });
        Ok(
            json!({"coverage":crate::editions::report(&engine,entries,&locales),"editions":self.0.editions(id)?,"flags":self.0.flags(id)?,"settings":config,"locales":locales,"columns":refs,"pending":self.0.pending(id)?}),
        )
    }
    pub fn queue(&mut self, id: Uuid, keys: Vec<String>) -> Result<usize> {
        self.0.queue(id, &keys)
    }
    pub fn finish(&mut self, id: Uuid, e: &Entry, value: &str) -> Result<Value> {
        let saved = self.0.complete(id, e, value)?;
        self.changes(id, vec![saved])
    }
    pub fn task(
        &self,
        id: Uuid,
        segment: Option<&str>,
        revision: Option<u64>,
        context: bool,
    ) -> Result<crate::cloud::Task> {
        let (engine, source, target) = self.0.languages(id)?;
        let entry = match segment {
            Some(key) => self.0.row(id, key)?,
            None => self.0.next(id)?.ok_or("Hàng đợi trống.")?,
        };
        if entry.skip || segment.is_some() && revision != Some(entry.revision) {
            return Err("Câu đã thay đổi.".into());
        }
        let mut extra = Value::Null;
        if context {
            let mut settings = self.0.studio(id)?;
            let mut terms = settings.shared;
            let dict = self.0.dictionary(id)?;
            terms.extend(dict.terms);
            terms.extend(dict.pronouns);
            terms.retain(|k, _| entry.text.contains(k));
            settings.characters.retain(|name, p| {
                p.portrait.clear();
                name == &entry.speaker || entry.text.contains(name)
            });
            let mut sources = vec![];

            for lang in &settings.locales {
                if let Some(Local::Line(s)) = local(&engine, &entry, lang) {
                    sources.push((format!("local-{lang}"), lang.clone(), s.to_owned()));
                }
            }
            let family = self.0.editions(id)?;
            for r in &settings.references {
                if let Ok(b) = self.0.row(*r, &entry.id) {
                    if compatible(&entry, &b) {
                        let (other, lang, target) = self.0.languages(*r)?;
                        if family.iter().any(|(key, _)| *key == r.to_string()) {
                            if b.text == entry.text
                                && b.reviewed
                                && !b.needs_review
                                && !b.translation.trim().is_empty()
                                && localize_core::qa(&engine, &b.text, &b.translation)
                                    .errors
                                    .is_empty()
                            {
                                sources.push((r.to_string(), target, b.translation));
                            }
                        } else if other == engine {
                            sources.push((r.to_string(), lang, b.text));
                        }
                    }
                }
            }
            sources.sort_by_key(|(key, _, _)| {
                settings
                    .priority
                    .iter()
                    .position(|x| x == key)
                    .unwrap_or(usize::MAX)
            });
            let order: Vec<_> = sources
                .iter()
                .map(|(_, lang, text)| json!([lang, text]))
                .collect();
            let lines = self
                .0
                .neighbours(id, &entry)?
                .into_iter()
                .take_while(|r| !settings.spoiler_safe || r.id != entry.id)
                .filter(|r| {
                    r.id != entry.id
                        && r.extra.get("scene").and_then(|v| v.get("label"))
                            == entry.extra.get("scene").and_then(|v| v.get("label"))
                })
                .map(|r| json!([r.speaker, r.text]))
                .collect::<Vec<_>>();
            let speech: Vec<_> = self
                .0
                .speech(id, &entry, settings.rules)?
                .into_iter()
                .map(|r| json!({"from":r.from,"to":r.to,"address":r.address}))
                .collect();
            let roles = sources
                .iter()
                .filter_map(|(key, lang, _)| settings.roles.get(key).map(|s| json!([lang, s])))
                .collect::<Vec<_>>();
            extra = json!({"tone":settings.emotion,"referenceRoles":roles,"story":if settings.spoiler_safe {""} else {&settings.story},"speech":speech,"referencePriority":order,"speaker":entry.speaker,"nearby":lines,"glossary":terms,"characters":settings.characters,"style":settings.prompt});
            if settings.examples && extra.to_string().len() < 27000 {
                extra["reviewedStyleExamples"] = json!(self.0.examples(id, &entry)?);
            }
            if extra.to_string().len() > 32768 {
                return Err("Ngữ cảnh quá dài.".into());
            }
        }
        Ok(crate::cloud::Task {
            engine,
            source,
            target,
            entry,
            extra,
        })
    }
}
impl Library {
    pub fn audit(&self, id: Uuid) -> Result<Value> {
        let p = self.0.project(id)?;
        let config = self.0.studio(id)?;
        let mut terms = config.shared;
        terms.extend(self.0.dictionary(id)?.terms);
        terms.extend(
            config
                .characters
                .into_iter()
                .filter_map(|(k, c)| (!c.name.is_empty()).then_some((k, c.name))),
        );
        let mut names = BTreeMap::<&str, std::collections::BTreeSet<&str>>::new();
        for e in &p.entries {
            if category(e) == "Nhân vật" && !e.translation.is_empty() {
                names.entry(&e.text).or_default().insert(&e.translation);
            }
        }
        let mut report = vec![];
        for e in &p.entries {
            if e.skip || e.translation.is_empty() {
                continue;
            }
            let qa = localize_core::qa(&p.engine, &e.text, &e.translation);
            let mut warnings = qa.warnings;
            if e.needs_review {
                warnings.push("Cần xem lại".into())
            }
            if p.target_lang.starts_with("vi")
                && e.translation
                    .chars()
                    .any(|c| matches!(c,'\u{3040}'..='\u{30ff}'|'\u{3400}'..='\u{9fff}'))
            {
                warnings.push("Còn chữ Nhật hoặc Trung".into())
            }
            let lower = e.translation.to_lowercase();
            if [
                "here is",
                "here's",
                "translation:",
                "bản dịch:",
                "ghi chú:",
                "giải thích:",
            ]
            .iter()
            .any(|v| lower.contains(v))
            {
                warnings.push("Có thể chứa lời dẫn của AI".into())
            }
            if names.get(e.text.as_str()).is_some_and(|set| set.len() > 1) {
                warnings.push("Tên có nhiều bản dịch".into())
            }
            for (s, t) in &terms {
                if !s.is_empty() && e.text.contains(s) && !e.translation.contains(t) {
                    warnings.push(format!("Đối chiếu {s} → {t}"))
                }
            }
            let score = 100_usize.saturating_sub(qa.errors.len() * 50 + warnings.len() * 15);
            warnings.extend(qa.errors);
            if !warnings.is_empty() {
                report.push(json!({"id":e.id,"score":score,"warnings":warnings}))
            }
        }
        report.sort_by_key(|row| row["score"].as_u64());
        Ok(json!(report))
    }
}
