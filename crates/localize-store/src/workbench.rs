//! Project-scoped local working data. Deleted with its project, never exported in a patch.
use super::*;
use serde_json::{json, Value};
pub const MIGRATION:&str="
CREATE TABLE workbench(project TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
 slot TEXT NOT NULL, value TEXT NOT NULL, PRIMARY KEY(project,slot)) WITHOUT ROWID;
CREATE INDEX reviewed_examples ON segments(project_id,ordinal)
 WHERE json_extract(data,'$.reviewed') AND NOT json_extract(data,'$.needs_review') AND NOT json_extract(data,'$.skip');
PRAGMA user_version=9;";

impl Store {
    pub fn note(&self, id: Uuid, slot: &str, write: Option<&Value>) -> Result<Value> {
        if slot.len() > 1024 || slot.is_empty() {
            return Err("Tên mục không hợp lệ.".into());
        }
        if let Some(value) = write {
            let raw = serde_json::to_string(value)?;
            if raw.len() > 2_097_152 || contains_credentials(value) {
                return Err("Dữ liệu quá lớn hoặc có thông tin xác thực.".into());
            }
            if self.db.execute(
                "INSERT OR REPLACE INTO workbench SELECT id,?2,?3 FROM live_projects WHERE id=?1",
                params![id.to_string(), slot, raw],
            )? != 1
            {
                return Err("Không tìm thấy dự án.".into());
            }
        }
        let raw:String=self.db.query_row("SELECT coalesce((SELECT value FROM workbench WHERE project=?1 AND slot=?2),'null') FROM live_projects WHERE id=?1",params![id.to_string(),slot],|r|r.get(0))?;
        Ok(serde_json::from_str(&raw)?)
    }

    // A cursor is an ordinal, not the offset of a possibly changing filtered set.
    pub fn page(
        &self,
        id: Uuid,
        from: usize,
        query: &str,
        todo: bool,
    ) -> Result<(Vec<Entry>, Option<usize>)> {
        if query.len() > 512 {
            return Err("Từ khóa quá dài.".into());
        }
        self.engine(id)?;
        let mut s=self.db.prepare("SELECT ordinal,data FROM segments WHERE project_id=?1 AND ordinal>=?2
          AND (?3='' OR instr(lower(json_extract(data,'$.text')),lower(?3))>0 OR instr(lower(json_extract(data,'$.translation')),lower(?3))>0 OR instr(lower(legacy_id),lower(?3))>0)
          AND (NOT ?4 OR (NOT json_extract(data,'$.skip') AND (trim(json_extract(data,'$.translation'))='' OR json_extract(data,'$.needs_review'))))
          ORDER BY ordinal LIMIT 101")?;
        let mut rows = s.query(params![id.to_string(), from, query, todo])?;
        let mut items = vec![];
        while let Some(r) = rows.next()? {
            if items.len() == 100 {
                return Ok((items, Some(r.get(0)?)));
            }
            items.push(serde_json::from_str(&r.get::<_, String>(1)?)?);
        }
        Ok((items, None))
    }
    pub fn examples(&self, id: Uuid, entry: &Entry) -> Result<Vec<Value>> {
        let mut s=self.db.prepare("SELECT data FROM segments INDEXED BY reviewed_examples WHERE project_id=?1
          AND ordinal < (SELECT ordinal FROM segments WHERE project_id=?1 AND legacy_id=?2)
          AND json_extract(data,'$.reviewed') AND NOT json_extract(data,'$.needs_review') AND NOT json_extract(data,'$.skip')
          ORDER BY ordinal DESC LIMIT 32")?;
        let mut rows = s.query(params![id.to_string(), entry.id])?;
        let mut out = vec![];
        while let Some(r) = rows.next()? {
            let e: Entry = serde_json::from_str(&r.get::<_, String>(0)?)?;
            if e.file == entry.file
                && e.speaker == entry.speaker
                && e.kind == entry.kind
                && !e.translation.trim().is_empty()
                && e.text.len() + e.translation.len() <= 1024
                && e.text != entry.text
                && e.extra.get("scene").and_then(|s| s.get("label"))
                    == entry.extra.get("scene").and_then(|s| s.get("label"))
            {
                out.push(json!([e.text, e.translation]));
                if out.len() == 3 {
                    break;
                }
            }
        }
        Ok(out)
    }
    // A recovery record is a suggestion, never an edit. Verify the entire original
    // entry and the language pair again after reopening or updating the game.
    pub fn quick_draft(
        &self,
        id: Uuid,
        write: Option<(String, u64, String)>,
        discard: bool,
    ) -> Result<Value> {
        const SLOT: &str = "quick-draft";
        if discard {
            return self.note(id, SLOT, Some(&Value::Null));
        }
        let original = self.note(id, SLOT, None)?;
        let key = if let Some((key, _, _)) = &write {
            key.as_str()
        } else if let Some(key) = original["key"].as_str() {
            key
        } else {
            return Ok(Value::Null);
        };
        let record=self.db.query_row("SELECT s.ordinal,s.data,json_array(json_extract(p.metadata,'$.engine'),json_extract(p.metadata,'$.build_id'),json_extract(p.metadata,'$.source_lang')),coalesce(json_extract(p.metadata,'$.target_lang'),'') FROM segments s JOIN live_projects p ON p.id=s.project_id WHERE s.project_id=? AND s.legacy_id=?",params![id.to_string(),key],|r|Ok((r.get::<_,usize>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,String>(3)?)));
        let (ordinal, raw, source, target) = match record {
            Err(rusqlite::Error::QueryReturnedNoRows) if write.is_none() => {
                return Ok(json!({"draft":original["draft"],"conflict":true}))
            }
            other => other?,
        };
        let entry: Entry = serde_json::from_str(&raw)?;
        let digest = format!(
            "{:x}",
            Sha256::digest(serde_json::to_vec(&(&source, &target, &entry))?)
        );
        if let Some((_, revision, draft)) = &write {
            if entry.skip || entry.revision != *revision {
                return Err("Câu gốc đã thay đổi.".into());
            }
            let data = json!({"key":key,"draft":draft,"digest":digest});
            self.note(id, SLOT, Some(&data))?;
            return Ok(Value::Null);
        }
        if original["draft"] == entry.translation {
            return self.note(id, SLOT, Some(&Value::Null));
        }
        Ok(
            json!({"draft":original["draft"],"key":key,"from":ordinal,"conflict":original["digest"]!=digest}),
        )
    }
    pub fn backup_library(&self) -> Result<String> {
        let file = self.db.path().ok_or("Cần thư viện trên ổ đĩa.")?;
        let parent = Path::new(file).parent().ok_or("Thiếu thư mục dữ liệu.")?;
        let name = format!("library-{}.sqlite.bak", Uuid::new_v4());
        let path = parent.join(&name);
        fs::File::create_new(&path)?;
        self.db.backup(DatabaseName::Main, &path, None)?;
        let db = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        if db.query_row("PRAGMA quick_check", [], |r| r.get::<_, String>(0))? != "ok"
            || db.query_row("SELECT count(*) FROM projects", [], |r| {
                r.get::<_, usize>(0)
            })? != self
                .db
                .query_row("SELECT count(*) FROM projects", [], |r| {
                    r.get::<_, usize>(0)
                })?
        {
            return Err("Bản sao thư viện chưa qua kiểm tra.".into());
        }
        Ok(name)
    }
}
