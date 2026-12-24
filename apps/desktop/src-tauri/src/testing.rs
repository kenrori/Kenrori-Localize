//! Offline checks. Runtime claims are always user observations for one exact revision.
use super::*;
use localize_core::qa;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

fn eligible(e: &Entry) -> bool {
    !e.skip && !e.text.trim().is_empty()
}

impl Library {
    pub fn prepare_translation(&mut self, id: Uuid) -> Result<Value> {
        let p = self.0.project(id)?;
        let mut cfg = self.0.studio(id)?;
        let mut counts = BTreeMap::<String, usize>::new();
        let mut actors = BTreeMap::<String, usize>::new();
        for e in p.entries.iter().filter(|e| eligible(e)) {
            let speaker = e.speaker.trim();
            if !speaker.is_empty()
                && speaker.len() <= 120
                && !speaker.chars().any(char::is_control)
                && !matches!(speaker, "__proto__" | "prototype" | "constructor")
            {
                *actors.entry(speaker.into()).or_default() += 1;
            }
            if let Some(cols) = e.extra.get("parallel").and_then(Value::as_object) {
                for (lang, t) in cols {
                    if valid_language(lang)
                        && !lang.eq_ignore_ascii_case(&p.source_lang)
                        && !lang.eq_ignore_ascii_case(&p.target_lang)
                        && t.as_str().is_some_and(|s| {
                            !s.trim().is_empty() && qa(&p.engine, &e.text, s).errors.is_empty()
                        })
                    {
                        *counts.entry(lang.clone()).or_default() += 1;
                    }
                }
            }
        }
        let mut actors: Vec<_> = actors.into_iter().collect();
        actors.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        for (name, _) in actors.into_iter().take(200) {
            cfg.characters.entry(name).or_default();
        }
        let mut counts: Vec<_> = counts.into_iter().collect();
        counts.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        for (code, _) in counts {
            if cfg.locales.len() + cfg.references.len() >= 5 {
                break;
            }
            if !cfg.locales.contains(&code) {
                cfg.locales.push(code);
            }
        }
        let result = json!({"characters":cfg.characters.len(),"locales":cfg.locales});
        self.0.checkpoint(id, None)?;
        self.configure(id, cfg)?;
        self.0.checkpoint(id, Some(true))?;
        Ok(result)
    }
    pub fn testing(&self, id: Uuid, proof: Option<(String, [bool; 4])>) -> Result<Value> {
        let p = self.0.project(id)?;
        let fingerprint = format!("{:x}", Sha256::digest(serde_json::to_vec(&p)?));
        let value = if let Some((revision, stages)) = proof {
            if revision != fingerprint || stages.windows(2).any(|a| !a[0] && a[1]) {
                return Err("Hãy kiểm tra lại đúng bản dịch và thứ tự các bước.".into());
            }
            Some(json!({"digest":revision,"stages":stages}))
        } else {
            None
        };
        let note = self.0.note(id, "playtest", value.as_ref())?;
        let stages = if note["digest"] == fingerprint {
            serde_json::from_value(note["stages"].clone())?
        } else {
            [false; 4]
        };
        let mut files = BTreeSet::new();
        let mut counts = BTreeMap::new();
        let mut same = BTreeMap::new();
        let mut variants = BTreeSet::new();
        let mut missing = 0;
        let mut done = 0;
        let mut reviewed = 0;
        let mut warnings = 0;
        let mut errors = 0;
        let mut long = 0;
        let mut flags = vec![];
        let mut sample = |e: &Entry, message: &str| {
            if flags.len() < 150 {
                flags.push(json!({"id":e.id,"file":e.file,"message":message}))
            }
        };
        for e in p.entries.iter().filter(|e| eligible(e)) {
            files.insert(&e.file);
            *counts.entry(&e.kind).or_insert(0usize) += 1;
            if e.translation.trim().is_empty() {
                missing += 1;
                continue;
            }
            let check = qa(&p.engine, &e.text, &e.translation);
            if e.needs_review || !check.errors.is_empty() {
                errors += 1;
                sample(e, "Cần xem lại hoặc có lỗi mã điều khiển");
                continue;
            }
            done += 1;
            reviewed += usize::from(e.reviewed);
            let key = (&e.file, &e.kind, &e.speaker, &e.text);
            if same
                .insert(key, &e.translation)
                .is_some_and(|s| s != &e.translation)
            {
                variants.insert(key);
                sample(e, "Cùng ngữ cảnh có nhiều bản dịch")
            }
            let risky = e.translation.lines().count() > 4
                || e.translation.lines().any(|s| s.chars().count() > 64);
            if risky && matches!(e.kind.as_str(), "dialogue" | "message_literal" | "choice") {
                long += 1;
                sample(e, "Có thể tràn khung, cần xem trước")
            }
            if !check.warnings.is_empty() || e.text==e.translation || (p.target_lang.starts_with("vi") && e.translation.chars().any(|c|matches!(c,'\u{3040}'..='\u{30ff}'|'\u{3400}'..='\u{9fff}'|'\u{ac00}'..='\u{d7a3}'))){
            warnings+=1;sample(e,"Đối chiếu nguyên văn, số và ký tự còn sót")
        }
        }
        let total = done + errors + missing;
        let skipped = p
            .extra
            .get("unity_scan")
            .and_then(|s| s["skipped"].as_u64())
            .unwrap_or_default();
        // Compiled Ren'Py scripts in a private format.
        let unread = p.extra.get("unread").and_then(Value::as_array);
        let skipped = skipped + unread.map_or(0, |v| v.len() as u64);
        let build = p
            .extra
            .get("build_id")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let grade = if !supports_patch(&p.engine)
            && !matches!(p.engine.as_str(), "rpgmaker_mv" | "rpgmaker_mz")
        {
            "Unsupported"
        } else if build.is_empty() || total == 0 || (!can_patch(&p) && !trial_available(&p)) {
            "Untested"
        } else if !stages[0] || done == 0 {
            "Bronze"
        } else if !stages[1] || !stages[2] || errors > 0 {
            "Silver"
        } else if !stages[3]
            || reviewed != total
            || warnings + long + variants.len() > 0
            || skipped > 0
        {
            "Gold"
        } else {
            "Platinum"
        };
        Ok(
            json!({"grade":grade,"stages":stages,"digest":fingerprint,"build":build,"engine":p.engine,"source":p.source_lang,"target":p.target_lang,
        "files":files.len(),"total":total,"counts":counts,"translated":done,"reviewed":reviewed,"missing":missing,"errors":errors,"warnings":warnings,
        "variants":variants.len(),"long":long,"skipped":skipped,"flags":flags,"pending":self.0.pending(id)?,
        "basis":"Kiểm tra dữ liệu và các bước chơi thử do người dùng xác nhận. Độ dài chỉ là ước tính."}),
        )
    }
}
