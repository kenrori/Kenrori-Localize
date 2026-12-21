use super::*;
use serde_json::{json, Value};

pub const MIGRATION:&str="
ALTER TABLE projects ADD COLUMN auto_copy INTEGER NOT NULL DEFAULT 0;
ALTER TABLE projects ADD COLUMN last_copy INTEGER NOT NULL DEFAULT 0;
CREATE TABLE flags(project TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,segment TEXT NOT NULL,star INTEGER NOT NULL,later INTEGER NOT NULL,PRIMARY KEY(project,segment));
CREATE TABLE activity(project TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,day TEXT NOT NULL,drafts INTEGER NOT NULL,reviews INTEGER NOT NULL,PRIMARY KEY(project,day));
PRAGMA user_version=7;";

pub fn record(db: &Connection, id: Uuid, rows: &[Entry]) -> Result<()> {
    let reviews = rows.iter().filter(|e| e.reviewed).count();
    db.execute("INSERT INTO activity VALUES(?1,date('now','localtime'),?2,?3) ON CONFLICT(project,day) DO UPDATE SET drafts=drafts+excluded.drafts,reviews=reviews+excluded.reviews",params![id.to_string(),rows.len()-reviews,reviews])?;
    let enabled: bool = db.query_row(
        "SELECT auto_copy AND last_copy<unixepoch()-86400 FROM live_projects WHERE id=?",
        [id.to_string()],
        |r| r.get(0),
    )?;
    if enabled {
        save(db, id)?;
    }
    Ok(())
}
fn save(db: &Connection, id: Uuid) -> Result<()> {
    updates::freeze(db, &read_project(db, id)?)?;
    db.execute(
        "UPDATE projects SET last_copy=unixepoch() WHERE id=?",
        [id.to_string()],
    )?;
    Ok(())
}
impl Store {
    pub fn mark(&self, id: Uuid, key: &str, star: bool, later: bool) -> Result<()> {
        editor::segment(&self.db, id, key)?;
        if star || later {
            self.db.execute(
                "INSERT OR REPLACE INTO flags VALUES(?,?,?,?)",
                params![id.to_string(), key, star, later],
            )?;
        } else {
            self.db.execute(
                "DELETE FROM flags WHERE project=? AND segment=?",
                params![id.to_string(), key],
            )?;
        }
        Ok(())
    }
    pub fn flags(&self, id: Uuid) -> Result<Value> {
        let mut s=self.db.prepare("SELECT segment,star,later FROM flags WHERE project=? AND project IN(SELECT id FROM live_projects)")?;
        let rows = s.query_map([id.to_string()], |r| {
            Ok((
                r.get::<_, String>(0)?,
                json!([r.get::<_, bool>(1)?, r.get::<_, bool>(2)?]),
            ))
        })?;
        Ok(Value::Object(rows.collect::<rusqlite::Result<_>>()?))
    }
    pub fn activity(&self, id: Uuid) -> Result<Value> {
        let enabled: bool = self.db.query_row(
            "SELECT auto_copy FROM live_projects WHERE id=?",
            [id.to_string()],
            |r| r.get(0),
        )?;
        let mut s = self.db.prepare(
            "SELECT day,drafts,reviews FROM activity WHERE project=? ORDER BY day DESC LIMIT 30",
        )?;
        let days = s
            .query_map([id.to_string()], |r| {
                Ok(json!([
                    r.get::<_, String>(0)?,
                    r.get::<_, usize>(1)?,
                    r.get::<_, usize>(2)?
                ]))
            })?
            .collect::<rusqlite::Result<Vec<Value>>>()?;
        Ok(json!({"enabled":enabled,"days":days,"copies":self.history(id)?}))
    }
    pub fn checkpoint(&mut self, id: Uuid, auto: Option<bool>) -> Result<Value> {
        let db = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        if let Some(value) = auto {
            db.execute(
                "UPDATE projects SET auto_copy=? WHERE id=? AND trash_token IS NULL",
                params![value, id.to_string()],
            )?;
        } else {
            save(&db, id)?;
        }
        db.commit()?;
        self.activity(id)
    }
}
