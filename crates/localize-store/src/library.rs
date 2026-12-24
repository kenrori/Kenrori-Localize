use crate::{Result, Store};
use localize_core::UnityScan;
use rusqlite::params;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const MIGRATION: &str = "
ALTER TABLE projects ADD COLUMN pinned INTEGER NOT NULL DEFAULT 0;
ALTER TABLE projects ADD COLUMN archived INTEGER NOT NULL DEFAULT 0;
ALTER TABLE projects ADD COLUMN last_file TEXT NOT NULL DEFAULT '';
ALTER TABLE projects ADD COLUMN last_id TEXT NOT NULL DEFAULT '';
ALTER TABLE projects ADD COLUMN opened INTEGER NOT NULL DEFAULT 0;
PRAGMA user_version=2;";

#[derive(Debug, Serialize)]
pub struct Summary {
    pub details: crate::Details,
    pub pending: usize,
    pub id: Uuid,
    pub name: String,
    pub engine: String,
    pub root: String,
    pub missing_root: bool,
    pub source: String,
    pub target: String,
    pub pinned: bool,
    pub archived: bool,
    pub trash_token: Option<Uuid>,
    pub trashed_at: Option<i64>,
    pub storage_bytes: u64,
    pub last_file: String,
    pub last_id: String,
    pub opened: i64,
    pub build: String,
    pub patch: String,
    pub total: usize,
    pub translated: usize,
    pub reviewed: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unity_scan: Option<UnityScan>,
}

impl Store {
    pub fn list(&self) -> Result<Vec<Summary>> {
        // Logical bytes of project content, excluding SQLite page/index overhead.
        // Include skipped rows in storage, never in translation progress. Aggregate
        // each collection independently so snapshots cannot multiply row counts.
        let mut stmt=self.db.prepare("
            WITH per_project AS (
                SELECT project_id, SUM(octet_length(data)+octet_length(legacy_id)) AS bytes,
                    COUNT(*) FILTER (WHERE visible) AS total,
                    COUNT(*) FILTER (WHERE visible AND translated) AS translated,
                    COUNT(*) FILTER (WHERE visible AND translated AND json_extract(data,'$.reviewed')) AS reviewed
                FROM (
                    SELECT project_id,legacy_id,data,
                        NOT json_extract(data,'$.skip') AND trim(json_extract(data,'$.text'))<>'' AS visible,
                        trim(json_extract(data,'$.translation'))<>'' AND NOT json_extract(data,'$.needs_review') AS translated
                    FROM segments
                ) GROUP BY project_id
            )
            SELECT p.id,name,metadata,pinned,archived,last_file,last_id,opened,
                COALESCE(s.total,0),COALESCE(s.translated,0),COALESCE(s.reviewed,0),
                trashed_at,trash_token,
                octet_length(name)+octet_length(metadata)+octet_length(original)+octet_length(dictionary)
                +COALESCE(s.bytes,0)
                +COALESCE((SELECT SUM(octet_length(prior)) FROM changes WHERE project_id=p.id),0)
                +COALESCE((SELECT SUM(octet_length(data)) FROM snapshots WHERE project=p.id),0)+octet_length(details)+octet_length(studio)+COALESCE((SELECT SUM(octet_length(slot)+octet_length(value)) FROM workbench WHERE project=p.id),0)+COALESCE((SELECT SUM(octet_length(source)) FROM queue WHERE project_id=p.id),0),details,(SELECT count(*) FROM queue WHERE project_id=p.id)
            FROM projects p LEFT JOIN per_project s ON s.project_id=p.id
            ORDER BY trashed_at DESC, pinned DESC, opened DESC, p.rowid DESC")?;
        let mut rows = stmt.query([])?;
        let mut result = Vec::new();
        while let Some(r) = rows.next()? {
            let meta: serde_json::Value = serde_json::from_str(&r.get::<_, String>(2)?)?;
            let field = |key: &str| meta[key].as_str().unwrap_or_default().to_string();
            result.push(Summary {
                id: r.get::<_, String>(0)?.parse()?,
                name: r.get(1)?,
                engine: field("engine"),
                root: field("root"),
                missing_root: super::missing_root(&field("root")),
                source: field("source_lang"),
                target: field("target_lang"),
                build: field("game_version"),
                patch: field("patch_version"),
                pinned: r.get(3)?,
                archived: r.get(4)?,
                last_file: r.get(5)?,
                last_id: r.get(6)?,
                opened: r.get(7)?,
                total: r.get(8)?,
                translated: r.get(9)?,
                reviewed: r.get(10)?,
                trashed_at: r.get(11)?,
                trash_token: r
                    .get::<_, Option<String>>(12)?
                    .map(|s| s.parse())
                    .transpose()?,
                storage_bytes: r.get(13)?,
                details: serde_json::from_str(&r.get::<_, String>(14)?)?,
                pending: r.get(15)?,
                unity_scan: meta
                    .get("unity_scan")
                    .filter(|scan| {
                        meta["engine"] == "unity"
                            && scan["details"]
                                .as_array()
                                .is_some_and(|v| v.len() <= UnityScan::MAX_DETAILS)
                    })
                    .and_then(|scan| UnityScan::deserialize(scan).ok())
                    .filter(|scan| scan.skipped > 0 && scan.skipped >= scan.details.len()),
            });
        }
        Ok(result)
    }

    /// Correct a mislabeled source without re-keying any segment or changing the original import.
    pub fn correct_source(&self, id: Uuid, expected: &str, source: &str) -> Result<()> {
        if self.db.execute(
            "UPDATE projects SET metadata=json_set(metadata,'$.source_lang',?1)
            WHERE id=?2 AND trash_token IS NULL AND json_extract(metadata,'$.source_lang')=?3
            AND lower(json_extract(metadata,'$.target_lang'))<>lower(?1)",
            params![source, id.to_string(), expected],
        )? != 1
        {
            return Err("Dự án đã thay đổi hoặc ngôn ngữ nguồn trùng với đích.".into());
        }
        Ok(())
    }

    pub fn set_flags(&self, id: Uuid, pinned: bool, archived: bool) -> Result<()> {
        if self.db.execute(
            "UPDATE projects SET pinned=?,archived=? WHERE id=? AND trash_token IS NULL",
            params![pinned, archived, id.to_string()],
        )? != 1
        {
            return Err("Không tìm thấy dự án".into());
        }
        Ok(())
    }

    pub fn resume(&self, id: Uuid, file: &str, segment: &str) -> Result<()> {
        if self.db.execute("UPDATE projects SET last_file=?2,last_id=?3,opened=unixepoch() WHERE id=?1 AND trash_token IS NULL
            AND EXISTS(SELECT 1 FROM segments WHERE project_id=?1 AND legacy_id=?3 AND json_extract(data,'$.file')=?2)",
            params![id.to_string(),file,segment])?!=1{
            return Err("Không tìm thấy câu trong dự án".into())
        }
        Ok(())
    }
}
