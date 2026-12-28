//! Build transitions operate only on local project data. Never restore files from metadata.
use super::*;
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub const MIGRATION:&str="
CREATE TABLE snapshots(id TEXT PRIMARY KEY, project TEXT NOT NULL REFERENCES projects(id),
 build TEXT NOT NULL, created TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP, digest TEXT NOT NULL, data BLOB NOT NULL,
 UNIQUE(project,digest));
CREATE TRIGGER frozen BEFORE UPDATE ON snapshots BEGIN SELECT RAISE(ABORT,'immutable'); END;
CREATE TRIGGER retained BEFORE DELETE ON snapshots BEGIN SELECT RAISE(ABORT,'immutable'); END;
PRAGMA user_version=4;";

#[derive(Serialize)]
pub struct Snapshot {
    pub id: Uuid,
    pub build: String,
    pub created: String,
    pub digest: String,
}
#[derive(Serialize)]
pub struct Plan {
    pub counts: [usize; 5],
    pub rows: Vec<Change>,
    pub token: String,
    pub from: String,
    pub to: String,
}
#[derive(Serialize)]
pub struct Change {
    pub group: usize,
    pub id: String,
    pub before: String,
    pub after: String,
    pub translation: String,
}
fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn field<'a>(p: &'a Project, k: &str) -> Result<&'a str> {
    p.extra
        .get(k)
        .and_then(Value::as_str)
        .filter(|v| !v.is_empty())
        .ok_or_else(|| "Thiếu bằng chứng bản cài. Hãy trích xuất lại từ bản sạch.".into())
}
fn native(p: &Project) -> bool {
    matches!(
        p.extra.get("adapter").and_then(Value::as_str),
        Some("text-v1" | "extended-v1" | "unity-v2")
    )
}
/// The scene of a line. Pictures on the stage do not change its meaning, and
/// newer versions of the reader describe them in more detail.
fn setting(e: &Entry) -> Option<Value> {
    let mut scene = e.extra.get("scene")?.clone();
    for key in ["bg", "sprite", "stage", "exit", "say"] {
        scene.as_object_mut()?.remove(key);
    }
    Some(scene)
}
/// A newer version can read more from the same game: lines, scenes, languages.
fn read_alike(old: &Project, new: &Project) -> bool {
    ["language_folders", "language_tables", "language_writes"]
        .iter()
        .all(|k| old.extra.get(*k) == new.extra.get(*k))
        && old.entries.len() == new.entries.len()
        && old.entries.iter().zip(&new.entries).all(|(a, b)| {
            (&a.id, &a.text, &a.speaker) == (&b.id, &b.text, &b.speaker)
                && ["scene", "parallel", "parallel_loose", "parallel_warning"]
                    .iter()
                    .all(|k| a.extra.get(*k) == b.extra.get(*k))
        })
}
fn validate(old: &Project, new: &Project) -> Result<()> {
    if old.root.is_empty()
        || old.root != new.root
        || old.engine != new.engine
        || old.source_lang != new.source_lang
        || old.target_lang != new.target_lang
        || old.extra.get("edition") != new.extra.get("edition")
        || field(old, "adapter")? != field(new, "adapter")?
        || new.entries.is_empty()
    {
        return Err("Sai game, bản cài, engine hoặc cặp ngôn ngữ.".into());
    }
    if native(old) {
        let sources = |p: &Project| -> Result<()> {
            let m = p.extra.get("source_hashes").ok_or("Thiếu nguồn.")?;
            if !m.is_object() || field(p, "build_id")? != hash(&serde_json::to_vec(m)?) {
                return Err("Mã nguồn không khớp.".into());
            }
            Ok(())
        };
        sources(old)?;
        sources(new)?;
        // A known source file must still be byte-identical, in the same relative location.
        let files = old.extra["source_hashes"].as_object().unwrap();
        let anchor = old.entries.iter().any(|e| {
            !e.skip
                && !e.text.trim().is_empty()
                && files.get(&e.file).is_some_and(|h| {
                    h.as_str().is_some_and(|s| s.len() == 64)
                        && &new.extra["source_hashes"][&e.file] == h
                })
        });
        if !anchor {
            return Err("Không có tệp văn bản gốc trùng khớp để xác nhận bản cài. Hãy trích xuất thành dự án mới.".into());
        }
    } else {
        if old.extra.get("game_identity") != new.extra.get("game_identity")
            || old
                .extra
                .get("game_identity")
                .and_then(|v| v[0].as_str())
                .is_none_or(|v| v.trim().is_empty())
            || field(old, "platform")? != field(new, "platform")?
        {
            return Err("Sai game hoặc nền tảng.".into());
        }
        for p in [old, new] {
            let manifest = p.extra.get("manifest").ok_or("Thiếu danh sách tệp gốc.")?;
            if field(p, "build_id")? != hash(&serde_json::to_vec(manifest)?) {
                return Err("Sai mã bản dựng.".into());
            }
        }
    }
    if field(old, "build_id")? == field(new, "build_id")? && read_alike(old, new) {
        return Err("Bản game chưa thay đổi.".into());
    }
    Ok(())
}

fn keep(e: &mut Entry, p: &Entry) {
    e.translation.clone_from(&p.translation);
    e.skip = p.skip;
    e.reviewed = p.reviewed;
    e.needs_review = p.needs_review;
}
fn diff(old: &Project, mut new: Project) -> Result<(Plan, Project)> {
    validate(old, &new)?;
    new.project_id = old.project_id;
    if !native(old) {
        new.extra.insert(
            "installation_id".into(),
            json!(field(old, "installation_id")?),
        );
    }
    let mut digest = Sha256::new();
    digest.update(serde_json::to_vec(old)?);
    digest.update(serde_json::to_vec(&new)?);
    let mut plan = Plan {
        counts: [0; 5],
        rows: vec![],
        token: format!("{:x}", digest.finalize()),
        from: field(old, "build_id")?.into(),
        to: field(&new, "build_id")?.into(),
    };
    let mut used = BTreeSet::new();
    let mut by_id = BTreeMap::new();
    let mut by_text = BTreeMap::<_, Vec<usize>>::new();
    let mut totals = BTreeMap::new();
    let mut translated = BTreeSet::new();
    for (i, e) in old.entries.iter().enumerate() {
        by_id.insert(&e.id, i);
        by_text
            .entry((e.file.clone(), e.text.clone()))
            .or_default()
            .push(i);
        if !e.translation.is_empty() && e.text != e.translation {
            translated.insert((e.file.clone(), e.translation.clone()));
        }
    }
    for e in &new.entries {
        *totals
            .entry((e.file.clone(), e.text.clone()))
            .or_insert(0usize) += 1;
    }
    // Reserve exact occurrences first, so an insertion never steals a shifted line.
    let mut matches = vec![None; new.entries.len()];
    // The same game, read by a newer version. Every line is where it was.
    let reread = field(old, "build_id")? == field(&new, "build_id")?;
    for (i, e) in new.entries.iter().enumerate() {
        if translated.contains(&(e.file.clone(), e.text.clone()))
            && !by_text.contains_key(&(e.file.clone(), e.text.clone()))
        {
            return Err("Phát hiện nội dung đã dịch trong nguồn. Chọn game sạch.".into());
        }
        if let Some(indices) = by_text.get_mut(&(e.file.clone(), e.text.clone())) {
            let place = by_id.get(&e.id).filter(|_| reread);
            let place = place.and_then(|i| indices.iter().position(|n| n == i));
            let index = place.map(|n| indices.remove(n)).or_else(|| indices.pop());
            if let Some(index) = index {
                matches[i] = Some(index);
                used.insert(index);
            }
        }
    }
    for (i, e) in new.entries.iter_mut().enumerate() {
        let prior = matches[i]
            .or_else(|| by_id.get(&e.id).copied().filter(|j| used.insert(*j)))
            .map(|j| &old.entries[j]);
        let group = match prior {
            None => 2,
            Some(p) if p.text != e.text => 1,
            Some(p)
                if reread
                    && (&p.id, &p.kind, &p.speaker) == (&e.id, &e.kind, &e.speaker)
                    && setting(p) == setting(e) =>
            {
                keep(e, p);
                0
            }
            Some(p)
                if totals[&(e.file.clone(), e.text.clone())] == 1
                    && by_text[&(e.file.clone(), e.text.clone())].is_empty()
                    && (!native(old)
                        || p.id == e.id
                            && p.loc == e.loc
                            && setting(p) == setting(e)
                            && p.extra.get("object_id") == e.extra.get("object_id"))
                    && p.kind == e.kind
                    && p.speaker == e.speaker
                    && p.extra.get("context") == e.extra.get("context")
                    && p.extra
                        .get("context")
                        .is_some_and(|c| c.as_str().is_some_and(|s| !s.is_empty()))
                    && (p.id == e.id
                        || e.id.contains("/list/")
                            && p.id.contains("/list/")
                            && e.kind == "dialogue") =>
            {
                keep(e, p);
                0
            }
            _ => 3,
        };
        if group == 1 || group == 3 {
            e.needs_review = true;
        }
        plan.counts[group] += 1;
        plan.rows.push(Change {
            group,
            id: e.id.clone(),
            before: prior.map(|p| p.text.clone()).unwrap_or_default(),
            after: e.text.clone(),
            translation: prior.map(|p| p.translation.clone()).unwrap_or_default(),
        });
    }
    for (i, e) in old.entries.iter().enumerate() {
        if !used.contains(&i) {
            plan.counts[4] += 1;
            plan.rows.push(Change {
                group: 4,
                id: e.id.clone(),
                before: e.text.clone(),
                after: String::new(),
                translation: e.translation.clone(),
            });
        }
    }
    Ok((plan, new))
}

pub(crate) fn freeze(tx: &Connection, p: &Project) -> Result<()> {
    let raw = serde_json::to_vec(p)?;
    tx.execute("INSERT INTO snapshots(id,project,build,digest,data) VALUES(?,?,?,?,?) ON CONFLICT(project,digest) DO NOTHING",params![Uuid::new_v4().to_string(),p.project_id.ok_or("Thiếu dự án")?.to_string(),field(p,"build_id").unwrap_or("local"),hash(&raw),raw])?;
    Ok(())
}
fn switch(tx: &Connection, old: Project, mut new: Project) -> Result<()> {
    let uuid = old.project_id.ok_or("Thiếu dự án")?;
    if new.project_id != Some(uuid) {
        return Err("Sai dự án".into());
    }
    let id = uuid.to_string();
    freeze(tx, &old)?;
    let revision = old
        .entries
        .iter()
        .map(|e| e.revision)
        .max()
        .unwrap_or_default()
        .checked_add(1)
        .ok_or("Vượt giới hạn revision")?;
    for e in &mut new.entries {
        e.revision = revision;
    }
    freeze(tx, &new)?;
    let entries = std::mem::take(&mut new.entries);
    tx.execute(
        "UPDATE projects SET metadata=?,last_file='',last_id='' WHERE id=?",
        params![serde_json::to_string(&new)?, id],
    )?;
    tx.execute("DELETE FROM flags WHERE project=?", [&id])?;
    tx.execute("DELETE FROM queue WHERE project_id=?", [&id])?;
    tx.execute("DELETE FROM changes WHERE project_id=?", [&id])?;
    tx.execute("DELETE FROM segments WHERE project_id=?", [&id])?;
    let mut stmt =
        tx.prepare("INSERT INTO segments(project_id,ordinal,legacy_id,data) VALUES(?,?,?,?)")?;
    for (i, e) in entries.iter().enumerate() {
        stmt.execute(params![id, i, e.id, serde_json::to_string(e)?])?;
    }
    new.entries = entries;
    if read_project(tx, uuid)? != new {
        return Err("Đối chiếu snapshot thất bại".into());
    }
    Ok(())
}
impl Store {
    pub fn preview_update(&self, id: Uuid, new: Project) -> Result<Plan> {
        Ok(diff(&self.project(id)?, new)?.0)
    }
    pub fn apply_update(&mut self, id: Uuid, candidate: Project, token: &str) -> Result<()> {
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let old = read_project(&tx, id)?;
        let (plan, new) = diff(&old, candidate)?;
        if plan.token != token {
            return Err("Dữ liệu đã thay đổi. Hãy xem lại.".into());
        }
        switch(&tx, old, new)?;
        tx.commit()?;
        Ok(())
    }
    pub fn history(&self, id: Uuid) -> Result<Vec<Snapshot>> {
        let mut stmt = self.db.prepare(
            "SELECT id,build,created,digest FROM snapshots WHERE project=?1 AND EXISTS (SELECT 1 FROM live_projects WHERE id=?1) ORDER BY rowid DESC",
        )?;
        let mut rows = stmt.query([id.to_string()])?;
        let mut result = vec![];
        while let Some(r) = rows.next()? {
            result.push(Snapshot {
                id: r.get::<_, String>(0)?.parse()?,
                build: r.get(1)?,
                created: r.get(2)?,
                digest: r.get(3)?,
            });
        }
        Ok(result)
    }
    pub fn restore(&mut self, id: Uuid, snapshot: Uuid) -> Result<()> {
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let (bytes, digest): (Vec<u8>, String) = tx.query_row(
            "SELECT data,digest FROM snapshots WHERE project=? AND id=?",
            params![id.to_string(), snapshot.to_string()],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        if hash(&bytes) != digest {
            return Err("Snapshot đã bị thay đổi".into());
        }
        switch(&tx, read_project(&tx, id)?, serde_json::from_slice(&bytes)?)?;
        tx.commit()?;
        Ok(())
    }
}
