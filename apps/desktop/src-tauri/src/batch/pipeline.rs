//! One queue item is committed only when all three providers have returned valid drafts.
use super::*;
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Stage {
    pub service: Service,
    pub price: f64,
}
pub fn pipeline(
    lib: &Arc<Mutex<Library>>,
    id: Uuid,
    o: Options,
    stages: [Stage; 2],
    keys: [&str; 3],
) -> Result<Value> {
    process(lib, id, o, stages, keys, |p| {
        p.provider.raw(&p.body, p.key, &p.provider.address()?, 1)
    })
}
#[derive(Deserialize)]
struct Review {
    text: String,
    #[serde(default)]
    issues: Vec<String>,
}
fn instruction(body: &mut Value, s: &Service, step: &str) {
    let slot = match s.provider.as_str() {
        "claude" => &mut body["system"],
        "gemini" => &mut body["system_instruction"]["parts"][0]["text"],
        _ => &mut body["messages"][0]["content"],
    };
    *slot = json!(format!(
        "{} {step}",
        slot.as_str()
            .unwrap_or("")
            .trim_end_matches("Return only the translated source.")
    ))
}
pub(super) fn process(
    lib: &Arc<Mutex<Library>>,
    id: Uuid,
    o: Options,
    stages: [Stage; 2],
    keys: [&str; 3],
    send: impl Fn(&Packet) -> Result<Value>,
) -> Result<Value> {
    o.validate()?;
    if o.backup.is_some() || o.retry {
        return Err("Chế độ ba bước không chuyển dịch vụ khi lỗi.".into());
    }
    let [review, edit] = stages;
    let chain = [
        Stage {
            service: o.primary,
            price: o.price,
        },
        review,
        edit,
    ];
    let lock = || lib.lock().map_err(|_| "Thư viện đang bận.");
    let tasks = {
        let db = lock()?;
        let first = db.0.next(id)?.ok_or("Hàng đợi trống.")?;
        chain
            .iter()
            .enumerate()
            .map(|(i, stage)| {
                stage.service.address()?;
                if i > 0 && machine(&stage.service)
                    || !(0.0..=100000.).contains(&stage.price)
                    || o.remaining.is_some() && stage.price == 0.
                {
                    return Err("Kiểm tra mô hình soát, biên tập và đơn giá từng bước.".into());
                }
                let task = db.task(
                    id,
                    Some(&first.id),
                    Some(first.revision),
                    stage.service.context,
                )?;
                Packet::new(&stage.service, keys[i], std::slice::from_ref(&task), false)?;
                Ok(task)
            })
            .collect::<Result<Vec<_>>>()?
    };
    let mut cost = 0.;
    let mut meter = Meter::default();
    let mut drafts: Vec<Value> = vec![];
    let mut draft: Option<String> = None;
    let mut issues = vec![];
    let mut error = String::new();
    for (i, stage) in chain.iter().enumerate() {
        let s = &stage.service;
        let t = &tasks[i];
        let mut p = Packet::new(s, keys[i], std::slice::from_ref(t), false)?;
        if i > 0 {
            let mut body = s.body(t, draft.as_deref())?;
            // Keep the same generation limits as regular single-item packets.
            for key in [
                "options",
                "generationConfig",
                "max_tokens",
                "max_completion_tokens",
            ] {
                if let Some(v) = p.body.get(key) {
                    body[key] = v.clone()
                }
            }
            instruction(
                &mut body,
                s,
                if i == 1 {
                    r#"Compare source and draft. Correct mistranslations, omissions, and robotic writing. Return JSON only {"text":"corrected translation","issues":[]} with any applicable issue codes from "meaning","missing","robotic","terms"."#
                } else {
                    "Polish the corrected draft as natural in-game dialogue or UI, preserving intent, voice and meaning. Return only the translation."
                },
            );
            p.body = body;
            p.reserve = p.body.to_string().len() as u64 + 4608;
        }
        if p.reserve > 266752
            || cost + p.reserve as f64 * stage.price / 1e6 > o.remaining.unwrap_or(f64::INFINITY)
        {
            error = "Đã dừng trước bước tiếp theo vì giới hạn ngân sách hoặc kích thước.".into();
            break;
        }
        let reply = send(&p);
        let tokens = reply.as_ref().ok().and_then(usage);
        meter.record(tokens, p.reserve, false);
        let fee = tokens.unwrap_or(p.reserve) as f64 * stage.price / 1e6;
        cost += fee;
        let res = reply.and_then(|v| -> Result<String> {
            if i != 1 {
                return Ok(answers(s, std::slice::from_ref(t), &v)?.remove(0));
            }
            let r: Review = serde_json::from_str(s.content(&v)?)
                .map_err(|_| "AI soát dịch trả sai định dạng.")?;
            issues = r
                .issues
                .into_iter()
                .filter(|k| matches!(k.as_str(), "meaning" | "missing" | "robotic" | "terms"))
                .take(4)
                .collect();
            if r.text.trim().is_empty()
                || !localize_core::qa(&t.engine, &t.entry.text, &r.text)
                    .errors
                    .is_empty()
            {
                return Err("Bản soát không đạt QA.".into());
            }
            Ok(r.text)
        });
        match res {
            Ok(text) if text.len() <= 16384 => {
                drafts.push(json!({"text":text,"cost":fee,"model":s.model}));
                draft = Some(text)
            }
            Ok(_) => {
                error = "Bản dịch quá dài.".into();
                break;
            }
            Err(e) => {
                error = e.to_string();
                break;
            }
        }
    }
    let t = &tasks[0];
    let mut db = lock()?;
    let mut rows = vec![];
    if error.is_empty() {
        if db.0.next(id)?.as_ref() != Some(&t.entry)
            || db.0.languages(id)? != (t.engine.clone(), t.source.clone(), t.target.clone())
        {
            error = "Hàng đợi hoặc câu đã thay đổi. Giữ nguyên bản sửa của bạn.".into()
        } else {
            rows = db.0.edit(
                id,
                &[Edit {
                    id: t.entry.id.clone(),
                    revision: t.entry.revision,
                    translation: draft.ok_or("Thiếu bản dịch.")?,
                    reviewed: false,
                }],
            )?;
        }
    }
    let mut result = db.changes(id, rows)?;
    result["stats"] = json!({"pending":db.0.pending(id)?,"calls":meter.calls,"tokens":meter.tokens,"estimated":meter.estimated,"backup":0,"cost":cost,"error":error,"drafts":drafts,"issues":issues,"source":t.entry.text});
    Ok(result)
}
