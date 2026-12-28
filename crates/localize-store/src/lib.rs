//! SQLite owns a copy. Never open a game file for writing during import.
mod activity;
mod studio;
mod workbench;
pub use studio::{Character, Details, Studio};
pub use workbench::Brief;
mod updates;
pub use updates::{Plan, Snapshot};
mod editor;
pub use editor::{Bundle, Dictionary, Edit, Row};
mod trash;
pub use trash::{TrashAction, TrashItem};
mod library;
pub use library::Summary;
use localize_core::{Entry, Project};
use rusqlite::{params, Connection, DatabaseName, TransactionBehavior};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, fs, path::Path};
use uuid::Uuid;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
pub struct Store {
    db: Connection,
}

#[derive(Serialize, Debug)]
pub struct Report {
    pub total: usize,
    pub missing_root: bool,
    pub duplicates: BTreeSet<String>,
    pub unknown: BTreeSet<String>,
    pub fingerprint: String,
}

fn contains_credentials(value: &serde_json::Value) -> bool {
    match value {
        serde_json::Value::Object(items) => items.iter().any(|(key, v)| {
            matches!(
                key.to_ascii_lowercase().replace(['_', '-'], "").as_str(),
                "apikey"
                    | "apikeys"
                    | "bridgesecret"
                    | "accesstoken"
                    | "authorization"
                    | "password"
            ) || contains_credentials(v)
        }),
        serde_json::Value::Array(items) => items.iter().any(contains_credentials),
        _ => false,
    }
}

fn missing_root(root: &str) -> bool {
    let path = Path::new(root);
    // Windows canonicalize returns a verbatim disk path. Never probe UNC or device paths.
    #[cfg(windows)]
    let local = matches!(
        path.components().next(),
        Some(std::path::Component::Prefix(p))
            if matches!(p.kind(), std::path::Prefix::Disk(_) | std::path::Prefix::VerbatimDisk(_))
    );
    #[cfg(not(windows))]
    let local = !root.replace('\\', "/").starts_with("//");
    !local || !path.is_absolute() || !path.is_dir()
}

fn parse(raw: &[u8]) -> Result<(Project, Report)> {
    let data: serde_json::Value =
        serde_json::from_slice(raw.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(raw))?;
    if contains_credentials(&data) {
        return Err("Tệp có trường thông tin xác thực. Hãy loại bỏ trước khi nhập.".into());
    }
    let p: Project = serde_json::from_value(data)?;
    let mut seen = BTreeSet::new();
    let mut duplicates = BTreeSet::new();
    let mut unknown: BTreeSet<_> = p.extra.keys().cloned().collect();
    for e in &p.entries {
        if e.id.trim().is_empty() || !seen.insert(&e.id) {
            duplicates.insert(e.id.clone());
        }
        unknown.extend(e.extra.keys().cloned());
    }
    let report = Report {
        total: p.entries.len(),
        missing_root: missing_root(&p.root),
        duplicates,
        unknown,
        fingerprint: format!("{:x}", Sha256::digest(raw)),
    };
    Ok((p, report))
}

pub fn inspect(raw: &[u8]) -> Result<Report> {
    Ok(parse(raw)?.1)
}

pub fn preview(path: &Path) -> Result<Report> {
    Ok(parse(&fs::read(path)?)?.1)
}

const SCHEMA: &str = "
CREATE TABLE projects (
 id TEXT PRIMARY KEY NOT NULL, name TEXT NOT NULL, metadata TEXT NOT NULL,
 fingerprint TEXT NOT NULL, original BLOB NOT NULL
);
CREATE INDEX project_source ON projects(fingerprint);
CREATE TABLE segments (
 project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
 ordinal INTEGER NOT NULL, legacy_id TEXT NOT NULL, data TEXT NOT NULL,
 PRIMARY KEY(project_id,ordinal), UNIQUE(project_id,legacy_id)
);
PRAGMA user_version=1;";

impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        let backup = path.is_file() && path.metadata()?.len() > 0;
        let mut db = Connection::open(path)?;
        db.pragma_update(None, "foreign_keys", true)?;
        let version: i64 = db.pragma_query_value(None, "user_version", |r| r.get(0))?;
        match version {
            0..=8 => {
                if backup {
                    db.backup(
                        DatabaseName::Main,
                        path.with_extension(format!("{}.bak", Uuid::new_v4())),
                        None,
                    )?;
                }
                let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
                if version == 0 {
                    tx.execute_batch(SCHEMA)?;
                }
                if version < 2 {
                    tx.execute_batch(library::MIGRATION)?;
                }
                if version < 3 {
                    tx.execute_batch(editor::MIGRATION)?;
                }
                if version < 4 {
                    tx.execute_batch(updates::MIGRATION)?;
                }
                if version < 5 {
                    tx.execute_batch(trash::MIGRATION)?;
                }
                if version < 6 {
                    tx.execute_batch(studio::MIGRATION)?;
                }
                if version < 7 {
                    tx.execute_batch(activity::MIGRATION)?;
                }
                if version < 8 {
                    tx.execute_batch(
                        "ALTER TABLE projects ADD COLUMN family TEXT;
                  CREATE INDEX project_family ON projects(family);
                  PRAGMA user_version=8;",
                    )?;
                }
                tx.execute_batch(workbench::MIGRATION)?;
                tx.commit()?;
            }
            9 => {}
            _ => return Err("Phiên bản dữ liệu không được hỗ trợ".into()),
        }
        Ok(Self { db })
    }

    pub fn count(&self) -> Result<usize> {
        Ok(self
            .db
            .query_row("SELECT COUNT(*) FROM projects", [], |r| r.get(0))?)
    }

    pub fn import(&mut self, path: &Path, copy: bool) -> Result<Uuid> {
        self.import_bytes(
            &fs::read(path)?,
            path.file_stem().and_then(|v| v.to_str()).unwrap_or("Dự án"),
            copy,
        )
    }

    pub fn import_bytes(&mut self, raw: &[u8], name: &str, copy: bool) -> Result<Uuid> {
        self.insert(raw, name, copy, None)
    }
    pub fn editions(&self, id: Uuid) -> Result<Vec<(String, String)>> {
        let mut q=self.db.prepare("SELECT id,json_extract(metadata,'$.target_lang') FROM live_projects WHERE COALESCE(family,id)=(SELECT COALESCE(family,id) FROM live_projects WHERE id=?) ORDER BY 2")?;
        let rows = q.query_map([id.to_string()], |row| Ok((row.get(0)?, row.get(1)?)))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
    pub fn new_edition(&mut self, id: Uuid, target: &str) -> Result<Uuid> {
        let mut p = self.project(id)?;
        if target.is_empty()
            || target.eq_ignore_ascii_case(&p.source_lang)
            || self
                .editions(id)?
                .iter()
                .any(|(_, code)| code.eq_ignore_ascii_case(target))
        {
            return Err("Ngôn ngữ này đã có trong dự án.".into());
        }
        // A CSV or catalog slot may not exist for the new language. Patching
        // still resolves every key against a fresh extraction for that slot.
        p.target_lang = target.into();
        p.project_id = None;
        for e in &mut p.entries {
            e.translation.clear();
            e.reviewed = false;
            e.needs_review = false;
            e.revision = 0;
        }
        let name: String = self.db.query_row(
            "SELECT name FROM live_projects WHERE id=?",
            [id.to_string()],
            |r| r.get(0),
        )?;
        self.insert(&serde_json::to_vec(&p)?, &name, true, Some(id))
    }
    fn insert(&mut self, raw: &[u8], name: &str, copy: bool, parent: Option<Uuid>) -> Result<Uuid> {
        let (mut p, report) = parse(raw)?;
        if !report.duplicates.is_empty() {
            return Err("ID câu bị thiếu hoặc trùng".into());
        }
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        if !copy {
            let (present, live): (bool, bool) = tx.query_row(
                "SELECT COUNT(*)>0,COUNT(*) FILTER (WHERE trash_token IS NULL)>0 FROM projects
                    WHERE fingerprint=?1 OR id=?2",
                params![report.fingerprint, p.project_id.map(|id| id.to_string())],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?;
            if live {
                return Err("Dự án đã được nhập. Có thể chọn tạo bản sao.".into());
            }
            if present {
                return Err("Dự án nằm trong Thùng rác. Hãy khôi phục hoặc nhập bản sao.".into());
            }
        }
        let uuid = if copy {
            Uuid::new_v4()
        } else {
            p.project_id.unwrap_or_else(Uuid::new_v4)
        };
        p.project_id = Some(uuid);
        let id = uuid.to_string();
        let entries = std::mem::take(&mut p.entries);
        tx.execute(
            "INSERT INTO projects(id,name,metadata,fingerprint,original) VALUES(?,?,?,?,?)",
            params![
                id,
                name,
                serde_json::to_string(&p)?,
                report.fingerprint,
                raw
            ],
        )?;
        {
            let mut stmt = tx.prepare(
                "INSERT INTO segments(project_id,ordinal,legacy_id,data) VALUES(?,?,?,?)",
            )?;
            for (index, entry) in entries.iter().enumerate() {
                stmt.execute(params![id, index, entry.id, serde_json::to_string(entry)?])?;
            }
        }
        if let Some(parent) = parent {
            let parent = parent.to_string();
            let changed=tx.execute("UPDATE projects SET family=(SELECT COALESCE(family,id) FROM live_projects WHERE id=?1), details=(SELECT details FROM live_projects WHERE id=?1) WHERE id=?2 AND EXISTS(SELECT 1 FROM live_projects WHERE id=?1) AND NOT EXISTS (SELECT 1 FROM projects WHERE COALESCE(family,id)=(SELECT COALESCE(family,id) FROM live_projects WHERE id=?1) AND lower(json_extract(metadata,'$.target_lang'))=lower(?3))",params![parent,id,p.target_lang])?;
            if changed != 1 {
                return Err("Bản ngôn ngữ đã có, hãy kiểm tra cả Thùng rác.".into());
            }
        }
        p.entries = entries;
        if read_project(&tx, uuid)? != p {
            return Err("Dữ liệu nhập không khớp".into());
        }
        tx.commit()?;
        Ok(uuid)
    }

    pub fn source(&self, id: Uuid) -> Result<Vec<u8>> {
        Ok(self.db.query_row(
            "SELECT original FROM live_projects WHERE id=?",
            [id.to_string()],
            |r| r.get(0),
        )?)
    }

    pub fn project(&self, id: Uuid) -> Result<Project> {
        read_project(&self.db, id)
    }
}

fn read_project(db: &Connection, uuid: Uuid) -> Result<Project> {
    let id = uuid.to_string();
    let data: String = db.query_row(
        "SELECT metadata FROM live_projects WHERE id=?",
        [&id],
        |r| r.get(0),
    )?;
    let mut p: Project = serde_json::from_str(&data)?;
    let mut stmt = db.prepare("SELECT data FROM segments WHERE project_id=? ORDER BY ordinal")?;
    let mut rows = stmt.query([id])?;
    while let Some(row) = rows.next()? {
        p.entries
            .push(serde_json::from_str::<Entry>(&row.get::<_, String>(0)?)?);
    }
    Ok(p)
}

#[cfg(test)]
mod migration_tests {
    use super::*;
    #[test]
    fn v4_library_is_backed_up_once_and_keeps_archived_rows() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let file = tmp.path().join("library.sqlite");
        let db = Connection::open(&file)?;
        for sql in [
            SCHEMA,
            library::MIGRATION,
            editor::MIGRATION,
            updates::MIGRATION,
        ] {
            db.execute_batch(sql)?;
        }
        let id = Uuid::new_v4();
        db.execute("INSERT INTO projects(id,name,metadata,fingerprint,original,pinned,archived) VALUES(?,'Cảng','{}','sample',x'ff',1,1)",[id.to_string()])?;
        drop(db);
        for _ in 0..2 {
            let store = Store::open(&file)?;
            let row = store.list()?.remove(0);
            assert!(row.archived && row.pinned && row.trash_token.is_none());
            assert_eq!(row.id, id);
            assert_eq!(store.source(id)?, vec![0xff]);
            assert_eq!(
                store
                    .db
                    .pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))?,
                9
            );
        }
        let copies: Vec<_> = fs::read_dir(tmp.path())?
            .flatten()
            .filter(|e| e.path().extension().is_some_and(|ext| ext == "bak"))
            .collect();
        assert_eq!(copies.len(), 1);
        let backup = Connection::open(copies[0].path())?;
        assert_eq!(
            backup.pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))?,
            4
        );
        assert_eq!(
            backup.query_row("SELECT name FROM projects", [], |r| r.get::<_, String>(0))?,
            "Cảng"
        );
        Ok(())
    }
}
