use crate::{editor::segment, Entry, Result, Store};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use uuid::Uuid;

pub const MIGRATION:&str="
ALTER TABLE projects ADD COLUMN details TEXT NOT NULL DEFAULT '{}';
ALTER TABLE projects ADD COLUMN studio TEXT NOT NULL DEFAULT '{}';
CREATE TABLE common_terms(pair TEXT PRIMARY KEY, terms TEXT NOT NULL);
CREATE TABLE queue(project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,ordinal INTEGER NOT NULL,segment TEXT NOT NULL, revision INTEGER NOT NULL,source TEXT NOT NULL,context TEXT NOT NULL,PRIMARY KEY(project_id,ordinal));
CREATE UNIQUE INDEX queued_segment ON queue(project_id,segment);
PRAGMA user_version=6;";
#[derive(Default, Serialize, Deserialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct Details {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub appid: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub cover: String,
    pub icon: String,
    pub note: String,
    pub platform: String,
    pub version: String,
}
#[derive(Default, Serialize, Deserialize, Debug, Clone)]
#[serde(default, deny_unknown_fields)]
pub struct Studio {
    pub examples: bool,
    pub references: Vec<Uuid>,
    pub locales: Vec<String>,
    pub characters: BTreeMap<String, Character>,
    pub prompt: String,
    pub fallback: Vec<String>,
    pub roles: BTreeMap<String, String>,
    pub spoiler_safe: bool,
    pub emotion: String,
    pub switchable: bool,
    pub layout: serde_json::Value,
    pub rules: Vec<SpeechRule>,
    pub story: String,
    pub priority: Vec<String>,
    pub locked: Vec<String>,
    pub shared: BTreeMap<String, String>,
    /// The language of the game that gives way to the translation.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub slot: String,
}
#[derive(Default, Serialize, Deserialize, Debug, Clone)]
#[serde(default, deny_unknown_fields)]
pub struct SpeechRule {
    pub from: String,
    pub to: String,
    pub address: String,
    pub file: String,
    pub start: String,
    pub end: String,
}
#[derive(Default, Serialize, Deserialize, Debug, Clone)]
#[serde(default, deny_unknown_fields)]
pub struct Character {
    pub name: String,
    pub gender: String,
    pub personality: String,
    pub relationship: String,
    pub pronouns: String,
    pub style: String,
    pub portrait: String,
}
impl Store {
    pub fn describe(&self, id: Uuid, name: &str, details: &Details) -> Result<()> {
        let name = name.trim();
        if name.is_empty()
            || name.chars().count() > 160
            || name.chars().any(char::is_control)
            || details.note.len() > 8192
            || details.appid.len() > 12
            || !details.appid.bytes().all(|b| b.is_ascii_digit())
            || details.cover.len() > 360000
            || (!details.cover.is_empty() && !details.cover.starts_with("data:image/jpeg;base64,"))
            || details.icon.len() > 1500000
            || details.version.len() > 160
            || details.platform.len() > 120
        {
            return Err("Kiểm tra tên và thông tin dự án.".into());
        }
        if self.db.execute(
            "UPDATE projects SET name=?,details=? WHERE id=? AND trash_token IS NULL",
            params![name, serde_json::to_string(details)?, id.to_string()],
        )? != 1
        {
            return Err("Dự án không còn ở thư viện.".into());
        }
        Ok(())
    }
    fn pair(&self, id: Uuid) -> Result<String> {
        Ok(self.db.query_row("SELECT json_array(json_extract(metadata,'$.source_lang'),json_extract(metadata,'$.target_lang')) FROM live_projects WHERE id=?",[id.to_string()],|r|r.get(0))?)
    }
    pub fn studio(&self, id: Uuid) -> Result<Studio> {
        let pair = self.pair(id)?;
        let (s,t):(String,String)=self.db.query_row("SELECT studio,coalesce((SELECT terms FROM common_terms WHERE pair=?),'{}') FROM live_projects WHERE id=?",params![pair,id.to_string()],|r|Ok((r.get(0)?,r.get(1)?)))?;
        let mut config: Studio = serde_json::from_str(&s)?;
        config.shared = serde_json::from_str(&t)?;
        Ok(config)
    }
    pub fn set_studio(&mut self, id: Uuid, mut config: Studio) -> Result<()> {
        let pair = self.pair(id)?;
        let terms = serde_json::to_string(&std::mem::take(&mut config.shared))?;
        let data = serde_json::to_string(&config)?;
        if config.references.len() + config.locales.len() > 5
            || config.references.contains(&id)
            || config.fallback.len() > 5
            || config.roles.len() > 64
            || config.roles.values().any(|s| s.len() > 300)
            || config.emotion.len() > 120
            || config.layout.to_string().len() > 65536
            || config.prompt.len() > 8192
            || config.story.len() > 8192
            || config.rules.len() > 1000
            || config.priority.len() > 5
            || data.len() > 16 * 1024 * 1024
            || terms.len() > 1024 * 1024
        {
            return Err("Kiểm tra giới hạn hồ sơ hoặc ngôn ngữ tham khảo.".into());
        }
        let tx = self.db.transaction()?;
        tx.execute(
            "INSERT OR REPLACE INTO common_terms VALUES(?,?)",
            params![pair, terms],
        )?;
        tx.execute(
            "UPDATE projects SET studio=? WHERE id=? AND trash_token IS NULL",
            params![data, id.to_string()],
        )?;
        tx.commit()?;
        Ok(())
    }
    pub fn find_reviewed(&self, id: Uuid, query: &str) -> Result<Vec<serde_json::Value>> {
        let q = query.trim();
        if q.is_empty() || q.len() > 512 {
            return Err("Nhập một cụm từ ngắn.".into());
        }
        let mut stmt=self.db.prepare("SELECT p.name,json_extract(data,'$.text'),json_extract(data,'$.translation'),json_extract(data,'$.speaker') FROM segments JOIN live_projects p ON p.id=project_id WHERE json_array(json_extract(metadata,'$.source_lang'),json_extract(metadata,'$.target_lang'))=?1 AND json_extract(data,'$.reviewed') AND NOT json_extract(data,'$.skip') AND NOT json_extract(data,'$.needs_review') AND (instr(lower(json_extract(data,'$.text')),lower(?2))>0 OR instr(lower(json_extract(data,'$.translation')),lower(?2))>0) ORDER BY json_extract(data,'$.text')=?2 DESC,project_id=?3 DESC,p.name,ordinal LIMIT 40")?;
        let rows=stmt.query_map(params![self.pair(id)?,q,id.to_string()],|r|Ok(serde_json::json!({"project":r.get::<_,String>(0)?,"text":r.get::<_,String>(1)?,"translation":r.get::<_,String>(2)?,"speaker":r.get::<_,Option<String>>(3)?})))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
    pub fn memory(&self, id: Uuid, key: &str) -> Result<Vec<String>> {
        let e = segment(&self.db, id, key)?;
        let mut result = self.suggestions(id, key)?;
        let mut stmt=self.db.prepare("SELECT DISTINCT json_extract(data,'$.translation') FROM segments JOIN live_projects p ON p.id=project_id WHERE project_id<>? AND json_array(json_extract(metadata,'$.source_lang'),json_extract(metadata,'$.target_lang'))=? AND json_extract(data,'$.text')=? AND json_extract(data,'$.kind')=? AND json_extract(data,'$.reviewed') AND NOT json_extract(data,'$.skip') AND NOT json_extract(data,'$.needs_review') LIMIT 10")?;
        let rows = stmt.query_map(
            params![id.to_string(), self.pair(id)?, e.text, e.kind],
            |r| r.get(0),
        )?;
        for s in rows {
            let s = s?;
            if !result.contains(&s) {
                result.push(s)
            }
        }
        Ok(result)
    }
    pub fn row(&self, id: Uuid, key: &str) -> Result<Entry> {
        segment(&self.db, id, key)
    }
    pub fn neighbours(&self, id: Uuid, e: &Entry) -> Result<Vec<Entry>> {
        let mut stmt=self.db.prepare("WITH here AS (SELECT ordinal n FROM segments WHERE project_id=?1 AND legacy_id=?2) SELECT data FROM segments,here WHERE project_id=?1 AND ordinal BETWEEN n-2 AND n+2 AND json_extract(data,'$.file')=?3 AND NOT json_extract(data,'$.skip') ORDER BY ordinal")?;
        let rows = stmt.query_map(params![id.to_string(), e.id, e.file], |r| {
            r.get::<_, String>(0)
        })?;
        rows.map(|r| Ok(serde_json::from_str(&r?)?)).collect()
    }
    pub fn queue(&mut self, id: Uuid, keys: &[String]) -> Result<usize> {
        let pair = self.pair(id)?;
        let tx = self.db.transaction()?;
        let mut seen = std::collections::HashSet::new();
        tx.execute("DELETE FROM queue WHERE project_id=?", [id.to_string()])?;
        let mut n = 0;
        for key in keys {
            if !seen.insert(key) {
                continue;
            }
            let e = segment(&tx, id, key)?;
            if !e.skip && !e.reviewed && e.translation.trim().is_empty() {
                tx.execute(
                    "INSERT INTO queue VALUES(?,?,?,?,?,?)",
                    params![
                        id.to_string(),
                        n,
                        key,
                        e.revision,
                        serde_json::to_string(&e)?,
                        pair
                    ],
                )?;
                n += 1
            }
        }
        tx.commit()?;
        Ok(n)
    }
    pub fn window(&self, id: Uuid, limit: usize) -> Result<Vec<Entry>> {
        if !(1..=64).contains(&limit) {
            return Err("Kích thước lô không hợp lệ.".into());
        }
        let pair = self.pair(id)?;
        let mut stmt=self.db.prepare("SELECT q.source,q.context,s.data FROM queue q LEFT JOIN segments s ON s.project_id=q.project_id AND s.legacy_id=q.segment WHERE q.project_id=? ORDER BY q.ordinal LIMIT ?")?;
        let rows = stmt.query_map(params![id.to_string(), limit], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        })?;
        rows.map(|r| {
            let (guard, ctx, raw) = r?;
            let entry: Entry = serde_json::from_str(&raw)?;
            if ctx != pair
                || guard != serde_json::to_string(&entry)?
                || entry.reviewed
                || entry.skip
                || !entry.translation.trim().is_empty()
            {
                return Err("Hàng đợi đã đổi, hãy chọn lại.".into());
            }
            Ok(entry)
        })
        .collect()
    }
    pub fn segment_history(&self, id: Uuid, key: &str) -> Result<Vec<serde_json::Value>> {
        segment(&self.db, id, key)?;
        let mut stmt=self.db.prepare("SELECT seq, json_extract(j.value,'$.revision'),json_extract(j.value,'$.translation') FROM changes c, json_each(c.prior) j WHERE project_id=? AND json_extract(j.value,'$.id')=? ORDER BY seq DESC LIMIT 100")?;
        let rows=stmt.query_map(params![id.to_string(),key],|r|Ok(serde_json::json!({"seq":r.get::<_,u64>(0)?,"revision":r.get::<_,Option<u64>>(1)?.unwrap_or_default(),"text":r.get::<_,Option<String>>(2)?.unwrap_or_default()})))?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }
    pub fn speech(
        &self,
        id: Uuid,
        entry: &Entry,
        rules: Vec<SpeechRule>,
    ) -> Result<Vec<SpeechRule>> {
        let mut result = vec![];
        for rule in rules {
            if rule.from != entry.speaker
                || (!rule.file.is_empty() && rule.file != entry.file)
                || rule.address.trim().is_empty()
            {
                continue;
            }
            let applies:bool=self.db.query_row("SELECT EXISTS(SELECT 1 FROM segments WHERE project_id=?1 AND legacy_id=?2 AND (?3='' OR ordinal >= (SELECT ordinal FROM segments WHERE project_id=?1 AND legacy_id=?3)) AND (?4='' OR ordinal <= (SELECT ordinal FROM segments WHERE project_id=?1 AND legacy_id=?4)))",params![id.to_string(),entry.id,rule.start,rule.end],|r|r.get(0))?;
            if applies {
                result.push(rule)
            }
        }
        Ok(result)
    }
    pub fn next(&self, id: Uuid) -> Result<Option<Entry>> {
        let pair = self.pair(id)?;
        let row:Option<(String,String,String)>=rusqlite::OptionalExtension::optional(self.db.query_row("SELECT segment,source,context FROM queue WHERE project_id=? ORDER BY ordinal LIMIT 1",[id.to_string()],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))))?;
        if let Some((key, guard, ctx)) = row {
            let e = segment(&self.db, id, &key)?;
            if ctx != pair || serde_json::to_string(&e)? != guard {
                return Err("Câu hoặc nguồn đã thay đổi. Hãy chọn lại hàng đợi.".into());
            }
            return Ok(Some(e));
        }
        Ok(None)
    }
    pub fn pending(&self, id: Uuid) -> Result<usize> {
        Ok(self.db.query_row("SELECT count(*) FROM queue WHERE project_id=? AND project_id IN (SELECT id FROM live_projects)",[id.to_string()],|r|r.get(0))?)
    }
    pub fn complete(&mut self, id: Uuid, expected: &Entry, translation: &str) -> Result<Entry> {
        if self.next(id)?.as_ref() != Some(expected) {
            return Err("Đã thay đổi hàng đợi hoặc sửa tay.".into());
        }
        let row = self
            .edit(
                id,
                &[crate::Edit {
                    id: expected.id.clone(),
                    revision: expected.revision,
                    translation: translation.to_owned(),
                    reviewed: false,
                }],
            )?
            .remove(0);
        Ok(row)
    }
}
impl Store {
    pub fn languages(&self, id: Uuid) -> Result<(String, String, String)> {
        Ok(self.db.query_row("SELECT json_extract(metadata,'$.engine'),json_extract(metadata,'$.source_lang'),json_extract(metadata,'$.target_lang') FROM live_projects WHERE id=?",[id.to_string()],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?)))?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn upgrade_beta5_backup_and_preserve_payload() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let file = dir.path().join("library.sqlite");
        let db = rusqlite::Connection::open(&file)?;
        for sql in [
            crate::SCHEMA,
            crate::library::MIGRATION,
            crate::editor::MIGRATION,
            crate::updates::MIGRATION,
            crate::trash::MIGRATION,
        ] {
            db.execute_batch(sql)?
        }
        let id = Uuid::new_v4();
        db.execute("INSERT INTO projects(id,name,metadata,fingerprint,original,pinned) VALUES(?,'data',?,'fixture',x'fa',1)",params![id.to_string(),r#"{"engine":"unity","root":"","source_lang":"ja","target_lang":"vi","entries":[]}"#])?;
        drop(db);
        let store = Store::open(&file)?;
        store.describe(id, "New name", &Details::default())?;
        drop(store);
        let store = Store::open(&file)?;
        let p = store.list()?.remove(0);
        assert!(p.pinned && p.name == "New name" && p.id == id);
        assert_eq!(store.source(id)?, vec![250]);
        let backups: Vec<_> = std::fs::read_dir(dir.path())?
            .flatten()
            .filter(|f| f.path().extension().is_some_and(|s| s == "bak"))
            .collect();
        assert_eq!(backups.len(), 1);
        let old = rusqlite::Connection::open(backups[0].path())?;
        assert_eq!(
            old.query_row("SELECT name FROM projects", [], |r| r.get::<_, String>(0))?,
            "data"
        );
        assert_eq!(
            old.query_row("PRAGMA user_version", [], |r| r.get::<_, usize>(0))?,
            5
        );
        Ok(())
    }
}
